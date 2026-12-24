# SDKs

Client libraries are generated from the service's own OpenAPI description, so they never drift from the API. Each comes out as a package for its registry. The TypeScript, Rust and Go ones are published, since 0.10.2; the Python one waits for its project on PyPI.

| Language | Package | Command |
|---|---|---|
| TypeScript, `fetch`-based | `@crafted-systems/rusticdoc` for npm | `make sdk-typescript` → `sdk/typescript` |
| Python | `rusticdoc` for PyPI | `make sdk-python` → `sdk/python` |
| Go | `github.com/crafted-systems/rusticdoc/sdk/go` | `make sdk-go` → `sdk/go` |
| Rust, asynchronous, on `reqwest` | `rusticdoc-client` for crates.io | `make sdk-rust` → `sdk/rust` |
| All four | | `make sdk` |

`make openapi` refreshes `openapi.json` first, and CI fails if it is stale. Generation runs `openapi-generator` from its Docker image, so it needs only Docker and Python 3. The generated folders are not committed.

| File | What it does |
|---|---|
| `generate.sh` | Runs the generator, then `finish.py` |
| `typescript.lock.json` | The lock the TypeScript package is built from: one exact compiler. `generate.sh` says how to make it again |
| `finish.py` | Puts the project's name, licence, links and README on each package, and drops the files the generator writes for other hosts. It also mends one type the Rust generator gets wrong |
| `readme/` | The README each package is published with. Its example is what `smoke/` runs |
| `check.sh` | Starts a service from an image with a store, builds each client and runs `smoke/` against it |
| `smoke/` | Five calls per language with the sample invoice: version, template upload, render to PDF, metadata write and metadata read |

`make sdk-check IMAGE=ghcr.io/crafted-systems/rusticdoc:0.10.2` runs the check. CI runs it on every change, against the image it has just built. It needs Node.js 20 or newer, Python 3.9 or newer, Go and Rust.

The generated `render` sends a JSON body, so it takes a stored template's `templateId` and not a file. In Go the form field `ctx` is `TemplateCtx`, because `ctx` is the request context, and a file the service returns has no extension, so a result is copied to a `.pdf` name before it goes to a PDF operation. In Rust the crate is `rusticdoc-client` because `rusticdoc` is the command-line tool's crate, a file is sent from a path, and an optional field of a request body is an `Option` of an `Option`.

## Publishing

`.github/workflows/sdk.yml` runs when a GitHub release is published, or by hand from `main` for a release that is already out. It generates the clients from that release's `openapi.json`, packs them, and runs the check against that release's image. A registry's job runs only once its repository variable is `true`.

| Registry | Switch | What has to exist first |
|---|---|---|
| npm | `PUBLISH_NPM` | The `crafted-systems` organisation on npm, which owns the `@crafted-systems` scope. The first publish needs an access token in the secret `NPM_TOKEN`. After it, add this repository, `sdk.yml` and the environment `publish` as the package's trusted publisher and delete the secret. A new trusted publisher on npm allows only `npm stage publish` unless direct publishing is also allowed, and this workflow runs `npm publish` |
| PyPI | `PUBLISH_PYPI` | A pending trusted publisher for the project `rusticdoc`: this repository, workflow `sdk.yml`, environment `publish`. The first run makes the project |
| crates.io | `PUBLISH_CRATES` | The first publish needs an API token in the secret `CRATES_TOKEN`. After it, add this repository, `sdk.yml` and the environment `publish` as the crate's trusted publisher and delete the secret |
| Go | `PUBLISH_GO` | Nothing. The job pushes the tag `sdk/go/v<version>`, on a commit that adds the module to the release's tree |

The publishing jobs run in the environment `publish`, and so does the job that copies the image to Docker Hub. The environment is limited to `main` and `v0.*` tags, and the tokens are its secrets and not the repository's, so a copy of a workflow on another branch cannot reach a registry. Required reviewers on it would make each publish wait for a person.

A registry never takes the same version twice, and a Go version must never move, so a second run for a release fails at that job.

What the build trusts: the generator's image by digest, run without a network; the TypeScript compiler by the lock in `typescript.lock.json`; and Python's `build` 1.3.0 with the setuptools it fetches, which is not locked. The packages are packed and put away before the check installs any client's dependencies; the Rust and Go ones for the check are not locked either. The crate is published without building it again, so no dependency's build script runs beside the token.

The image is copied to Docker Hub by `release.yml` at each release, with the variables `DOCKERHUB_IMAGE` (`craftedsystems/rusticdoc`) and `DOCKERHUB_USERNAME` and the secret `DOCKERHUB_TOKEN` in the environment `publish`. `dockerhub.yml`, run by hand from `main`, copies a release that is already out. The text for the repository's page there is `deploy/dockerhub.md`, pasted in by hand.

## Plain HTTP

Every endpoint is one multipart request, so a plain HTTP client works without an SDK. For example, in TypeScript:

```ts
const form = new FormData();
form.append("template", new Blob([templateBytes]), "invoice.docx");
form.append("data", JSON.stringify({ customer: { name: "Ada" } }));
form.append("steps", "convert,pdfa");
form.append("pdfa", "PDF/A-2b");

const res = await fetch("http://localhost:9027/v1/render", {
  method: "POST",
  headers: { "X-Api-Key": process.env.RUSTICDOC_API_KEY! },
  body: form,
});
const pdf = await res.arrayBuffer();
```

## Webhooks

Add `X-Rusticdoc-Webhook-Url` (and optionally `X-Rusticdoc-Webhook-Error-Url`) to any request to get `204` at once and the result delivered by HTTP. When `RUSTICDOC_WEBHOOK_SECRET` is set, each delivery and event carries `X-Rusticdoc-Timestamp`, `X-Rusticdoc-Event` and `X-Rusticdoc-Signature: v1=<hex HMAC-SHA256 of "<timestamp>.<event>.<request id>.<body>">`, with the request id from `X-Request-Id`. Each caller signs with its own key, `HMAC-SHA256(secret, principal)`; with no credentials configured, the secret itself. `rusticdoc webhook-secret --api-key <key>` prints a caller's key in hex, and a receiver verifies with the decoded bytes. Verify the signature with a constant-time comparison and reject timestamps older than your freshness window, which stops replays. Deliveries retry three times with backoff. The SDKs will include a signature verifier.
