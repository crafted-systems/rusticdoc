//! `rusticdoc cloud`: the hosted service from the command line. Sign in with
//! an API key, manage stored templates, render, convert, and read jobs and
//! usage, all through the same `/v1` API the engine serves.
//!
//! A key is never taken as an argument: `login` asks for it with the input
//! hidden or reads it from stdin, and CI sets RUSTICDOC_API_KEY. It is kept
//! in the system's credential store, sent only over TLS to the API URL it was
//! stored for, and never printed.

mod client;
mod key;
mod output;
mod store;

use std::io::{IsTerminal, Read, Write};
use std::path::PathBuf;
use std::time::Duration;

use anyhow::{Context, anyhow, bail};
use clap::{ArgGroup, Args, Subcommand};
use reqwest::header::CONTENT_TYPE;
use reqwest::multipart::{Form, Part};
use reqwest::{Method, RequestBuilder, StatusCode};

use client::{Client, PRODUCTION_URL, check_api_url};
use key::{ApiKey, Environment, check_profile_name};
use output::{Output, deliver, print_json, save};
use store::{CredentialStore, Profile, Profiles};

/// The variable CI puts a key in. It overrides the stored key.
const KEY_VARIABLE: &str = "RUSTICDOC_API_KEY";

const CLOUD_HELP: &str = "\
Keys are never taken as arguments. `login` asks for one with the input hidden,
or reads it from stdin with --with-key. In CI, set RUSTICDOC_API_KEY instead:
it overrides the stored key.

Keys are kept in the macOS Keychain or the Windows Credential Manager (service
rusticdoc-cloud, account: the profile's name). Elsewhere they are kept in
rusticdoc/credentials.json in the configuration directory, readable only by
you. RUSTICDOC_CREDENTIAL_STORE=file uses that file on any system, for tests
and machines without a desktop session.

Environment:
  RUSTICDOC_API_KEY           A key to use instead of the stored one
  RUSTICDOC_CLOUD_PROFILE     The profile, as --profile
  RUSTICDOC_CLOUD_URL         The API URL, as --api-url
  RUSTICDOC_CREDENTIAL_STORE  `file` to keep keys in credentials.json on any system
  XDG_CONFIG_HOME             Where rusticdoc/cloud.json and credentials.json go";

#[derive(Args)]
#[command(after_help = CLOUD_HELP)]
pub struct CloudArgs {
    /// The profile: one stored key and the API URL it is for.
    #[arg(
        long,
        global = true,
        env = "RUSTICDOC_CLOUD_PROFILE",
        hide_env_values = true,
        default_value = "default",
        value_name = "NAME"
    )]
    profile: String,
    /// The API URL. By default the profile's, else https://api.rusticdoc.com.
    /// https:// only, or http:// to 127.0.0.1, ::1 or localhost.
    #[arg(
        long,
        global = true,
        env = "RUSTICDOC_CLOUD_URL",
        hide_env_values = true,
        value_name = "URL"
    )]
    api_url: Option<String>,
    /// Seconds to wait for an answer.
    #[arg(
        long,
        global = true,
        default_value_t = 300,
        value_name = "SECS",
        value_parser = clap::value_parser!(u64).range(1..=86_400)
    )]
    timeout: u64,
    /// Print nothing on stderr but errors: no live-key notice, no "wrote" line.
    #[arg(short, long, global = true)]
    quiet: bool,
    #[command(subcommand)]
    command: CloudCommand,
}

#[derive(Subcommand)]
enum CloudCommand {
    /// Store an API key for the profile, after checking it with the service.
    ///
    /// At a terminal the key is asked for with the input hidden. With
    /// --with-key it is read from stdin: `rusticdoc cloud login --with-key <
    /// key.txt`. A key the service refuses is not stored.
    Login {
        /// Read the key from stdin instead of asking for it.
        #[arg(long)]
        with_key: bool,
    },
    /// Remove the profile's key from the credential store, and the profile.
    Logout,
    /// Show the profile, the API URL, the key's prefix and where it came
    /// from, and this period's use when the key may read it.
    Status,
    /// List, show, upload, download and delete stored templates.
    #[command(subcommand)]
    Templates(TemplatesCommand),
    /// Render a stored template, or a template file, and save the result.
    Render(RenderArgs),
    /// Check a template file against sample data and list every problem.
    /// Exits 1 when it would not render. Partials beside it go with it, as
    /// for `render --file`.
    Validate {
        /// The template file.
        template: PathBuf,
        /// JSON file with the data the template sees.
        #[arg(short, long, value_name = "FILE")]
        data: Option<PathBuf>,
    },
    /// Convert documents, and save the result.
    Convert(ConvertArgs),
    /// Follow background jobs and collect their files.
    #[command(subcommand)]
    Jobs(JobsCommand),
    /// Show this period's use: the plan, documents made and included.
    Usage,
    /// Call any /v1 route with the stored key, as `gh api` does.
    ///
    /// A JSON answer is printed; any other answer is saved as a file. DELETE
    /// asks first, or needs --yes.
    Api(ApiArgs),
}

#[derive(Subcommand)]
enum TemplatesCommand {
    /// List stored templates, newest first, a page at a time.
    List {
        /// Only templates with exactly this file name.
        #[arg(long)]
        name: Option<String>,
        /// How many to list, up to 200. The service's default is 50.
        #[arg(long, value_name = "N")]
        limit: Option<u32>,
        /// Where to carry on: `nextCursor` from the page before.
        #[arg(long)]
        cursor: Option<String>,
    },
    /// Show a stored template's details.
    Show {
        /// The template's id, or an alias as `name` or `name@version`.
        #[arg(value_name = "REF")]
        template: String,
    },
    /// Store a template file. Its syntax is checked first.
    Upload {
        /// The template file.
        file: PathBuf,
        /// A name for it in place of the file's. The extension stays the file's.
        #[arg(long)]
        name: Option<String>,
    },
    /// Download a stored template's file.
    Download {
        /// The template's id, or an alias as `name` or `name@version`.
        #[arg(value_name = "REF")]
        template: String,
        #[command(flatten)]
        output: OutputArgs,
    },
    /// Delete a stored template, by its id. Asks first, or needs --yes.
    Delete {
        /// The template's id. An alias is refused, so a name that moves never
        /// decides what is deleted.
        #[arg(value_name = "ID")]
        template: String,
        /// Delete without asking.
        #[arg(long)]
        yes: bool,
    },
    /// List the variables a stored template reads.
    Variables {
        /// The template's id, or an alias as `name` or `name@version`.
        #[arg(value_name = "REF")]
        template: String,
    },
}

#[derive(Args)]
#[command(group(ArgGroup::new("source").required(true).args(["template", "file"])))]
struct RenderArgs {
    /// A stored template's id, or an alias as `name` or `name@version`.
    #[arg(value_name = "REF")]
    template: Option<String>,
    /// Render this template file instead of a stored template. The partials
    /// it includes or imports go with it, read from files beside it.
    #[arg(long, value_name = "TEMPLATE")]
    file: Option<PathBuf>,
    /// JSON file with the data the template sees.
    #[arg(short, long, value_name = "FILE")]
    data: Option<PathBuf>,
    /// Output format for `convert`: pdf, docx, xlsx, pptx, odt, ods, odp,
    /// html, txt or eml.
    #[arg(long, value_name = "FMT")]
    to: Option<String>,
    /// Steps in order, comma-separated: convert, pdfa, merge, watermark, …
    #[arg(short, long, value_name = "LIST")]
    steps: Option<String>,
    /// Another form field: name=value, name=@file (sent as a file) or
    /// name=<file (the file's text). Repeat it for each.
    #[arg(short = 'F', long = "field", value_name = "NAME=VALUE", value_parser = parse_field)]
    fields: Vec<Field>,
    /// Name this request, such as by an order number, so a repeat is not made
    /// twice: sent again with the same key within a day, it is refused
    /// instead of counted again. The same key with a different request is
    /// refused too. 1 to 255 printable characters, no spaces.
    #[arg(long, value_name = "KEY", value_parser = parse_idempotency_key)]
    idempotency_key: Option<String>,
    #[command(flatten)]
    output: OutputArgs,
}

#[derive(Args)]
struct ConvertArgs {
    /// Documents to convert.
    #[arg(required = true)]
    files: Vec<PathBuf>,
    /// Output format: pdf, docx, xlsx, pptx, odt, ods, odp, html or txt.
    #[arg(long, value_name = "FMT")]
    to: Option<String>,
    /// Merge all inputs into one PDF instead of a ZIP of them.
    #[arg(long)]
    merge: bool,
    /// Name this request, such as by an order number, so a repeat is not made
    /// twice: sent again with the same key within a day, it is refused
    /// instead of counted again. The same key with a different request is
    /// refused too. 1 to 255 printable characters, no spaces.
    #[arg(long, value_name = "KEY", value_parser = parse_idempotency_key)]
    idempotency_key: Option<String>,
    #[command(flatten)]
    output: OutputArgs,
}

#[derive(Subcommand)]
enum JobsCommand {
    /// List this environment's recent jobs.
    List,
    /// Show a job: its status, and its error if it failed.
    Show {
        /// The job's id.
        id: String,
    },
    /// Download a finished job's file. It is handed over once, then deleted.
    Result {
        /// The job's id.
        id: String,
        #[command(flatten)]
        output: OutputArgs,
    },
}

#[derive(Args)]
#[command(group(ArgGroup::new("body").args(["fields", "json"])))]
struct ApiArgs {
    /// GET, POST, PUT, PATCH or DELETE.
    method: String,
    /// The path, starting /v1/, with any query: /v1/templates?limit=5.
    path: String,
    /// A multipart form field: name=value, name=@file (sent as a file) or
    /// name=<file (the file's text). Repeat it for each.
    #[arg(short = 'F', long = "field", value_name = "NAME=VALUE", value_parser = parse_field)]
    fields: Vec<Field>,
    /// Send this JSON file as the body, or `-` for stdin.
    #[arg(long, value_name = "FILE")]
    json: Option<PathBuf>,
    /// Send a DELETE without asking.
    #[arg(long)]
    yes: bool,
    /// Send this as the Idempotency-Key header: a render, a background job or
    /// a pipeline run sent again with the same key is not made twice. 1 to
    /// 255 printable characters, no spaces.
    #[arg(long, value_name = "KEY", value_parser = parse_idempotency_key)]
    idempotency_key: Option<String>,
    /// Write the answer to this file, whatever it is, or `-` for stdout.
    #[arg(short, long, value_name = "PATH")]
    output: Option<PathBuf>,
    /// Replace the output file if it exists.
    #[arg(long)]
    force: bool,
}

#[derive(Args)]
struct OutputArgs {
    /// Where to write the file, or `-` for stdout. By default the name the
    /// service gives it, in the current directory.
    #[arg(short, long, value_name = "PATH")]
    output: Option<PathBuf>,
    /// Replace the file if it exists.
    #[arg(long)]
    force: bool,
}

/// A form field from `-F`.
#[derive(Clone, Debug)]
struct Field {
    name: String,
    value: FieldValue,
}

#[derive(Clone, Debug)]
enum FieldValue {
    /// `name=value`
    Text(String),
    /// `name=@file`: the file, sent as a file.
    File(PathBuf),
    /// `name=<file`: the file's text, sent as text.
    TextFile(PathBuf),
}

/// An `Idempotency-Key` as the service takes it: 1 to 255 printable ASCII
/// characters, no spaces. Checked here so a bad one is not sent at all.
fn parse_idempotency_key(text: &str) -> Result<String, String> {
    if text.is_empty() || text.len() > 255 || !text.bytes().all(|b| b.is_ascii_graphic()) {
        return Err("an idempotency key is 1 to 255 printable characters without spaces".into());
    }
    Ok(text.to_string())
}

/// The request with the caller's `Idempotency-Key`, if one was given.
fn with_idempotency_key(request: RequestBuilder, key: Option<&str>) -> RequestBuilder {
    match key {
        Some(key) => request.header("idempotency-key", key),
        None => request,
    }
}

fn parse_field(text: &str) -> Result<Field, String> {
    let (name, value) = text
        .split_once('=')
        .ok_or("a field is name=value, name=@file or name=<file")?;
    if name.is_empty() {
        return Err("a field needs a name before the `=`".into());
    }
    let value = if let Some(path) = value.strip_prefix('@') {
        FieldValue::File(path.into())
    } else if let Some(path) = value.strip_prefix('<') {
        FieldValue::TextFile(path.into())
    } else {
        FieldValue::Text(value.into())
    };
    Ok(Field {
        name: name.into(),
        value,
    })
}

/// Where the key in use came from.
enum KeySource {
    Variable,
    Store(String),
}

struct Ctx {
    profile: String,
    api_url: Option<String>,
    timeout: Duration,
    quiet: bool,
    /// Every key seen in this run, taken out of any error before it is shown.
    secrets: Vec<String>,
}

/// Runs a `cloud` command. The error, if any, never contains a key.
pub async fn run(args: CloudArgs) -> anyhow::Result<()> {
    let CloudArgs {
        profile,
        api_url,
        timeout,
        quiet,
        command,
    } = args;
    let mut ctx = Ctx {
        profile,
        api_url,
        timeout: Duration::from_secs(timeout),
        quiet,
        secrets: env_key().into_iter().collect(),
    };
    let result = match check_profile_name(&ctx.profile) {
        Ok(()) => ctx.dispatch(command).await,
        Err(e) => Err(e),
    };
    result.map_err(|e| anyhow!(ctx.scrub(&format!("{e:#}"))))
}

/// RUSTICDOC_API_KEY, when it is set to something.
fn env_key() -> Option<String> {
    std::env::var(KEY_VARIABLE)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

impl Ctx {
    fn scrub(&self, text: &str) -> String {
        self.secrets
            .iter()
            .filter(|s| !s.is_empty())
            .fold(text.to_string(), |t, s| t.replace(s.as_str(), "[redacted]"))
    }

    async fn dispatch(&mut self, command: CloudCommand) -> anyhow::Result<()> {
        match command {
            CloudCommand::Login { with_key } => self.login(with_key).await,
            CloudCommand::Logout => self.logout(),
            CloudCommand::Status => self.status().await,
            CloudCommand::Templates(command) => self.templates(command).await,
            CloudCommand::Render(args) => self.render(args).await,
            CloudCommand::Validate { template, data } => self.validate(template, data).await,
            CloudCommand::Convert(args) => self.convert(args).await,
            CloudCommand::Jobs(command) => self.jobs(command).await,
            CloudCommand::Usage => {
                let (client, _) = self.connect()?;
                let url = client.url(&["v1", "usage"])?;
                print_json(client.call(client.request(Method::GET, url)).await?).await
            }
            CloudCommand::Api(args) => self.api(args).await,
        }
    }

    /// The API URL given by --api-url or RUSTICDOC_CLOUD_URL, checked.
    fn chosen_url(&self) -> anyhow::Result<Option<String>> {
        self.api_url.as_deref().map(check_api_url).transpose()
    }

    /// A client with the key to use: RUSTICDOC_API_KEY if set, else the profile's.
    fn connect(&mut self) -> anyhow::Result<(Client, KeySource)> {
        let profiles = Profiles::load()?;
        let stored = profiles.profiles.get(&self.profile).cloned();
        let chosen = self.chosen_url()?;
        if let Some(text) = env_key() {
            let key = ApiKey::parse(&text).map_err(|e| anyhow!("{KEY_VARIABLE}: {e}"))?;
            let url = chosen
                .or(stored.map(|p| p.api_url))
                .unwrap_or_else(|| PRODUCTION_URL.to_string());
            return Ok((Client::new(&url, key, self.timeout)?, KeySource::Variable));
        }
        let Some(profile) = stored else {
            bail!(
                "profile {} is not signed in: run `rusticdoc cloud login{}`, or set {KEY_VARIABLE}",
                self.profile,
                self.profile_flag()
            );
        };
        let url = check_api_url(&profile.api_url)?;
        if let Some(chosen) = chosen
            && chosen != url
        {
            bail!(
                "profile {}'s key was stored for {url}, and is sent nowhere else; to use {chosen}, \
                 sign in to it with `rusticdoc cloud login --api-url {chosen}`, under another \
                 --profile if you want to keep this one",
                self.profile
            );
        }
        let store = CredentialStore::from_env()?;
        let secret = store.get(&self.profile)?.ok_or_else(|| {
            anyhow!(
                "profile {} has no key in {}: run `rusticdoc cloud login{}` again",
                self.profile,
                store.describe(&self.profile),
                self.profile_flag()
            )
        })?;
        self.secrets.push(secret.clone());
        let key = ApiKey::parse(&secret)
            .map_err(|e| anyhow!("the key in {}: {e}", store.describe(&self.profile)))?;
        Ok((
            Client::new(&url, key, self.timeout)?,
            KeySource::Store(store.describe(&self.profile)),
        ))
    }

    fn profile_flag(&self) -> String {
        if self.profile == "default" {
            String::new()
        } else {
            format!(" --profile {}", self.profile)
        }
    }

    /// One line on stderr before something that counts against the plan.
    fn live_notice(&self, key: &ApiKey) {
        if key.environment() == Environment::Live && !self.quiet {
            eprintln!(
                "note: {}… is a live key: what this makes counts against your plan (--quiet hides this)",
                key.prefix()
            );
        }
    }

    fn say(&self, line: &str) {
        if !self.quiet {
            eprintln!("{line}");
        }
    }

    async fn login(&mut self, with_key: bool) -> anyhow::Result<()> {
        let text = if with_key {
            if std::io::stdin().is_terminal() {
                eprintln!(
                    "Paste the key, then press Enter and Ctrl-D (it will be shown as you paste):"
                );
            }
            let mut text = String::new();
            std::io::stdin()
                .read_to_string(&mut text)
                .context("read the key from stdin")?;
            text
        } else if std::io::stdin().is_terminal() {
            rpassword::prompt_password("rusticdoc Cloud API key (the input is hidden): ")
                .context("read the key")?
        } else {
            bail!(
                "stdin is not a terminal; to pass the key on stdin, add --with-key: \
                 `rusticdoc cloud login --with-key < key.txt`"
            );
        };
        let text = text.trim().to_string();
        if text.is_empty() {
            bail!("no key was given");
        }
        self.secrets.push(text.clone());
        let key = ApiKey::parse(&text)?;

        let mut profiles = Profiles::load()?;
        let url = match self.chosen_url()? {
            Some(url) => url,
            None => match profiles.profiles.get(&self.profile) {
                Some(p) => check_api_url(&p.api_url)?,
                None => PRODUCTION_URL.to_string(),
            },
        };
        let client = Client::new(&url, key.clone(), self.timeout)?;
        let response = client
            .send(client.request(Method::GET, client.url(&["v1", "usage"])?))
            .await
            .context("could not check the key, so nothing was stored")?;
        let reads_usage = match response.status() {
            s if s.is_success() => true,
            StatusCode::FORBIDDEN => false,
            StatusCode::UNAUTHORIZED => {
                let error = client.api_error(response).await;
                bail!("the service refused this key, so nothing was stored: {error}");
            }
            _ => {
                let error = client.api_error(response).await;
                bail!("could not check the key, so nothing was stored: {error}");
            }
        };

        let store = CredentialStore::from_env()?;
        store.set(&self.profile, key.secret())?;
        profiles.profiles.insert(
            self.profile.clone(),
            Profile {
                api_url: url.clone(),
                key_prefix: key.prefix(),
                environment: key.environment().as_str().into(),
                region: key.region().into(),
            },
        );
        profiles.save()?;

        println!(
            "Signed in to profile {} with {}… ({}, region {}).",
            self.profile,
            key.prefix(),
            key.environment().as_str(),
            key.region()
        );
        println!("API URL:  {url}");
        println!("Key in:   {}", store.describe(&self.profile));
        println!("Settings: {}", Profiles::path()?.display());
        if !reads_usage {
            println!(
                "This key cannot read usage (that needs the admin scope); it works for what its scopes allow."
            );
        }
        if env_key().is_some() {
            eprintln!(
                "note: {KEY_VARIABLE} is set, and is used instead of the stored key while it is"
            );
        }
        Ok(())
    }

    fn logout(&mut self) -> anyhow::Result<()> {
        let store = CredentialStore::from_env()?;
        let removed_key = store.delete(&self.profile)?;
        let mut profiles = Profiles::load()?;
        let removed_profile = profiles.profiles.remove(&self.profile).is_some();
        if removed_profile {
            profiles.save()?;
        }
        if removed_key || removed_profile {
            println!(
                "Signed out of profile {}: its key is removed from {}.",
                self.profile,
                store.describe(&self.profile)
            );
        } else {
            println!("Profile {} was not signed in.", self.profile);
        }
        if env_key().is_some() {
            eprintln!("note: {KEY_VARIABLE} is still set, and is still used");
        }
        Ok(())
    }

    async fn status(&mut self) -> anyhow::Result<()> {
        let (client, source) = self.connect()?;
        let key = client.key();
        println!("Profile:     {}", self.profile);
        println!("API URL:     {}", client.api_url());
        println!("Key:         {}…", key.prefix());
        println!("Environment: {}", key.environment().as_str());
        println!("Region:      {}", key.region());
        match &source {
            KeySource::Variable => {
                println!("Key from:    {KEY_VARIABLE} (it overrides any stored key)")
            }
            KeySource::Store(place) => println!("Key from:    {place}"),
        }
        let url = client.url(&["v1", "usage"])?;
        let response = client.send(client.request(Method::GET, url)).await?;
        match response.status() {
            s if s.is_success() => {
                let usage: serde_json::Value = response.json().await.context("read the usage")?;
                print_usage(&usage);
            }
            StatusCode::FORBIDDEN => {
                println!("Usage:       this key cannot read usage (that needs the admin scope)")
            }
            StatusCode::UNAUTHORIZED => {
                let error = client.api_error(response).await;
                println!("Usage:       the service refused this key");
                return Err(error.into());
            }
            _ => {
                let error = client.api_error(response).await;
                println!(
                    "Usage:       could not be read: {}",
                    client.scrub(&error.to_string())
                );
            }
        }
        Ok(())
    }

    async fn templates(&mut self, command: TemplatesCommand) -> anyhow::Result<()> {
        let (client, _) = self.connect()?;
        match command {
            TemplatesCommand::List {
                name,
                limit,
                cursor,
            } => {
                let mut url = client.url(&["v1", "templates"])?;
                let mut pairs = Vec::new();
                if let Some(name) = name {
                    pairs.push(("name", name));
                }
                if let Some(limit) = limit {
                    pairs.push(("limit", limit.to_string()));
                }
                if let Some(cursor) = cursor {
                    pairs.push(("cursor", cursor));
                }
                if !pairs.is_empty() {
                    url.query_pairs_mut().extend_pairs(pairs);
                }
                print_json(client.call(client.request(Method::GET, url)).await?).await
            }
            TemplatesCommand::Show { template } => {
                let url = client.url(&["v1", "templates", &template])?;
                print_json(client.call(client.request(Method::GET, url)).await?).await
            }
            TemplatesCommand::Upload { file, name } => {
                let mut form = Form::new().part("template", file_part(&file)?);
                if let Some(name) = name {
                    form = form.text("name", name);
                }
                let url = client.url(&["v1", "templates"])?;
                let request = client.request(Method::POST, url).multipart(form);
                print_json(client.call(request).await?).await
            }
            TemplatesCommand::Download { template, output } => {
                let url = client.url(&["v1", "templates", &template, "content"])?;
                let response = client.call(client.request(Method::GET, url)).await?;
                save(response, &self.output(output)).await
            }
            TemplatesCommand::Delete { template, yes } => {
                let url = client.url(&["v1", "templates", &template])?;
                let shown: serde_json::Value = client
                    .call(client.request(Method::GET, url.clone()))
                    .await?
                    .json()
                    .await
                    .context("read the template")?;
                let id = shown.get("id").and_then(|v| v.as_str()).unwrap_or("");
                let name = shown.get("name").and_then(|v| v.as_str()).unwrap_or("?");
                if id != template {
                    bail!(
                        "`{template}` is an alias for template {id}; delete takes the template's \
                         id, so a name that moves never decides what is deleted. To delete it: \
                         rusticdoc cloud templates delete {id}"
                    );
                }
                confirm(
                    &format!("Delete template {name} ({id})? This cannot be undone."),
                    yes,
                )?;
                client.call(client.request(Method::DELETE, url)).await?;
                self.say(&format!("deleted template {name} ({id})"));
                Ok(())
            }
            TemplatesCommand::Variables { template } => {
                let url = client.url(&["v1", "templates", &template, "variables"])?;
                print_json(client.call(client.request(Method::GET, url)).await?).await
            }
        }
    }

    async fn render(&mut self, args: RenderArgs) -> anyhow::Result<()> {
        let (client, _) = self.connect()?;
        let mut form = Form::new();
        form = match (&args.template, &args.file) {
            (Some(reference), None) => form.text("templateId", reference.clone()),
            (None, Some(file)) => with_partials(form.part("template", file_part(file)?), file)?,
            _ => bail!("give a stored template's id or alias, or --file, not both"),
        };
        if let Some(data) = &args.data {
            form = form.text("data", read_json_text(data)?);
        }
        if let Some(to) = args.to {
            form = form.text("to", to);
        }
        if let Some(steps) = args.steps {
            form = form.text("steps", steps);
        }
        form = add_fields(form, &args.fields)?;
        self.live_notice(client.key());
        let url = client.url(&["v1", "render"])?;
        let request = client.request(Method::POST, url).multipart(form);
        let response = client
            .call(with_idempotency_key(
                request,
                args.idempotency_key.as_deref(),
            ))
            .await?;
        deliver(response, &self.output(args.output)).await
    }

    async fn validate(&mut self, template: PathBuf, data: Option<PathBuf>) -> anyhow::Result<()> {
        let (client, _) = self.connect()?;
        let mut form = with_partials(
            Form::new().part("template", file_part(&template)?),
            &template,
        )?;
        if let Some(data) = &data {
            form = form.text("data", read_json_text(data)?);
        }
        let url = client.url(&["v1", "templates", "validate"])?;
        let result: serde_json::Value = client
            .call(client.request(Method::POST, url).multipart(form))
            .await?
            .json()
            .await
            .context("read the validation")?;
        println!("{}", serde_json::to_string_pretty(&result)?);
        if result.get("ok").and_then(|v| v.as_bool()) == Some(false) {
            std::process::exit(1);
        }
        Ok(())
    }

    async fn convert(&mut self, args: ConvertArgs) -> anyhow::Result<()> {
        let (client, _) = self.connect()?;
        let mut form = Form::new();
        for file in &args.files {
            form = form.part("files", file_part(file)?);
        }
        if let Some(to) = args.to {
            form = form.text("to", to);
        }
        if args.merge {
            form = form.text("merge", "true");
        }
        self.live_notice(client.key());
        let url = client.url(&["v1", "convert"])?;
        let request = client.request(Method::POST, url).multipart(form);
        let response = client
            .call(with_idempotency_key(
                request,
                args.idempotency_key.as_deref(),
            ))
            .await?;
        deliver(response, &self.output(args.output)).await
    }

    async fn jobs(&mut self, command: JobsCommand) -> anyhow::Result<()> {
        let (client, _) = self.connect()?;
        match command {
            JobsCommand::List => {
                let url = client.url(&["v1", "jobs"])?;
                print_json(client.call(client.request(Method::GET, url)).await?).await
            }
            JobsCommand::Show { id } => {
                let url = client.url(&["v1", "jobs", &id])?;
                print_json(client.call(client.request(Method::GET, url)).await?).await
            }
            JobsCommand::Result { id, output } => {
                let url = client.url(&["v1", "jobs", &id, "result"])?;
                let response = client.call(client.request(Method::GET, url)).await?;
                save(response, &self.output(output)).await
            }
        }
    }

    async fn api(&mut self, args: ApiArgs) -> anyhow::Result<()> {
        let method = match args.method.to_ascii_uppercase().as_str() {
            "GET" => Method::GET,
            "POST" => Method::POST,
            "PUT" => Method::PUT,
            "PATCH" => Method::PATCH,
            "DELETE" => Method::DELETE,
            other => bail!("the method is GET, POST, PUT, PATCH or DELETE, not {other}"),
        };
        let (client, _) = self.connect()?;
        let url = client.raw_url(&args.path)?;
        if method == Method::DELETE {
            confirm(&format!("Send DELETE {}?", url.path()), args.yes)?;
        }
        let mut request = with_idempotency_key(
            client.request(method.clone(), url.clone()),
            args.idempotency_key.as_deref(),
        );
        if let Some(json) = &args.json {
            let bytes = if json.as_os_str() == "-" {
                let mut bytes = Vec::new();
                std::io::stdin()
                    .read_to_end(&mut bytes)
                    .context("read JSON from stdin")?;
                bytes
            } else {
                std::fs::read(json).with_context(|| format!("read {}", json.display()))?
            };
            serde_json::from_slice::<serde_json::Value>(&bytes)
                .with_context(|| format!("{} is not valid JSON", json.display()))?;
            request = request.header(CONTENT_TYPE, "application/json").body(bytes);
        } else if !args.fields.is_empty() {
            request = request.multipart(add_fields(Form::new(), &args.fields)?);
        }
        if method == Method::POST && makes_documents(url.path()) {
            self.live_notice(client.key());
        }
        let response = client.call(request).await?;
        let output = Output {
            path: args.output,
            force: args.force,
            quiet: self.quiet,
        };
        if output.path.is_some() {
            save(response, &output).await
        } else {
            deliver(response, &output).await
        }
    }

    fn output(&self, args: OutputArgs) -> Output {
        Output {
            path: args.output,
            force: args.force,
            quiet: self.quiet,
        }
    }
}

/// Whether a POST to this path makes documents that a live key pays for.
fn makes_documents(path: &str) -> bool {
    let path = path.split_once("/v1/").map_or(path, |(_, rest)| rest);
    path == "render"
        || path == "render/batch"
        || path == "convert"
        || (path.starts_with("pdf/") && !path.ends_with("/read") && path != "pdf/forms/fields")
}

fn print_usage(usage: &serde_json::Value) {
    let number = |v: &serde_json::Value, a: &str, b: &str| {
        let get = |k: &str| v.get(k).and_then(|n| n.as_i64());
        match (get(a), get(b)) {
            (Some(x), Some(y)) => Some(format!("{x} of {y}")),
            _ => None,
        }
    };
    if let Some(plan) = usage.get("plan").and_then(|v| v.as_str()) {
        println!("Plan:        {plan}");
    }
    if let Some(used) = number(usage, "documents", "included") {
        let until = usage
            .get("periodEnd")
            .and_then(|v| v.as_str())
            .map(|e| format!(", period ends {e}"))
            .unwrap_or_default();
        println!("Documents:   {used} this period{until}");
    }
    if let Some(test) = usage
        .get("test")
        .and_then(|t| number(t, "documents", "included"))
    {
        println!("Test:        {test} test documents");
    }
    if let Some(previews) = usage
        .get("previews")
        .and_then(|t| number(t, "made", "included"))
    {
        println!("Previews:    {previews}");
    }
}

/// Asks before something that cannot be undone. Without a terminal to ask
/// at, only --yes will do.
fn confirm(question: &str, yes: bool) -> anyhow::Result<()> {
    if yes {
        return Ok(());
    }
    if !std::io::stdin().is_terminal() || !std::io::stderr().is_terminal() {
        bail!("{question} Not at a terminal to ask, so refusing; pass --yes to go ahead");
    }
    eprint!("{question} [y/N] ");
    std::io::stderr().flush()?;
    let mut answer = String::new();
    std::io::stdin().read_line(&mut answer)?;
    if matches!(answer.trim().to_ascii_lowercase().as_str(), "y" | "yes") {
        Ok(())
    } else {
        bail!("cancelled; nothing was changed")
    }
}

/// `form` with a `partials` part for each partial the template at `path`
/// uses, read from the file of that name beside it and named as the template
/// names it. The cloud looks up stored partials only for a stored template,
/// so one that isn't there is an error here, before anything is sent.
fn with_partials(mut form: Form, path: &std::path::Path) -> anyhow::Result<Form> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "template".to_string());
    let doc = rusticdoc_core::Document::new(name, bytes);
    for (name, text) in crate::translate::local_partials(path, &doc)? {
        form = form.part("partials", Part::text(text).file_name(name));
    }
    Ok(form)
}

/// A file as a form part, under its own name.
fn file_part(path: &std::path::Path) -> anyhow::Result<Part> {
    let bytes = std::fs::read(path).with_context(|| format!("read {}", path.display()))?;
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| "file".to_string());
    Ok(Part::bytes(bytes).file_name(name))
}

/// A JSON file's text, checked here so a typo fails before anything is sent.
fn read_json_text(path: &std::path::Path) -> anyhow::Result<String> {
    let text = std::fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
    serde_json::from_str::<serde_json::Value>(&text)
        .with_context(|| format!("{} is not valid JSON", path.display()))?;
    Ok(text)
}

fn add_fields(mut form: Form, fields: &[Field]) -> anyhow::Result<Form> {
    for field in fields {
        form = match &field.value {
            FieldValue::Text(text) => form.text(field.name.clone(), text.clone()),
            FieldValue::File(path) => form.part(field.name.clone(), file_part(path)?),
            FieldValue::TextFile(path) => form.text(
                field.name.clone(),
                std::fs::read_to_string(path)
                    .with_context(|| format!("read {}", path.display()))?,
            ),
        };
    }
    Ok(form)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_read() {
        let f = parse_field("lang=fr").unwrap();
        assert_eq!(f.name, "lang");
        assert!(matches!(f.value, FieldValue::Text(ref t) if t == "fr"));
        assert!(matches!(
            parse_field("files=@a.pdf").unwrap().value,
            FieldValue::File(ref p) if p == std::path::Path::new("a.pdf")
        ));
        assert!(matches!(
            parse_field("data=<d.json").unwrap().value,
            FieldValue::TextFile(ref p) if p == std::path::Path::new("d.json")
        ));
        assert!(matches!(
            parse_field("x=a=b").unwrap().value,
            FieldValue::Text(ref t) if t == "a=b"
        ));
        assert!(parse_field("novalue").is_err());
        assert!(parse_field("=x").is_err());
    }

    #[test]
    fn idempotency_keys_are_checked() {
        assert_eq!(parse_idempotency_key("order-1001").unwrap(), "order-1001");
        assert!(parse_idempotency_key(&"x".repeat(255)).is_ok());
        assert!(parse_idempotency_key(&"x".repeat(256)).is_err());
        assert!(parse_idempotency_key("").is_err());
        assert!(parse_idempotency_key("two words").is_err());
        assert!(parse_idempotency_key("caf\u{e9}").is_err());
    }

    #[test]
    fn counted_routes() {
        assert!(makes_documents("/v1/render"));
        assert!(makes_documents("/v1/render/batch"));
        assert!(makes_documents("/v1/convert"));
        assert!(makes_documents("/v1/pdf/merge"));
        assert!(!makes_documents("/v1/pdf/metadata/read"));
        assert!(!makes_documents("/v1/pdf/forms/fields"));
        assert!(!makes_documents("/v1/templates"));
        assert!(!makes_documents("/v1/templates/validate"));
    }
}
