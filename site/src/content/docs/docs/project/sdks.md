---
title: SDKs
description: rusticdoc's client libraries for TypeScript, Rust and Go, what they cover, and how to call the API with plain HTTP.
sidebar:
  order: 4
---

rusticdoc has client libraries for TypeScript, Rust and Go, published with every release. The Python one isn't on PyPI yet, so generate it from a checkout of the repository, or use plain HTTP.

## Install a client

| Language | Package | Install |
|---|---|---|
| TypeScript, `fetch`-based | [`@crafted-systems/rusticdoc`](https://www.npmjs.com/package/@crafted-systems/rusticdoc) on npm | `npm install @crafted-systems/rusticdoc` |
| Rust, asynchronous, on `reqwest` | [`rusticdoc-client`](https://crates.io/crates/rusticdoc-client) on crates.io | `cargo add rusticdoc-client` |
| Go | [`github.com/crafted-systems/rusticdoc/sdk/go`](https://pkg.go.dev/github.com/crafted-systems/rusticdoc/sdk/go) | `go get github.com/crafted-systems/rusticdoc/sdk/go` |
| Python | `rusticdoc`, not on PyPI yet | `make sdk-python`, then `pip install ./sdk/python` |

A client's version is the rusticdoc version it was generated from, so install the one that matches the service you run. Each package's README has an example that stores a template and renders it.

## What the clients cover

The client libraries are generated from the service's own OpenAPI description. Every change to the project builds all four and runs each through five calls against the image, with a [store](/docs/guides/stored-templates/): read the version, upload a template, render it, write a PDF's metadata and read it back. That's a small part of the API, so treat a generated client as a starting point. `make sdk-check IMAGE=ghcr.io/crafted-systems/rusticdoc:0.10.2` runs the same test on your machine.

The generated `render` sends a JSON body, so it renders a stored template by its `templateId`. To send the template file in the same request, use plain HTTP as shown below. In Go the form field `ctx` is `TemplateCtx`, because Go keeps `ctx` for the request context. In Rust the crate is `rusticdoc-client`, because `rusticdoc` is the command-line tool's own crate.

To generate the clients yourself, run `make sdk` for all four or `make sdk-typescript`, `make sdk-python`, `make sdk-go` or `make sdk-rust` for one. `make openapi` refreshes `openapi.json` first. Generation runs `openapi-generator` from its Docker image, so you need only Docker and Python 3. The generated folders aren't committed.

## Use plain HTTP

Every endpoint takes one multipart request, so any HTTP client works. Here it is in TypeScript, with Node's built-in `fetch`:

```ts
import { readFile } from "node:fs/promises";

const template = await readFile("invoice.docx");
const data = await readFile("invoice.json", "utf8");

const form = new FormData();
form.append("template", new Blob([template]), "invoice.docx");
form.append("data", data);
form.append("steps", "convert,pdfa");
form.append("pdfa", "PDF/A-2b");

const res = await fetch("http://localhost:9027/v1/render", {
  method: "POST",
  headers: { "X-Api-Key": process.env.API_KEY ?? "" },
  body: form,
});
if (!res.ok) {
  throw new Error(`${res.status}: ${await res.text()}`);
}
const pdf = new Uint8Array(await res.arrayBuffer());
```

A string is the simplest way to send `data`. A `Blob` or a file works too, as long as it goes in the `data` field. In any other field, a file is only read as data when its filename is `data.json`. The [quickstart](/docs/start/quickstart/) shows both ways.

The same request with `curl`:

```bash test
curl -H "X-Api-Key: $KEY" -F template=@invoice.docx -F "data=<invoice.json" \
  -F steps=convert,pdfa -F pdfa=PDF/A-2b \
  http://localhost:9027/v1/render -o invoice.pdf
```

Every route is in the [HTTP API reference](/docs/reference/api/), and a running service serves the description itself at `/openapi.json`:

```bash test
curl http://localhost:9027/openapi.json -o openapi.json
```

When you need to find a request in the logs, check `x-request-id` on its response. Verifying a webhook delivery's signature only needs an HMAC, and [Webhooks](/docs/guides/webhooks/) shows how.
