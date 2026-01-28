// Auto-generated from Woodpecker API swagger.json
// API version: 3.13.0
// Source: https://ci.jruz.io/swagger/doc.json
// Generated: 2026-01-27 19:00:38 UTC
//
// Do not edit manually. Run `cargo run --bin codegen` to regenerate.

use serde::{Deserialize, Serialize};
use strum::AsRefStr;

pub const API_VERSION: &str = "3.13.0";

pub const WEBHOOK_EVENT_NAMES: &[&str] = &[
    "cron",
    "deployment",
    "manual",
    "pull_request",
    "pull_request_closed",
    "pull_request_metadata",
    "push",
    "release",
    "tag",
];

pub const SETTINGS_HELP: &str = r#"Available settings for woodpecker-settings.toml:

[repo]
full_name = "owner/repo"         # Repository full name (required)

[settings]
allow_deploy = true               # Allow deployment pipelines
allow_pr = true                   # Allow pull request pipelines
cancel_previous_pipeline_events = ["push", "pull_request"]# Cancel running pipelines on new events
config_file = ".woodpecker/"      # Pipeline configuration path
netrc_trusted = ["plugin/git"]    # Plugins receiving git credentials
require_approval = "forks"        # Approval mode for pipelines
timeout = 60                      # Pipeline timeout in minutes
visibility = "public"             # Repository visibility

# require_approval values: all_events, forks, none, pull_requests
# visibility values: internal, private, public
# cancel_previous_pipeline_events values: cron, deployment, manual, pull_request, pull_request_closed, pull_request_metadata, push, release, tag

[settings.trusted]               # Requires admin privileges
network = false                   # Allow network access
security = false                  # Allow security escalation
volumes = false                   # Allow volume mounting

[secrets.MY_SECRET]              # Secret name becomes the key
events = ["push", "tag"]          # Events when secret is available (required)
images = ["alpine"]               # Limit secret to specific images
value = "plaintext or encrypted"  # Secret value (plaintext or age-encrypted)

# events values: cron, deployment, manual, pull_request, pull_request_closed, pull_request_metadata, push, release, tag
"#;

#[derive(Debug, Clone, AsRefStr, Deserialize, Serialize)]
pub enum ApprovalMode {
    #[serde(rename = "all_events")]
    #[strum(serialize = "all_events")]
    AllEvents,
    #[serde(rename = "forks")]
    #[strum(serialize = "forks")]
    Forks,
    #[serde(rename = "none")]
    #[strum(serialize = "none")]
    None,
    #[serde(rename = "pull_requests")]
    #[strum(serialize = "pull_requests")]
    PullRequests,
}

#[derive(Debug, Clone, AsRefStr, Deserialize, Serialize)]
pub enum RepoVisibility {
    #[serde(rename = "internal")]
    #[strum(serialize = "internal")]
    Internal,
    #[serde(rename = "private")]
    #[strum(serialize = "private")]
    Private,
    #[serde(rename = "public")]
    #[strum(serialize = "public")]
    Public,
}

#[derive(Debug, Clone, AsRefStr, Deserialize, Serialize)]
pub enum WebhookEvent {
    #[serde(rename = "cron")]
    #[strum(serialize = "cron")]
    Cron,
    #[serde(rename = "deployment")]
    #[strum(serialize = "deployment")]
    Deploy,
    #[serde(rename = "manual")]
    #[strum(serialize = "manual")]
    Manual,
    #[serde(rename = "pull_request")]
    #[strum(serialize = "pull_request")]
    Pull,
    #[serde(rename = "pull_request_closed")]
    #[strum(serialize = "pull_request_closed")]
    PullClosed,
    #[serde(rename = "pull_request_metadata")]
    #[strum(serialize = "pull_request_metadata")]
    PullMetadata,
    #[serde(rename = "push")]
    #[strum(serialize = "push")]
    Push,
    #[serde(rename = "release")]
    #[strum(serialize = "release")]
    Release,
    #[serde(rename = "tag")]
    #[strum(serialize = "tag")]
    Tag,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Repo {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_deploy: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_pr: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_allowed_users: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub avatar_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_previous_pipeline_events: Option<Vec<WebhookEvent>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clone_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub clone_url_ssh: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_extension_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub default_branch: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forge_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forge_remote_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub forge_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub full_name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub netrc_trusted: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub pr_enabled: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub private: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_approval: Option<ApprovalMode>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trusted: Option<TrustedConfiguration>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<RepoVisibility>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct RepoPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_deploy: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allow_pr: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub approval_allowed_users: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub cancel_previous_pipeline_events: Option<Vec<WebhookEvent>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_extension_endpoint: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub config_file: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub netrc_trusted: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub require_approval: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timeout: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub trusted: Option<TrustedConfigurationPatch>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub visibility: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Secret {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<WebhookEvent>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub org_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub repo_id: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct SecretPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<WebhookEvent>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub images: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub note: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub value: Option<String>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TrustedConfiguration {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volumes: Option<bool>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TrustedConfigurationPatch {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub network: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub security: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub volumes: Option<bool>,
}
