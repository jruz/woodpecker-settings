use color_eyre::Result;
use color_eyre::eyre::eyre;
use serde::Deserialize;

use crate::config;
use crate::schema::{ModelTrustedConfigurationPatch, Repo, RepoPatch, Secret, SecretPatch};

pub struct Client {
    http: reqwest::blocking::Client,
    server: String,
    token: String,
}

#[derive(Deserialize)]
struct VersionResponse {
    version: String,
}

fn api_error(response: reqwest::blocking::Response) -> color_eyre::Report {
    let status = response.status().as_u16();
    let body = match response.text() {
        Ok(text) => text,
        Err(read_err) => format!("(failed to read response: {read_err})"),
    };
    eyre!("API request failed: {status}: {body}")
}

fn require_env(name: &str) -> Result<String> {
    std::env::var(name).map_err(|err| eyre!("Missing environment variable {name}: {err}"))
}

pub fn get_server_url() -> Result<String> {
    require_env("WOODPECKER_SERVER")
}

pub fn get_server_version() -> Result<String> {
    let server = get_server_url()?;
    fetch_version(&server)
}

pub fn fetch_version(server: &str) -> Result<String> {
    let url = format!("{}/version", server.trim_end_matches('/'));
    let http = reqwest::blocking::Client::new();
    let response = http.get(&url).send()?;

    if !response.status().is_success() {
        return Err(api_error(response));
    }

    let version_response: VersionResponse = response.json()?;
    Ok(version_response.version)
}

pub fn fetch_swagger(server: &str) -> Result<String> {
    let url = format!("{}/swagger/doc.json", server.trim_end_matches('/'));
    let http = reqwest::blocking::Client::new();
    let response = http.get(&url).send()?;

    if !response.status().is_success() {
        return Err(api_error(response));
    }

    response
        .text()
        .map_err(|err| eyre!("Failed to read swagger response: {err}"))
}

pub fn get_repo(client: &Client, repo_name: &str) -> Result<Repo> {
    let url = format!(
        "{}/api/repos/lookup/{}",
        client.server.trim_end_matches('/'),
        repo_name
    );

    let response = client
        .http
        .get(&url)
        .header("Authorization", format!("Bearer {}", client.token))
        .send()?;

    if !response.status().is_success() {
        return Err(api_error(response));
    }

    Ok(response.json::<Repo>()?)
}

pub fn new_client() -> Result<Client> {
    let server = require_env("WOODPECKER_SERVER")?;
    let token = require_env("WOODPECKER_TOKEN")?;
    let http = reqwest::blocking::Client::new();

    Ok(Client {
        http,
        server,
        token,
    })
}

#[must_use]
pub fn repo_to_settings(repo: &Repo) -> config::Settings {
    let cancel_previous_pipeline_events = repo
        .cancel_previous_pipeline_events
        .clone()
        .filter(|events| !events.is_empty());

    let visibility = repo.visibility.as_ref().map(|vis| vis.as_ref().to_string());
    let require_approval = repo
        .require_approval
        .as_ref()
        .map(|mode| mode.as_ref().to_string());
    let trusted = repo
        .trusted
        .as_ref()
        .map(|trusted| ModelTrustedConfigurationPatch {
            network: trusted.network,
            security: trusted.security,
            volumes: trusted.volumes,
        });

    config::Settings {
        allow_deploy: repo.allow_deploy,
        allow_pr: repo.allow_pr,
        approval_allowed_users: repo.approval_allowed_users.clone(),
        cancel_previous_pipeline_events,
        config_extension_endpoint: repo.config_extension_endpoint.clone(),
        config_file: repo.config_file.clone().filter(|cfg| !cfg.is_empty()),
        netrc_trusted: repo.netrc_trusted.clone(),
        require_approval,
        timeout: repo.timeout,
        trusted,
        visibility,
    }
}

#[must_use]
pub fn settings_to_patch(settings: &config::Settings) -> RepoPatch {
    settings.clone()
}

pub fn update_repo(client: &Client, repo_id: i64, patch: &RepoPatch) -> Result<()> {
    let url = format!(
        "{}/api/repos/{}",
        client.server.trim_end_matches('/'),
        repo_id
    );

    let response = client
        .http
        .patch(&url)
        .header("Authorization", format!("Bearer {}", client.token))
        .json(patch)
        .send()?;

    if !response.status().is_success() {
        return Err(api_error(response));
    }

    Ok(())
}

pub fn get_secrets(client: &Client, repo_id: i64) -> Result<Vec<Secret>> {
    let url = format!(
        "{}/api/repos/{}/secrets",
        client.server.trim_end_matches('/'),
        repo_id
    );

    let response = client
        .http
        .get(&url)
        .header("Authorization", format!("Bearer {}", client.token))
        .send()?;

    if !response.status().is_success() {
        return Err(api_error(response));
    }

    let secrets = response.json::<Option<Vec<Secret>>>()?;
    match secrets {
        Some(list) => Ok(list),
        None => Ok(Vec::new()),
    }
}

pub fn create_secret(client: &Client, repo_id: i64, patch: &SecretPatch) -> Result<()> {
    let url = format!(
        "{}/api/repos/{}/secrets",
        client.server.trim_end_matches('/'),
        repo_id
    );

    let response = client
        .http
        .post(&url)
        .header("Authorization", format!("Bearer {}", client.token))
        .json(patch)
        .send()?;

    if !response.status().is_success() {
        return Err(api_error(response));
    }

    Ok(())
}

pub fn update_secret(
    client: &Client,
    repo_id: i64,
    secret_name: &str,
    patch: &SecretPatch,
) -> Result<()> {
    let url = format!(
        "{}/api/repos/{}/secrets/{}",
        client.server.trim_end_matches('/'),
        repo_id,
        secret_name
    );

    let response = client
        .http
        .patch(&url)
        .header("Authorization", format!("Bearer {}", client.token))
        .json(patch)
        .send()?;

    if !response.status().is_success() {
        return Err(api_error(response));
    }

    Ok(())
}
