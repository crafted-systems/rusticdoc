---
title: Cloud or self-hosted
seoTitle: "rusticdoc Cloud or self-hosted: what's the same and what differs"
description: rusticdoc Cloud and the self-hosted engine run the same code and answer the same requests. Choose by who should run it.
sidebar:
  order: 2
---

rusticdoc comes two ways. The **engine** is open source under Apache-2.0: one container you run on your own servers. **rusticdoc Cloud** runs that same engine for you, with a dashboard, API keys for an organisation, and plans. Both answer the same `/v1` requests, so a client moves from one to the other by changing a base URL and a key.

## What's the same

- The `/v1` paths, multipart fields and error shape, `{ "error": "...", "message": "..." }`. The [HTTP API reference](/docs/reference/api/) describes both.
- Templates: Word, Excel, PowerPoint, OpenDocument, HTML, text, XML and PDF forms, with the same [syntax](/docs/templates/syntax/).
- Conversion, the [PDF steps](/docs/guides/pdf-operations/), batches, splits and [e-invoices](/docs/use-cases/e-invoices/).
- [Stored templates](/docs/guides/stored-templates/) and aliases, [background jobs](/docs/guides/background-jobs/) and signed [webhooks](/docs/guides/webhooks/).
- The [agent skills](/docs/ai/skills/).

## What differs

| | rusticdoc Cloud | Self-hosted |
|---|---|---|
| Who runs it | We do, on Cloudflare, in the EU or the US | You do, wherever a container runs |
| Address | `https://api.staging.rusticdoc.com` | Yours, such as `http://localhost:9027` |
| Credentials | [API keys](/docs/cloud/api-keys/) per organisation, test or live, with scopes | One [API key](/docs/guides/authentication/) for the whole service, or none |
| Templates and assets | Kept per organisation, in its region | One store for the service: a volume or your S3 bucket |
| Your data and documents | [Zero data retention](/docs/cloud/#zero-data-retention): used for the render, then deleted | Up to you |
| What you can make | Your [plan's](/pricing/) allowance, page and time limits | What your hardware allows |
| Test documents | Free with a test key, marked | Every document is yours, unmarked |
| People | Organisations with five [roles](/docs/cloud/accounts/) | Whoever holds the key |
| Signing PDFs and validating XML | Not offered: the cloud's engines hold no key or validator | With your certificate and validator |
| Pipelines on a schedule | On Pro and Scale ([pipelines](/docs/cloud/pipelines/)) | Your own scheduler, calling the API |
| Agents | An [MCP server](/docs/mcp/), with OAuth or a key | The agent skills, against your address |
| Cost | A [plan](/pricing/), from free | Free; you pay for the servers |

[Differences from the engine](/docs/cloud/differences/) lists every request the cloud answers differently.

## How to choose

Choose **rusticdoc Cloud** when you'd rather not run, size and patch a service, when several people need their own access, or when you want agents to work with your templates through MCP. Start on the Free plan with a test key.

Choose **self-hosted** when documents must not leave your network, when you sign PDFs with your own certificate, when you need more than a plan allows, or when you want to change the code. Read the [known limits](/docs/project/known-limits/) and the [security overview](/docs/project/security-overview/) first.

You can also use both: test keys in the cloud while you build, your own container in production, or the other way round. [Move between cloud and self-hosted](/docs/cloud/move/) shows what to change.
