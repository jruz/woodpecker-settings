use color_eyre::eyre::{Result, WrapErr as _, bail};
use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

use crate::config;
use crate::crypto;

const DEFAULT_EDITOR: &str = "vi";

const SECRETS_HEADER: &str = "# Edit secrets below. Values will be encrypted on save.\n\
# Lines starting with # are comments.\n\
# Format: SECRET_NAME = \"secret value\"\n\n";

pub struct EditResult {
    pub updated_count: usize,
}

pub struct SetResult {
    pub created: bool,
    pub name: String,
}

pub fn set(config_path: &Path, name: &str, value: &str) -> Result<SetResult> {
    let identity = crypto::load_identity()?;
    let cfg = config::load_config(config_path)?;

    let existing = cfg.secrets.get(name);
    let created = existing.is_none();
    let encrypted_value = crypto::encrypt_value(value, &identity)?;

    let new_secret = config::SecretConfig {
        events: existing.and_then(|secret| secret.events.clone()),
        images: existing.and_then(|secret| secret.images.clone()),
        value: encrypted_value,
    };

    let mut secrets = cfg.secrets;
    secrets.insert(name.to_string(), new_secret);

    let updated_cfg = config::Config {
        repo: cfg.repo,
        secrets,
        settings: cfg.settings,
    };

    let toml_content =
        toml::to_string_pretty(&updated_cfg).wrap_err("Failed to serialize config")?;

    std::fs::write(config_path, &toml_content)
        .wrap_err_with(|| format!("Failed to write file {}", config_path.display()))?;

    Ok(SetResult {
        name: name.to_string(),
        created,
    })
}

pub fn run(config_path: &Path) -> Result<EditResult> {
    let identity = crypto::load_identity()?;
    let cfg = config::load_config(config_path)?;

    let decrypted_secrets = decrypt_secrets(&cfg.secrets, &identity)?;
    let plaintext_content =
        format_secrets_for_editor(&decrypted_secrets).wrap_err("Failed to format secrets")?;

    let edited_content = open_editor(&plaintext_content)?;
    let new_secrets = parse_secrets_from_editor(&edited_content);

    let encrypted_secrets = encrypt_secrets(&new_secrets, &cfg.secrets, &identity)?;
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
        toml::to_string_pretty(&updated_cfg).wrap_err("Failed to serialize config")?;

    std::fs::write(config_path, &toml_content)
        .wrap_err_with(|| format!("Failed to write file {}", config_path.display()))?;

    Ok(EditResult { updated_count })
}

fn decrypt_secrets(
    secrets: &std::collections::HashMap<String, config::SecretConfig>,
    identity: &age::x25519::Identity,
) -> Result<BTreeMap<String, String>> {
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

fn open_editor(content: &str) -> Result<String> {
    let editor = std::env::var("EDITOR").unwrap_or_else(|_| DEFAULT_EDITOR.to_string());

    let mut temp_file = tempfile::NamedTempFile::new().wrap_err("Failed to create temp file")?;

    temp_file
        .write_all(content.as_bytes())
        .wrap_err_with(|| format!("Failed to write file {}", temp_file.path().display()))?;

    let temp_path = temp_file.path().to_path_buf();

    let status = std::process::Command::new(&editor)
        .arg(&temp_path)
        .status()
        .wrap_err_with(|| format!("Failed to run editor {editor}"))?;

    if !status.success() {
        bail!("Editor exited with error");
    }

    std::fs::read_to_string(&temp_path)
        .wrap_err_with(|| format!("Failed to read file {}", temp_path.display()))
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

            let unquoted = match value
                .strip_prefix('"')
                .and_then(|stripped| stripped.strip_suffix('"'))
            {
                Some(inner) => inner.replace("\\\"", "\"").replace("\\\\", "\\"),
                None => value.to_string(),
            };

            secrets.insert(name, unquoted);
        }
    }

    secrets
}

fn encrypt_secrets(
    secrets: &BTreeMap<String, String>,
    original: &std::collections::HashMap<String, config::SecretConfig>,
    identity: &age::x25519::Identity,
) -> Result<BTreeMap<String, config::SecretConfig>> {
    let mut encrypted = BTreeMap::new();

    for (name, value) in secrets {
        let encrypted_value = crypto::encrypt_value(value, identity)?;
        let existing = original.get(name);
        encrypted.insert(
            name.clone(),
            config::SecretConfig {
                events: existing.and_then(|secret| secret.events.clone()),
                images: existing.and_then(|secret| secret.images.clone()),
                value: encrypted_value,
            },
        );
    }

    Ok(encrypted)
}
