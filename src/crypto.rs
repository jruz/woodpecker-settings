use color_eyre::eyre::{Result, WrapErr as _, bail, eyre};
use std::io::{Read as _, Write as _};
use std::path::PathBuf;

const AGE_ARMOR_PREFIX: &str = "-----BEGIN AGE ENCRYPTED FILE-----";

pub fn load_identity() -> Result<age::x25519::Identity> {
    let key_file_path = if let Ok(key_data) = std::env::var("SOPS_AGE_KEY") {
        return parse_identity_from_string(&key_data);
    } else if let Ok(path) = std::env::var("SOPS_AGE_KEY_FILE") {
        PathBuf::from(path)
    } else {
        default_key_path()?
    };

    if key_file_path.exists() {
        let key_data = std::fs::read_to_string(&key_file_path)
            .wrap_err_with(|| format!("Failed to read key file {}", key_file_path.display()))?;
        return parse_identity_from_string(&key_data);
    }

    bail!(
        "Age identity not found. Set SOPS_AGE_KEY, SOPS_AGE_KEY_FILE, or create ~/.config/sops/age/keys.txt"
    );
}

fn default_key_path() -> Result<PathBuf> {
    let config_dir = if let Ok(path) = std::env::var("XDG_CONFIG_HOME") {
        PathBuf::from(path)
    } else {
        let home = dirs::home_dir().ok_or_else(|| {
            eyre!("Age identity not found. Set SOPS_AGE_KEY, SOPS_AGE_KEY_FILE, or create ~/.config/sops/age/keys.txt")
        })?;
        home.join(".config")
    };
    Ok(config_dir.join("sops").join("age").join("keys.txt"))
}

fn parse_identity_from_string(key_data: &str) -> Result<age::x25519::Identity> {
    for line in key_data.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with("AGE-SECRET-KEY-") {
            let identity = trimmed
                .parse::<age::x25519::Identity>()
                .map_err(|err| eyre!("Failed to parse age identity: {err}"))?;
            return Ok(identity);
        }
    }
    bail!("Failed to parse age identity: No valid AGE-SECRET-KEY found");
}

#[must_use]
pub fn is_encrypted(value: &str) -> bool {
    value.trim().starts_with(AGE_ARMOR_PREFIX)
}

pub fn decrypt_value(encrypted: &str, identity: &age::x25519::Identity) -> Result<String> {
    let decryptor =
        age::Decryptor::new_buffered(age::armor::ArmoredReader::new(encrypted.as_bytes()))
            .map_err(|err| eyre!("Decryption failed: {err}"))?;

    let identity_ref: &dyn age::Identity = identity;
    let mut reader = decryptor
        .decrypt(std::iter::once(identity_ref))
        .map_err(|err| eyre!("Decryption failed: {err}"))?;

    let mut decrypted = Vec::new();
    reader
        .read_to_end(&mut decrypted)
        .wrap_err("Decryption failed")?;

    String::from_utf8(decrypted).wrap_err("Decryption failed: invalid UTF-8")
}

pub fn encrypt_value(plaintext: &str, identity: &age::x25519::Identity) -> Result<String> {
    let recipient = identity.to_public();
    let recipient_ref: &dyn age::Recipient = &recipient;
    let encryptor = age::Encryptor::with_recipients(std::iter::once(recipient_ref))
        .map_err(|err| eyre!("Encryption failed: {err}"))?;

    let mut encrypted = Vec::new();
    let armor_writer =
        age::armor::ArmoredWriter::wrap_output(&mut encrypted, age::armor::Format::AsciiArmor)
            .wrap_err("Encryption failed")?;

    let mut writer = encryptor
        .wrap_output(armor_writer)
        .map_err(|err| eyre!("Encryption failed: {err}"))?;

    writer
        .write_all(plaintext.as_bytes())
        .wrap_err("Encryption failed")?;

    let finished_writer = writer
        .finish()
        .map_err(|err| eyre!("Encryption failed: {err}"))?;

    finished_writer.finish().wrap_err("Encryption failed")?;

    String::from_utf8(encrypted).wrap_err("Encryption failed: invalid UTF-8")
}

#[must_use]
pub fn get_public_key(identity: &age::x25519::Identity) -> String {
    identity.to_public().to_string()
}
