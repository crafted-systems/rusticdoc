# Jobs, webhooks and buckets

<!-- Generated from site/src/content/docs/docs/cloud/delivery.md by site/scripts/generate-skills.mjs. Do not edit. -->

Run renders in the background, collect the result once, deliver it to a saved webhook address or a storage bucket, and verify each delivery.

A render can answer straight away with its file, or run in the background and hand the file over later: to you when you collect it, to a webhook address, or to a storage bucket. The cloud keeps no copy, as part of its [zero data retention](cloud.md#zero-data-retention). Once a file has gone where it was meant to go, it's deleted.

The requests are the engine's, so start with its guides to [background jobs](https://rusticdoc.com/docs/guides/background-jobs/) and [webhooks](https://rusticdoc.com/docs/guides/webhooks/). This page covers what the cloud adds and what it does differently.

## Background jobs

Add `Prefer: respond-async` to any request that makes a file: `/v1/render`, `/v1/render/batch`, `/v1/convert` and the `/v1/pdf/*` operations. Background jobs need Starter or above; on Free the request gets `403 plan_required`.

```bash
curl -i https://api.staging.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -H "Prefer: respond-async" \
  -H "Content-Type: application/json" \
  -d '{"templateId": "invoice", "data": {"customer": {"name": "Ada"}, "total": 1500}}'
```

The answer is `202` with the job in its body, its address in `Location`, `Preference-Applied: respond-async` and `Retry-After: 1`:

```json
{
  "id": "019a5d2c-4e1f-7b3a-9c2d-0e4f5a6b7c8d",
  "status": "queued",
  "createdAt": "2026-12-08T10:15:02.114Z",
  "startedAt": null,
  "finishedAt": null,
  "expiresAt": null,
  "expired": false,
  "requestId": "4740dce6-331f-4c2f-88f4-51d6c1c4b317",
  "template": "invoice.docx",
  "environment": "live",
  "documents": null,
  "result": null,
  "error": null,
  "delivery": null,
  "pipeline": null
}
```

Send the request as a multipart form, or as JSON that names a stored template. It may be up to 32 MB (`413 payload_too_large` past that). A JSON request that names a template by alias keeps the template the alias named when the job was made, even if you point the alias elsewhere while it waits.

### What's checked when a job is made

A job is refused for whatever its render would be refused for, before anything is stored: the minute's limit (`429 rate_limited`), the organisation's standing (`403 organisation_held` or `organisation_suspended`), the month's allowance (`429 quota_exceeded`), and the plan's limit on jobs waiting or running at once (`429 queue_full`). Jobs already waiting count against the allowance, so you can't queue more than you have left. See [Plans, limits and usage](limits.md).

### Waiting for room

A job that can't start yet, because the minute's renders are used or every render slot is busy, isn't a failure. It waits and tries again, longer each time, for up to 24 hours. A job that has waited that long is marked `failed` with `job_not_started`, its request is deleted, and the failure is delivered like any other. Send it again.

### Follow it

| Route | What it does |
|---|---|
| `GET /v1/jobs` | The environment's jobs, newest first |
| `GET /v1/jobs/{id}` | One job. While it's `queued` or `running`, the answer carries `Retry-After: 1` |
| `GET /v1/jobs/{id}/result` | The file, once |

A key needs `jobs:read` or `render`. A key sees only its own environment's jobs. Job records are kept for 30 days.

Besides the engine's fields, a job in the cloud has:

| Field | Meaning |
|---|---|
| `expired` | `true` once the file has been handed over or its time is up |
| `template` | The stored template's name, or the file sent with the request |
| `environment` | `live` or `test` |
| `documents` | Documents it counted, once done |
| `delivery` | Where the result was sent: `target` (`webhook` or `bucket`), `endpointId`, `url`, `state` (`delivering`, `delivered`, `retrying` or `undelivered`), `attempts`, `lastStatus` and `nextAttemptAt` |
| `pipeline` | The [pipeline](pipelines.md) and version that started it, such as `monthly-invoice@3` |

The engine's `runsUntil` isn't there: a job in the cloud isn't lost when a server stops.

### Collect the result once

`GET /v1/jobs/{id}/result` hands the file over once, and the cloud deletes it as soon as the whole file has gone. A download that breaks part way deletes nothing, so you can ask again. `HEAD` on the same address says what the file is without collecting it.

```bash
curl -f https://api.staging.rusticdoc.com/v1/jobs/$JOB/result \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -o invoice.pdf
```

A result nobody collects is deleted an hour after the job ends. `expiresAt` on the job says when.

| Status | When |
|---|---|
| `200` | The file |
| `409 job_not_done` | Still queued or running |
| `409 job_failed` | It failed, so there's no file. The error is on the job |
| `404 not_found` | Already collected, its time is up, or no such job |

### Send it once

Add an `Idempotency-Key` header, 1 to 255 printable characters, when your client may send the same request again. Asked for again with the same key within 24 hours, the answer is the job made the first time, as it stands now, with `Idempotent-Replayed: true`. Nothing new is made or counted. The same key with a different request is refused with `422 idempotency_key_reused`.

## Webhook addresses

A job delivers only to an address saved for the organisation, on the Webhooks screen of the dashboard or with `POST /v1/webhooks`. Webhooks need Starter or above.

- An organisation can save 10 addresses.
- An address must be HTTPS, on the public internet, on port 443 or a port from 1024 up, with no user or password in it. Redirects aren't followed.
- Saving and changing addresses takes an owner, admin or developer, or a live key with the `admin` scope. A test key can read them but not change them, because they're shared with live.

```bash
curl https://api.staging.rusticdoc.com/v1/webhooks \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "url": "https://receiver.example.com/documents",
    "description": "Invoices",
    "events": ["completed", "failed"]
  }'
```

`events` says which outcomes the address gets: `completed`, `failed`, or both (the default).

### Send a job to an address

Name the saved address in `X-Rusticdoc-Webhook-Url`, as on the engine:

```bash
curl -i https://api.staging.rusticdoc.com/v1/render \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -H "X-Rusticdoc-Webhook-Url: https://receiver.example.com/documents" \
  -H "Content-Type: application/json" \
  -d '{"templateId": "invoice", "data": {"customer": {"name": "Ada"}, "total": 1500}}'
```

The answer is `204`, with the job's id in `X-Rusticdoc-Job` and its address in `Location`. An address that isn't saved gets `403 url_not_allowed`. Asking for a webhook and `Prefer: respond-async` together is a `400`, as on the engine.

### How a delivery is made

By default a delivery is the engine's: a `POST` with the file as the body, or the error as JSON for a failure. Each address can change that in its `request` settings:

| Setting | Values |
|---|---|
| `method` | `POST` (default), `PUT` or `PATCH` |
| `headers` | Up to 30, each with `key`, `value` and `secret`. Values may hold `{{ path }}` placeholders |
| `query` | Up to 30 query parameters, with placeholders |
| `auth` | `none`, `bearer` with `token`, `basic` with `username` and `password`, or `api_key` with `header` and `value` |
| `body` | `document` (the file itself, the default); `json` with a `template`; `fields`, JSON built from rows of `path` and `value`; or `multipart`, the file as a part named by `fileField`, with text `fields` beside it |
| `successCodes` | Statuses that count as delivered. Empty means any `2xx` |
| `timeoutSeconds` | 1 to 60, default 30 |
| `maxAttempts` | 1 to 11, default 11 |

Placeholders name parts of the delivery, such as `{{ job.id }}`, `{{ job.pipeline }}`, `{{ document.name }}`, `{{ document.sha256 }}` or `{{ error.message }}`. `{{ document.base64 }}` puts the file inside a JSON body. A placeholder that's a whole JSON value keeps its type.

You can't set `Authorization`, cookies, transport headers or anything starting with `x-rusticdoc-` by hand: use `auth` for credentials. Secrets come back masked, as `••••` and their last four characters. To see the request a delivery would make without sending it, use `POST /v1/webhooks/preview`, or the preview on the Webhooks screen.

A body that only names the job, without `{{ document.base64 }}`, doesn't carry the file. The file then waits for you to [collect it](#collect-the-result-once), for about an hour.

### Try an address

`POST /v1/webhooks/{id}/test` sends one signed `ping` to the address, so you can check your receiver before any job runs. Its body is JSON, and it's signed like a real delivery.

## Verify a delivery

Every delivery is signed with the organisation's signing secret. The headers and the signature are the engine's:

| Header | Meaning |
|---|---|
| `x-rusticdoc-event` | `render.completed`, `render.failed` or `ping` |
| `x-request-id` | The render's request id |
| `x-rusticdoc-timestamp` | Unix seconds when this attempt was sent |
| `x-rusticdoc-attempt` | Which try this is, from `1` |
| `x-rusticdoc-signature` | `v1=` and the hex HMAC-SHA256 of `<timestamp>.<event>.<request id>.<body>` |

The `user-agent` is `rusticdoc-cloud`. The signature covers the body as sent, whatever its settings.

### The signing secret

Make the secret on the Webhooks screen, or with `POST /v1/webhooks/secret`. It's shown once:

```json
{
  "secret": "whsec_eu_W8mQ2cN0vYp4Lk6sRt1aZx9bHd3fJg5uE7oTi2nC4Bk",
  "prefix": "whsec_eu_W8mQ...",
  "createdAt": "2026-12-08T10:00:00.000Z"
}
```

Making a new one replaces the old one at once, so update your receiver at the same time. `GET /v1/webhooks/secret` shows only the prefix and when it was made. If no secret exists when the first delivery goes out, one is made then that nobody has seen, so make yours before you send jobs.

The signing key is the bytes of the secret as text. The Node and Python receivers in the [engine's guide](https://rusticdoc.com/docs/guides/webhooks/#signatures) read the key as hex, so give them the secret in hex:

```bash
export RUSTICDOC_SIGNING_KEY=$(printf %s "$RUSTICDOC_WEBHOOK_SECRET" | xxd -p | tr -d '\n')
```

They then verify the cloud's deliveries unchanged.

## Retries and pausing

A delivery that doesn't get a success status is tried again: up to `maxAttempts` tries, waiting a minute after the first and about twice as long each time, so 11 tries take about 17 hours. After the last, the job's delivery is `undelivered`. `GET /v1/webhooks/{id}/deliveries` lists each try with its status.

An address takes no more deliveries a minute than your plan's renders a minute. After 20 failed deliveries in a row it's paused. While it's busy or paused, deliveries wait without using up their tries, for about a day. Deliveries start again when you:

- resume it, with `POST /v1/webhooks/{id}/resume` or on the Webhooks screen;
- save it again; or
- send it a test that arrives.

A delivery whose stored settings can no longer be read isn't sent, unsigned or otherwise. The address shows `settingsUnreadable: true` until someone saves it again.

### Send a result again

`POST /v1/jobs/{id}/redeliver` sends a finished job's outcome to its address once more. It needs an owner, admin or developer, or a key with the `admin` scope.

- A delivered file is deleted as soon as it arrives, so it can't be sent again (`409 conflict`). Render it again instead.
- A failure has no file to lose, so it can be sent again while the job is kept.
- A job that wasn't sent to an address answers `409 conflict`.
- An address that's paused answers `409 conflict`; one that's had its deliveries this minute answers `429 rate_limited`. The job stays as it was.

## Storage buckets

On Pro and Scale, a [pipeline](pipelines.md) can write its result to an S3-compatible bucket: AWS S3, Cloudflare R2, Backblaze B2, Wasabi, MinIO and others. Save the bucket under Settings, Storage, or with `POST /v1/storage`:

```bash
curl https://api.staging.rusticdoc.com/v1/storage \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{
    "name": "Invoices",
    "endpoint": "https://<account>.r2.cloudflarestorage.com",
    "region": "auto",
    "bucket": "invoices",
    "prefix": "rusticdoc/",
    "accessKeyId": "'"$ACCESS_KEY_ID"'",
    "secretAccessKey": "'"$SECRET_ACCESS_KEY"'",
    "pathStyle": true
  }'
```

| Field | Meaning |
|---|---|
| `name` | Up to 80 characters |
| `endpoint` | The service's address. HTTPS and public, as for webhook addresses |
| `region` | The bucket's region; `auto` by default |
| `bucket` | 3 to 63 lower-case letters, digits, dots and dashes |
| `prefix` | Put before every object's name, such as `invoices/` |
| `accessKeyId`, `secretAccessKey` | Keys that may write and delete in the bucket |
| `pathStyle` | `true` (default) for `https://endpoint/bucket/key`, `false` for `https://bucket.endpoint/key` |

The secret access key is stored encrypted and never shown again; the list shows its last four characters. An organisation can save 10 buckets. As with webhook addresses, a test key can read them but not change them.

Each result is written to `{prefix}{pipeline}/{yyyy-mm-dd}/{job id}-{file name}`. A write that fails is retried as a webhook delivery is, and the cloud's copy is deleted once the file is written.

### Check a bucket

`POST /v1/storage/{id}/check` writes a small file to the bucket and deletes it again:

```json
{ "ok": true, "status": 200, "message": "Wrote and deleted rusticdoc/.rusticdoc-check-019a….txt in invoices." }
```

When it fails, the answer gives the service's status and, when it's one of S3's own, its error code. Nothing else the service said is passed back.

## What differs from the engine

| | rusticdoc Cloud | Engine |
|---|---|---|
| Who can use them | Starter and above | Any service; background jobs need a store |
| Webhook address | Must be saved first; only `X-Rusticdoc-Webhook-Url` is read | Any allowed URL in the header |
| Method, extra headers, error address | From the address's saved settings. `X-Rusticdoc-Webhook-Method`, `X-Rusticdoc-Webhook-Extra-Headers` and `X-Rusticdoc-Webhook-Error-Url` aren't read | From the request's headers |
| Signing | Always, with the organisation's secret | When `RUSTICDOC_WEBHOOK_SECRET` is set |
| Retries | Up to 11 tries over about 17 hours, with pausing | Up to 3 tries over a few seconds |
| Collecting a result | Once, within an hour | Again and again until the job expires |
| A busy service | The job waits up to 24 hours for room | `429 too_many_jobs` |
| A list of jobs | `GET /v1/jobs` | None |
| Storage buckets | For pipelines, on Pro and Scale | None |
