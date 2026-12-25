<!--
The text for the repository's page on Docker Hub. Docker Hub documents no way
to set it from a workflow, so paste it in by hand: the line below into the
short description (100 characters at most), and everything under the rule
into the overview (25,000 characters at most).

Fill Word, Excel, HTML and PDF templates from JSON, convert and finish PDFs. One container.
-->

---

# rusticdoc

Keep document layout out of your code. rusticdoc is a document engine written in Rust: it fills templates with tags like `{{ customer.name }}` from JSON, converts the result with LibreOffice or Fagus, and finishes it with PDF operations, all in one multipart request.

- **Templates in any format:** Word, Excel, PowerPoint and OpenDocument files, PDF forms, HTML and plain text.
- **Rich content:** images, QR codes and barcodes, native charts, links and safe HTML.
- **Finished PDFs:** merge, split, stamp, encrypt, sign, PDF/A and PDF/UA, e-invoices.
- **Small surface:** no Chromium, Node or Java in the image. No URL is fetched and no JavaScript runs.

This is the same image as `ghcr.io/crafted-systems/rusticdoc`, copied under the same tags with the same digest, for `linux/amd64` and `linux/arm64`.

## Quickstart

Run the image, hardened:

```bash
docker run -d --name rusticdoc --read-only --cap-drop ALL --security-opt no-new-privileges \
  --tmpfs /tmp --tmpfs /home/rusticdoc:uid=1001,gid=1001 -p 127.0.0.1:9027:9027 \
  craftedsystems/rusticdoc:latest
```

Fill a template and get a PDF:

```bash
printf 'Dear {{ customer.name }},\nTotal: {{ total | currency("KES") }}\n' > letter.txt
curl -F template=@letter.txt -F 'data={"customer":{"name":"Ada"},"total":1500}' -F steps=convert \
  http://localhost:9027/v1/render -o letter.pdf
```

Or just convert a file:

```bash
curl -F files=@report.docx http://localhost:9027/v1/convert -o report.pdf
```

## Tags

Each release is a tag such as `0.10.3`, and `latest` follows the highest version. Versions stay below 1.0, and a new minor number may break compatibility, so pin a version where it matters. The [changelog](https://rusticdoc.com/docs/project/changelog/) says what each one changed.

## Running it for other people

Before you leave a container running for others, give it credentials, limits and fonts:

- [Install](https://rusticdoc.com/docs/start/install/) explains the hardening flags.
- [Docker](https://rusticdoc.com/docs/operate/docker/) has the full command, with memory limits, an environment file and font and asset folders.
- [Kubernetes](https://rusticdoc.com/docs/operate/kubernetes/) and [many containers](https://rusticdoc.com/docs/operate/many-containers/) cover more than one.
- [Security](https://rusticdoc.com/docs/operate/security/) says what the image does and does not protect against.

## Links

- [Documentation](https://rusticdoc.com/docs/) and [quickstart](https://rusticdoc.com/docs/start/quickstart/)
- [API reference](https://rusticdoc.com/docs/reference/api/)
- [Template gallery](https://rusticdoc.com/docs/gallery/): nineteen ready templates with their data
- [Source and issues](https://github.com/crafted-systems/rusticdoc)
- [rusticdoc Cloud](https://rusticdoc.com/docs/cloud/), if you would rather not run it

The image's provenance attestation is kept on GHCR. `gh attestation verify oci://ghcr.io/crafted-systems/rusticdoc:<version> --repo crafted-systems/rusticdoc` checks it, and the digest it covers is the one this repository serves.

Apache-2.0.
