use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;
use std::path::PathBuf;

use crate::config;
use crate::crypto;

const DEFAULT_EDITOR: &str = "vi";

const SECRETS_HEADER: &str = "# Edit secrets below. Values will be encrypted on save.\n\
# Lines starting with # are comments.\n\
# Format: SECRET_NAME = \"secret value\"\n\n";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Config(#[from] config::Error),

    #[error(transparent)]
    Crypto(#[from] crypto::Error),

    #[error("Editor exited with error")]
    Editor,

    #[error("Failed to format secrets")]
    Format {
        #[source]
        source: std::fmt::Error,
    },

    #[error("Failed to read file: {path}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },

    #[error("Failed to serialize config")]
    Serialize {
        #[source]
        source: toml::ser::Error,
    },

    #[error("Failed to write file: {path}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub struct EditResult {
    pub updated_count: usize,
}

pub struct SetResult {
    pub created: bool,
    pub name: String,
}

pub fn set(config_path: &Path, name: &str, value: &str) -> Result<SetResult, Error> {
    let identity = crypto::load_identity()?;
    let cfg = config::load_config(config_path)?;

    let created = !cfg.secrets.contains_key(name);
    let encrypted_value = crypto::encrypt_value(value, &identity)?;

    let mut secrets = cfg.secrets;
    secrets.insert(
        name.to_string(),
        config::SecretConfig {
            events: None,
            images: None,
            value: encrypted_value,
        },
    );

    let updated_cfg = config::Config {
        repo: cfg.repo,
        secrets,
        settings: cfg.settings,
    };

    let toml_content =
        toml::to_string_pretty(&updated_cfg).map_err(|source| Error::Serialize { source })?;

    std::fs::write(config_path, &toml_content).map_err(|source| Error::Write {
        path: config_path.to_path_buf(),
        source,
    })?;

    Ok(SetResult {
        name: name.to_string(),
        created,
    })
}

pub fn run(config_path: &Path) -> Result<EditResult, Error> {
    let identity = crypto::load_identity()?;
    let cfg = config::load_config(config_path)?;

    let decrypted_secrets = decrypt_secrets(&cfg.secrets, &identity)?;
    let plaintext_content =
        format_secrets_for_editor(&decrypted_secrets).map_err(|source| Error::Format { source })?;

    let edited_content = open_editor(&plaintext_content)?;
    let new_secrets = parse_secrets_from_editor(&edited_content);

    let encrypted_secrets = encrypt_secrets(&new_secrets, &identity)?;
    let updated_count = encrypted_secrets.len();

    let mut secrets_hashmap = std::collections::HashMap::new();
    for (name, secret) in encrypted_secrets {
        secrets_hashmap.insert(name, secret);
    }

    let updated_cfg = config::Config {
        repo: cfg.repo,
        secrets: secrets_hashmap,
        settings: cfg.settings,
    };

    let toml_content =
        toml::to_string_pretty(&updated_cfg).map_err(|source| Error::Serialize { source })?;

    std::fs::write(config_path, &toml_content).map_err(|source| Error::Write {
        path: config_path.to_path_buf(),
        source,
    })?;

    Ok(EditResult { updated_count })
}

fn decrypt_secrets(
    secrets: &std::collections::HashMap<String, config::SecretConfig>,
    identity: &age::x25519::Identity,
) -> Result<BTreeMap<String, String>, Error> {
    let mut decrypted = BTreeMap::new();

    let mut names: Vec<_> = secrets.keys().collect();
    names.sort();

    for name in names {
        if let Some(secret) = secrets.get(name) {
            let value = if crypto::is_encrypted(&secret.value) {
                crypto::decrypt_value(&secret.value, identity)?
            } else {
                secret.value.clone()
            };
            decrypted.insert(name.clone(), value);
        }
    }

    Ok(decrypted)
}

fn format_secrets_for_editor(
    secrets: &BTreeMap<String, String>,
) -> Result<String, std::fmt::Error> {
    let mut content = SECRETS_HEADER.to_string();

    for (name, value) in secrets {
        let escaped_value = value.replace('\\', "\\\\").replace('"', "\\\"");
        writeln!(content, "{name} = \"{escaped_value}\"")?;
    }

    Ok(content)
}

fn open_editor(content: &str) -> Result<String, Error> {
    let editor = match std::env::var("EDITOR") {
        Ok(val) => val,
        Err(_env_err) => DEFAULT_EDITOR.to_string(),
    };

    let mut temp_file = tempfile::NamedTempFile::new().map_err(|source| Error::Write {
        path: PathBuf::from("temp"),
        source,
    })?;

    temp_file
        .write_all(content.as_bytes())
        .map_err(|source| Error::Write {
            path: temp_file.path().to_path_buf(),
            source,
        })?;

    let temp_path = temp_file.path().to_path_buf();

    let status = std::process::Command::new(&editor)
        .arg(&temp_path)
        .status()
        .map_err(|source| Error::Write {
            path: temp_path.clone(),
            source,
        })?;

    if !status.success() {
        return Err(Error::Editor);
    }

    std::fs::read_to_string(&temp_path).map_err(|source| Error::Read {
        path: temp_path,
        source,
    })
}

fn parse_secrets_from_editor(content: &str) -> BTreeMap<String, String> {
    let mut secrets = BTreeMap::new();

    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }

        if let Some((name, rest)) = trimmed.split_once('=') {
            let name = name.trim().to_string();
            let value = rest.trim();

            let unquoted = value
                .strip_prefix('"')
                .and_then(|stripped| stripped.strip_suffix('"'))
                .map_or_else(
                    || value.to_string(),
                    |inner| inner.replace("\\\"", "\"").replace("\\\\", "\\"),
                );

            secrets.insert(name, unquoted);
        }
    }

    secrets
}

fn encrypt_secrets(
    secrets: &BTreeMap<String, String>,
    identity: &age::x25519::Identity,
) -> Result<BTreeMap<String, config::SecretConfig>, Error> {
    let mut encrypted = BTreeMap::new();

    for (name, value) in secrets {
        let encrypted_value = crypto::encrypt_value(value, identity)?;
        encrypted.insert(
            name.clone(),
            config::SecretConfig {
                events: None,
                images: None,
                value: encrypted_value,
            },
        );
    }

    Ok(encrypted)
}
