// Five calls with the generated Go client against a running service with a
// store: version, template upload, render, metadata write and read. Run by
// sdk/check.sh.
package main

import (
	"context"
	"encoding/json"
	"fmt"
	"io"
	"log"
	"os"
	"path/filepath"
	"regexp"

	rusticdoc "github.com/crafted-systems/rusticdoc/sdk/go"
)

func main() {
	base, templatePath, dataPath := os.Args[1], os.Args[2], os.Args[3]
	cfg := rusticdoc.NewConfiguration()
	cfg.Servers = rusticdoc.ServerConfigurations{{URL: base}}
	client := rusticdoc.NewAPIClient(cfg)
	ctx := context.Background()

	version, _, err := client.ServiceAPI.Version(ctx).Execute()
	check(err)
	if !regexp.MustCompile(`^0\.\d+\.\d+$`).MatchString(version.Version) {
		log.Fatalf("version %q", version.Version)
	}

	file, err := os.Open(templatePath)
	check(err)
	defer file.Close()
	template, _, err := client.TemplatesAPI.UploadTemplate(ctx).Template(file).Execute()
	check(err)
	if template.Format != "docx" {
		log.Fatalf("format %q", template.Format)
	}

	raw, err := os.ReadFile(dataPath)
	check(err)
	var data any
	check(json.Unmarshal(raw, &data))
	body := *rusticdoc.NewRenderJson(template.Id)
	body.Data = data
	body.Steps = []string{"convert"}
	pdf, _, err := client.RenderAPI.Render(ctx).RenderJson(body).Execute()
	check(err)
	defer os.Remove(pdf.Name())
	// The service tells a PDF by its file name, and a returned file has none
	// of its own.
	dir, err := os.MkdirTemp("", "rusticdoc")
	check(err)
	defer os.RemoveAll(dir)
	named, err := os.Create(filepath.Join(dir, "invoice.pdf"))
	check(err)
	defer named.Close()
	size, err := io.Copy(named, pdf)
	check(err)
	head := make([]byte, 5)
	_, err = named.ReadAt(head, 0)
	check(err)
	if string(head) != "%PDF-" {
		log.Fatalf("not a PDF: %q", head)
	}
	_, err = named.Seek(0, io.SeekStart)
	check(err)

	titled, _, err := client.PdfAPI.MetadataWrite(ctx).Files(named).Metadata(`{"Title":"Go client"}`).Execute()
	check(err)
	defer os.Remove(titled.Name())
	again, err := os.Create(filepath.Join(dir, "titled.pdf"))
	check(err)
	defer again.Close()
	_, err = io.Copy(again, titled)
	check(err)
	_, err = again.Seek(0, io.SeekStart)
	check(err)
	read, _, err := client.PdfAPI.MetadataRead(ctx).Files([]*os.File{again}).Execute()
	check(err)
	title := ""
	for _, of := range read {
		if m, ok := of.(map[string]any); ok {
			title, _ = m["Title"].(string)
		}
	}
	if title != "Go client" {
		log.Fatalf("metadata %v", read)
	}

	fmt.Printf("go: ok against %s, %d byte PDF\n", version.Version, size)
}

func check(err error) {
	if err != nil {
		if api, ok := err.(*rusticdoc.GenericOpenAPIError); ok {
			log.Fatalf("%v: %s", err, api.Body())
		}
		log.Fatal(err)
	}
}
