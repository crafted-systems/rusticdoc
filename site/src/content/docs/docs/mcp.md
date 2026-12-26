---
title: MCP server
seoTitle: "rusticdoc MCP server: render documents from Claude, ChatGPT and coding agents"
description: Connect Claude, ChatGPT, Claude Code and other MCP clients to rusticdoc Cloud, with OAuth for people or an API key for scripts.
sidebar:
  order: 2
---

rusticdoc Cloud is an MCP server. An agent connected to it can list your templates, read what data they need, check data against them, look at a page, render, convert and work on PDFs, follow jobs and, for a person, read usage and manage the team. It's built for coding agents first, and works in chat apps too.

| What | Where |
|---|---|
| Address | `https://mcp.rusticdoc.com/mcp` (also `/mcp` on `https://api.rusticdoc.com`) |
| Transport | Streamable HTTP, stateless |
| Plans | Every plan, Free included |
| Credentials | OAuth 2.1, signed in as yourself, or an API key |

The MCP server runs in the cloud only. With a self-hosted engine, give your agent the [agent skills](/docs/ai/skills/) instead.

## Connect

### Claude Code

Signed in as yourself, with OAuth. Claude Code opens the consent page the first time it connects:

```bash
claude mcp add --transport http rusticdoc https://mcp.rusticdoc.com/mcp
```

With an API key, for a machine or CI:

```bash
claude mcp add --transport http rusticdoc https://mcp.rusticdoc.com/mcp \
  --header "Authorization: Bearer $RUSTICDOC_API_KEY"
```

### Claude and ChatGPT

Add a custom connector with the address `https://mcp.rusticdoc.com/mcp`. The app finds the sign-in on its own and sends you to rusticdoc to approve it.

### Other clients

Any client that follows the MCP authorization spec can connect with OAuth: it discovers everything from the server's `401` answer. A client that takes headers can send an API key as `Authorization: Bearer` or `X-Api-Key`.

## Signing in with OAuth

1. The app registers itself and sends you to rusticdoc.
2. You sign in to the dashboard if you aren't already, choose one of your organisations, and tick what the app may do. An app that asks for nothing in particular starts with reading templates and rendering.
3. The app gets a token that lasts an hour and a refresh token that lasts thirty days from its last use.

The app then acts as you. On every request it may do only what both your role and the scopes you ticked allow: move to a smaller role and the app does less at once; leave the organisation and it stops working. It works in **test** unless you tick **live**, which is also needed to change what both environments share: webhooks, the signing secret, storage buckets and fonts.

Some things stay in the dashboard whatever you tick: making API keys, opening the billing portal, connecting apps, deleting or exporting the organisation, and deleting your account. A chat app can't change your plan either; `start_checkout` gives a payment page for you to open.

**See and end connections** under Settings, Connected apps in the dashboard. An owner or admin sees everyone's. Each connection made and ended is in the audit log, and what an app does is recorded in your name.

## With an API key

A key's [scopes](/docs/cloud/api-keys/) decide which tools are offered, and its environment decides where they work: a test key makes marked test documents. Use a key for unattended agents and CI, and keep it in the client's secret store, not in a prompt.

A key can do two things an OAuth app can't, because each hands back a secret that would otherwise sit in a chat's history: `rotate_signing_secret` and `open_inbound_address`.

## Tools

Each tool says what it needs and is offered only when the connection has it. Tools carry MCP's read-only, destructive, idempotent and open-world hints, so a client can ask you before a destructive one.

| Group | Tools |
|---|---|
| Templates | `list_templates`, `get_template`, `get_template_content`, `upload_template`, `delete_template`, `get_template_variables`, `write_sample_data`, `validate_template` |
| Aliases | `list_aliases`, `get_alias`, `set_alias`, `delete_alias` |
| Assets and fonts | `list_assets`, `upload_asset`, `delete_asset`, `list_fonts`, `upload_font`, `delete_font` |
| Rendering | `preview_template`, `render`, `render_batch`, `convert`, `edit_pdf`, `read_pdf` |
| Jobs | `list_jobs`, `get_job`, `collect_result`, `redeliver_job` |
| Pipelines | `list_pipelines`, `get_pipeline`, `create_pipeline`, `update_pipeline`, `delete_pipeline`, `list_pipeline_versions`, `run_pipeline`, `add_pipeline_file`, `delete_pipeline_file`, `open_inbound_address`, `close_inbound_address` |
| Delivery | `list_webhooks`, `get_webhook`, `create_webhook`, `update_webhook`, `delete_webhook`, `resume_webhook`, `list_webhook_deliveries`, `test_webhook`, `preview_webhook`, `get_signing_secret`, `rotate_signing_secret`, `list_storage`, `add_storage`, `delete_storage`, `check_storage` |
| Account | `whoami`, `get_usage`, `usage_history`, `list_plans` |
| For a person only | `get_subscription`, `quote_plan`, `start_checkout`, `list_invoices`, `get_invoice`, `cancel_plan`, `resume_plan`, `sync_billing`, `set_overage`, `get_billing_details`, `set_billing_details`, `list_api_keys`, `revoke_api_key`, `list_members`, `list_invitations`, `invite_member`, `change_member_role`, `remove_member`, `cancel_invitation` |

Every tool is a call to the `/v1` API with the connection's own credential, so the API's rules apply unchanged: scopes and roles, the minute's limits, your plan's allowance, the test mark, a suspended organisation and the audit log. A refusal comes back to the agent as the API's own message.

Tools that take a template accept its id, an alias such as `invoice@3`, or its file name, such as `invoice.html`. A file name two templates share is refused with a request for the id.

When a connection has both environments, a tool that works in one takes `environment`, `test` by default.

Sample data is the one answer another AI model writes. `get_template_variables` returns it and `write_sample_data` asks for a new set. It is written by Meta's Llama 4 Scout, run by Cloudflare Workers AI, which is sent the template's file name and field names and nothing else: no template content and none of your data.

## Getting files back

The MCP server follows the cloud's [zero data retention](/docs/cloud/#zero-data-retention): a file is handed over once and then deleted.

Documents never land in a coding agent's conversation. For an API key, `render` and `convert` start a background job, wait for it (20 seconds by default, 50 at most) and answer with how to collect the file once, within the hour, including the `curl` line:

```bash
curl https://api.rusticdoc.com/v1/jobs/$JOB/result \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" -o invoice.pdf
```

A chat app can't download with a header, so for an OAuth connection the finished file comes back inside the tool's answer, up to 5 MB. A larger one goes to a saved webhook address or storage bucket instead. Only `preview_template` returns an image the model can look at.

## Limits

Each request to the server counts against your plan's calls a minute, and each render counts as a render. A message is read up to 5 MiB. See [plans, limits and usage](/docs/cloud/limits/).

## For client developers

- Without a credential, `/mcp` answers `401` with `WWW-Authenticate: Bearer realm="rusticdoc", resource_metadata="…/.well-known/oauth-protected-resource/mcp"` (RFC 9728). The authorization server's metadata is at `/.well-known/oauth-authorization-server`, and at `/.well-known/openid-configuration` for clients that look there.
- Clients register at `/oauth/register` (RFC 7591), public with PKCE or with a secret, or name the https address of their own metadata document. PKCE `S256` is required. Redirect addresses are https, loopback http (any port) or an app's own scheme.
- Tokens are bound to the MCP server as their resource (RFC 8707) and are refused by the rest of the API. A refresh token is replaced on every refresh; one used again after that ends the grant.
- A credential that may not do what was asked gets `403` with `error="insufficient_scope"`. Revoke a token at `/oauth/revoke`.
- The server is stateless: every request gets a fresh server, a 2025 client's `GET` stream and `DELETE` are `405`, and `subscriptions/listen` is refused because the tool list never changes. Clients on the 2025 handshake and on the 2026-07-28 revision are both served.
