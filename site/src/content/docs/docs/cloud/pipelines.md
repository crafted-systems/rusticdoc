---
title: Pipelines
seoTitle: "rusticdoc Cloud pipelines: saved renders by API, schedule or inbound address"
description: Save a template, its steps and where the result goes under a name, then run it by API, on a schedule or from an inbound address.
sidebar: { order: 6 }
---

A pipeline is a render you save under a name: a stored template, the steps that follow it, and where the result goes. You run it by calling its name with data, on a schedule, or by posting data to an inbound address. Each run is one [background job](/docs/cloud/delivery/#background-jobs).

Pipelines come with Pro and Scale. On Free and Starter, saving or running one gets `403 plan_required`.

## What a pipeline holds

| Field | Meaning |
|---|---|
| `name` | Lower-case letters, digits and dashes, starting with a letter or digit, up to 63 characters. It's the pipeline's address and can't be changed |
| `description` | Up to 200 characters |
| `templateId` | A template stored in the same environment, by its id |
| `steps` | Up to 12 steps, at most one of each kind, run in order |
| `delivery` | Where the result goes: `collect`, `webhook` or `bucket` |
| `schedule` | When it runs by itself, with saved data, or `null` |

A pipeline belongs to one environment, test or live, as its template does. An environment can keep 50 pipelines.

### Steps

A run fills the template and converts it to PDF, then runs each step on the result of the one before. A `pdfa` or `pdfua` step placed first converts straight to that kind of PDF instead. These are the engine's [PDF steps](/docs/guides/pdf-operations/):

| Step | What it does |
|---|---|
| `pdfa` | PDF/A, at `level` `PDF/A-1b`, `PDF/A-2b` (default), `PDF/A-2u`, `PDF/A-3b`, `PDF/A-3u` or `PDF/A-4` |
| `pdfua` | PDF/UA, at `level` `PDF/UA-1` (default) or `PDF/UA-2`. PDF/UA-2 goes with PDF/A-4 only |
| `merge` | Appends the pipeline's PDFs, by `fileIds`, in order |
| `split` | Splits by `pages` or `intervals`, with `span` and `unify` |
| `watermark`, `stamp` | Text, or one of the pipeline's images or PDFs, with `position`, `opacity`, `rotation`, `scale`, `fontSize`, `colour` and `pages` |
| `underlay` | Lays each page over the matching page of one of the pipeline's PDFs, such as letterhead |
| `rotate` | Turns `pages` by `angle`: `90`, `180`, `270` or `-90` |
| `flatten` | Fixes forms and annotations into the page content |
| `optimize` | Recompresses streams and drops unused objects |
| `bookmarks` | The outline, from a data field (`from`) holding `[{ "title", "page", "children" }]` |
| `metadata` | Sets `Title`, `Author`, `Subject`, `Keywords` and `Creator` |
| `embed` | Attaches the pipeline's files, by `fileIds` |
| `factur-x` | A Factur-X or ZUGFeRD invoice, at `level` up to `EXTENDED`, or `XRECHNUNG` |
| `order-x` | An Order-X purchase order, with `profile` and `documentType` |
| `ubl` | A UBL invoice with the PDF inside it. It must be the last step, and runs in live only |
| `encrypt` | Locks the PDF with passwords read from the data at run time (`passwordFrom`, `ownerPasswordFrom`). It must be the last step, and the passwords are never stored |

Any step can take `when`, a data field such as `paid` or `customer.vip`. The step then runs only when that field is true.

The three e-invoice steps take their XML from one of two places: `xmlFrom`, a data field holding the XML as text, or `xmlTemplateId`, one of the environment's stored templates whose name ends in `.xml`, filled with the same data as the document. The engine's rules for combining them are checked when you save, so a pipeline that could never run is refused with a `400` that says why.

## Save a pipeline

Save one on the Pipelines screen, or with `POST /v1/pipelines`:

```bash
curl https://api.staging.rusticdoc.com/v1/pipelines \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "monthly-invoice",
    "description": "Invoices, marked when unpaid",
    "templateId": "'"$TEMPLATE_ID"'",
    "steps": [
      { "kind": "watermark", "source": "text", "text": "UNPAID", "when": "unpaid" },
      { "kind": "metadata", "values": { "Title": "Invoice", "Author": "Example Ltd" } }
    ],
    "delivery": { "kind": "collect" }
  }'
```

The answer is `201` with the pipeline. A name already used in the environment gets `409 conflict`.

### Versions

`PUT /v1/pipelines/{name}` saves the whole definition again as a new version. The name in the body must match: make a new pipeline to use another name. Runs always use the latest version. `GET /v1/pipelines/{name}/versions` lists every version with who saved it and when.

### Where the result goes

| `delivery` | What happens |
|---|---|
| `{ "kind": "collect" }` | The result waits at `GET /v1/jobs/{id}/result` for an hour, to be [collected once](/docs/cloud/delivery/#collect-the-result-once) |
| `{ "kind": "webhook", "endpointId": "..." }` | Sent to a [saved webhook address](/docs/cloud/delivery/#webhook-addresses) |
| `{ "kind": "bucket", "storageId": "..." }` | Written to one of the organisation's [storage buckets](/docs/cloud/delivery/#storage-buckets) |

The address or bucket must be saved before the pipeline names it. Results are never emailed.

### Pipeline files

Steps that need a file (`merge`, `underlay`, `embed`, and a `watermark` or `stamp` drawn from an image or PDF) use the pipeline's own files. Upload one at a time, as `file` in a form:

```bash
curl https://api.staging.rusticdoc.com/v1/pipelines/monthly-invoice/files \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F file=@letterhead.pdf
```

The answer gives the file's `id`, which the step names. A pipeline keeps up to 10 files, 10 MB each and 25 MB in all. A file's type is read from its first bytes: PDF, PNG or JPEG for the steps that check it. `DELETE /v1/pipelines/{name}/files/{id}` removes a file, unless a step still uses it (`409 conflict`).

## Run it by API

`POST /v1/pipelines/{name}/runs` runs the pipeline with the data you send:

```bash
curl -i https://api.staging.rusticdoc.com/v1/pipelines/monthly-invoice/runs \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"data": {"customer": {"name": "Ada"}, "total": 1500, "unpaid": true}, "outputFilename": "invoice-1042.pdf"}'
```

The answer is always `202` with the job and its address in `Location`. Follow it as any [background job](/docs/cloud/delivery/#follow-it). A run is refused for the same reasons a background job is: the organisation's standing, the allowance and the queue.

Send an `Idempotency-Key` when your client may send the same run twice. Each pipeline has its own set of keys, so one event sent to two pipelines with the same key runs both. The same key with different data is refused with `422 idempotency_key_reused`.

## Run it on a schedule

Give the pipeline a `schedule` and it runs by itself with the data you saved:

```json
{
  "schedule": {
    "every": "month",
    "on": 1,
    "time": "06:00",
    "timezone": "Africa/Nairobi",
    "data": { "period": "monthly", "unpaid": false }
  }
}
```

| Field | Meaning |
|---|---|
| `every` | `day`, `week` or `month` |
| `on` | For `week`, 1 (Monday) to 7 (Sunday). For `month`, 1 to 28, so every month has it |
| `time` | `HH:MM`, 24-hour |
| `timezone` | An IANA time zone, such as `Africa/Nairobi` or `Europe/Berlin` |
| `data` | The data each run renders with |

Due pipelines are looked for every five minutes, so a run starts within a few minutes of its time. `nextRunAt` on the pipeline says when it runs next. A run the organisation can't make at that moment, for example because it's held or out of documents, is skipped and written to the organisation's audit log.

The saved data is kept with the pipeline until you change or delete it.

## Run it from an inbound address

An inbound address lets another system start a run by posting its data, without an API key. Make one with `POST /v1/pipelines/{name}/inbound`:

```json
{
  "url": "https://…/in/in_eu_…",
  "prefix": "in_eu_k2Rw...",
  "createdAt": "2026-12-08T10:00:00.000Z"
}
```

The whole address is shown only this once, and only a hash of it is kept. Treat it as a secret: anyone who has it can start runs. Making a new one replaces the old one, and `DELETE /v1/pipelines/{name}/inbound` stops it.

Post a JSON object, up to 1 MB, and it becomes the run's data:

```bash
curl -i "$INBOUND_URL" \
  -H "Content-Type: application/json" \
  -d '{"customer": {"name": "Ada"}, "total": 1500, "unpaid": true}'
```

The answer is `202` with `{ "jobId": "..." }`. A wrong address gets `404` and nothing more. Inbound requests count against the organisation's calls a minute, and a sender that retries can send an `Idempotency-Key` to get the first run's job back.

## Scopes and roles

| To | A key needs | A person needs |
|---|---|---|
| List and read pipelines and their versions | `templates:read` | Owner, admin or developer |
| Save, delete, and add or remove files | `templates:write` | Owner, admin or developer |
| Add or change a schedule, or make an inbound address | `templates:write` and `render` | Owner, admin or developer |
| Run it | `render` | Owner, admin or developer |

A schedule and an inbound address need `render` because both start renders by themselves, and keep going after the key that set them up is revoked. Saving a pipeline with its schedule left exactly as it was doesn't need `render`.

## What pipelines can't do yet

- **Sign.** The `sign` step is listed in the editor but can't be saved: the cloud's engines hold no signing key.
- **Use a step twice.** A pipeline takes at most one step of each kind.
- **Wait for the result.** A run always answers `202`; collect the result, or have it delivered.
- **Name a template by alias.** A pipeline names its template by id.
- **Send email.** Results go to the API, a webhook address or a bucket.
- **Run `ubl` with test data.** The `ubl` step needs live, because its PDF is inside the XML and can't carry the test mark.
