# Organisations and people

<!-- Generated from site/src/content/docs/docs/cloud/accounts.md by site/scripts/generate-skills.mjs. Do not edit. -->

Sign up, choose a region, give people roles, invite and remove them, and export or delete an organisation or your own account.

Everything in rusticdoc Cloud happens inside an organisation: its templates, keys, jobs, plan and people. You sign in as a person, and you can belong to more than one organisation.

## Sign up and sign in

Go to [app.rusticdoc.com](https://app.rusticdoc.com) and enter your email address. You get a link by email, and opening it signs you in. Where the sign-in page offers Google, GitHub or Microsoft, you can use one of those instead.

The sign-in page runs a Cloudflare Turnstile check. A request without a valid check gets `403 challenge_failed`. Sign-in links are also limited per mailbox and per network address; past a limit you get `429 rate_limited` with a `Retry-After` header.

A session ends after an hour without a request. Each request renews it, so you stay signed in while you work.

## Create an organisation

After you sign in for the first time, the dashboard asks for an organisation:

- **Name**, from 2 to 80 characters.
- **Country**, the one you bill from. It decides how you pay: see [Plans, limits and usage](limits.md).
- **Region**, the EU or the US. The dashboard suggests the one nearest your country: the US for the Americas, the EU for everywhere else.
- **KRA PIN**, optional, asked only when the country is Kenya. It's a letter `A` or `P`, nine digits and a letter, such as `P051234567X`, and the tax invoice carries it. You can leave it out and give it later, on the Billing screen or when paying: see [Plans, limits and usage](limits.md).

The new organisation starts on the Free plan, with a test and a live environment, and you're its owner.

`POST /v1/organisations` takes the PIN as an optional `taxNumber`, for a signed-in person. A PIN sent with another country gets `400 invalid_request`, and nothing is created.

### The region is fixed

An organisation's region can't be changed later. Its templates, assets, fonts and pipelines are kept in that region, and its API keys carry it in their prefix (`rd_live_eu_…`). To move to the other region, create a new organisation there and upload your templates again.

### How many you can own

One person can own a few organisations. The refusal, `403 forbidden`, says how many. Organisations you deleted in the last 30 days still count, so deleting and creating again doesn't give you a new Free allowance.

## Sign-up checks

Creating an organisation is the sign-up, and it's checked for abuse. There are three outcomes:

| Outcome | What happens |
|---|---|
| Accepted | The organisation is `active` |
| Held for review | The organisation is created as `held` (below), and a person looks at it |
| Refused | `403 signup_refused`, and nothing is created. If you think that's a mistake, write to [support@rusticdoc.com](mailto:support@rusticdoc.com) |

The [Privacy Policy](https://rusticdoc.com/privacy/) lists what the check looks at and how long it's kept.

## Standing

An organisation is `active`, `held` or `suspended`. `GET /v1/organisations` and `GET /v1/me` show it as `standing`.

| Standing | What works |
|---|---|
| `active` | Everything your plan allows |
| `held` | Everything except live rendering. Test keys render as usual. A live render or background job gets `403 organisation_held` |
| `suspended` | Reading only: the organisation, usage, billing, templates and keys. Every render and every change gets `403 organisation_suspended`. You can still cancel the plan and leave the organisation |

A sign-up held for review becomes `active` when the review is done, or as soon as a plan is paid for. An organisation can also be held while a disputed payment is looked into, and paying doesn't clear that hold. Staff suspend an organisation; the reason isn't shown in the API. Write to support to ask about it.

## Roles

Each person in an organisation has one of five roles.

| | Owner | Admin | Developer | Billing | Viewer |
|---|---|---|---|---|---|
| Render, preview and check templates | Yes | Yes | Yes | | |
| Read and change templates, aliases, assets, fonts and pipelines | Yes | Yes | Yes | | |
| Follow jobs, and set webhook addresses, the signing secret and buckets | Yes | Yes | Yes | | |
| Make, list and revoke API keys | Yes | Yes | Yes | | |
| See usage | Yes | Yes | Yes | Yes | Yes |
| See the people in the organisation | Yes | Yes | Yes | Yes | Yes |
| Invite and remove people, change roles, rename the organisation | Yes | Yes | | | |
| Pay for, change and cancel the plan, set extra documents | Yes | | | Yes | |
| Export the organisation | Yes | Yes | | | |
| Delete the organisation | Yes | | | | |

Some things only an owner may do with other owners: invite an owner, make someone an owner, and change or remove an owner. An organisation always keeps at least one owner.

A role is checked on every request, so a change takes effect at once. The [MCP server](mcp.md) and apps you connect with OAuth act with your role and no more.

## Seats

People and open invitations together count against the plan's seats.

| Plan | Seats |
|---|---|
| Free | 1, its owner |
| Starter | 3 |
| Pro | 10 |
| Scale | 25 |

On Free the owner fills the only seat, so inviting someone needs Starter or above. When every seat is taken, cancel an invitation, remove someone or change the plan.

## Invite people

Owners and admins invite people from the People screen of the dashboard, with an email address and a role. The invitation email links to the dashboard and works for 48 hours. Inviting the same address again replaces the earlier invitation. An organisation can send 50 invitations an hour, resends included.

`GET /v1/members` lists the people and the open invitations, for anyone signed in to the organisation:

```json
{
  "members": [
    {
      "id": "mem_01",
      "userId": "usr_01",
      "name": "Ada Lovelace",
      "email": "ada@example.com",
      "role": "owner",
      "status": "active",
      "expiresAt": null
    },
    {
      "id": "inv_01",
      "userId": null,
      "name": "",
      "email": "grace@example.com",
      "role": "developer",
      "status": "invited",
      "expiresAt": "2026-12-10T09:30:00.000Z"
    }
  ]
}
```

An invitation that has run out isn't listed. This route is for people, not API keys: a key gets `403 forbidden`.

## Remove people

Owners and admins remove people from the People screen, and anyone can leave an organisation. Removing someone takes effect on their next request. Apps they connected with OAuth stop working for that organisation.

API keys a person made stay with the organisation and keep working after they leave. Revoke them on the API keys screen if they should stop too.

## Export an organisation

An owner or an admin can download everything the organisation keeps in rusticdoc Cloud as one ZIP, from Settings, "Export everything", or with `GET /v1/organisations/{id}/export` while signed in.

The ZIP holds the organisation, its plan and usage, its people and invitations, its keys by name and first characters, its fonts, and for each environment its templates, assets, aliases, pipelines and job history, its webhook addresses and buckets, and its audit log. An owner's export also holds the billing account and payments; an admin's has the plan alone. No secrets are in it: no key, signing secret, webhook credential or bucket secret. Documents aren't in it either, because none are kept.

You can ask for one export every five minutes. A second one sooner gets `429 rate_limited` with `Retry-After`.

## Delete an organisation

An owner deletes an organisation from Settings, under "Leave or close", by typing its name. The API route is `POST /v1/organisations/{id}/delete` with the name as `confirm`, for a signed-in owner.

An organisation with a plan that's being paid for can't be deleted (`409 conflict`). Cancel the plan on the Billing screen first. One that's cancelled and running out its paid time can be deleted.

Deleting removes the organisation's templates, aliases, assets, fonts, pipelines, webhook addresses, buckets, jobs, keys, people and invitations, and then its files. Every key and session stops working at once. The answer says whether all the files went straight away:

```json
{
  "deleted": true,
  "filesGone": true,
  "kept": ["billing account", "payments", "tax filings", "audit log, until its lines expire"]
}
```

When `filesGone` is `false`, the rest go within a day. The records a seller must keep stay, under the name "Deleted organisation": the [Privacy Policy](https://rusticdoc.com/privacy/) lists them and how long each is kept.

## Delete your own account

Delete your account from Settings, under "Your account", by typing your email address. This is done in the dashboard only, not with an API key.

- If you signed in more than 15 minutes ago, you're asked to sign in again first (`403 reauthentication_required`).
- If you're the only owner of an organisation, make another member an owner or delete the organisation first.
- If you're an owner of an organisation whose plan is being paid for, cancel the plan first, or have another owner take over payment and change your role.

Either refusal is `409 conflict`, and it names each organisation in the way.

Your name, email address, sessions, sign-in details, places in organisations and invitations are deleted. What you made for an organisation stays with it, including the API keys you created. The [Privacy Policy](https://rusticdoc.com/privacy/) says what else stays and for how long.
