//! Secure credential storage for Whale.
//!
//! Environment credentials take precedence for CI and ephemeral shells. The
//! interactive CLI stores a key only in the operating system credential vault;
//! Whale never writes API keys to its TOML, session, or log files.

const SERVICE: &str = "dev.whalecode.cli";
const ACCOUNT: &str = "deepseek-api-key";
pub const DEEPSEEK_API_KEY_ENV: &str = "DEEPSEEK_API_KEY";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CredentialSource {
    Environment,
    OperatingSystem,
}

pub struct ResolvedCredential {
    pub value: String,
    pub source: CredentialSource,
}

impl std::fmt::Debug for ResolvedCredential {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("ResolvedCredential")
            .field("value", &"[REDACTED]")
            .field("source", &self.source)
            .finish()
    }
}

#[derive(Debug, thiserror::Error)]
pub enum CredentialError {
    #[error("the DeepSeek API key is empty or contains control characters")]
    Invalid,
    #[error("the operating system credential store is unavailable: {0}")]
    Store(String),
    #[error("secure credential storage is not supported on this platform")]
    UnsupportedPlatform,
}

pub fn validate_api_key(value: &str) -> Result<&str, CredentialError> {
    let value = value.trim();
    if value.is_empty() || value.chars().any(char::is_control) {
        return Err(CredentialError::Invalid);
    }
    Ok(value)
}

pub fn resolve_deepseek_api_key() -> Result<Option<ResolvedCredential>, CredentialError> {
    if let Ok(value) = std::env::var(DEEPSEEK_API_KEY_ENV)
        && let Ok(value) = validate_api_key(&value)
    {
        return Ok(Some(ResolvedCredential {
            value: value.to_owned(),
            source: CredentialSource::Environment,
        }));
    }

    load_from_operating_system().map(|value| {
        value.map(|value| ResolvedCredential {
            value,
            source: CredentialSource::OperatingSystem,
        })
    })
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub fn store_deepseek_api_key(value: &str) -> Result<(), CredentialError> {
    let value = validate_api_key(value)?;
    entry()?
        .set_password(value)
        .map_err(|error| CredentialError::Store(error.to_string()))
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn store_deepseek_api_key(_value: &str) -> Result<(), CredentialError> {
    Err(CredentialError::UnsupportedPlatform)
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
pub fn delete_deepseek_api_key() -> Result<bool, CredentialError> {
    match entry()?.delete_credential() {
        Ok(()) => Ok(true),
        Err(keyring::Error::NoEntry) => Ok(false),
        Err(error) => Err(CredentialError::Store(error.to_string())),
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
pub fn delete_deepseek_api_key() -> Result<bool, CredentialError> {
    Err(CredentialError::UnsupportedPlatform)
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn load_from_operating_system() -> Result<Option<String>, CredentialError> {
    match entry()?.get_password() {
        Ok(value) => Ok(Some(validate_api_key(&value)?.to_owned())),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(error) => Err(CredentialError::Store(error.to_string())),
    }
}

#[cfg(not(any(target_os = "macos", target_os = "windows", target_os = "linux")))]
fn load_from_operating_system() -> Result<Option<String>, CredentialError> {
    Ok(None)
}

#[cfg(any(target_os = "macos", target_os = "windows", target_os = "linux"))]
fn entry() -> Result<keyring::Entry, CredentialError> {
    keyring::Entry::new(SERVICE, ACCOUNT).map_err(|error| CredentialError::Store(error.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validation_trims_but_never_accepts_control_characters() {
        assert_eq!(validate_api_key("  sk-test  ").unwrap(), "sk-test");
        assert!(validate_api_key("").is_err());
        assert!(validate_api_key("sk-test\nsecond-line").is_err());
    }

    #[test]
    fn debug_output_never_contains_the_secret() {
        let credential = ResolvedCredential {
            value: "sk-never-log-this".to_owned(),
            source: CredentialSource::OperatingSystem,
        };

        let output = format!("{credential:?}");
        assert!(output.contains("[REDACTED]"));
        assert!(!output.contains("sk-never-log-this"));
    }
}
