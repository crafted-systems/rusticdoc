# @crafted-systems/rusticdoc

TypeScript client for [rusticdoc](https://rusticdoc.com), the document engine that fills Word, Excel, PowerPoint, HTML and PDF form templates from JSON, converts them and finishes the PDFs. It is generated from the service's OpenAPI description, so version {{version}} matches the API of rusticdoc {{version}}.

It uses `fetch`, `FormData` and `File`, so it runs on Node.js 20 and newer, Deno, Bun, Cloudflare Workers and browsers.

## Install

```sh
npm install @crafted-systems/rusticdoc
```

## Render a document

Start a service with a template store:

```sh
docker run --rm -p 9027:9027 -e RUSTICDOC_STORE=file:///data --tmpfs /data:uid=1001,gid=1001 ghcr.io/crafted-systems/rusticdoc:{{version}}
```

Store a template once, then render it with data as often as you like:

```ts
import { readFile, writeFile } from "node:fs/promises";
import { Configuration, RenderApi, TemplatesApi } from "@crafted-systems/rusticdoc";

const config = new Configuration({
  basePath: "http://localhost:9027",
  apiKey: process.env.RUSTICDOC_API_KEY, // leave out when the service has no key
});

const template = await new TemplatesApi(config).uploadTemplate({
  template: new File([await readFile("invoice.docx")], "invoice.docx"),
});

const pdf = await new RenderApi(config).render({
  renderJson: {
    templateId: template.id,
    data: { customer: { name: "Ada" } },
    steps: ["convert"],
  },
});
await writeFile("invoice.pdf", Buffer.from(await pdf!.arrayBuffer()));
```

`render` sends JSON, so it takes a stored template's `templateId`. To send the template file with the request, without a store, post a multipart form with `fetch`: the [quickstart](https://rusticdoc.com/docs/start/quickstart/) shows the fields.

## The rest of the API

Each group of endpoints is a class: `TemplatesApi`, `RenderApi`, `ConvertApi`, `PdfApi`, `PdfFormsApi`, `JobsApi`, `FontsApi`, `AssetsApi` and `ServiceApi`. Every method is named after the operation in the [API reference](https://rusticdoc.com/docs/reference/api/). A response the service refuses throws a `ResponseError`, and its `response` holds the status and the JSON body that says why.

## Links

- [Documentation](https://rusticdoc.com/docs/)
- [Source and issues](https://github.com/crafted-systems/rusticdoc)
- [Changelog](https://rusticdoc.com/docs/project/changelog/)

Apache-2.0.
