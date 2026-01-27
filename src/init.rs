use std::fs;
use std::path::Path;
use std::path::PathBuf;

use crate::api;
use crate::config;
use crate::git;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error(transparent)]
    Api(#[from] api::Error),

    #[error("Config already exists: {path}")]
    ConfigAlreadyExists { path: PathBuf },

    #[error(transparent)]
    Git(#[from] git::Error),

    #[error("failed to serialize config")]
    Serialize(#[source] toml::ser::Error),

    #[error("failed to write config to {path}")]
    Write {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

pub fn run(config_path: &Path) -> Result<String, Error> {
    if config_path.exists() {
        return Err(Error::ConfigAlreadyExists {
            path: config_path.to_path_buf(),
        });
    }

    let repo_name = git::get_repo_name()?;
    let client = api::new_client()?;
    let repo = api::get_repo(&client, &repo_name)?;
    let settings = api::repo_to_settings(&repo);

    let full_name = repo.full_name.ok_or_else(|| api::Error::MissingRepoField {
        field: "full_name".to_string(),
    })?;

    let cfg = config::Config {
        repo: config::RepoConfig {
            name: full_name.clone(),
        },
        secrets: std::collections::HashMap::new(),
        settings,
    };

    let toml = toml::to_string_pretty(&cfg).map_err(Error::Serialize)?;

    fs::write(config_path, &toml).map_err(|source| Error::Write {
        path: config_path.to_path_buf(),
        source,
    })?;

    Ok(full_name)
}
