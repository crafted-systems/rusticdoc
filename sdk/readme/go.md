# rusticdoc for Go

Go client for [rusticdoc](https://rusticdoc.com), the document engine that fills Word, Excel, PowerPoint, HTML and PDF form templates from JSON, converts them and finishes the PDFs. It is generated from the service's OpenAPI description, so version {{version}} matches the API of rusticdoc {{version}}.

## Install

```sh
go get github.com/crafted-systems/rusticdoc/sdk/go@v{{version}}
```

## Render a document

Start a service with a template store:

```sh
docker run --rm -p 9027:9027 -e RUSTICDOC_STORE=file:///data --tmpfs /data:uid=1001,gid=1001 ghcr.io/crafted-systems/rusticdoc:{{version}}
```

Store a template once, then render it with data as often as you like:

```go
package main

import (
	"context"
	"io"
	"log"
	"os"

	rusticdoc "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	cfg := rusticdoc.NewConfiguration()
	cfg.Servers = rusticdoc.ServerConfigurations{{URL: "http://localhost:9027"}}
	client := rusticdoc.NewAPIClient(cfg)

	ctx := context.Background()
	if key := os.Getenv("RUSTICDOC_API_KEY"); key != "" {
		ctx = context.WithValue(ctx, rusticdoc.ContextAPIKeys, map[string]rusticdoc.APIKey{"api_key": {Key: key}})
	}

	file, err := os.Open("invoice.docx")
	if err != nil {
		log.Fatal(err)
	}
	defer file.Close()
	template, _, err := client.TemplatesAPI.UploadTemplate(ctx).Template(file).Execute()
	if err != nil {
		log.Fatal(err)
	}

	body := *rusticdoc.NewRenderJson(template.Id)
	body.Data = map[string]any{"customer": map[string]any{"name": "Ada"}}
	body.Steps = []string{"convert"}
	pdf, _, err := client.RenderAPI.Render(ctx).RenderJson(body).Execute()
	if err != nil {
		log.Fatal(err)
	}
	defer os.Remove(pdf.Name())

	out, err := os.Create("invoice.pdf")
	if err != nil {
		log.Fatal(err)
	}
	defer out.Close()
	if _, err := io.Copy(out, pdf); err != nil {
		log.Fatal(err)
	}
}
```

A file the service returns arrives as a temporary `*os.File`, open at its start; remove it when you have read it. Its name has no extension, and the service tells a file's type by its name, so copy a result to a file named like `invoice.pdf` before you pass it to a PDF operation. `Render` sends JSON, so it takes a stored template's id. On a stored template's forms the field `ctx` is `TemplateCtx`, because `ctx` is the request context.

## The rest of the API

Each group of endpoints is a field of the client: `TemplatesAPI`, `RenderAPI`, `ConvertAPI`, `PdfAPI`, `PdfFormsAPI`, `JobsAPI`, `FontsAPI`, `AssetsAPI` and `ServiceAPI`. Every method is named after the operation in the [API reference](https://rusticdoc.com/docs/reference/api/). A response the service refuses returns a `*rusticdoc.GenericOpenAPIError`, and its `Body()` holds the JSON that says why.

## Links

- [Documentation](https://rusticdoc.com/docs/)
- [Source and issues](https://github.com/crafted-systems/rusticdoc)
- [Changelog](https://rusticdoc.com/docs/project/changelog/)

Apache-2.0.
