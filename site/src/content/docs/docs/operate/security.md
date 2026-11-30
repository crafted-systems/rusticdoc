---
title: Security
description: What to set up around rusticdoc, what to do where tenants don't trust each other, and how to check the image you run.
sidebar:
  order: 5
---

rusticdoc contains what a hostile document tries to do, and the [security overview](/docs/project/security-overview/) says how. This page is what you do around it.

## Before anyone else can reach it

- Set `RUSTICDOC_API_KEY` and `RUSTICDOC_WEBHOOK_SECRET`. With no key, anyone can use the service and it warns at every start. See [authentication](/docs/guides/authentication/).
- Rate limit at a reverse proxy. The per-caller and connection limits bound what one client can hold, but many clients together can still fill them for as long as the timeouts allow.
- Terminate TLS in front of it, because the service speaks plain HTTP.
- Rebuild the image regularly, because fixes from Debian only arrive when you rebuild. `make docker` uses the digests pinned in the [`Dockerfile`](https://github.com/crafted-systems/rusticdoc/blob/main/Dockerfile).
- Run it with the flags under [Install](/docs/start/install/), and do not add `--init`, which puts a process at PID 1 that exposes the environment.
- Protect the store. Back up the bucket and turn on its encryption. It's the only copy, and templates can hold whatever your documents hold.
- Give `/tmp` room. The disk limit applies to each conversion and is measured every 100 ms, so several conversions together can use `RUSTICDOC_WORKERS` times the limit and a little more.
- Run it on Linux. The render memory limit relies on it.
- Keep `docker exec` for people you'd trust with the secrets. Anyone who can run it can read the environment.

## Where tenants don't trust each other

- Run one container per tenant. The container is the boundary between them.
- Prefer a bucket with keys in the environment. Where [Landlock](#libreoffice) is unavailable, a compromised LibreOffice can read anything the service's user can, like a `file://` store or a web identity token mounted for a pod's S3 role.
- Give each tenant's container its own key. A service has one key, and webhooks are signed per key. See [authentication](/docs/guides/authentication/).
- Give each tenant its own store or prefix. Templates, aliases and fonts are one set per store, and anyone with a key to a service on it can read and delete them.

## LibreOffice

Each LibreOffice worker is confined with [Landlock](https://landlock.io). It can read the system and the fonts, read and write its own directory, and create its pipes in `/tmp`. It can't read or list other requests' files, the store's directory, mounted tokens or `/proc`. On Linux 6.12 or newer it also can't signal processes outside it.

- It needs Linux 5.13 or newer with Landlock enabled. Docker's default seccomp profile allows it. At start the service logs `LibreOffice workers are confined with Landlock` with the ABI version, or a warning that it's unavailable.
- If a confined worker can't read LibreOffice or the fonts, the service logs a warning naming the path and runs workers unconfined. Landlock can't follow Docker Desktop's bind mounts from macOS, so mount fonts there as a named volume to keep workers confined.
- A confined worker can still connect to another worker's pipe if it learns its name. The names are random, and a worker can't list `/tmp` or read other processes' command lines.
- `RUSTICDOC_LIBREOFFICE_SANDBOX_DISABLED=yes` turns it off. macOS has no Landlock.

## Templates and files

- Check values yourself where escaping doesn't reach. In `.html`, `.xml` and `.svg` templates it covers text and quoted attributes, not a `<script>` or `<style>` block, an unquoted attribute or a URL. Nothing is escaped in `.csv` and `.md` templates, where a value starting with `=` can run as a formula in a spreadsheet. See [escaping](/docs/templates/syntax/#escaping).
- Don't use a conversion to clean a document. Rendering takes macros, OLE objects, ActiveX controls, external links and hyperlinks into private networks out of its output (see [what rendering takes out](/docs/templates/office/#what-rendering-takes-out)). A file sent to a conversion route is converted as it is, though LibreOffice doesn't run its macros or fetch its links.
- Send `keep` only with templates you wrote or trust. It leaves in what rendering would take out.

## Check the image you run

Scan it. The last Grype scan reported 761 findings in Debian packages, 31 critical and 204 high, none with a Debian fix at the time of the scan. 24 of them, 12 critical, are curl findings that the image's backported curl already fixes; the project's `.grype.yaml` lists them. An earlier Trivy scan also found one advisory, with no severity, in a module `pdfcpu` builds against. These numbers will change.

Three `make` targets attack a running image and fail if it gives way. They need Docker and the image, and they start their own containers:

```bash
make outbound IMAGE=rusticdoc:local
make isolation IMAGE=rusticdoc:local
make disk IMAGE=rusticdoc:local
```

- `make outbound` sends crafted documents through the conversion routes: remote images, linked sections, `WEBSERVICE()`, external cell links and `file://` references, in DOCX, PPTX, XLSX, ODP, the flat ODF formats, HTML, XHTML, SVG and RTF. It sends them through both HTML engines, sends them again as templates with and without `keep`, sends a picture that names outside files as a template's data, and sends a PDF that names files and URLs through the PDF routes. Before that it checks that the container can reach its listener and that it can find a leaked line inside a PDF, because otherwise the run would prove nothing. It fails if any document makes a request or leaks a local file.
- `make disk` converts documents that make LibreOffice write without stopping, and checks that the disk limit stops them, frees the space and leaves other conversions running.
- `make isolation` checks that the environments of `soffice`, its bridge and a render worker hold no secrets, that the service's own `/proc/<pid>/environ`, `mem` and `maps` are closed to that user, and that `soffice` and its bridge run confined.

To see a limit hold, send a template that doubles a variable 40 times. It fails with `413`, and the next request works:

```bash test=fail
python3 -c 'print("{% set x = \"aaaaaaaa\" %}"
  + "{% set x = x ~ x %}" * 40 + "{{ x | length }}")' > bomb.txt
curl -F template=@bomb.txt -F 'data={"a":1}' http://localhost:9027/v1/render
```

[Known limits](/docs/project/known-limits/) lists what doesn't work and what could surprise you.
