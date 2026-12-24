# rusticdoc

Python client for [rusticdoc](https://rusticdoc.com), the document engine that fills Word, Excel, PowerPoint, HTML and PDF form templates from JSON, converts them and finishes the PDFs. It is generated from the service's OpenAPI description, so version {{version}} matches the API of rusticdoc {{version}}.

Python 3.9 and newer. Requests and responses are typed with pydantic.

## Install

```sh
pip install rusticdoc
```

## Render a document

Start a service with a template store:

```sh
docker run --rm -p 9027:9027 -e RUSTICDOC_STORE=file:///data --tmpfs /data:uid=1001,gid=1001 ghcr.io/crafted-systems/rusticdoc:{{version}}
```

Store a template once, then render it with data as often as you like:

```python
import os

import rusticdoc

config = rusticdoc.Configuration(host="http://localhost:9027")
if os.environ.get("RUSTICDOC_API_KEY"):
    config.api_key["api_key"] = os.environ["RUSTICDOC_API_KEY"]

with rusticdoc.ApiClient(config) as client:
    template = rusticdoc.TemplatesApi(client).upload_template(template="invoice.docx")

    pdf = rusticdoc.RenderApi(client).render(
        rusticdoc.RenderJson(
            template_id=template.id,
            data={"customer": {"name": "Ada"}},
            steps=["convert"],
        )
    )

with open("invoice.pdf", "wb") as out:
    out.write(pdf)
```

A file argument takes a path, the bytes, or a `(name, bytes)` pair. `render` sends JSON, so it takes a stored template's `template_id`. To send the template file with the request, without a store, post a multipart form with any HTTP library: the [quickstart](https://rusticdoc.com/docs/start/quickstart/) shows the fields.

## The rest of the API

Each group of endpoints is a class: `TemplatesApi`, `RenderApi`, `ConvertApi`, `PdfApi`, `PdfFormsApi`, `JobsApi`, `FontsApi`, `AssetsApi` and `ServiceApi`. Every method is named after the operation in the [API reference](https://rusticdoc.com/docs/reference/api/), in snake case. A response the service refuses raises `rusticdoc.ApiException`, and its `body` holds the JSON that says why.

## Links

- [Documentation](https://rusticdoc.com/docs/)
- [Source and issues](https://github.com/crafted-systems/rusticdoc)
- [Changelog](https://rusticdoc.com/docs/project/changelog/)

Apache-2.0.
