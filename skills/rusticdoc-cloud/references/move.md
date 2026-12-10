# Move between cloud and self-hosted

<!-- Generated from site/src/content/docs/docs/cloud/move.md by site/scripts/generate-skills.mjs. Do not edit. -->

Point a client at rusticdoc Cloud or at your own engine by changing the base URL and the key, and carry your templates across.

The cloud serves the engine's `/v1` paths, fields and error shape unchanged, so the same client works against both. What changes is where it sends requests and how it proves who it is.

## Change the address and the key

| | Self-hosted | rusticdoc Cloud |
|---|---|---|
| Base URL | Your address, such as `http://localhost:9027` | `https://api.staging.rusticdoc.com` |
| Key | The service's `RUSTICDOC_API_KEY`, if one is set | An organisation's [API key](api-keys.md), `rd_test_…` or `rd_live_…` |
| Header | `X-Api-Key` or `Authorization: Bearer` | The same |

Keep both in configuration rather than code, for example `RUSTICDOC_URL` and `RUSTICDOC_API_KEY`, and a move is a deploy with two new values.

## Carry templates across

Templates are ordinary files. Download each one from where it is and upload it to where it's going:

```bash
# From your engine
curl http://localhost:9027/v1/templates/$ID/content -o invoice.docx

# To the cloud
curl https://api.staging.rusticdoc.com/v1/templates \
  -H "Authorization: Bearer $RUSTICDOC_API_KEY" \
  -F template=@invoice.docx
```

In the cloud, templates belong to one environment: store them with a test key for testing and with a live key for production. Template ids differ between stores, so point your [aliases](https://rusticdoc.com/docs/guides/stored-templates/) at the new ids and render by alias. A client that renders by alias, such as `templateId=invoice`, needs no change.

Assets and fonts move the same way, through `/v1/assets` and `/v1/fonts`. In the cloud, assets belong to one environment, so upload them with a test key and with a live key. Fonts are shared by both environments, and uploading one needs a live key.

## What to check before moving to the cloud

- Your documents fit your [plan's limits](limits.md): pages in a file, render time and file size.
- You don't use what the cloud doesn't offer, such as the `sign` step. [Differences from the engine](differences.md) lists them.
- Webhook receivers verify with the organisation's signing secret, not the engine's `RUSTICDOC_WEBHOOK_SECRET`. See [jobs, webhooks and buckets](delivery.md).

## What to check before moving to your own servers

- Size the service for your load: [sizing](https://rusticdoc.com/docs/operate/sizing/) and [many containers](https://rusticdoc.com/docs/operate/many-containers/).
- Set a key and terminate TLS: [security](https://rusticdoc.com/docs/operate/security/).
- Give the service a store if you render stored templates: `RUSTICDOC_STORE`, in [configuration](https://rusticdoc.com/docs/reference/configuration/).
