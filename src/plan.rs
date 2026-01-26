use std::collections::HashMap;

use colored::Colorize as _;

use crate::config::{
    ApprovalMode, SecretConfig, Settings, TrustedConfig, Visibility, WebhookEvent,
};
use crate::schema::Secret;

pub struct PlanResult {
    pub has_changes: bool,
    pub lines: Vec<String>,
}

pub enum SecretChange {
    Create { name: String },
    Update { name: String },
}

pub struct SecretsPlanResult {
    pub changes: Vec<SecretChange>,
    pub has_changes: bool,
    pub lines: Vec<String>,
}

pub fn plan_settings(desired: &Settings, current: &Settings) -> PlanResult {
    let mut has_changes = false;
    let mut lines = vec![String::new(), "Repository Settings:".cyan().to_string()];

    if let Some(desired_val) = desired.allow_deploy {
        let current_val = current.allow_deploy;
        let line = format_diff_bool("allow_deploy", current_val, Some(desired_val));
        if current_val != Some(desired_val) {
            has_changes = true;
        }
        lines.push(line);
    }

    if let Some(desired_val) = desired.allow_pr {
        let current_val = current.allow_pr;
        let line = format_diff_bool("allow_pr", current_val, Some(desired_val));
        if current_val != Some(desired_val) {
            has_changes = true;
        }
        lines.push(line);
    }

    if let Some(desired_val) = &desired.config {
        let current_val = current.config.as_deref();
        let line = format_diff_string("config", current_val, Some(desired_val));
        if current_val != Some(desired_val.as_str()) {
            has_changes = true;
        }
        lines.push(line);
    }

    if let Some(desired_val) = desired.timeout {
        let current_val = current.timeout;
        let line = format_diff_i64("timeout", current_val, Some(desired_val));
        if current_val != Some(desired_val) {
            has_changes = true;
        }
        lines.push(line);
    }

    if let Some(desired_val) = &desired.visibility {
        let current_val = current.visibility.as_ref();
        let line = format_diff_visibility("visibility", current_val, Some(desired_val));
        if current_val != Some(desired_val) {
            has_changes = true;
        }
        lines.push(line);
    }

    if let Some(desired_val) = &desired.require_approval {
        let current_val = current.require_approval.as_ref();
        let line = format_diff_approval("require_approval", current_val, Some(desired_val));
        if current_val != Some(desired_val) {
            has_changes = true;
        }
        lines.push(line);
    }

    if let Some(desired_val) = &desired.netrc_trusted {
        let current_val = current.netrc_trusted.as_ref();
        let line = format_diff_vec_string("netrc_trusted", current_val, Some(desired_val));
        if current_val != Some(desired_val) {
            has_changes = true;
        }
        lines.push(line);
    }

    if let Some(desired_val) = &desired.cancel_previous_pipeline_events {
        let current_val = current.cancel_previous_pipeline_events.as_ref();
        let line = format_diff_vec_events(
            "cancel_previous_pipeline_events",
            current_val,
            Some(desired_val),
        );
        if current_val != Some(desired_val) {
            has_changes = true;
        }
        lines.push(line);
    }

    if let Some(desired_val) = &desired.trusted {
        let current_val = current.trusted.as_ref();
        let trusted_lines = format_diff_trusted("trusted", current_val, Some(desired_val));
        if current_val != Some(desired_val) {
            has_changes = true;
        }
        lines.extend(trusted_lines);
    }

    PlanResult { has_changes, lines }
}

fn format_diff_bool(key: &str, current: Option<bool>, desired: Option<bool>) -> String {
    match (current, desired) {
        (Some(cur), Some(des)) if cur == des => format!("    {key}: {cur}"),
        (None, Some(des)) => format!("    {}   {}: {}", "+".green(), key, des)
            .green()
            .to_string(),
        (Some(cur), Some(des)) => {
            format!(
                "    {}   {}: {}\n    {}   {}: {}",
                "-".red(),
                key,
                cur.to_string().red(),
                "+".green(),
                key,
                des.to_string().green()
            )
        }
        _ => format!("    {key}: (none)"),
    }
}

fn format_diff_string(key: &str, current: Option<&str>, desired: Option<&str>) -> String {
    match (current, desired) {
        (Some(cur), Some(des)) if cur == des => format!("    {key}: {cur}"),
        (None, Some(des)) => format!("    {}   {}: {}", "+".green(), key, des)
            .green()
            .to_string(),
        (Some(cur), Some(des)) => {
            format!(
                "    {}   {}: {}\n    {}   {}: {}",
                "-".red(),
                key,
                cur.red(),
                "+".green(),
                key,
                des.green()
            )
        }
        _ => format!("    {key}: (none)"),
    }
}

fn format_diff_i64(key: &str, current: Option<i64>, desired: Option<i64>) -> String {
    match (current, desired) {
        (Some(cur), Some(des)) if cur == des => format!("    {key}: {cur}"),
        (None, Some(des)) => format!("    {}   {}: {}", "+".green(), key, des)
            .green()
            .to_string(),
        (Some(cur), Some(des)) => {
            format!(
                "    {}   {}: {}\n    {}   {}: {}",
                "-".red(),
                key,
                cur.to_string().red(),
                "+".green(),
                key,
                des.to_string().green()
            )
        }
        _ => format!("    {key}: (none)"),
    }
}

fn format_diff_visibility(
    key: &str,
    current: Option<&Visibility>,
    desired: Option<&Visibility>,
) -> String {
    let current_str = current.map(visibility_to_str);
    let desired_str = desired.map(visibility_to_str);
    format_diff_string(key, current_str, desired_str)
}

fn visibility_to_str(vis: &Visibility) -> &'static str {
    match vis {
        Visibility::Internal => "internal",
        Visibility::Private => "private",
        Visibility::Public => "public",
    }
}

fn format_diff_approval(
    key: &str,
    current: Option<&ApprovalMode>,
    desired: Option<&ApprovalMode>,
) -> String {
    let current_str = current.map(approval_to_str);
    let desired_str = desired.map(approval_to_str);
    format_diff_string(key, current_str, desired_str)
}

fn approval_to_str(mode: &ApprovalMode) -> &'static str {
    match mode {
        ApprovalMode::AllEvents => "all_events",
        ApprovalMode::Forks => "forks",
        ApprovalMode::None => "none",
        ApprovalMode::PullRequests => "pull_requests",
    }
}

fn format_diff_vec_string(
    key: &str,
    current: Option<&Vec<String>>,
    desired: Option<&Vec<String>>,
) -> String {
    match (current, desired) {
        (Some(cur), Some(des)) if cur == des => format!("    {key}: {cur:?}"),
        (None, Some(des)) => format!("    {}   {}: {:?}", "+".green(), key, des)
            .green()
            .to_string(),
        (Some(cur), Some(des)) => {
            format!(
                "    {}   {}: {:?}\n    {}   {}: {:?}",
                "-".red(),
                key,
                cur,
                "+".green(),
                key,
                des
            )
        }
        _ => format!("    {key}: (none)"),
    }
}

fn format_diff_vec_events(
    key: &str,
    current: Option<&Vec<WebhookEvent>>,
    desired: Option<&Vec<WebhookEvent>>,
) -> String {
    let current_strs: Option<Vec<&str>> =
        current.map(|events| events.iter().map(event_to_str).collect());
    let desired_strs: Option<Vec<&str>> =
        desired.map(|events| events.iter().map(event_to_str).collect());

    match (&current_strs, &desired_strs) {
        (Some(cur), Some(des)) if cur == des => format!("    {key}: {cur:?}"),
        (None, Some(des)) => format!("    {}   {}: {:?}", "+".green(), key, des)
            .green()
            .to_string(),
        (Some(cur), Some(des)) => {
            format!(
                "    {}   {}: {:?}\n    {}   {}: {:?}",
                "-".red(),
                key,
                cur,
                "+".green(),
                key,
                des
            )
        }
        _ => format!("    {key}: (none)"),
    }
}

fn event_to_str(event: &WebhookEvent) -> &'static str {
    match event {
        WebhookEvent::Cron => "cron",
        WebhookEvent::Deployment => "deployment",
        WebhookEvent::Manual => "manual",
        WebhookEvent::PullRequest => "pull_request",
        WebhookEvent::PullRequestClosed => "pull_request_closed",
        WebhookEvent::PullRequestMetadata => "pull_request_metadata",
        WebhookEvent::Push => "push",
        WebhookEvent::Release => "release",
        WebhookEvent::Tag => "tag",
    }
}

fn format_diff_trusted(
    key: &str,
    current: Option<&TrustedConfig>,
    desired: Option<&TrustedConfig>,
) -> Vec<String> {
    match (current, desired) {
        (Some(cur), Some(des)) if cur == des => format_trusted_unchanged(key, cur),
        (None, Some(des)) => format_trusted_new(key, des),
        (Some(cur), Some(des)) => format_trusted_changed(key, cur, des),
        _ => vec![format!("    {key}: (none)")],
    }
}

fn format_trusted_unchanged(key: &str, cur: &TrustedConfig) -> Vec<String> {
    vec![
        format!("    {key}:"),
        format!("        network: {}", cur.network.unwrap_or(false)),
        format!("        security: {}", cur.security.unwrap_or(false)),
        format!("        volumes: {}", cur.volumes.unwrap_or(false)),
    ]
}

fn format_trusted_new(key: &str, des: &TrustedConfig) -> Vec<String> {
    let mut lines = vec![
        format!("    {}   {}:", "+".green(), key)
            .green()
            .to_string(),
    ];

    if let Some(network) = des.network {
        lines.push(
            format!("    {}       network: {}", "+".green(), network)
                .green()
                .to_string(),
        );
    }
    if let Some(security) = des.security {
        lines.push(
            format!("    {}       security: {}", "+".green(), security)
                .green()
                .to_string(),
        );
    }
    if let Some(volumes) = des.volumes {
        lines.push(
            format!("    {}       volumes: {}", "+".green(), volumes)
                .green()
                .to_string(),
        );
    }

    lines
}

fn format_trusted_changed(key: &str, cur: &TrustedConfig, des: &TrustedConfig) -> Vec<String> {
    let mut lines = vec![format!("    {key}:")];

    format_trusted_field_diff(&mut lines, "network", cur.network, des.network);
    format_trusted_field_diff(&mut lines, "security", cur.security, des.security);
    format_trusted_field_diff(&mut lines, "volumes", cur.volumes, des.volumes);

    lines
}

fn format_trusted_field_diff(
    lines: &mut Vec<String>,
    field: &str,
    current: Option<bool>,
    desired: Option<bool>,
) {
    if current == desired {
        if let Some(val) = current {
            lines.push(format!("        {field}: {val}"));
        }
    } else {
        if let Some(cur_val) = current {
            lines.push(format!(
                "        {}   {}: {}",
                "-".red(),
                field,
                cur_val.to_string().red()
            ));
        }
        if let Some(des_val) = desired {
            lines.push(format!(
                "        {}   {}: {}",
                "+".green(),
                field,
                des_val.to_string().green()
            ));
        }
    }
}

pub fn plan_secrets(
    desired: &HashMap<String, SecretConfig>,
    current: &[Secret],
) -> SecretsPlanResult {
    let mut changes = Vec::new();
    let mut lines = vec![String::new(), "Secrets:".cyan().to_string()];

    let current_names: std::collections::HashSet<_> = current
        .iter()
        .filter_map(|secret| secret.name.as_ref())
        .collect();

    let mut sorted_desired: Vec<_> = desired.keys().collect();
    sorted_desired.sort();

    for name in sorted_desired {
        let exists = current_names.contains(name);
        if exists {
            lines.push(format!("    {name}: ***"));
            changes.push(SecretChange::Update { name: name.clone() });
        } else {
            lines.push(
                format!("    {}   {}: ***", "+".green(), name)
                    .green()
                    .to_string(),
            );
            changes.push(SecretChange::Create { name: name.clone() });
        }
    }

    if desired.is_empty() {
        lines.push("    (no secrets configured)".dimmed().to_string());
    }

    let has_changes = !changes.is_empty();

    SecretsPlanResult {
        changes,
        has_changes,
        lines,
    }
}
