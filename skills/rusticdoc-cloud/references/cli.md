# The cloud from the command line

<!-- Generated from site/src/content/docs/docs/cloud/cli.md by site/scripts/generate-skills.mjs. Do not edit. -->

Sign in to rusticdoc Cloud with an API key once, then render, manage stored templates, collect job results and read usage with rusticdoc cloud. Where the key is kept and what the CLI refuses to do.

`rusticdoc cloud` is the [CLI](https://rusticdoc.com/docs/reference/cli/)'s way into rusticdoc Cloud. You sign in once with an [API key](api-keys.md). After that you can render, store templates, collect job results and read usage without the key showing up in your shell history or your scripts. It's part of the same `rusticdoc` binary as the engine's commands ([install](https://rusticdoc.com/docs/start/install/)), from release 0.10.0 on.

## Sign in

Make a key on the API keys screen of the dashboard, then:

```bash
rusticdoc cloud login
```

rusticdoc Cloud answers on its staging address for now, and the CLI's default is the production one, so sign in with `rusticdoc cloud --api-url https://api.staging.rusticdoc.com login`. The profile keeps that URL for later commands.

It asks for the key with the input hidden. To read it from a file or a secret manager instead, use `--with-key`, which reads standard input:

```bash
rusticdoc cloud login --with-key < key.txt
```

The CLI never takes a key as an argument, so a key can't end up in your shell history or in the process list. Before storing the key it checks it with the service, and a key the service refuses isn't stored. Signing in prints the key's prefix, its environment (test or live), its region, the API URL and where the key is kept.

```bash
rusticdoc cloud status    # the profile, the key's prefix and where it came from, and this period's use
rusticdoc cloud logout    # remove the key and the profile
```

`status` shows the period's use only for a key with the `admin` scope, and says so otherwise.

### Where the key is kept

| System | Where |
|---|---|
| macOS | The login Keychain, service `rusticdoc-cloud`, account the profile's name. macOS may ask once to allow access after an upgrade |
| Windows | Credential Manager, service `rusticdoc-cloud`, account the profile's name |
| Linux and other systems | `rusticdoc/credentials.json` in `$XDG_CONFIG_HOME`, or `~/.config` |

The credentials file is written with permissions `0600`, in a folder with permissions `0700`. The CLI refuses to read it if it's a link, belongs to someone else, or anyone but you can read or write it. The error then gives the `chmod` that fixes it. `RUSTICDOC_CREDENTIAL_STORE=file` uses the file on any system, for example a machine with no desktop session.

The rest of a profile (the API URL, the key's prefix, environment and region, but never the key) is in `cloud.json` in the same folder.

### Profiles

Each profile holds one key and the API URL it's for. The default profile is `default`. Use another for a second organisation, or to keep a test key and a live key apart:

```bash
rusticdoc cloud --profile live login
rusticdoc cloud --profile live usage
```

`RUSTICDOC_CLOUD_PROFILE` does the same as `--profile`. A stored key is only ever sent to the URL it was stored for: if `--api-url` or `RUSTICDOC_CLOUD_URL` names another one, the command stops and asks you to sign in there.

### In CI

Set `RUSTICDOC_API_KEY` from your CI's secret store. It overrides any stored key, so no `login` is needed:

```bash
RUSTICDOC_API_KEY="$RUSTICDOC_CLOUD_KEY" rusticdoc cloud render invoice --data invoice.json --steps convert -o invoice.pdf
```

Give a CI key only the scopes it needs, usually `render`.

## Templates

```bash
rusticdoc cloud templates list                       # newest first; --name, --limit, --cursor
rusticdoc cloud templates upload invoice.docx        # its syntax is checked first; --name to rename
rusticdoc cloud templates show invoice               # an id, or an alias: invoice or invoice@3
rusticdoc cloud templates variables invoice          # the data paths it reads
rusticdoc cloud templates download invoice -o invoice.docx
rusticdoc cloud templates delete 0f6c…               # by id; asks first, or --yes
```

Templates are kept per environment, so a template stored with a test key isn't there for a live key. `delete` takes only an id, never an alias, so the template deleted is never decided by a name that has since moved. Before it asks, it names the template and its id.

## Render, check and convert

```bash
rusticdoc cloud validate invoice.docx --data invoice.json
rusticdoc cloud render invoice --data invoice.json --steps convert -o invoice.pdf
rusticdoc cloud render --file invoice.docx --data invoice.json --steps convert -o invoice.pdf
rusticdoc cloud convert a.docx b.xlsx --merge -o both.pdf
```

`validate` lists every problem and exits `1` when the template wouldn't render, so it can gate a build. `render` takes a stored template or, with `--file`, a template file. With `--file`, and in `validate`, the partials the template includes or imports are sent with it, read from files beside it as `rusticdoc render` reads them. Any other [render field](https://rusticdoc.com/docs/guides/pipeline/) goes in `-F`, as in curl: `-F name=value`, `-F name=@file` for a file, or `-F 'name=<file'` for a file's text. The data file is checked as JSON before anything is sent.

```bash
rusticdoc cloud render invoice --data invoice.json --steps pdfa,metadata \
  -F 'metadata={"Title":"Invoice INV-2041"}' -o invoice.pdf
```

With a live key, `render` and `convert` print a line on standard error before they send anything, because what they make counts against your plan. `--quiet` hides it.

When a script may run the same render twice, for example when a CI job is retried after a timeout, name the request with `--idempotency-key`. `render`, `convert` and `api` send it as the [`Idempotency-Key` header](limits.md#sending-the-same-request-twice). If the same key comes back within a day, the request is refused, not made and counted again. The same key with a different request is refused too, so use one key per document, such as its order number:

```bash
rusticdoc cloud render invoice --data order-1001.json --steps convert -o order-1001.pdf --idempotency-key order-1001
```

## Jobs and usage

```bash
rusticdoc cloud jobs list
rusticdoc cloud jobs show 7d1e…
rusticdoc cloud jobs result 7d1e… -o invoice.pdf
rusticdoc cloud usage
```

A job's result is handed over once and then deleted, as described in [delivery](delivery.md). `usage` needs a key with the `admin` scope.

## Any other route

`rusticdoc cloud api` calls any `/v1` route with the stored key, as `gh api` does:

```bash
rusticdoc cloud api GET '/v1/templates?limit=5'
rusticdoc cloud api PUT /v1/aliases/invoice --json alias.json
rusticdoc cloud api POST /v1/pdf/merge -F files=@a.pdf -F files=@b.pdf -o merged.pdf
```

A JSON answer is printed, and any other answer is saved as a file. `--json` sends a JSON file as the body, or standard input with `-`. A `DELETE` asks first, or needs `--yes`. The path must start with `/v1/` and stay under it.

## Files

- With `-o PATH` the result goes to `PATH`, and with `-o -` to standard output. Without `-o`, it's saved in the current folder under the name the service gives it, cleaned of anything that could point elsewhere.
- An existing file is never replaced unless you add `--force`.
- A download that fails partway is deleted.
- After saving, the CLI prints the path, the size and, when the service says, how many documents were counted.

## What it refuses

- **Keys as arguments.** Sign in at a prompt, from standard input, or with `RUSTICDOC_API_KEY`.
- **Plain HTTP**, except to `127.0.0.1`, `::1` or `localhost`. An `https://` URL can't fall back to HTTP.
- **Redirects.** A redirect fails with an error that names where it pointed, so a key is never sent on to another host.
- **Deleting without asking.** `templates delete` and `api DELETE` ask, and without a terminal to ask at they need `--yes`.

Every error has any key seen during the run replaced by `[redacted]`, including a key the service sends back.

## Options and exit codes

| Option | Meaning |
|---|---|
| `--profile <NAME>` | The profile, `default` by default. Or `RUSTICDOC_CLOUD_PROFILE` |
| `--api-url <URL>` | The API URL, by default the profile's, else `https://api.rusticdoc.com`. Or `RUSTICDOC_CLOUD_URL` |
| `--timeout <SECS>` | How long to wait for an answer, 300 seconds by default |
| `-q`, `--quiet` | Print nothing on standard error but errors |

The command exits `0` on success, `1` on any failure (an error from the service, a refusal, not being signed in, or `validate` finding problems), and `2` on a mistake in the command. Errors read `error: <message> (<code>, HTTP <status>, request <id>)`. The request id is what to quote to support.

`rusticdoc cloud <command> --help` lists every option.
