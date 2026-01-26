use std::path::Path;
use std::path::PathBuf;

pub const SETTINGS_HELP: &str = r#"Available settings for woodpecker-settings.toml:

[repo]
name = "owner/repo"              # Repository full name (required)

[settings]
allow_deploy = true              # Allow deployment pipelines
allow_pr = true                  # Allow pull request pipelines
config = ".woodpecker/"          # Pipeline configuration path
require_approval = "forks"       # Approval mode: none, forks, pull_requests, all_events
timeout = 60                     # Pipeline timeout in minutes
visibility = "public"            # Visibility: public, private, internal

cancel_previous_pipeline_events = ["push", "pull_request"]
                                 # Events: push, pull_request, pull_request_closed,
                                 #         pull_request_metadata, tag, release,
                                 #         deployment, cron, manual

netrc_trusted = ["plugin/git"]   # Plugins receiving git credentials

[settings.trusted]               # Requires admin privileges
network = false                  # Allow network access
security = false                 # Allow security escalation
volumes = false                  # Allow volume mounting

[secrets.MY_SECRET]              # Secret name becomes the key
value = "plaintext or encrypted" # Use 'secrets edit' to encrypt
events = ["push", "tag"]         # Optional: limit to specific events
images = ["alpine"]              # Optional: limit to specific images
"#;

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ApprovalMode {
    AllEvents,
    Forks,
    None,
    PullRequests,
}

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("failed to parse config file: {path}")]
    Parse {
        path: PathBuf,
        #[source]
        source: toml::de::Error,
    },

    #[error("failed to read config file: {path}")]
    Read {
        path: PathBuf,
        #[source]
        source: std::io::Error,
    },
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct Config {
    pub repo: RepoConfig,
    #[serde(default)]
    pub secrets: std::collections::HashMap<String, SecretConfig>,
    pub settings: Settings,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct SecretConfig {
    #[serde(default)]
    pub events: Option<Vec<WebhookEvent>>,
    #[serde(default)]
    pub images: Option<Vec<String>>,
    pub value: String,
}

#[derive(Debug, Clone, serde::Deserialize, serde::Serialize)]
pub struct RepoConfig {
    pub name: String,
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

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Visibility {
    Internal,
    Private,
    Public,
}

#[derive(Debug, Clone, Eq, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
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

pub fn load_config(path: &Path) -> Result<Config, Error> {
    let content = std::fs::read_to_string(path).map_err(|source| Error::Read {
        path: path.to_path_buf(),
        source,
    })?;

    let config: Config = toml::from_str(&content).map_err(|source| Error::Parse {
        path: path.to_path_buf(),
        source,
    })?;

    Ok(config)
}
