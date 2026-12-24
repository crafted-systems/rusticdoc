# syntax=docker/dockerfile:1
#
# Builds the rusticdoc service image: one Rust binary on Debian 13 with
# LibreOffice (from trixie-backports) and its Python UNO bridge, qpdf,
# pdfcpu, and poppler's pdftoppm for template previews (libpoppler itself
# comes with LibreOffice's PDF import). No Node, Java or Chromium. Build
# from the project root:
#   docker build -t rusticdoc .

# Base images are pinned by digest; dependabot's docker ecosystem keeps them fresh.

# ----------------------------------------------
# pdfcpu, a static Go binary, verified through the Go checksum database.
# ----------------------------------------------
FROM golang:1-trixie@sha256:0927a69e8e51ee2a7c8a9eebd81faf0dc9b363f3192a7e84f8c9b41635565f3c AS pdfcpu
ARG PDFCPU_VERSION=v0.16.4
RUN CGO_ENABLED=0 GOBIN=/out go install -ldflags "-s -w -X 'main.version=$PDFCPU_VERSION' -X 'github.com/pdfcpu/pdfcpu/pkg/pdfcpu/model.VersionStr=$PDFCPU_VERSION'" \
    github.com/pdfcpu/pdfcpu/cmd/pdfcpu@$PDFCPU_VERSION

# ----------------------------------------------
# Build
# ----------------------------------------------
FROM rust:1.100.1-slim-trixie@sha256:391b75c3f92c9be38199a8c5b93a4e05394f1b33e288aac99f327706f918a578 AS build
WORKDIR /src
# Dependencies first, so source edits do not refetch them.
COPY Cargo.toml Cargo.lock ./
COPY crates/template/Cargo.toml crates/template/Cargo.toml
COPY crates/core/Cargo.toml crates/core/Cargo.toml
COPY crates/server/Cargo.toml crates/server/Cargo.toml
COPY crates/cli/Cargo.toml crates/cli/Cargo.toml
RUN mkdir -p crates/template/src crates/core/src crates/server/src crates/cli/src \
    && echo 'pub fn placeholder() {}' > crates/template/src/lib.rs \
    && echo 'pub fn placeholder() {}' > crates/core/src/lib.rs \
    && echo 'pub fn placeholder() {}' > crates/server/src/lib.rs \
    && echo 'fn main() {}' > crates/cli/src/main.rs \
    && cargo build --release --locked -p rusticdoc \
    && rm -rf crates/*/src
COPY crates ./crates
# The missing-font report reads the image's font aliases at compile time.
COPY deploy/fonts.conf deploy/fonts-class.conf deploy/
# Touch so cargo sees the real sources as newer than the placeholders.
RUN find crates -name '*.rs' -exec touch {} + \
    && cargo build --release --locked -p rusticdoc \
    && cp target/release/rusticdoc /rusticdoc

# ----------------------------------------------
# Runtime
# ----------------------------------------------
FROM debian:13-slim@sha256:8aa5a7bf5a1955bddbe7d74fcdd0b91ab30e74362a8b73af672b0481b35b44a0 AS runtime

ENV TZ=UTC LANG=C.UTF-8 LC_ALL=C.UTF-8

LABEL org.opencontainers.image.title="rusticdoc" \
      org.opencontainers.image.description="Keep document layout out of your code: fill Word, Excel, PowerPoint, HTML and PDF form templates from JSON, convert with LibreOffice and finish PDFs in one container." \
      org.opencontainers.image.url="https://rusticdoc.com" \
      org.opencontainers.image.documentation="https://rusticdoc.com/docs/" \
      org.opencontainers.image.source="https://github.com/crafted-systems/rusticdoc" \
      org.opencontainers.image.licenses="Apache-2.0" \
      org.opencontainers.image.base.name="debian:13-slim"

COPY deploy/dpkg-excludes /etc/dpkg/dpkg.cfg.d/rusticdoc
RUN groupadd --gid 1001 rusticdoc \
    && useradd --uid 1001 --gid rusticdoc --shell /usr/sbin/nologin --home /home/rusticdoc --no-create-home rusticdoc \
    && mkdir -p /home/rusticdoc /fonts /font-rules /assets \
    && echo "deb http://deb.debian.org/debian trixie-backports main" >> /etc/apt/sources.list \
    && apt-get update -qq \
    && apt-get upgrade -yqq \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends \
        ca-certificates qpdf poppler-utils fontconfig python3 \
        fonts-crosextra-carlito fonts-crosextra-caladea fonts-liberation fonts-liberation2 \
        fonts-dejavu fonts-noto-cjk fonts-noto-color-emoji fonts-noto-core \
        hyphen-en-us hyphen-en-gb hyphen-de hyphen-fr hyphen-es hyphen-it hyphen-nl hyphen-pt-pt hyphen-pt-br \
        # Backports has a newer libexttextcat-data, which its LibreOffice cannot
        # use. With this here first, apt keeps the one that goes with it.
        libexttextcat-2.0-0 \
    && DEBIAN_FRONTEND=noninteractive apt-get install -y -qq --no-install-recommends -t trixie-backports \
        libreoffice-writer libreoffice-calc libreoffice-impress libreoffice-draw libreoffice-math python3-uno \
    # GStreamer is installed because LibreOffice's package asks for it, to play
    # video and sound in a slide show. A conversion plays nothing, and no decoder
    # is installed for it to play with. An empty package that provides the two
    # names takes their place, so apt still finds every dependency met and can
    # install on top of this image.
    && mkdir -p /tmp/no-gstreamer/DEBIAN \
    && printf 'Package: rusticdoc-no-gstreamer\nVersion: 1\nArchitecture: all\nMaintainer: rusticdoc <https://github.com/crafted-systems/rusticdoc>\nProvides: libgstreamer1.0-0 (= %s), libgstreamer-plugins-base1.0-0 (= %s)\nDescription: Stands in for GStreamer, which this image leaves out\n LibreOffice asks for GStreamer to play video and sound in a slide show.\n rusticdoc converts documents and plays nothing, so the libraries are not\n installed. This package has no files.\n' \
        "$(dpkg-query -W -f='${Version}' libgstreamer1.0-0)" "$(dpkg-query -W -f='${Version}' libgstreamer-plugins-base1.0-0)" \
        > /tmp/no-gstreamer/DEBIAN/control \
    && dpkg-deb --build /tmp/no-gstreamer /tmp/no-gstreamer.deb \
    && dpkg -i /tmp/no-gstreamer.deb \
    && apt-get purge -y -qq libgstreamer1.0-0 libgstreamer-plugins-base1.0-0 liborc-0.4-0t64 \
    # Programs nothing here runs. LibreOffice's OpenPGP library needs only gpg, so
    # the rest of GnuPG goes, with its network daemon; so does mount.
    && apt-get purge -y -qq gnupg gnupg-l10n gpgsm gpg-agent dirmngr pinentry-curses mount \
    && rm -rf /var/lib/apt/lists/* /tmp/* /var/tmp/* \
    # Arbitrary user IDs, as on OpenShift: group 0 owns the home directory.
    && usermod -aG root rusticdoc \
    && chgrp -R 0 /home/rusticdoc /fonts /font-rules /assets \
    && chmod -R g=u /home/rusticdoc /fonts /font-rules /assets

# LibreOffice has no setting that stops its HTML loader fetching stylesheets, so
# beside the dead proxy in its profile, its HTTP, WebDAV and CMIS providers go.
# Its media player goes with them: GStreamer, the library it plays through, is
# not in the image.
RUN rm -f /usr/lib/libreoffice/program/libucpdav1.so /usr/lib/libreoffice/program/libucpcmis1lo.so \
        /usr/lib/libreoffice/program/libavmediagst.so

COPY deploy/fonts.conf /etc/fonts/conf.d/100-rusticdoc.conf
COPY deploy/fonts-class.conf /etc/fonts/conf.d/101-rusticdoc-class.conf
COPY --from=pdfcpu /out/pdfcpu /usr/bin/pdfcpu
COPY --from=build /rusticdoc /usr/bin/rusticdoc
COPY LICENSE /usr/share/doc/rusticdoc/LICENSE

ENV RUSTICDOC_LIBREOFFICE_BIN=/usr/lib/libreoffice/program/soffice.bin \
    RUSTICDOC_QPDF_BIN=/usr/bin/qpdf \
    RUSTICDOC_PDFCPU_BIN=/usr/bin/pdfcpu \
    RUSTICDOC_FONTS_DIR=/fonts \
    RUSTICDOC_FONT_RULES_DIR=/font-rules \
    RUSTICDOC_ASSETS_DIR=/assets \
    RUSTICDOC_LOG_FORMAT=json

USER rusticdoc
WORKDIR /home/rusticdoc
VOLUME ["/fonts", "/assets"]
EXPOSE 9027
HEALTHCHECK --interval=30s --timeout=6s --start-period=20s --retries=3 CMD ["/usr/bin/rusticdoc", "health"]
# As PID 1 it reaps and forwards signals itself, so that /proc/1/environ, which holds
# the service's secrets, can be closed to the user LibreOffice runs as.
ENTRYPOINT ["/usr/bin/rusticdoc"]
CMD ["serve"]
