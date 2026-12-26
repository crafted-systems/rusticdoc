# Plans, limits and usage

<!-- Generated from site/src/content/docs/docs/cloud/limits.md by site/scripts/generate-skills.mjs. Do not edit. -->

What counts as a document, what each plan allows, the errors you get at each limit, extra documents, and how to read your usage.

Each plan has a monthly allowance of documents and limits on how fast and how large you can go. This page lists them and the answer you get at each one. Prices are on the [pricing page](https://rusticdoc.com/pricing/).

## The plans

| | Free | Starter | Pro | Scale |
|---|---|---|---|---|
| Documents a month | 50 | 3,500 | 20,000 | 75,000 |
| Pages one document covers | 10 | 20 | 30 | 50 |
| Previews a month | 200 | 1,000 | 5,000 | 20,000 |
| Renders a minute | 20 | 60 | 200 | 400 |
| Previews and checks a minute | 30 | 60 | 120 | 240 |
| Other calls a minute | 120 | 300 | 300 | 600 |
| Renders at once | 2 | 4 | 8 | 16 |
| Wait for a free render slot | None | 10 s | 10 s | 10 s |
| Most pages in one file | 50 | 200 | 500 | 2,000 |
| Longest render | 30 s | 60 s | 120 s | 300 s |
| Largest file | 25 MB | 25 MB | 100 MB | 100 MB |
| Your own fonts | None | 20 files, 25 MB | 50 files, 50 MB | 100 files, 100 MB |
| Background jobs waiting or running | None | 500 | 5,000 | 25,000 |
| Seats | 1 | 3 | 10 | 25 |
| Background jobs and webhooks | | Yes | Yes | Yes |
| Pipelines and buckets | | | Yes | Yes |
| MCP server | Yes | Yes | Yes | Yes |
| Extra documents, each | Not offered | $0.008 | $0.004 | $0.002 |

An organisation that pays in Kenya shillings pays KSh 0.80, 0.50 and 0.25 for an extra document on Starter, Pro and Scale.

An organisation billed in Kenya pays 16% VAT on top of these prices. Its owner or a billing member can give its KRA PIN, on the Billing screen or when paying, so the tax invoice carries it. The PIN is optional. The API routes are `GET` and `PUT /v1/billing/details`, for people only:

```json
{ "taxNumber": "P051234567X" }
```

Send `null` to take it away. A PIN is kept only while the organisation is billed in Kenya; elsewhere the payment provider asks for a tax number on its own page.

Test keys have their own limits on every plan: 100 test documents a month, 20 renders a minute and one render at a time. See [API keys, test and live](api-keys.md#test-and-live).

If you agreed other limits with us for your organisation, those apply instead of the plan's.

## What counts as a document

A document is one file that comes out of a live render. A PDF counts by its pages: one document covers the plan's pages, and each further block of that many pages, or part of one, counts as one more. On Starter, a 20-page PDF is one document and a 21-page PDF is two.

- **Several files in one ZIP** (a batch, a split, several files converted and not merged) are a document each, each counted by its pages.
- **A file with no page count** counts as one document: a file that isn't a PDF, such as a spreadsheet, an email or an HTML page, and a PDF over 32 MB or one whose pages couldn't be counted in time. The page limit doesn't apply to these.
- **A UBL invoice** counts by the pages of the PDF inside it.

The response says how many documents it counted in `X-Rusticdoc-Documents`. A render that fails, or is refused at a limit, counts nothing.

Test documents count against their own 100 a month and are never billed.

### Previews and checks

A preview draws one page of a template as a PNG. It makes no document and isn't billed, so it has a monthly ceiling of its own and is limited to a screen's size: at most 1,000 pixels wide and 120 dots an inch, with a faint mark across the page. A wider preview is refused with `400 invalid_request` and not counted.

A check makes nothing: validating a template, listing the fields it reads, and the PDF routes that answer in JSON (`/v1/pdf/metadata/read`, `/v1/pdf/bookmarks/read`, `/v1/pdf/forms/fields`). Checks and previews share the "previews and checks a minute" limit. Only previews count against the monthly ceiling.

## The answer at each limit

Every limit answers with the [usual error body](https://rusticdoc.com/docs/reference/errors/), `{ "error": "...", "message": "..." }`. Nothing is counted against your allowance when a request is refused.

| Limit | Status and code | What to do |
|---|---|---|
| Renders, checks or other calls in a minute | `429 rate_limited` | Wait for `Retry-After` seconds |
| Every render slot busy, after the plan's wait | `429 rate_limited`, `Retry-After: 2` | Try again shortly |
| A second test render at once | `429 rate_limited` | Wait for the first to finish |
| The month's documents used | `429 quota_exceeded` | Turn on extra documents, change plan, or wait for the next period. `Retry-After` counts down to it |
| The month's test documents used | `429 quota_exceeded` | Live keys still work |
| The month's previews used | `429 quota_exceeded` | Renders and checks still work |
| Too many background jobs waiting | `429 queue_full`, `Retry-After: 60` | Send it when some have finished |
| More pages in one file than the plan allows | `422 file_too_long` | Split the data, or change plan |
| A file larger than the plan allows | `422 file_too_large` | See below |
| A render that takes longer than the plan allows | `503 render_too_slow` | Simplify the template, or change plan |
| A feature the plan doesn't have | `403 plan_required` | The message names the plan that has it |
| Fonts, assets, webhook addresses, buckets or pipelines past their limit | `403 quota_exceeded` | Delete one first |
| A JSON body over 1 MB on the cloud's own routes | `413 payload_too_large` | |

When the engine streams a file without saying its length, a file that grows past the plan's size is cut off as it passes. By then the `200` has been sent, so you see the download fail instead of a `422`.

### Rate limit headers

Every answer to a known organisation carries the count that applied:

| Header | Meaning |
|---|---|
| `RateLimit-Limit` | The limit for this kind of call, a minute |
| `RateLimit-Remaining` | What's left this minute |
| `RateLimit-Reset` | Seconds until the minute starts again |

Limits are counted per organisation by the fixed minute, and renders, checks and other calls each have their own count. Separately, more than 600 requests in ten seconds from one key, or from one address without a key, get `429 rate_limited` with `Retry-After: 10`.

### Renders at once

A render needs a free slot. With every slot busy, a render waits up to the plan's wait for one and is then refused. Free doesn't wait. A [background job](delivery.md) refused for the minute or for a slot isn't a failure: it waits and tries again for up to 24 hours.

### Sending the same request twice

Name a request with an `Idempotency-Key` header, 1 to 255 printable characters, when your client may send it again after a slow answer. A render that made and delivered a document holds its key for 24 hours, and the same key is then refused with `409 conflict`, so the document isn't made and counted twice. A render that made nothing gives its key back at once. A background job asked for again with the same key within 24 hours answers with the job made the first time, with `Idempotent-Replayed: true`.

A key belongs to one request. Sent again with a different request, such as other data, another file, another route or another output format, a background job or pipeline run is refused with `422 idempotency_key_reused` and nothing is made, so you are never handed the first request's job for a request that wasn't taken in. A form built again with a new multipart boundary still counts as the same request.

## Extra documents and the spending cap

On a paid plan paid by card, an owner or a billing member can let documents go past the allowance, up to a spending cap. Set it on the Billing screen. The API route is `PUT /v1/usage/overage`, for people only:

```json
{ "enabled": true, "cap": 2000 }
```

`cap` is in the minor units of the currency you pay in: 2000 is $20.00, or KSh 20.00. Turning extra documents on without a cap is refused.

- Each document past the allowance is priced at your plan's rate, in the table above. Once the next one would go past the cap, renders get `429 quota_exceeded`.
- Extra documents are charged after they're made, as one line once the period closes, or when the plan is cancelled. An amount under 50 cents, or KSh 50, isn't charged.
- They aren't offered on Free, or on a plan paid by M-PESA a term at a time (`409 conflict`). They're off while a plan is ending or a payment is overdue; your setting is kept for when it applies again.

The [Terms of Service](https://rusticdoc.com/terms/) set out how extra documents are billed, and the [Refund Policy](https://rusticdoc.com/refunds/) says when they're refunded.

## Read your usage

`GET /v1/usage` says where the current period stands. It needs a person signed in, or a key with the `admin` scope.

```bash
curl https://api.rusticdoc.com/v1/usage \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY"
```

```json
{
  "plan": "starter",
  "periodStart": "2026-11-14T00:00:00.000Z",
  "periodEnd": "2026-12-14T00:00:00.000Z",
  "documents": 1840,
  "included": 3500,
  "planIncluded": 3500,
  "pagesPerDocument": 20,
  "test": { "documents": 37, "included": 100 },
  "previews": { "made": 212, "included": 1000 },
  "currency": "USD",
  "overage": { "enabled": true, "cap": 2000 }
}
```

| Field | Meaning |
|---|---|
| `periodStart`, `periodEnd` | The period: its first instant, and the first instant after it |
| `documents` | Live documents counted this period |
| `included` | Documents this period includes. In the period you move to a larger plan, it's the larger allowance for the days left, so it can differ from `planIncluded` |
| `planIncluded` | What the plan includes in a whole period |
| `pagesPerDocument` | Pages one document covers on this plan |
| `test` | Test documents made this period, and the ceiling |
| `previews` | Previews drawn this period, and the plan's ceiling |
| `currency` | `USD`, or `KES` for an organisation that pays in shillings |
| `overage` | Whether extra documents are on, and the cap in minor units of `currency` |

### Usage by day

`GET /v1/usage/history?days=30` gives the documents counted on each of the last days, from 1 to 365 (30 when you don't say). Days are UTC, oldest first and today last, with a zero for a day when nothing was made.

```bash
curl "https://api.rusticdoc.com/v1/usage/history?days=3" \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY"
```

```json
{
  "days": [
    { "day": "2026-12-06", "documents": 112, "testDocuments": 0 },
    { "day": "2026-12-07", "documents": 0, "testDocuments": 4 },
    { "day": "2026-12-08", "documents": 57, "testDocuments": 2 }
  ]
}
```

Days are kept for 400 days. A render counts on the UTC day it ended.
