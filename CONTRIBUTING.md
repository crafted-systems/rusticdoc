# Contributing to rusticdoc

Thanks for taking the time. Bug reports, fixes, documentation and new template features are all welcome.

## Before you start

- **A question** about using rusticdoc goes in the [documentation](https://rusticdoc.com/docs/) first, then in an issue labelled `question`.
- **A security problem** is never a public issue. Report it privately as [SECURITY.md](SECURITY.md) describes.
- **A bug** needs the version or image tag you ran, the request you sent and, where you can share one, a small template that reproduces it. The [bug report form](https://github.com/crafted-systems/rusticdoc/issues/new?template=bug.yml) asks for each.
- **A larger change**, such as a new endpoint, a new template format or a change to the request shape, starts as an issue. Agree the design there before writing code, so the work isn't wasted.

Check the [known limits](https://rusticdoc.com/docs/project/known-limits/) before reporting something as a bug. Issues labelled [`good first issue`](https://github.com/crafted-systems/rusticdoc/labels/good%20first%20issue) are small and self-contained.

## Build and test

You need the Rust toolchain named in [`rust-toolchain.toml`](rust-toolchain.toml), which `rustup` installs for you.

```bash
make test      # unit and integration tests, no LibreOffice needed
make lint      # rustfmt and clippy, warnings are errors
make run       # the service on 127.0.0.1:9027 with pretty logs
make docker    # the image
```

The service looks for LibreOffice, qpdf and pdfcpu at fixed paths, not on your `PATH`. Set `RUSTICDOC_LIBREOFFICE_BIN`, `RUSTICDOC_QPDF_BIN` and `RUSTICDOC_PDFCPU_BIN` if yours are elsewhere; the [configuration reference](https://rusticdoc.com/docs/reference/configuration/) lists the paths it tries. Filling a template needs none of them, and converting to PDF needs LibreOffice, so `make docker` is the simplest way to try a conversion.

Some checks need Docker, and CI runs them on the image:

```bash
make outbound    # crafted documents must reach no network and read no local file
make isolation   # secrets stay out of worker processes, and /proc stays closed
make disk        # one conversion cannot fill the disk
make replicas    # several containers on one store
make sign-check  # signs at every level, then validates with pdfsig and pyHanko
```

## Where things live

| Path | Holds |
|---|---|
| `crates/template` | The template engine: tags, filters, loops and conditions |
| `crates/core` | The pipeline, the engines and the render worker |
| `crates/server` | The HTTP API, authentication, webhooks, metrics and OpenAPI |
| `crates/cli` | The `rusticdoc` binary: the CLI and `serve` |
| `site/` | rusticdoc.com and the documentation. See [`site/README.md`](site/README.md) |
| `skills/` | The agent skills. Their references are generated from the docs |
| `test/` | Checks that run against the image |

## Generated files

Three things are generated and committed, and CI fails when one is out of date:

- **`openapi.json`**: run `make openapi` after changing a route, a field or its description.
- **`skills/`**: run `make agent-docs` after changing a guide the skills copy from.
- **`site/src/content/docs/docs/reference/`**: the API and CLI reference. Don't edit these by hand.

## Pull requests

- Branch from `main` and keep one change to a pull request.
- Add a test for the behaviour you change. A bug fix comes with a test that fails without it.
- Run `make lint` and `make test` before you push.
- Update the documentation in `site/` in the same pull request when behaviour changes. The site's own README covers languages and wording.
- Add a line to the [changelog](site/src/content/docs/docs/project/changelog.md) for anything a user would notice.
- Title the pull request with the area and what changed, as the history does: `Image: the text library LibreOffice needs is installed from Debian stable`.

A change that touches how templates are sandboxed, how secrets reach worker processes or what a document can reach is reviewed with extra care. Say in the description what you considered.

## Licence

rusticdoc is licensed under [Apache-2.0](LICENSE). By opening a pull request you agree that your contribution is licensed under the same terms.
