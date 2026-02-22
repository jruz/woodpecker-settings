use color_eyre::eyre::{Result, WrapErr as _, bail};
use std::collections::BTreeMap;
use std::io::Write as _;
use std::path::Path;

use crate::config;
use crate::crypto;

const DEFAULT_EDITOR: &str = "vi";

const SECTION_PREFIX: &str = "### ";

const SECRETS_HEADER: &str = "# Edit secrets below. Values will be encrypted on save.\n\
# Each secret starts with ### SECRET_NAME on its own line.\n\
# Everything until the next ### or end of file is the value.\n\
# Blank lines within a value are preserved.\n\n";

pub struct EditResult {
    pub updated_count: usize,
}

pub struct SetResult {
    pub created: bool,
    pub name: String,
}

pub fn set_from_file(config_path: &Path, name: &str, file_path: &Path) -> Result<SetResult> {
    let value = std::fs::read_to_string(file_path)
        .wrap_err_with(|| format!("Failed to read file {}", file_path.display()))?;
    set(config_path, name, &value)
}

pub fn set_from_stdin(config_path: &Path, name: &str) -> Result<SetResult> {
    use std::io::Read as _;
    let mut value = String::new();
    std::io::stdin()
        .read_to_string(&mut value)
        .wrap_err("Failed to read from stdin")?;
    set(config_path, name, &value)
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
    let plaintext_content = format_secrets_for_editor(&decrypted_secrets);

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

fn format_secrets_for_editor(secrets: &BTreeMap<String, String>) -> String {
    let mut content = SECRETS_HEADER.to_string();

    for (name, value) in secrets {
        content.push_str(SECTION_PREFIX);
        content.push_str(name);
        content.push('\n');
        content.push_str(value);
        if !value.ends_with('\n') {
            content.push('\n');
        }
        content.push('\n');
    }

    content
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
    let mut current_name: Option<String> = None;
    let mut current_value = String::new();

    for line in content.lines() {
        if let Some(name) = line.strip_prefix(SECTION_PREFIX) {
            if let Some(prev_name) = current_name.take() {
                let trimmed = current_value.trim_end_matches('\n').to_string();
                secrets.insert(prev_name, trimmed);
            }
            current_name = Some(name.trim().to_string());
            current_value.clear();
            continue;
        }

        if current_name.is_some() {
            if !current_value.is_empty() {
                current_value.push('\n');
            }
            current_value.push_str(line);
        }
    }

    if let Some(name) = current_name {
        let trimmed = current_value.trim_end_matches('\n').to_string();
        secrets.insert(name, trimmed);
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

#[cfg(test)]
mod tests {
    use super::*;

    fn make_map(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
        pairs
            .iter()
            .map(|(key, val)| ((*key).to_string(), (*val).to_string()))
            .collect()
    }

    #[test]
    fn parse_single_line_secret() {
        let content = "### API_TOKEN\nmy-token\n";
        let secrets = parse_secrets_from_editor(content);
        assert_eq!(secrets, make_map(&[("API_TOKEN", "my-token")]));
    }

    #[test]
    fn parse_multiline_secret() {
        let content = "### SSH_KEY\n-----BEGIN OPENSSH PRIVATE KEY-----\nbase64data\n-----END OPENSSH PRIVATE KEY-----\n";
        let secrets = parse_secrets_from_editor(content);
        assert_eq!(
            secrets,
            make_map(&[(
                "SSH_KEY",
                "-----BEGIN OPENSSH PRIVATE KEY-----\nbase64data\n-----END OPENSSH PRIVATE KEY-----"
            )])
        );
    }

    #[test]
    fn parse_multiple_secrets() {
        let content = "### TOKEN\nmy-token\n\n### SSH_KEY\nline1\nline2\n";
        let secrets = parse_secrets_from_editor(content);
        assert_eq!(
            secrets,
            make_map(&[("SSH_KEY", "line1\nline2"), ("TOKEN", "my-token")])
        );
    }

    #[test]
    fn parse_ignores_header_comments() {
        let content = "# Edit secrets below.\n# Header comment\n\n### TOKEN\nvalue\n";
        let secrets = parse_secrets_from_editor(content);
        assert_eq!(secrets, make_map(&[("TOKEN", "value")]));
    }

    #[test]
    fn parse_preserves_blank_lines_within_value() {
        let content = "### KEY\nline1\n\nline3\n";
        let secrets = parse_secrets_from_editor(content);
        assert_eq!(secrets, make_map(&[("KEY", "line1\n\nline3")]));
    }

    #[test]
    fn parse_trims_trailing_newlines() {
        let content = "### KEY\nvalue\n\n\n";
        let secrets = parse_secrets_from_editor(content);
        assert_eq!(secrets, make_map(&[("KEY", "value")]));
    }

    #[test]
    fn parse_empty_content() {
        let secrets = parse_secrets_from_editor("");
        assert!(secrets.is_empty());
    }

    #[test]
    fn parse_only_comments() {
        let content = "# just comments\n# nothing else\n";
        let secrets = parse_secrets_from_editor(content);
        assert!(secrets.is_empty());
    }

    #[test]
    fn format_single_line_secret() {
        let secrets = make_map(&[("TOKEN", "my-token")]);
        let output = format_secrets_for_editor(&secrets);
        assert!(output.contains("### TOKEN\n"));
        assert!(output.contains("my-token\n"));
    }

    #[test]
    fn format_multiline_secret() {
        let secrets = make_map(&[("SSH_KEY", "line1\nline2\nline3")]);
        let output = format_secrets_for_editor(&secrets);
        assert!(output.contains("### SSH_KEY\nline1\nline2\nline3\n"));
    }

    #[test]
    fn round_trip_single_line() {
        let original = make_map(&[("TOKEN", "my-token")]);
        let formatted = format_secrets_for_editor(&original);
        let parsed = parse_secrets_from_editor(&formatted);
        assert_eq!(original, parsed);
    }

    #[test]
    fn round_trip_multiline() {
        let original = make_map(&[(
            "SSH_KEY",
            "-----BEGIN OPENSSH PRIVATE KEY-----\nbase64data\n-----END OPENSSH PRIVATE KEY-----",
        )]);
        let formatted = format_secrets_for_editor(&original);
        let parsed = parse_secrets_from_editor(&formatted);
        assert_eq!(original, parsed);
    }

    #[test]
    fn round_trip_multiple_secrets() {
        let original = make_map(&[
            ("API_KEY", "simple-value"),
            ("SSH_KEY", "line1\nline2\nline3"),
            ("TOKEN", "another-value"),
        ]);
        let formatted = format_secrets_for_editor(&original);
        let parsed = parse_secrets_from_editor(&formatted);
        assert_eq!(original, parsed);
    }

    #[test]
    fn round_trip_value_with_blank_lines() {
        let original = make_map(&[("KEY", "line1\n\nline3")]);
        let formatted = format_secrets_for_editor(&original);
        let parsed = parse_secrets_from_editor(&formatted);
        assert_eq!(original, parsed);
    }

    #[test]
    fn round_trip_value_with_special_characters() {
        let original = make_map(&[("KEY", "pass=\"word\" with\\backslash")]);
        let formatted = format_secrets_for_editor(&original);
        let parsed = parse_secrets_from_editor(&formatted);
        assert_eq!(original, parsed);
    }
}
