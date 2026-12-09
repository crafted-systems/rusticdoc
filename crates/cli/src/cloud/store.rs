//! Where `rusticdoc cloud` keeps what it knows between runs.
//!
//! The key itself goes to the system's credential store: the macOS Keychain
//! or the Windows Credential Manager, under the service `rusticdoc-cloud`
//! with the profile's name as the account. Elsewhere, or when
//! `RUSTICDOC_CREDENTIAL_STORE=file`, it goes to `credentials.json` in the
//! configuration directory: written 0600 into a 0700 directory, and refused
//! when read if anyone else could read it, if it is a link, or if it belongs
//! to someone else.
//!
//! What is not secret (the API URL, the key's prefix, environment and region)
//! is kept per profile in `cloud.json` beside it.

use std::collections::BTreeMap;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, anyhow, bail};
use serde::{Deserialize, Serialize};

/// The service name keys are stored under in the system's credential store.
#[cfg(any(target_os = "macos", windows))]
pub const KEYRING_SERVICE: &str = "rusticdoc-cloud";

/// The variable that picks the credential store: `file`, or `native` (the default where there is one).
pub const STORE_VARIABLE: &str = "RUSTICDOC_CREDENTIAL_STORE";

/// `rusticdoc` under the platform's configuration directory:
/// `$XDG_CONFIG_HOME` when set, else `~/Library/Application Support` on
/// macOS, `%APPDATA%` on Windows and `~/.config` elsewhere.
pub fn config_dir() -> anyhow::Result<PathBuf> {
    let absolute = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    if let Some(xdg) = absolute("XDG_CONFIG_HOME") {
        return Ok(xdg.join("rusticdoc"));
    }
    #[cfg(windows)]
    {
        absolute("APPDATA")
            .map(|p| p.join("rusticdoc"))
            .ok_or_else(|| anyhow!("APPDATA is not set, so there is nowhere to keep settings"))
    }
    #[cfg(not(windows))]
    {
        let home = absolute("HOME")
            .ok_or_else(|| anyhow!("HOME is not set, so there is nowhere to keep settings"))?;
        if cfg!(target_os = "macos") {
            Ok(home.join("Library/Application Support/rusticdoc"))
        } else {
            Ok(home.join(".config/rusticdoc"))
        }
    }
}

/// What is kept about a profile besides its key.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Profile {
    /// The API the key was stored for, and the only one it is sent to.
    pub api_url: String,
    /// The key's first characters, as the dashboard shows them.
    pub key_prefix: String,
    /// `test` or `live`.
    pub environment: String,
    /// `eu` or `us`.
    pub region: String,
}

/// `cloud.json`: every profile by name.
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Profiles {
    #[serde(default)]
    pub profiles: BTreeMap<String, Profile>,
}

impl Profiles {
    pub fn path() -> anyhow::Result<PathBuf> {
        Ok(config_dir()?.join("cloud.json"))
    }

    pub fn load() -> anyhow::Result<Profiles> {
        let path = Self::path()?;
        match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes)
                .with_context(|| format!("{} is not valid; fix or delete it", path.display())),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Profiles::default()),
            Err(e) => Err(e).with_context(|| format!("read {}", path.display())),
        }
    }

    pub fn save(&self) -> anyhow::Result<()> {
        let path = Self::path()?;
        write_private(&path, &serde_json::to_vec_pretty(self)?)
    }
}

/// Where keys are kept.
pub enum CredentialStore {
    /// The macOS Keychain or the Windows Credential Manager.
    #[cfg(any(target_os = "macos", windows))]
    Native,
    /// A private JSON file.
    File(PathBuf),
}

/// `credentials.json`: each profile's key.
#[derive(Default, Serialize, Deserialize)]
struct Credentials {
    #[serde(default)]
    keys: BTreeMap<String, String>,
}

impl CredentialStore {
    /// The system's store where there is one, unless `RUSTICDOC_CREDENTIAL_STORE=file`.
    pub fn from_env() -> anyhow::Result<CredentialStore> {
        let asked = std::env::var(STORE_VARIABLE).unwrap_or_default();
        let file = || {
            Ok(CredentialStore::File(
                config_dir()?.join("credentials.json"),
            ))
        };
        match asked.as_str() {
            "file" => file(),
            "" | "native" => {
                #[cfg(any(target_os = "macos", windows))]
                {
                    Ok(CredentialStore::Native)
                }
                #[cfg(not(any(target_os = "macos", windows)))]
                {
                    if asked == "native" {
                        bail!(
                            "this system has no credential store rusticdoc can use; \
                             unset {STORE_VARIABLE} to use the file store"
                        );
                    }
                    file()
                }
            }
            other => bail!("{STORE_VARIABLE} is `{other}`; it can be `file` or `native`"),
        }
    }

    /// Where the key is, for a person.
    pub fn describe(&self, profile: &str) -> String {
        match self {
            #[cfg(target_os = "macos")]
            CredentialStore::Native => {
                format!("the macOS Keychain (service {KEYRING_SERVICE}, account {profile})")
            }
            #[cfg(windows)]
            CredentialStore::Native => format!(
                "the Windows Credential Manager (service {KEYRING_SERVICE}, account {profile})"
            ),
            CredentialStore::File(path) => {
                let _ = profile;
                format!("the file {}", path.display())
            }
        }
    }

    pub fn get(&self, profile: &str) -> anyhow::Result<Option<String>> {
        match self {
            #[cfg(any(target_os = "macos", windows))]
            CredentialStore::Native => match entry(profile)?.get_password() {
                Ok(secret) => Ok(Some(secret)),
                Err(keyring::Error::NoEntry) => Ok(None),
                Err(e) => Err(anyhow!("read the key from {}: {e}", self.describe(profile))),
            },
            CredentialStore::File(path) => Ok(read_credentials(path)?.keys.remove(profile)),
        }
    }

    pub fn set(&self, profile: &str, secret: &str) -> anyhow::Result<()> {
        match self {
            #[cfg(any(target_os = "macos", windows))]
            CredentialStore::Native => entry(profile)?
                .set_password(secret)
                .map_err(|e| anyhow!("store the key in {}: {e}", self.describe(profile))),
            CredentialStore::File(path) => {
                let mut credentials = read_credentials(path)?;
                credentials
                    .keys
                    .insert(profile.to_string(), secret.to_string());
                write_private(path, &serde_json::to_vec_pretty(&credentials)?)
            }
        }
    }

    /// Removes the profile's key. False when there was none.
    pub fn delete(&self, profile: &str) -> anyhow::Result<bool> {
        match self {
            #[cfg(any(target_os = "macos", windows))]
            CredentialStore::Native => match entry(profile)?.delete_credential() {
                Ok(()) => Ok(true),
                Err(keyring::Error::NoEntry) => Ok(false),
                Err(e) => Err(anyhow!(
                    "remove the key from {}: {e}",
                    self.describe(profile)
                )),
            },
            CredentialStore::File(path) => {
                let mut credentials = read_credentials(path)?;
                if credentials.keys.remove(profile).is_none() {
                    return Ok(false);
                }
                write_private(path, &serde_json::to_vec_pretty(&credentials)?)?;
                Ok(true)
            }
        }
    }
}

#[cfg(any(target_os = "macos", windows))]
fn entry(profile: &str) -> anyhow::Result<keyring::Entry> {
    keyring::Entry::new(KEYRING_SERVICE, profile)
        .map_err(|e| anyhow!("open the system's credential store: {e}"))
}

fn read_credentials(path: &Path) -> anyhow::Result<Credentials> {
    match read_private(path)? {
        None => Ok(Credentials::default()),
        Some(bytes) => serde_json::from_slice(&bytes)
            .with_context(|| format!("{} is not valid; fix or delete it", path.display())),
    }
}

/// Reads a file that must be private: not a link, the current user's, and
/// readable by no one else. None when it does not exist.
fn read_private(path: &Path) -> anyhow::Result<Option<Vec<u8>>> {
    match std::fs::symlink_metadata(path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("read {}", path.display())),
        Ok(meta) if meta.file_type().is_symlink() => bail!(
            "{} is a symbolic link; refusing to read keys through it. Replace it with the file itself",
            path.display()
        ),
        Ok(_) => {}
    }
    let mut options = std::fs::OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        // A link put in its place since the check above is refused too.
        options.custom_flags(libc::O_NOFOLLOW);
    }
    let mut file = options
        .open(path)
        .with_context(|| format!("read {}", path.display()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        let meta = file
            .metadata()
            .with_context(|| format!("read {}", path.display()))?;
        if !meta.is_file() {
            bail!("{} is not a regular file", path.display());
        }
        // SAFETY: geteuid has no preconditions and cannot fail.
        let me = unsafe { libc::geteuid() };
        if meta.uid() != me {
            bail!(
                "{} belongs to another user (uid {}); refusing to read keys from it",
                path.display(),
                meta.uid()
            );
        }
        if meta.mode() & 0o077 != 0 {
            bail!(
                "{} can be read or changed by other users (mode {:03o}); refusing to read \
                 keys from it. Fix it with: chmod 600 {}",
                path.display(),
                meta.mode() & 0o777,
                path.display()
            );
        }
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .with_context(|| format!("read {}", path.display()))?;
    Ok(Some(bytes))
}

/// Writes a file only the current user can read: its directory made 0700
/// when created, the bytes written to a new 0600 file beside it, then renamed
/// into place, so the file is never briefly readable or half written.
fn write_private(path: &Path, bytes: &[u8]) -> anyhow::Result<()> {
    let dir = path
        .parent()
        .ok_or_else(|| anyhow!("{} has no directory", path.display()))?;
    let mut builder = std::fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder
        .create(dir)
        .with_context(|| format!("create {}", dir.display()))?;
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("settings");
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    let temp = dir.join(format!(".{name}.{}.{nanos}.tmp", std::process::id()));
    let mut options = std::fs::OpenOptions::new();
    options.write(true).create_new(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let written = (|| -> anyhow::Result<()> {
        let mut file = options
            .open(&temp)
            .with_context(|| format!("create {}", temp.display()))?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&temp, path).with_context(|| format!("move {} into place", path.display()))
    })();
    if written.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    written
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_round_trip_through_a_private_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("rusticdoc/credentials.json");
        let store = CredentialStore::File(path.clone());
        assert_eq!(store.get("default").unwrap(), None);
        store.set("default", "secret-one").unwrap();
        store.set("ci", "secret-two").unwrap();
        assert_eq!(store.get("default").unwrap().as_deref(), Some("secret-one"));
        assert!(store.delete("default").unwrap());
        assert!(!store.delete("default").unwrap());
        assert_eq!(store.get("ci").unwrap().as_deref(), Some("secret-two"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = |p: &Path| std::fs::metadata(p).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode(&path), 0o600);
            assert_eq!(mode(path.parent().unwrap()), 0o700);
        }
        // No temporary files are left behind.
        let left: Vec<_> = std::fs::read_dir(path.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect();
        assert_eq!(left, vec![std::ffi::OsString::from("credentials.json")]);
    }

    #[cfg(unix)]
    #[test]
    fn a_file_others_can_read_is_refused() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("credentials.json");
        let store = CredentialStore::File(path.clone());
        store.set("default", "secret").unwrap();
        for loose in [0o644, 0o640, 0o604, 0o620] {
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(loose)).unwrap();
            let error = store.get("default").unwrap_err().to_string();
            assert!(error.contains("chmod 600"), "{error}");
            assert!(!error.contains("secret"), "{error}");
            // Nor is it written over.
            assert!(store.set("default", "other").is_err());
        }
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();
        assert_eq!(store.get("default").unwrap().as_deref(), Some("secret"));
    }

    /// Run by hand with `--ignored`: it writes to, and then removes from, the
    /// real Keychain or Credential Manager.
    #[cfg(any(target_os = "macos", windows))]
    #[test]
    #[ignore = "uses the system's real credential store"]
    fn the_system_store_round_trips() {
        let store = CredentialStore::Native;
        let profile = "rusticdoc-cli-selftest";
        store.set(profile, "not-a-real-key").unwrap();
        assert_eq!(
            store.get(profile).unwrap().as_deref(),
            Some("not-a-real-key")
        );
        assert!(store.delete(profile).unwrap());
        assert_eq!(store.get(profile).unwrap(), None);
        assert!(!store.delete(profile).unwrap());
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let real = dir.path().join("real.json");
        CredentialStore::File(real.clone())
            .set("default", "secret")
            .unwrap();
        let link = dir.path().join("credentials.json");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let error = CredentialStore::File(link)
            .get("default")
            .unwrap_err()
            .to_string();
        assert!(error.contains("symbolic link"), "{error}");
    }
}
