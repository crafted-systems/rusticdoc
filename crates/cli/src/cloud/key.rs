//! rusticdoc Cloud API keys: their shape, and what the shape says.
//!
//! A key is `rd_{test|live}_{secret}`, the secret at least 32 letters and
//! digits. An `eu_` or `us_` before the secret is accepted too. The shape is
//! checked before a key is stored or sent, so a typo or a pasted password
//! never leaves the machine. Nothing here ever puts the key itself in a
//! message.

use std::fmt;

use anyhow::bail;

/// The environment a key works in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Environment {
    /// Documents carry the rusticdoc Cloud mark and are free.
    Test,
    /// Documents are real and count against the plan.
    Live,
}

impl Environment {
    pub fn as_str(self) -> &'static str {
        match self {
            Environment::Test => "test",
            Environment::Live => "live",
        }
    }
}

/// The shortest secret part a key may have.
const MIN_SECRET: usize = 32;

/// How many characters of the secret the prefix shows.
const PREFIX_CHARS: usize = 4;

/// A key whose shape is right. Its `Debug` shows the prefix only.
#[derive(Clone)]
pub struct ApiKey {
    whole: String,
    environment: Environment,
    /// Where the secret starts in `whole`.
    secret_at: usize,
}

impl ApiKey {
    /// Checks the shape. The error says what a key looks like, never what was given.
    pub fn parse(text: &str) -> anyhow::Result<ApiKey> {
        let refuse = || {
            anyhow::anyhow!(
                "that is not a rusticdoc Cloud API key: a key starts rd_test_ or rd_live_, \
                 then at least {MIN_SECRET} letters and digits"
            )
        };
        let rest = text.strip_prefix("rd_").ok_or_else(refuse)?;
        let (environment, rest) = if let Some(r) = rest.strip_prefix("test_") {
            (Environment::Test, r)
        } else if let Some(r) = rest.strip_prefix("live_") {
            (Environment::Live, r)
        } else {
            return Err(refuse());
        };
        let secret = rest
            .strip_prefix("eu_")
            .or_else(|| rest.strip_prefix("us_"))
            .unwrap_or(rest);
        if secret.len() < MIN_SECRET || !secret.bytes().all(|b| b.is_ascii_alphanumeric()) {
            return Err(refuse());
        }
        Ok(ApiKey {
            whole: text.to_string(),
            environment,
            secret_at: text.len() - secret.len(),
        })
    }

    /// The whole key, for the Authorization header and the credential store only.
    pub fn secret(&self) -> &str {
        &self.whole
    }

    pub fn environment(&self) -> Environment {
        self.environment
    }

    /// What the dashboard shows to recognise a key by: `rd_live_9f2c`.
    pub fn prefix(&self) -> &str {
        &self.whole[..self.secret_at + PREFIX_CHARS]
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ApiKey({}…)", self.prefix())
    }
}

/// A profile name, which is also the account the key is stored under.
pub fn check_profile_name(name: &str) -> anyhow::Result<()> {
    if name.is_empty()
        || name.len() > 64
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
    {
        bail!("a profile name is 1 to 64 letters, digits, `-` or `_`");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SECRET: &str = "9f2cAbCdEfGhIjKlMnOpQrStUvWxYz012345";

    #[test]
    fn good_keys_are_read() {
        let key = ApiKey::parse(&format!("rd_live_{SECRET}")).unwrap();
        assert_eq!(key.environment(), Environment::Live);
        assert_eq!(key.prefix(), "rd_live_9f2c");
        let key = ApiKey::parse(&format!("rd_test_{SECRET}")).unwrap();
        assert_eq!(key.environment(), Environment::Test);
        assert_eq!(key.prefix(), "rd_test_9f2c");
    }

    #[test]
    fn keys_with_eu_or_us_before_the_secret_are_read() {
        let key = ApiKey::parse(&format!("rd_live_eu_{SECRET}")).unwrap();
        assert_eq!(key.environment(), Environment::Live);
        assert_eq!(key.prefix(), "rd_live_eu_9f2c");
        let key = ApiKey::parse(&format!("rd_test_us_{SECRET}")).unwrap();
        assert_eq!(key.environment(), Environment::Test);
        assert_eq!(key.prefix(), "rd_test_us_9f2c");
    }

    #[test]
    fn wrong_shapes_are_refused_without_echoing_them() {
        for bad in [
            String::new(),
            format!("rd_prod_{SECRET}"),
            format!("rd_{SECRET}"),
            format!("rd_live_de_{SECRET}"),
            format!("rk_live_{SECRET}"),
            "rd_live_tooShort123".to_string(),
            "rd_live_eu_tooShort123".to_string(),
            format!("rd_live_{SECRET}!"),
            format!("rd_live_{SECRET}\n"),
            format!(" rd_live_{SECRET}"),
            format!("rd_live_{}", "é".repeat(40)),
        ] {
            let error = ApiKey::parse(&bad).unwrap_err().to_string();
            assert!(!error.contains(SECRET), "{error}");
        }
    }

    #[test]
    fn debug_shows_the_prefix_only() {
        let key = ApiKey::parse(&format!("rd_live_{SECRET}")).unwrap();
        let shown = format!("{key:?}");
        assert!(!shown.contains(SECRET));
        assert!(shown.contains("rd_live_9f2c"));
    }

    #[test]
    fn profile_names() {
        assert!(check_profile_name("default").is_ok());
        assert!(check_profile_name("ci-eu_2").is_ok());
        assert!(check_profile_name("").is_err());
        assert!(check_profile_name("../x").is_err());
        assert!(check_profile_name(&"a".repeat(65)).is_err());
    }
}
