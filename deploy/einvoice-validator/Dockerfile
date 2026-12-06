# syntax=docker/dockerfile:1.7
# An EN 16931 validator to run beside rusticdoc, built on Mustang. From the
# project root:
#   docker build -t rusticdoc-einvoice-validator deploy/einvoice-validator
# and point rusticdoc at it with
#   RUSTICDOC_EINVOICE_VALIDATOR_URL=http://einvoice-validator:8080/

ARG MUSTANG_VERSION=2.26.0

FROM eclipse-temurin:21-jdk AS build
ARG MUSTANG_VERSION
WORKDIR /src
ADD --checksum=sha256:42d7868cb68264874a7b8cab4c3587b03b23ccc7cd72373da917f66758bb9736 \
    https://repo1.maven.org/maven2/org/mustangproject/Mustang-CLI/${MUSTANG_VERSION}/Mustang-CLI-${MUSTANG_VERSION}.jar \
    mustang.jar
COPY Validator.java .
RUN javac -cp mustang.jar -d classes Validator.java

FROM eclipse-temurin:21-jre
WORKDIR /app
COPY --from=build --chmod=0644 /src/mustang.jar /app/mustang.jar
COPY --from=build --chmod=0755 /src/classes /app/classes
USER 65532:65532
EXPOSE 8080
HEALTHCHECK --interval=30s --timeout=5s CMD ["bash", "-c", "exec 3<>/dev/tcp/127.0.0.1/8080 && printf 'GET /health HTTP/1.0\\r\\n\\r\\n' >&3 && grep -q ok <&3"]
ENTRYPOINT ["java", "-Xss8m", "-cp", "/app/mustang.jar:/app/classes", "Validator"]
