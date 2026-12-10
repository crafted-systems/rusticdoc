# rusticdoc Cloud

<!-- Generated from site/src/content/docs/docs/cloud/index.md by site/scripts/generate-skills.mjs. Do not edit. -->

What rusticdoc Cloud is, its addresses and regions, and where to find each part of it in these docs.

rusticdoc Cloud runs the open-source rusticdoc engine for you. You sign up, make an organisation and an API key, and send the same `/v1` requests you would send to your own container. The cloud keeps your templates, assets and fonts, counts what you make against your plan, and has [zero data retention](#zero-data-retention) for what you render: the data you send and the documents made from it aren't kept.

## Addresses

| Address | What it is |
|---|---|
| `https://staging.rusticdoc.com` | The dashboard: sign up, templates, the playground, keys, jobs, usage, people and billing |
| `https://api.staging.rusticdoc.com` | The API, for your code, the [CLI](cli.md) and SDKs |
| `https://mcp.staging.rusticdoc.com/mcp` | The [MCP server](mcp.md), for agents and chat apps |

## Regions

An organisation is in the EU or the US, chosen when it's made and never changed. Its stored templates, assets and fonts stay in that region, and its API keys carry the region in their prefix: `rd_live_eu_…` or `rd_live_us_…`. The [Privacy Policy](https://rusticdoc.com/privacy/) says where the providers that run the service may handle data.

## Test and live

Each organisation has a **test** and a **live** environment, with their own keys, templates and history. Test keys are free on every plan, make up to 100 documents a month, and stamp their PDFs with the rusticdoc Cloud mark. Live keys make unmarked documents that count against your plan. See [API keys, test and live](api-keys.md).

## Zero data retention

rusticdoc Cloud doesn't keep what you render. The data you send and the documents made from it pass through the service, and are deleted as soon as the document has reached you.

| What | Held for |
|---|---|
| A direct render's data and document | Only while it renders. The document goes back in the answer |
| A background job's request | Until the job runs: seconds, or up to 24 hours when the organisation is at its limits |
| A background job's document | Until it's delivered in full to your webhook address or storage bucket. One you collect yourself waits an hour at most. While a delivery is failing and being tried again, it's held until the tries end, a little over a day at most |
| A record of each job | 30 days: when it ran, whether it worked and where it was delivered, never its contents |

What you choose to store is kept until you delete it: templates, assets, fonts, pipelines, and the data you save with a pipeline that runs on a schedule. These stay in your organisation's region. The [Privacy Policy](https://rusticdoc.com/privacy/) lists every retention period.

## In these docs

- [Quickstart](https://rusticdoc.com/docs/start/quickstart/): your first document with a test key.
- [Cloud or self-hosted](https://rusticdoc.com/docs/start/cloud-or-self-hosted/): what's the same and what differs.
- [Organisations and people](accounts.md): signing up, regions, roles and invitations.
- [API keys, test and live](api-keys.md): scopes, the test mark and revoking.
- [Plans, limits and usage](limits.md): what counts as a document and what each plan allows.
- [Jobs, webhooks and buckets](delivery.md): getting results back without keeping them.
- [Pipelines](pipelines.md): saved renders that run by API, on a schedule or from an inbound address.
- [Differences from the engine](differences.md): what the cloud answers differently.
- [The rusticdoc cloud CLI](cli.md): the command line, with the key in your keychain.
- [Move between cloud and self-hosted](move.md).
- [MCP server](mcp.md) and [agent skills](https://rusticdoc.com/docs/ai/skills/).

Everything else in these docs, from [template syntax](https://rusticdoc.com/docs/templates/syntax/) to the [PDF steps](https://rusticdoc.com/docs/guides/pdf-operations/), applies to the cloud as it does to the engine. Where the engine's docs name a local address such as `http://localhost:9027`, use `https://api.staging.rusticdoc.com` and send your key.

The terms of the service are in the [Terms of Service](https://rusticdoc.com/terms/), the [Privacy Policy](https://rusticdoc.com/privacy/) and the [Refund Policy](https://rusticdoc.com/refunds/). For help, write to [support@rusticdoc.com](mailto:support@rusticdoc.com).
