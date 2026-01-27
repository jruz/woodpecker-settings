use std::fs;
use std::path::Path;

use color_eyre::Result;
use color_eyre::eyre::eyre;

use crate::api;
use crate::config;
use crate::git;

pub fn run(config_path: &Path) -> Result<String> {
    if config_path.exists() {
        return Err(eyre!("Config already exists: {}", config_path.display()));
    }

    let repo_name = git::get_repo_name()?;
    let client = api::new_client()?;
    let repo = api::get_repo(&client, &repo_name)?;
    let settings = api::repo_to_settings(&repo);

    let full_name = repo
        .full_name
        .ok_or_else(|| eyre!("Repository response missing required field: full_name"))?;

    let cfg = config::Config {
        repo: config::RepoConfig {
            name: full_name.clone(),
        },
        secrets: std::collections::HashMap::new(),
        settings,
    };

    let toml = toml::to_string_pretty(&cfg)?;
    fs::write(config_path, &toml)?;

    Ok(full_name)
}
