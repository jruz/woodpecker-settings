use serde::Deserialize;

use crate::config;
use crate::schema::{
    ApprovalMode, Repo, RepoPatch, RepoVisibility, Secret, SecretPatch, TrustedConfigurationPatch,
    WebhookEvent,
};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("API request failed: status {status}")]
    Api {
        status: u16,
        message: Option<String>,
    },

    #[error("HTTP request failed")]
    HttpRequest {
        #[source]
        source: reqwest::Error,
    },

    #[error("Missing environment variable: {name}")]
    MissingEnvVar { name: String },

    #[error("Repository response missing required field: {field}")]
    MissingRepoField { field: String },
}

pub struct Client {
    http: reqwest::blocking::Client,
    server: String,
    token: String,
}

#[derive(Deserialize)]
struct VersionResponse {
    version: String,
}

pub fn get_server_version() -> Result<String, Error> {
    let server = std::env::var("WOODPECKER_SERVER").map_err(|_env_err| Error::MissingEnvVar {
        name: "WOODPECKER_SERVER".to_string(),
    })?;

    let url = format!("{}/version", server.trim_end_matches('/'));

    let http = reqwest::blocking::Client::new();

    let response = http
        .get(&url)
        .send()
        .map_err(|source| Error::HttpRequest { source })?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let message = response.text().map_or_else(
            |read_err| Some(format!("(failed to read response: {read_err})")),
            Some,
        );
        return Err(Error::Api { status, message });
    }

    let version_response: VersionResponse = response
        .json()
        .map_err(|source| Error::HttpRequest { source })?;

    Ok(version_response.version)
}

pub fn get_repo(client: &Client, repo_name: &str) -> Result<Repo, Error> {
    let url = format!(
        "{}/api/repos/lookup/{}",
        client.server.trim_end_matches('/'),
        repo_name
    );

    let response = client
        .http
        .get(&url)
        .header("Authorization", format!("Bearer {}", client.token))
        .send()
        .map_err(|source| Error::HttpRequest { source })?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let message = response.text().map_or_else(
            |read_err| Some(format!("(failed to read response: {read_err})")),
            Some,
        );
        return Err(Error::Api { status, message });
    }

    response
        .json::<Repo>()
        .map_err(|source| Error::HttpRequest { source })
}

pub fn new_client() -> Result<Client, Error> {
    let server = std::env::var("WOODPECKER_SERVER").map_err(|_env_err| Error::MissingEnvVar {
        name: "WOODPECKER_SERVER".to_string(),
    })?;

    let token = std::env::var("WOODPECKER_TOKEN").map_err(|_env_err| Error::MissingEnvVar {
        name: "WOODPECKER_TOKEN".to_string(),
    })?;

    let http = reqwest::blocking::Client::new();

    Ok(Client {
        http,
        server,
        token,
    })
}

pub fn repo_to_settings(repo: &Repo) -> config::Settings {
    let visibility = repo.visibility.as_ref().map(schema_visibility_to_config);

    let require_approval = repo
        .require_approval
        .as_ref()
        .map(schema_approval_to_config);

    let trusted = repo
        .trusted
        .as_ref()
        .map(|trusted_cfg| config::TrustedConfig {
            network: trusted_cfg.network,
            security: trusted_cfg.security,
            volumes: trusted_cfg.volumes,
        });

    let cancel_previous_pipeline_events: Option<Vec<config::WebhookEvent>> = repo
        .cancel_previous_pipeline_events
        .as_ref()
        .filter(|events| !events.is_empty())
        .map(|events| events.iter().map(schema_webhook_to_config).collect());

    config::Settings {
        allow_deploy: repo.allow_deploy,
        allow_pr: repo.allow_pr,
        cancel_previous_pipeline_events,
        config: repo.config_file.clone().filter(|cfg| !cfg.is_empty()),
        netrc_trusted: repo.netrc_trusted.clone(),
        require_approval,
        timeout: repo.timeout,
        trusted,
        visibility,
    }
}

fn schema_approval_to_config(mode: &ApprovalMode) -> config::ApprovalMode {
    match mode {
        ApprovalMode::AllEvents => config::ApprovalMode::AllEvents,
        ApprovalMode::Forks => config::ApprovalMode::Forks,
        ApprovalMode::None => config::ApprovalMode::None,
        ApprovalMode::PullRequests => config::ApprovalMode::PullRequests,
    }
}

fn schema_visibility_to_config(vis: &RepoVisibility) -> config::Visibility {
    match vis {
        RepoVisibility::Internal => config::Visibility::Internal,
        RepoVisibility::Private => config::Visibility::Private,
        RepoVisibility::Public => config::Visibility::Public,
    }
}

fn schema_webhook_to_config(event: &WebhookEvent) -> config::WebhookEvent {
    match event {
        WebhookEvent::Cron => config::WebhookEvent::Cron,
        WebhookEvent::Deploy => config::WebhookEvent::Deployment,
        WebhookEvent::Manual => config::WebhookEvent::Manual,
        WebhookEvent::Pull => config::WebhookEvent::PullRequest,
        WebhookEvent::PullClosed => config::WebhookEvent::PullRequestClosed,
        WebhookEvent::PullMetadata => config::WebhookEvent::PullRequestMetadata,
        WebhookEvent::Push => config::WebhookEvent::Push,
        WebhookEvent::Release => config::WebhookEvent::Release,
        WebhookEvent::Tag => config::WebhookEvent::Tag,
    }
}

fn config_approval_to_string(mode: &config::ApprovalMode) -> String {
    match mode {
        config::ApprovalMode::AllEvents => "all_events",
        config::ApprovalMode::Forks => "forks",
        config::ApprovalMode::None => "none",
        config::ApprovalMode::PullRequests => "pull_requests",
    }
    .to_string()
}

fn config_visibility_to_string(vis: &config::Visibility) -> String {
    match vis {
        config::Visibility::Internal => "internal",
        config::Visibility::Private => "private",
        config::Visibility::Public => "public",
    }
    .to_string()
}

fn config_webhook_to_schema(event: &config::WebhookEvent) -> WebhookEvent {
    match event {
        config::WebhookEvent::Cron => WebhookEvent::Cron,
        config::WebhookEvent::Deployment => WebhookEvent::Deploy,
        config::WebhookEvent::Manual => WebhookEvent::Manual,
        config::WebhookEvent::PullRequest => WebhookEvent::Pull,
        config::WebhookEvent::PullRequestClosed => WebhookEvent::PullClosed,
        config::WebhookEvent::PullRequestMetadata => WebhookEvent::PullMetadata,
        config::WebhookEvent::Push => WebhookEvent::Push,
        config::WebhookEvent::Release => WebhookEvent::Release,
        config::WebhookEvent::Tag => WebhookEvent::Tag,
    }
}

pub fn settings_to_patch(settings: &config::Settings) -> RepoPatch {
    let visibility = settings
        .visibility
        .as_ref()
        .map(config_visibility_to_string);
    let require_approval = settings
        .require_approval
        .as_ref()
        .map(config_approval_to_string);

    let trusted = settings
        .trusted
        .as_ref()
        .map(|trusted| TrustedConfigurationPatch {
            network: trusted.network,
            security: trusted.security,
            volumes: trusted.volumes,
        });

    let cancel_previous_pipeline_events = settings
        .cancel_previous_pipeline_events
        .as_ref()
        .map(|events| events.iter().map(config_webhook_to_schema).collect());

    RepoPatch {
        allow_deploy: settings.allow_deploy,
        allow_pr: settings.allow_pr,
        approval_allowed_users: None,
        cancel_previous_pipeline_events,
        config_extension_endpoint: None,
        config_file: settings.config.clone(),
        netrc_trusted: settings.netrc_trusted.clone(),
        require_approval,
        timeout: settings.timeout,
        trusted,
        visibility,
    }
}

pub fn update_repo(client: &Client, repo_id: i64, patch: &RepoPatch) -> Result<(), Error> {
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
        .send()
        .map_err(|source| Error::HttpRequest { source })?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let message = response.text().map_or_else(
            |read_err| Some(format!("(failed to read response: {read_err})")),
            Some,
        );
        return Err(Error::Api { status, message });
    }

    Ok(())
}

pub fn get_secrets(client: &Client, repo_id: i64) -> Result<Vec<Secret>, Error> {
    let url = format!(
        "{}/api/repos/{}/secrets",
        client.server.trim_end_matches('/'),
        repo_id
    );

    let response = client
        .http
        .get(&url)
        .header("Authorization", format!("Bearer {}", client.token))
        .send()
        .map_err(|source| Error::HttpRequest { source })?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let message = response.text().map_or_else(
            |read_err| Some(format!("(failed to read response: {read_err})")),
            Some,
        );
        return Err(Error::Api { status, message });
    }

    response
        .json::<Vec<Secret>>()
        .map_err(|source| Error::HttpRequest { source })
}

pub fn create_secret(client: &Client, repo_id: i64, patch: &SecretPatch) -> Result<(), Error> {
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
        .send()
        .map_err(|source| Error::HttpRequest { source })?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let message = response.text().map_or_else(
            |read_err| Some(format!("(failed to read response: {read_err})")),
            Some,
        );
        return Err(Error::Api { status, message });
    }

    Ok(())
}

pub fn update_secret(
    client: &Client,
    repo_id: i64,
    secret_name: &str,
    patch: &SecretPatch,
) -> Result<(), Error> {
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
        .send()
        .map_err(|source| Error::HttpRequest { source })?;

    if !response.status().is_success() {
        let status = response.status().as_u16();
        let message = response.text().map_or_else(
            |read_err| Some(format!("(failed to read response: {read_err})")),
            Some,
        );
        return Err(Error::Api { status, message });
    }

    Ok(())
}
