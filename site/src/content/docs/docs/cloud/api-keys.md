---
title: API keys, test and live
seoTitle: "rusticdoc Cloud API keys: scopes, test keys and revoking"
description: Make an API key for test or live, choose its scopes, send it with each request, and revoke it when it may have leaked.
sidebar: { order: 3 }
---

An API key lets a program act for an organisation in one environment, test or live. People make keys in the dashboard; a key can't make another key.

## What a key looks like

```text
rd_live_eu_Xk3c9T0bLq7WmA2sYv5RfN8pZe1JhD4uGo6Kiw2M
```

| Part | Meaning |
|---|---|
| `rd_` | A rusticdoc Cloud key |
| `live` or `test` | The environment it works in |
| `eu` or `us` | The organisation's [region](/docs/cloud/accounts/#the-region-is-fixed) |
| The rest | 40 random letters and digits |

The whole key is shown once, when you make it. rusticdoc Cloud keeps only its SHA-256 hash and its first characters (`rd_live_eu_Xk3c`), so nobody can show it to you again. If you lose a key, revoke it and make another.

## Make a key

Owners, admins and developers make keys on the API keys screen of the dashboard. Give the key:

- a **name**, up to 60 characters, so you can tell keys apart;
- an **environment**, test or live;
- one or more **scopes** (below);
- an **expiry**, if you want one. A key past its expiry gets `401 unauthorized`.

Making a key is done only in the dashboard, so the key isn't left in an app's or an agent's history. The [MCP server](/docs/mcp/), acting for you, can list and revoke keys, but not make them.

## Send the key

Send the key as a bearer token, or in `X-Api-Key`, as you would to the engine:

```bash
curl https://api.rusticdoc.com/v1/templates \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY"
```

```bash
curl https://api.rusticdoc.com/v1/templates \
  -H "X-Api-Key: $RUSTICDOC_API_KEY"
```

A request without a key, or with one that isn't valid, has expired or was revoked, gets `401 unauthorized`. A key that's valid but lacks the scope gets `403 forbidden`, and the message names what was missing.

## Scopes

A scope says what a key may do. Give each key only the scopes its program needs.

| Scope | What the key may do |
|---|---|
| `render` | Render, batch, convert and run the PDF operations; validate and preview templates and list the fields they read; run [pipelines](/docs/cloud/pipelines/); follow jobs and collect their results |
| `templates:read` | List and read stored templates, their content and variables, aliases, assets, fonts and pipelines |
| `templates:write` | Everything `templates:read` does, plus upload and delete templates, set and delete aliases, upload and delete assets and fonts, and save and delete pipelines and their files |
| `jobs:read` | List and follow jobs, collect results, and see webhook addresses, their deliveries, the signing secret's prefix and buckets |
| `admin` | Everything above, plus read usage, and change webhook addresses, the signing secret and buckets, and send a job's result again |

Some combinations matter:

- A key with only `render` can render a stored template by its id, but can't list templates. Add `templates:read` if it needs to.
- A key that sees webhook addresses without being allowed to change them sees only each address's origin (`https://example.com/…`), with query, header and body values masked.
- Giving a pipeline a schedule or an inbound address needs `render` as well as `templates:write`: both start renders by themselves, and keep going after the key that set them up is revoked.

### What no key can do

Some routes are for people only. A key sent to one gets `403 forbidden`.

| Only a person signed in to the dashboard | Only a person, in the dashboard or through an app they connected |
|---|---|
| Making API keys | Listing and revoking API keys |
| Creating, choosing, exporting and deleting organisations | Listing the people in an organisation |
| Inviting and removing people, and changing roles | Billing: the plan, quotes, checkout, cancelling and invoices |
| Deleting your own account | Turning extra documents on or off and setting their cap |
| Opening the payment provider's billing portal | Reading and setting a Kenyan organisation's KRA PIN |

## Test and live

Every organisation has a test and a live environment. A key works in the one it was made for, and each environment has its own templates, aliases, assets, pipelines and jobs. Fonts, webhook addresses, the signing secret and buckets belong to the whole organisation and are shared by both.

| | Test key | Live key |
|---|---|---|
| Documents | Up to 100 a month, on every plan. Never billed | Count against your plan's allowance |
| Renders a minute | 20, on every plan | Your plan's limit |
| Renders at once | One. A second one gets `429 rate_limited` straight away | Your plan's limit |
| PDFs | Carry the rusticdoc Cloud mark | Unmarked |
| Previews | Marked "rusticdoc Cloud test" | Marked "rusticdoc Cloud preview" |
| Several files in one ZIP | Refused with `403 forbidden` | Allowed |
| Shared settings | Can read fonts, webhook addresses, the signing secret and buckets, but not change them | Can change them, with the right scope |

### The test mark

A test PDF is stamped with the rusticdoc Cloud logo before it reaches you. If the stamp fails, the request fails: a test key never returns an unmarked PDF. The response says what happened in `X-Rusticdoc-Test`:

| Value | Meaning |
|---|---|
| `marked` | A PDF, stamped |
| `unmarked` | A file that isn't a PDF, such as an email, an HTML page, a Word file or a spreadsheet. These pass through without the mark and are still for testing only |

Because the mark is drawn on one PDF at a time, a test key makes one file at a time. A batch, a split into several files, and any other answer that's a ZIP of files get `403 forbidden`. So does the `ubl` step, whose result is an XML invoice with the PDF inside it, out of reach of the mark. Use a live key for those.

When the 100 test documents are used, test renders get `429 quota_exceeded` until the next month starts. Live keys aren't affected. See [Plans, limits and usage](/docs/cloud/limits/).

## The region in the key

The key's prefix says which region it belongs to. A key sent to the other region's service is refused with `403 region_mismatch` before it's looked up.

## Revoke a key

Revoke a key on the API keys screen, or through the [MCP server](/docs/mcp/). It stops working straight away in most places, but a lookup cached at the edge can let it through for up to about a minute after you revoke it. Revoke a key as soon as you think it may have leaked.

The list of keys shows each key's name, environment, first characters, scopes, when it was made, when it was last used and when it expires. The last-used time is updated at most every five minutes.

A key isn't tied to the person who made it. It keeps working after that person leaves the organisation or deletes their account, until someone revokes it.
