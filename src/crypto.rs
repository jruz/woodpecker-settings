use std::io::{Read as _, Write as _};
use std::path::PathBuf;

const AGE_ARMOR_PREFIX: &str = "-----BEGIN AGE ENCRYPTED FILE-----";

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Decryption failed: {0}")]
    Decrypt(String),

    #[error("Encryption failed: {0}")]
    Encrypt(String),

    #[error(
        "Age identity not found. Set SOPS_AGE_KEY, SOPS_AGE_KEY_FILE, or create ~/.config/sops/age/keys.txt"
    )]
    IdentityNotFound,

    #[error("Failed to parse age identity: {0}")]
    IdentityParse(String),
}

pub fn load_identity() -> Result<age::x25519::Identity, Error> {
    let key_file_path = if let Ok(key_data) = std::env::var("SOPS_AGE_KEY") {
        return parse_identity_from_string(&key_data);
    } else if let Ok(path) = std::env::var("SOPS_AGE_KEY_FILE") {
        PathBuf::from(path)
    } else {
        default_key_path()?
    };

    if key_file_path.exists() {
        let key_data = match std::fs::read_to_string(&key_file_path) {
            Ok(data) => data,
            Err(err) => {
                return Err(Error::IdentityParse(format!(
                    "Failed to read key file {}: {}",
                    key_file_path.display(),
                    err
                )));
            }
        };
        return parse_identity_from_string(&key_data);
    }

    Err(Error::IdentityNotFound)
}

fn default_key_path() -> Result<PathBuf, Error> {
    let config_dir = if let Ok(path) = std::env::var("XDG_CONFIG_HOME") {
        PathBuf::from(path)
    } else {
        let home = dirs::home_dir().ok_or(Error::IdentityNotFound)?;
        home.join(".config")
    };
    Ok(config_dir.join("sops").join("age").join("keys.txt"))
}

fn parse_identity_from_string(key_data: &str) -> Result<age::x25519::Identity, Error> {
    for line in key_data.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if trimmed.starts_with("AGE-SECRET-KEY-") {
            let identity = match trimmed.parse::<age::x25519::Identity>() {
                Ok(id) => id,
                Err(err) => return Err(Error::IdentityParse(err.to_string())),
            };
            return Ok(identity);
        }
    }
    Err(Error::IdentityParse("No valid AGE-SECRET-KEY found".into()))
}

pub fn is_encrypted(value: &str) -> bool {
    value.trim().starts_with(AGE_ARMOR_PREFIX)
}

pub fn decrypt_value(encrypted: &str, identity: &age::x25519::Identity) -> Result<String, Error> {
    let decryptor =
        match age::Decryptor::new_buffered(age::armor::ArmoredReader::new(encrypted.as_bytes())) {
            Ok(dec) => dec,
            Err(err) => return Err(Error::Decrypt(err.to_string())),
        };

    let identity_ref: &dyn age::Identity = identity;
    let mut reader = match decryptor.decrypt(std::iter::once(identity_ref)) {
        Ok(rdr) => rdr,
        Err(err) => return Err(Error::Decrypt(err.to_string())),
    };

    let mut decrypted = Vec::new();
    if let Err(err) = reader.read_to_end(&mut decrypted) {
        return Err(Error::Decrypt(err.to_string()));
    }

    match String::from_utf8(decrypted) {
        Ok(text) => Ok(text),
        Err(err) => Err(Error::Decrypt(err.to_string())),
    }
}

pub fn encrypt_value(plaintext: &str, identity: &age::x25519::Identity) -> Result<String, Error> {
    let recipient = identity.to_public();
    let recipient_ref: &dyn age::Recipient = &recipient;
    let encryptor = match age::Encryptor::with_recipients(std::iter::once(recipient_ref)) {
        Ok(enc) => enc,
        Err(err) => return Err(Error::Encrypt(err.to_string())),
    };

    let mut encrypted = Vec::new();
    let armor_writer = match age::armor::ArmoredWriter::wrap_output(
        &mut encrypted,
        age::armor::Format::AsciiArmor,
    ) {
        Ok(writer) => writer,
        Err(err) => return Err(Error::Encrypt(err.to_string())),
    };

    let mut writer = match encryptor.wrap_output(armor_writer) {
        Ok(wrt) => wrt,
        Err(err) => return Err(Error::Encrypt(err.to_string())),
    };

    match writer.write_all(plaintext.as_bytes()) {
        Ok(()) => {}
        Err(err) => return Err(Error::Encrypt(err.to_string())),
    }

    let finished_writer = match writer.finish() {
        Ok(fin) => fin,
        Err(err) => return Err(Error::Encrypt(err.to_string())),
    };

    if let Err(err) = finished_writer.finish() {
        return Err(Error::Encrypt(err.to_string()));
    }

    match String::from_utf8(encrypted) {
        Ok(text) => Ok(text),
        Err(err) => Err(Error::Encrypt(err.to_string())),
    }
}

pub fn get_public_key(identity: &age::x25519::Identity) -> String {
    identity.to_public().to_string()
}
