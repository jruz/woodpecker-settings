use color_eyre::eyre::{Result, WrapErr as _};
use std::path::Path;
use strum::AsRefStr;

use crate::schema::{APPROVAL_MODE_NAMES, REPO_VISIBILITY_NAMES, WEBHOOK_EVENT_NAMES};

#[derive(Debug, Clone, Eq, PartialEq, AsRefStr, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum ApprovalMode {
    AllEvents,
    Forks,
    None,
    PullRequests,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Config {
    pub repo: RepoConfig,
    #[serde(default)]
    pub secrets: std::collections::HashMap<String, SecretConfig>,
    pub settings: Settings,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RepoConfig {
    pub name: String,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct SecretConfig {
    #[serde(default)]
    pub events: Option<Vec<WebhookEvent>>,
    #[serde(default)]
    pub images: Option<Vec<String>>,
    pub value: String,
}

#[derive(Debug, Clone, Default, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct Settings {
    pub allow_deploy: Option<bool>,
    pub allow_pr: Option<bool>,
    pub cancel_previous_pipeline_events: Option<Vec<WebhookEvent>>,
    pub config: Option<String>,
    pub netrc_trusted: Option<Vec<String>>,
    pub require_approval: Option<ApprovalMode>,
    pub timeout: Option<i64>,
    pub trusted: Option<TrustedConfig>,
    pub visibility: Option<Visibility>,
}

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct TrustedConfig {
    pub network: Option<bool>,
    pub security: Option<bool>,
    pub volumes: Option<bool>,
}

#[derive(Debug, Clone, Eq, PartialEq, AsRefStr, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum Visibility {
    Internal,
    Private,
    Public,
}

#[derive(Debug, Clone, Eq, PartialEq, AsRefStr, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
#[strum(serialize_all = "snake_case")]
pub enum WebhookEvent {
    Cron,
    Deployment,
    Manual,
    PullRequest,
    PullRequestClosed,
    PullRequestMetadata,
    Push,
    Release,
    Tag,
}

pub fn load_config(path: &Path) -> Result<Config> {
    let content = std::fs::read_to_string(path)
        .wrap_err_with(|| format!("failed to read config file {}", path.display()))?;

    let config: Config = toml::from_str(&content)
        .wrap_err_with(|| format!("failed to parse config file {}", path.display()))?;

    Ok(config)
}

pub fn settings_help() -> String {
    let approval_modes = APPROVAL_MODE_NAMES.join(", ");
    let visibilities = REPO_VISIBILITY_NAMES.join(", ");
    let events = WEBHOOK_EVENT_NAMES.join(", ");
    format!(
        r#"Available settings for woodpecker-settings.toml:

[repo]
name = "owner/repo"              # Repository full name (required)

[settings]
allow_deploy = true              # Allow deployment pipelines
allow_pr = true                  # Allow pull request pipelines
config = ".woodpecker/"          # Pipeline configuration path
require_approval = "forks"       # Approval mode: {approval_modes}
timeout = 60                     # Pipeline timeout in minutes
visibility = "public"            # Visibility: {visibilities}

cancel_previous_pipeline_events = ["push", "pull_request"]
                                 # Events: {events}

netrc_trusted = ["plugin/git"]   # Plugins receiving git credentials

[settings.trusted]               # Requires admin privileges
network = false                  # Allow network access
security = false                 # Allow security escalation
volumes = false                  # Allow volume mounting

[secrets.MY_SECRET]              # Secret name becomes the key
value = "plaintext or encrypted" # Use 'secrets edit' to encrypt
events = ["push", "tag"]         # Required: when secret is available
images = ["alpine"]              # Optional: limit to specific images
"#
    )
}
