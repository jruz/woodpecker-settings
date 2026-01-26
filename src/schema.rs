// Auto-generated from Woodpecker API swagger.json
// API version: 3.13.0
// Source: https://ci.jruz.io/swagger/doc.json
// Generated: 2026-01-26 19:44:33 UTC
//
// Do not edit manually. Run `cargo run --bin codegen` to regenerate.

use serde::{Deserialize, Serialize};

pub const API_VERSION: &str = "3.13.0";

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum ApprovalMode {
    #[serde(rename = "all_events")]
    AllEvents,
    #[serde(rename = "forks")]
    Forks,
    #[serde(rename = "none")]
    None,
    #[serde(rename = "pull_requests")]
    PullRequests,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum RepoVisibility {
    #[serde(rename = "internal")]
    Internal,
    #[serde(rename = "private")]
    Private,
    #[serde(rename = "public")]
    Public,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub enum WebhookEvent {
    #[serde(rename = "cron")]
    Cron,
    #[serde(rename = "deployment")]
    Deploy,
    #[serde(rename = "manual")]
    Manual,
    #[serde(rename = "pull_request")]
    Pull,
    #[serde(rename = "pull_request_closed")]
    PullClosed,
    #[serde(rename = "pull_request_metadata")]
    PullMetadata,
    #[serde(rename = "push")]
    Push,
    #[serde(rename = "release")]
    Release,
    #[serde(rename = "tag")]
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
