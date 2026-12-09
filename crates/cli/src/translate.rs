//! `rusticdoc translate`: lists the keys templates pass to `t` in a
//! dictionary for translators, and the language options `render` and
//! `validate` share with the service.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use clap::Args;
use rusticdoc_core::template::{is_office_format, is_text_template, translation_key_uses};
use rusticdoc_core::{Config, Document};
use rusticdoc_template::locale::{check_timezone, normalize_lang};
use rusticdoc_template::translate::{parse_table, parse_translations};

/// Most template files one run reads, so a directory given by mistake (`/`)
/// stops rather than reading everything under it.
const MAX_FILES: usize = 10_000;

#[derive(Args)]
pub struct TranslateArgs {
    /// The language of the dictionary, such as `fr` or `fr-CA`.
    #[arg(long)]
    pub lang: String,
    /// Where `<lang>.json` is created or updated.
    #[arg(long, default_value = "translations")]
    pub out: PathBuf,
    /// Office and text templates, or directories to search for them.
    #[arg(required = true)]
    pub paths: Vec<PathBuf>,
}

/// What a run did, for the summary line and the tests.
#[derive(Debug, PartialEq, Eq)]
pub struct Outcome {
    pub file: PathBuf,
    pub added: Vec<String>,
    pub kept: usize,
    pub unused: Vec<String>,
}

pub fn run(args: &TranslateArgs) -> anyhow::Result<Outcome> {
    let lang = normalize_lang(&args.lang).with_context(|| {
        format!(
            "--lang {:?} is not a language tag such as fr or fr-CA",
            args.lang
        )
    })?;
    let mut files = Vec::new();
    for path in &args.paths {
        collect(path, &mut files)?;
    }
    if files.is_empty() {
        bail!("no Office or text templates in the paths given");
    }
    let mut used = BTreeSet::new();
    for file in &files {
        let bytes = std::fs::read(file).with_context(|| format!("read {}", file.display()))?;
        let name = file
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("template");
        let doc = Document::new(name, bytes);
        let (mut keys, counted) = translation_key_uses(&doc)
            .with_context(|| format!("read the tags of {}", file.display()))?;
        // A key counted with `t(count=n)` is translated as one entry per
        // plural form the language has; used alone too, it keeps its own.
        let forms = rusticdoc_template::plural::categories(Some(&lang));
        for key in counted {
            keys.extend(forms.iter().map(|form| format!("{key}.{form}")));
        }
        used.extend(keys);
    }
    std::fs::create_dir_all(&args.out).with_context(|| format!("create {}", args.out.display()))?;
    let target = args.out.join(format!("{lang}.json"));
    let mut table: BTreeMap<String, String> = match std::fs::read(&target) {
        Ok(bytes) => {
            let value: serde_json::Value = serde_json::from_slice(&bytes)
                .with_context(|| format!("{} is not valid JSON", target.display()))?;
            parse_table(&value, &target.display().to_string()).map_err(anyhow::Error::msg)?
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => BTreeMap::new(),
        Err(e) => return Err(e).with_context(|| format!("read {}", target.display())),
    };
    let kept = table.len();
    let mut added = Vec::new();
    for key in &used {
        if !table.contains_key(key) {
            table.insert(key.clone(), String::new());
            added.push(key.clone());
        }
    }
    let unused: Vec<String> = table
        .keys()
        .filter(|k| !used.contains(*k))
        .cloned()
        .collect();
    let mut text = serde_json::to_string_pretty(&table)?;
    text.push('\n');
    std::fs::write(&target, text).with_context(|| format!("write {}", target.display()))?;
    Ok(Outcome {
        file: target,
        added,
        kept,
        unused,
    })
}

/// The template files under `path`: the file itself, or every template in a
/// directory and those below it.
fn collect(path: &Path, out: &mut Vec<PathBuf>) -> anyhow::Result<()> {
    let meta = std::fs::metadata(path).with_context(|| format!("read {}", path.display()))?;
    if meta.is_file() {
        out.push(path.to_path_buf());
        return Ok(());
    }
    let mut entries: Vec<PathBuf> = std::fs::read_dir(path)
        .with_context(|| format!("read {}", path.display()))?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .collect();
    entries.sort();
    for entry in entries {
        let Ok(meta) = std::fs::symlink_metadata(&entry) else {
            continue;
        };
        if meta.is_dir() {
            collect(&entry, out)?;
        } else if meta.is_file() {
            let ext = entry
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("")
                .to_ascii_lowercase();
            if is_office_format(&ext) || is_text_template(&ext) {
                out.push(entry);
            }
        }
        if out.len() > MAX_FILES {
            bail!("more than {MAX_FILES} templates under {}", path.display());
        }
    }
    Ok(())
}

/// The partials a template at `path` includes, imports or extends, and those
/// they use in turn, read from files beside it: `{% include "parts/footer.txt" %}`
/// reads `parts/footer.txt` in the template's folder. A name that leaves the
/// folder, absolute or with `..`, is refused. A file that isn't there is an
/// error unless every tag naming it says `ignore missing`.
pub fn local_partials(path: &Path, doc: &Document) -> anyhow::Result<BTreeMap<String, String>> {
    use rusticdoc_template::partials::{self, MAX_DEPTH, MAX_PARTIAL_BYTES, MAX_PARTIALS};
    let dir = path.parent().unwrap_or(Path::new("."));
    let ext = doc.extension();
    let source = if is_office_format(&ext) {
        // A template whose tags can't be read fails at its render instead,
        // with the reason.
        rusticdoc_core::template::tags(doc)
            .unwrap_or_default()
            .join("\n")
    } else if is_text_template(&ext) {
        String::from_utf8_lossy(&doc.bytes).into_owned()
    } else {
        return Ok(BTreeMap::new());
    };
    let mut found: BTreeMap<String, String> = BTreeMap::new();
    let mut tried = BTreeSet::new();
    let mut queue: std::collections::VecDeque<(partials::Use, usize)> =
        partials::referenced(&source)
            .into_iter()
            .map(|u| (u, 1))
            .collect();
    while let Some((usage, depth)) = queue.pop_front() {
        let name = usage.name;
        if found.contains_key(&name) || (usage.optional && tried.contains(&name)) {
            continue;
        }
        if depth > MAX_DEPTH {
            bail!("partials go more than {MAX_DEPTH} deep, at {name:?}");
        }
        let relative = Path::new(&name);
        if relative.is_absolute()
            || relative
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            bail!("partial {name:?} must be a path inside {}", dir.display());
        }
        let file = dir.join(relative);
        tried.insert(name.clone());
        // A link beside the template may point anywhere: what it names must
        // be inside the folder too.
        if let (Ok(real), Ok(folder)) = (file.canonicalize(), dir.canonicalize())
            && !real.starts_with(&folder)
        {
            bail!("partial {name:?} must be a path inside {}", dir.display());
        }
        let text = match std::fs::read_to_string(&file) {
            Ok(text) => text,
            // `ignore missing`: the render prints nothing for it.
            Err(e) if usage.optional && e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                return Err(e)
                    .with_context(|| format!("read partial {name:?} at {}", file.display()));
            }
        };
        queue.extend(
            partials::referenced(&text)
                .into_iter()
                .map(|u| (u, depth + 1)),
        );
        found.insert(name, text);
        let bytes: usize = found.values().map(String::len).sum();
        if found.len() > MAX_PARTIALS || bytes > MAX_PARTIAL_BYTES {
            bail!(
                "a template may use at most {MAX_PARTIALS} partials holding {MAX_PARTIAL_BYTES} bytes together"
            );
        }
    }
    Ok(found)
}

/// Where the command line finds assets: the mounted directory only, since the copy
/// of the stored ones is a service's.
pub fn asset_dirs(config: &Config) -> rusticdoc_template::assets::AssetDirs {
    rusticdoc_template::assets::AssetDirs {
        stored: None,
        ..config.asset_dirs()
    }
}

/// The template stage's language options, as the service builds them from
/// `lang`, `translations` and `timezone`, with the dictionaries in
/// `RUSTICDOC_TRANSLATIONS_DIR`.
pub fn render_options(
    config: &Config,
    lang: Option<&str>,
    translations: Option<&Path>,
    timezone: Option<&str>,
) -> anyhow::Result<rusticdoc_template::RenderOptions> {
    let lang = match lang {
        None => None,
        Some(raw) => Some(normalize_lang(raw).with_context(|| {
            format!("--lang {raw:?} is not a language tag such as fr or fr-CA")
        })?),
    };
    if let Some(tz) = timezone {
        check_timezone(tz).map_err(|e| anyhow::anyhow!("--timezone: {e}"))?;
    }
    let translations = match translations {
        None => Default::default(),
        Some(path) => {
            let text = std::fs::read_to_string(path)
                .with_context(|| format!("read {}", path.display()))?;
            let value: serde_json::Value = serde_json::from_str(&text)
                .with_context(|| format!("{} is not valid JSON", path.display()))?;
            parse_translations(&value, "--translations").map_err(anyhow::Error::msg)?
        }
    };
    let dictionaries =
        rusticdoc_core::dictionaries::Dictionaries::open(config.translations_dir.clone())
            .map_err(anyhow::Error::msg)?;
    Ok(rusticdoc_template::RenderOptions {
        lang: lang.clone(),
        timezone: timezone.map(str::to_string),
        translations,
        dictionary: dictionaries.for_lang(lang.as_deref()),
        assets: asset_dirs(config),
        ..Default::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(dir: &Path, out: &Path) -> TranslateArgs {
        TranslateArgs {
            lang: "FR".into(),
            out: out.to_path_buf(),
            paths: vec![dir.to_path_buf()],
        }
    }

    #[test]
    fn creates_updates_and_reports_unused_keys() {
        let dir = tempfile::tempdir().unwrap();
        let templates = dir.path().join("templates");
        std::fs::create_dir_all(templates.join("sub")).unwrap();
        std::fs::write(
            templates.join("letter.txt"),
            "{% settings t.greeting.fr=\"Bonjour\" %}{{ \"total\" | t }} {{ (\"due\" | t) ~ \":\" }}",
        )
        .unwrap();
        std::fs::write(templates.join("sub/page.html"), "<p>{{ 'title' | t }}</p>").unwrap();
        std::fs::write(templates.join("notes.pdf"), "not a template").unwrap();
        let out = dir.path().join("translations");

        let first = run(&args(&templates, &out)).unwrap();
        assert_eq!(first.added, ["due", "greeting", "title", "total"]);
        assert_eq!(first.kept, 0);
        let written: BTreeMap<String, String> =
            serde_json::from_str(&std::fs::read_to_string(out.join("fr.json")).unwrap()).unwrap();
        assert!(written.values().all(String::is_empty));

        // A translator fills one in; a template drops a key and adds another.
        let mut filled = written.clone();
        filled.insert("total".into(), "Montant".into());
        std::fs::write(out.join("fr.json"), serde_json::to_string(&filled).unwrap()).unwrap();
        std::fs::write(
            templates.join("sub/page.html"),
            "<p>{{ 'heading' | t }}</p>",
        )
        .unwrap();
        let second = run(&args(&templates, &out)).unwrap();
        assert_eq!(second.added, ["heading"]);
        assert_eq!(second.kept, 4);
        assert_eq!(second.unused, ["title"]);
        let written: BTreeMap<String, String> =
            serde_json::from_str(&std::fs::read_to_string(out.join("fr.json")).unwrap()).unwrap();
        assert_eq!(written["total"], "Montant");
        assert!(written.contains_key("title"), "unused keys stay");
    }

    #[test]
    fn counted_keys_get_one_entry_per_plural_form() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(
            dir.path().join("list.txt"),
            "{{ 'items' | t(name=x | default('a, b'), count=n) }} {{ 'items' | t }} {{ 'total' | t }}",
        )
        .unwrap();
        let out = dir.path().join("translations");
        let mut a = args(dir.path(), &out);
        a.paths = vec![dir.path().join("list.txt")];
        // French has `one`, `many` and `other`; `items` is used alone too.
        let done = run(&a).unwrap();
        assert_eq!(
            done.added,
            ["items", "items.many", "items.one", "items.other", "total"]
        );
        a.lang = "ja".into();
        assert_eq!(run(&a).unwrap().added, ["items", "items.other", "total"]);
    }

    #[test]
    fn partials_are_read_from_beside_the_template() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("parts")).unwrap();
        std::fs::write(
            dir.path().join("parts/money.txt"),
            "{% from 'parts/sign.txt' import sign %}{% macro eur(x) %}{{ sign() }}{{ x }}{% endmacro %}",
        )
        .unwrap();
        std::fs::write(
            dir.path().join("parts/sign.txt"),
            "{% macro sign() %}EUR {% endmacro %}",
        )
        .unwrap();
        let path = dir.path().join("letter.txt");
        let doc = Document::new(
            "letter.txt",
            b"{% import 'parts/money.txt' as m %}{{ m.eur(2) }}".to_vec(),
        );
        let found = local_partials(&path, &doc).unwrap();
        assert_eq!(
            found.keys().collect::<Vec<_>>(),
            ["parts/money.txt", "parts/sign.txt"]
        );
        // Commented out, in a raw block or under `ignore missing`: not needed.
        let optional = Document::new(
            "letter.txt",
            b"{# {% include 'gone.txt' %} #}{% raw %}{% include 'gone.txt' %}{% endraw %}{% include ['gone.txt', 'parts/sign.txt'] ignore missing %}".to_vec(),
        );
        assert_eq!(
            local_partials(&path, &optional)
                .unwrap()
                .keys()
                .collect::<Vec<_>>(),
            ["parts/sign.txt"]
        );
        let needed = Document::new("letter.txt", b"{% include 'gone.txt' %}".to_vec());
        assert!(local_partials(&path, &needed).is_err());
        // A link that leads out of the folder is refused like `..`.
        let outside = tempfile::tempdir().unwrap();
        std::fs::write(outside.path().join("secret.txt"), "secret").unwrap();
        std::os::unix::fs::symlink(
            outside.path().join("secret.txt"),
            dir.path().join("link.txt"),
        )
        .unwrap();
        let linked = Document::new("letter.txt", b"{% include 'link.txt' %}".to_vec());
        assert!(
            local_partials(&path, &linked)
                .unwrap_err()
                .to_string()
                .contains("must be a path inside")
        );
        let escape = Document::new("letter.txt", b"{% include '../secret.txt' %}".to_vec());
        assert!(
            local_partials(&path, &escape)
                .unwrap_err()
                .to_string()
                .contains("must be a path inside")
        );
    }

    #[test]
    fn a_bad_language_or_no_templates_is_an_error() {
        let dir = tempfile::tempdir().unwrap();
        let mut a = args(dir.path(), &dir.path().join("out"));
        assert!(
            run(&a)
                .unwrap_err()
                .to_string()
                .contains("no Office or text templates")
        );
        a.lang = "French".into();
        assert!(
            run(&a)
                .unwrap_err()
                .to_string()
                .contains("not a language tag")
        );
    }
}
