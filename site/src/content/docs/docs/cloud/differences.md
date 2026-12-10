---
title: Differences from the engine
seoTitle: "rusticdoc Cloud vs the self-hosted engine: API differences"
description: What a caller moving from a self-hosted engine to rusticdoc Cloud needs to know, from refused features to the routes and headers the cloud adds.
sidebar: { order: 7 }
---

rusticdoc Cloud runs the same engine and answers the same `/v1` requests, so most clients move by changing the base URL and the key. This page lists what's different. For the steps of a move, see [Move between cloud and self-hosted](/docs/cloud/move/).

## What's the same

- **Paths and fields.** `/v1/render`, `/v1/render/batch`, `/v1/convert`, the `/v1/pdf/*` operations, `/v1/templates`, `/v1/aliases`, `/v1/assets`, `/v1/fonts` and `/v1/jobs` take the same forms and JSON as on the engine, and answer with the same files and headers.
- **The error body**, `{ "error": "...", "message": "..." }`. The engine's error codes pass through unchanged, and the cloud adds some of its own (below).
- **Keys.** Send the key as `Authorization: Bearer` or in `X-Api-Key`, as on the engine.
- **Templates and output.** The same [template syntax](/docs/templates/syntax/), formats, steps, batches, splits and [e-invoices](/docs/use-cases/e-invoices/).
- **Stored templates and aliases.** An alias works wherever a template id does, as `invoice` or `invoice@2`. Deleting a template is by id only, as on the engine.
- **Background jobs and webhooks.** `Prefer: respond-async`, `X-Rusticdoc-Webhook-Url`, `GET /v1/jobs/{id}` and the delivery signature are the engine's. What differs is on [Jobs, webhooks and buckets](/docs/cloud/delivery/#what-differs-from-the-engine).
- **Emails are handed back.** An email render returns the message as a file. The cloud doesn't send it.

## What the cloud doesn't offer

| Feature | What happens |
|---|---|
| Signing PDFs with a certificate | The cloud's engines hold no signing key, so `/v1/pdf/sign` answers as an engine without one does. A pipeline's `sign` step can't be saved |
| Signing XML, ASiC-E containers | `/v1/xml/sign` and `/v1/xml/asic` answer `501 not_supported`. Nothing is counted |
| Validating e-invoices | `/v1/xml/validate` answers `501 not_supported`. `validateXml=true` on a render reaches the engine, which answers as it does without a validator |
| `downloadFrom` | Switched off. A request that sends it gets `400 invalid_request` saying so |
| A stored template named in a multipart form | The cloud doesn't read a `templateId` field in a form. Render a stored template by sending JSON |
| Engine settings | You can't set the engine's `RUSTICDOC_*` variables. Time, size and page limits come from your [plan](/docs/cloud/limits/), and the webhook secret is the organisation's |
| A `RUSTICDOC_STORE` of your own | Templates, assets and fonts are kept by the cloud, per organisation, in its region |

## What the cloud refuses or limits

- **Plan limits.** Every render counts against your allowance and is held to your plan's pages, file size, render time and calls a minute. A batch may take five times the plan's render time, and never more than 300 seconds. See [Plans, limits and usage](/docs/cloud/limits/).
- **Background jobs and webhooks** need Starter or above, and a job delivers only to an address saved for the organisation (`403 url_not_allowed` otherwise).
- **Test keys** mark their PDFs, make one file at a time, and refuse batches, any answer that's a ZIP of files, and the `ubl` step (`403 forbidden`). See [API keys, test and live](/docs/cloud/api-keys/#test-and-live).
- **Previews** are marked, at most 1,000 pixels wide and drawn at no more than 120 dots an inch, on every plan and with live keys too.
- **Uploading fonts** needs Starter or above (`403 plan_required`). On Free, templates use the fonts built into the service.
- **Assets** are held to 500 files and 50 MiB in an environment, and 25 MiB in one upload (`403 quota_exceeded` past the first two). One asset may be 20 MiB, as on the engine.
- **Aliases** are held to 1,000 an environment and 1,000 versions each, as on the engine. Two rules are stricter: a name shaped like a template id isn't an alias even in capitals, and an alias can't point at a template that isn't there.
- **A request's own asset library.** `assetLibrary` in a request works in an environment with no stored assets. In one that has some, the engine refuses it, because it takes one library. `assetLibraryHash` and `fontLibraryHash` in a JSON body are dropped.
- **Partials.** A stored template rendered, validated or previewed by `templateId` finds the stored partials it includes, imports or extends by alias or id, as on the engine. A template sent as a file finds only the partials sent with it as `partials` parts, and a partial picked from a variable, as in `{% include page %}`, is never fetched from the store. See [use other templates](/docs/templates/syntax/#use-other-templates).
- **The engine's version.** `GET /v1/version` gives the release, and says only whether each of the engine's tools is installed (`true`), not where.

## Kept per organisation and environment

On the engine, one store holds everything for the whole service. In the cloud, each organisation has its own, and most of it is split by environment:

| What | Kept for |
|---|---|
| Templates, aliases and assets | Each environment |
| Pipelines and jobs | Each environment |
| Fonts | The organisation, shared by test and live |
| Webhook addresses, the signing secret and buckets | The organisation, shared by test and live |

A test key reads the shared things but can't change them, because a change there changes live documents.

The cloud sends each organisation's assets and fonts with its own requests only. No other organisation can name them.

## Routes the cloud adds

| Routes | What they're for |
|---|---|
| `GET /v1/usage`, `GET /v1/usage/history`, `PUT /v1/usage/overage` | [Usage and extra documents](/docs/cloud/limits/#read-your-usage) |
| `GET /v1/jobs`, `POST /v1/jobs/{id}/redeliver` | [A list of jobs, and sending a result again](/docs/cloud/delivery/) |
| `/v1/webhooks` and its sub-routes | [Saved webhook addresses](/docs/cloud/delivery/#webhook-addresses), their deliveries, tests and previews, and the signing secret |
| `/v1/storage` and `POST /v1/storage/{id}/check` | [Storage buckets](/docs/cloud/delivery/#storage-buckets) |
| `/v1/pipelines` and its sub-routes, `POST /in/{token}` | [Pipelines](/docs/cloud/pipelines/) and their inbound addresses |
| `POST /v1/engine/wake` | Wakes the organisation's engine ahead of a render |
| `/v1/api-keys`, `/v1/members`, `/v1/organisations`, `/v1/me`, `/v1/billing/*` | Keys, people, organisations and billing, for people rather than keys. See [Organisations and people](/docs/cloud/accounts/) |
| `https://mcp.staging.rusticdoc.com/mcp` | The [MCP server](/docs/mcp/), on Pro and Scale |

A render by `templateId` also takes `facturxTemplateId`, `orderxTemplateId` and `ublTemplateId`: a stored template of the same environment whose name ends in `.xml`, filled with the same `data` as the document. One JSON request then makes the PDF, its XML and the invoice that holds both.

## Headers the cloud adds

| Header | Where | Meaning |
|---|---|---|
| `X-Rusticdoc-Documents` | Response | How many documents a live render counted |
| `X-Rusticdoc-Test` | Response | `marked` or `unmarked`, on a test render |
| `RateLimit-Limit`, `RateLimit-Remaining`, `RateLimit-Reset` | Response | The count that applied to this call |
| `Idempotency-Key` | Request | Names a request so a repeat isn't made twice. See [Plans, limits and usage](/docs/cloud/limits/#sending-the-same-request-twice) |
| `Idempotent-Replayed` | Response | `true` when the answer is the job made by an earlier request with the same key |
| `X-Rusticdoc-Job` | Response | The job's id, on the `204` to a webhook request |

## Error codes the cloud adds

| Code | Status | Meaning |
|---|---|---|
| `unauthorized` | 401 | No key, or one that isn't valid, has expired or was revoked |
| `forbidden` | 403 | The key lacks a scope, the role may not do it, or a test key tried something only live may do |
| `region_mismatch` | 403, 409 | A key or organisation of the other region |
| `plan_required` | 403 | The plan doesn't include the feature |
| `organisation_held` | 403 | The organisation is held: live rendering waits |
| `organisation_suspended` | 403 | The organisation is suspended: nothing can be rendered or changed |
| `rate_limited` | 429 | A limit a minute, a busy render slot, or a busy webhook address |
| `quota_exceeded` | 429, 403 | The month's documents, test documents or previews (429), or a limit on stored things (403) |
| `queue_full` | 429 | As many background jobs are waiting as the plan holds |
| `job_not_started` | On a job | It waited 24 hours for room, or couldn't be started |
| `file_too_long` | 422 | More pages in one file than the plan allows |
| `file_too_large` | 422 | A file larger than the plan allows |
| `render_too_slow` | 503 | The render took longer than the plan allows |
| `conflict` | 409 | The request clashes with the current state, such as a reused `Idempotency-Key` |
| `idempotency_key_reused` | 422 | The `Idempotency-Key` was sent before with a different request |
| `payment_required` | 402 | The saved payment method was refused when changing plan |
| `challenge_failed` | 403 | The sign-in check failed |
| `signup_refused` | 403 | A sign-up was refused |
| `reauthentication_required` | 403 | Sign in again first |
| `mail_not_sent` | 503 | A sign-in link or invitation couldn't be sent just now |
| `billing_unavailable` | 503 | The payment provider couldn't be asked just now |

The engine's own codes, listed in the [error reference](/docs/reference/errors/), mean the same in the cloud.
