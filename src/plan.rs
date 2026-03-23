use std::collections::HashMap;

use colored::Colorize as _;

use crate::config::{SecretConfig, Settings};
use crate::schema::{ModelTrustedConfigurationPatch, Secret, WebhookEvent};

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

#[must_use]
pub fn plan_settings(desired: &Settings, current: &Settings) -> PlanResult {
    let mut has_changes = false;
    let mut managed = Vec::new();
    let mut server_only = Vec::new();

    collect_bool(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "allow_deploy",
        current.allow_deploy,
        desired.allow_deploy,
    );
    collect_bool(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "allow_pr",
        current.allow_pr,
        desired.allow_pr,
    );
    collect_vec_string(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "approval_allowed_users",
        current.approval_allowed_users.as_ref(),
        desired.approval_allowed_users.as_ref(),
    );
    collect_vec_events(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "cancel_previous_pipeline_events",
        current.cancel_previous_pipeline_events.as_ref(),
        desired.cancel_previous_pipeline_events.as_ref(),
    );
    collect_string(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "config_extension_endpoint",
        current.config_extension_endpoint.as_deref(),
        desired.config_extension_endpoint.as_deref(),
    );
    collect_string(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "config_file",
        current.config_file.as_deref(),
        desired.config_file.as_deref(),
    );
    collect_vec_string(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "netrc_trusted",
        current.netrc_trusted.as_ref(),
        desired.netrc_trusted.as_ref(),
    );
    collect_string(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "require_approval",
        current.require_approval.as_deref(),
        desired.require_approval.as_deref(),
    );
    collect_i64(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "timeout",
        current.timeout,
        desired.timeout,
    );
    collect_trusted(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "trusted",
        current.trusted.as_ref(),
        desired.trusted.as_ref(),
    );
    collect_string(
        &mut managed,
        &mut server_only,
        &mut has_changes,
        "visibility",
        current.visibility.as_deref(),
        desired.visibility.as_deref(),
    );

    let mut lines = vec![String::new(), "Repository Settings:".cyan().to_string()];
    lines.extend(managed);

    if !server_only.is_empty() {
        lines.push(String::new());
        lines.push("Server-only (not in config):".dimmed().to_string());
        lines.extend(server_only);
    }

    PlanResult { has_changes, lines }
}

fn collect_bool(
    managed: &mut Vec<String>,
    server_only: &mut Vec<String>,
    has_changes: &mut bool,
    key: &str,
    current: Option<bool>,
    desired: Option<bool>,
) {
    match (current, desired) {
        (_, Some(_)) => {
            managed.push(format_diff_bool(key, current, desired));
            if current != desired {
                *has_changes = true;
            }
        }
        (Some(cur), None) => {
            server_only.push(format!("    {key}: {cur}").dimmed().to_string());
        }
        (None, None) => {}
    }
}

fn collect_string(
    managed: &mut Vec<String>,
    server_only: &mut Vec<String>,
    has_changes: &mut bool,
    key: &str,
    current: Option<&str>,
    desired: Option<&str>,
) {
    match (current, desired) {
        (_, Some(_)) => {
            managed.push(format_diff_string(key, current, desired));
            if current != desired {
                *has_changes = true;
            }
        }
        (Some(cur), None) => {
            server_only.push(format!("    {key}: {cur}").dimmed().to_string());
        }
        (None, None) => {}
    }
}

fn collect_i64(
    managed: &mut Vec<String>,
    server_only: &mut Vec<String>,
    has_changes: &mut bool,
    key: &str,
    current: Option<i64>,
    desired: Option<i64>,
) {
    match (current, desired) {
        (_, Some(_)) => {
            managed.push(format_diff_i64(key, current, desired));
            if current != desired {
                *has_changes = true;
            }
        }
        (Some(cur), None) => {
            server_only.push(format!("    {key}: {cur}").dimmed().to_string());
        }
        (None, None) => {}
    }
}

fn collect_vec_string(
    managed: &mut Vec<String>,
    server_only: &mut Vec<String>,
    has_changes: &mut bool,
    key: &str,
    current: Option<&Vec<String>>,
    desired: Option<&Vec<String>>,
) {
    match (current, desired) {
        (_, Some(_)) => {
            managed.push(format_diff_vec_string(key, current, desired));
            if current != desired {
                *has_changes = true;
            }
        }
        (Some(cur), None) => {
            server_only.push(format!("    {key}: {cur:?}").dimmed().to_string());
        }
        (None, None) => {}
    }
}

fn collect_vec_events(
    managed: &mut Vec<String>,
    server_only: &mut Vec<String>,
    has_changes: &mut bool,
    key: &str,
    current: Option<&Vec<WebhookEvent>>,
    desired: Option<&Vec<WebhookEvent>>,
) {
    match (current, desired) {
        (Some(cur), Some(des)) => {
            managed.push(format_diff_vec_events(key, current, desired));
            let mut cur_sorted: Vec<&str> = cur.iter().map(event_to_str).collect();
            let mut des_sorted: Vec<&str> = des.iter().map(event_to_str).collect();
            cur_sorted.sort_unstable();
            des_sorted.sort_unstable();
            if cur_sorted != des_sorted {
                *has_changes = true;
            }
        }
        (None, Some(des)) => {
            managed.push(format_diff_vec_events(key, current, desired));
            if !des.is_empty() {
                *has_changes = true;
            }
        }
        (Some(cur), None) => {
            let strs: Vec<&str> = cur.iter().map(event_to_str).collect();
            server_only.push(format!("    {key}: {strs:?}").dimmed().to_string());
        }
        (None, None) => {}
    }
}

fn collect_trusted(
    managed: &mut Vec<String>,
    server_only: &mut Vec<String>,
    has_changes: &mut bool,
    key: &str,
    current: Option<&ModelTrustedConfigurationPatch>,
    desired: Option<&ModelTrustedConfigurationPatch>,
) {
    match (current, desired) {
        (_, Some(_)) => {
            managed.extend(format_diff_trusted(key, current, desired));
            if current != desired {
                *has_changes = true;
            }
        }
        (Some(cur), None) => {
            server_only.extend(format_trusted_server_only(key, cur));
        }
        (None, None) => {}
    }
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
    let current_strs: Option<Vec<&str>> = current.map(|events| {
        let mut sorted: Vec<&str> = events.iter().map(event_to_str).collect();
        sorted.sort_unstable();
        sorted
    });
    let desired_strs: Option<Vec<&str>> = desired.map(|events| {
        let mut sorted: Vec<&str> = events.iter().map(event_to_str).collect();
        sorted.sort_unstable();
        sorted
    });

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

fn event_to_str(event: &WebhookEvent) -> &str {
    event.as_ref()
}

fn format_diff_trusted(
    key: &str,
    current: Option<&ModelTrustedConfigurationPatch>,
    desired: Option<&ModelTrustedConfigurationPatch>,
) -> Vec<String> {
    match (current, desired) {
        (Some(cur), Some(des)) if cur == des => format_trusted_unchanged(key, cur),
        (None, Some(des)) => format_trusted_new(key, des),
        (Some(cur), Some(des)) => format_trusted_changed(key, cur, des),
        _ => vec![format!("    {key}: (none)")],
    }
}

fn format_trusted_server_only(key: &str, cur: &ModelTrustedConfigurationPatch) -> Vec<String> {
    vec![
        format!("    {key}:").dimmed().to_string(),
        format!("        network: {}", cur.network.unwrap_or(false))
            .dimmed()
            .to_string(),
        format!("        security: {}", cur.security.unwrap_or(false))
            .dimmed()
            .to_string(),
        format!("        volumes: {}", cur.volumes.unwrap_or(false))
            .dimmed()
            .to_string(),
    ]
}

fn format_trusted_unchanged(key: &str, cur: &ModelTrustedConfigurationPatch) -> Vec<String> {
    vec![
        format!("    {key}:"),
        format!("        network: {}", cur.network.unwrap_or(false)),
        format!("        security: {}", cur.security.unwrap_or(false)),
        format!("        volumes: {}", cur.volumes.unwrap_or(false)),
    ]
}

fn format_trusted_new(key: &str, des: &ModelTrustedConfigurationPatch) -> Vec<String> {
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

fn format_trusted_changed(
    key: &str,
    cur: &ModelTrustedConfigurationPatch,
    des: &ModelTrustedConfigurationPatch,
) -> Vec<String> {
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

fn config_events_to_strings(events: Option<&Vec<WebhookEvent>>) -> Vec<&str> {
    match events {
        Some(evts) => evts.iter().map(std::convert::AsRef::as_ref).collect(),
        None => Vec::new(),
    }
}

fn schema_events_to_strings(events: Option<&Vec<crate::schema::WebhookEvent>>) -> Vec<&str> {
    match events {
        Some(evts) => evts.iter().map(std::convert::AsRef::as_ref).collect(),
        None => Vec::new(),
    }
}

fn images_to_strings(images: Option<&Vec<String>>) -> Vec<&str> {
    match images {
        Some(imgs) => imgs.iter().map(String::as_str).collect(),
        None => Vec::new(),
    }
}

fn secrets_match(desired: &SecretConfig, current: &Secret) -> bool {
    let mut desired_events = config_events_to_strings(desired.events.as_ref());
    let mut current_events = schema_events_to_strings(current.events.as_ref());
    desired_events.sort_unstable();
    current_events.sort_unstable();
    let mut desired_images = images_to_strings(desired.images.as_ref());
    let mut current_images = images_to_strings(current.images.as_ref());
    desired_images.sort_unstable();
    current_images.sort_unstable();

    desired_events == current_events && desired_images == current_images
}

fn format_secret_diff(name: &str, desired: &SecretConfig, current: &Secret) -> Vec<String> {
    let mut diff_lines = Vec::new();

    let mut desired_events = config_events_to_strings(desired.events.as_ref());
    let mut current_events = schema_events_to_strings(current.events.as_ref());
    desired_events.sort_unstable();
    current_events.sort_unstable();

    if desired_events != current_events {
        diff_lines.push(format!(
            "    {}   {}.events: {:?}",
            "-".red(),
            name,
            current_events
        ));
        diff_lines.push(
            format!(
                "    {}   {}.events: {:?}",
                "+".green(),
                name,
                desired_events
            )
            .green()
            .to_string(),
        );
    }

    let mut desired_images = images_to_strings(desired.images.as_ref());
    let mut current_images = images_to_strings(current.images.as_ref());
    desired_images.sort_unstable();
    current_images.sort_unstable();

    if desired_images != current_images {
        diff_lines.push(format!(
            "    {}   {}.images: {:?}",
            "-".red(),
            name,
            current_images
        ));
        diff_lines.push(
            format!(
                "    {}   {}.images: {:?}",
                "+".green(),
                name,
                desired_images
            )
            .green()
            .to_string(),
        );
    }

    diff_lines
}

#[must_use]
pub fn plan_secrets(
    desired: &HashMap<String, SecretConfig>,
    current: &[Secret],
) -> SecretsPlanResult {
    let mut changes = Vec::new();
    let mut lines = vec![String::new(), "Secrets:".cyan().to_string()];

    let current_by_name: HashMap<&str, &Secret> = current
        .iter()
        .filter_map(|secret| secret.name.as_ref().map(|name| (name.as_str(), secret)))
        .collect();

    let mut sorted_desired: Vec<_> = desired.keys().collect();
    sorted_desired.sort();

    for name in sorted_desired {
        let desired_secret = &desired[name];

        if let Some(current_secret) = current_by_name.get(name.as_str()) {
            if secrets_match(desired_secret, current_secret) {
                lines.push(format!("    {name}: ***"));
            } else {
                let diff = format_secret_diff(name, desired_secret, current_secret);
                lines.extend(diff);
                changes.push(SecretChange::Update { name: name.clone() });
            }
        } else {
            lines.push(
                format!("    {}   {}: ***", "+".green(), name)
                    .green()
                    .to_string(),
            );
            changes.push(SecretChange::Create { name: name.clone() });
        }
    }

    let mut unmanaged: Vec<_> = current_by_name
        .keys()
        .filter(|name| !desired.contains_key(**name))
        .collect();
    unmanaged.sort();

    if !unmanaged.is_empty() {
        lines.push(String::new());
        lines.push("Server-only (not in config):".dimmed().to_string());
        for name in unmanaged {
            if let Some(secret) = current_by_name.get(name) {
                let events = schema_events_to_strings(secret.events.as_ref());
                lines.push(
                    format!("    {name}: *** (events: {events:?})")
                        .dimmed()
                        .to_string(),
                );
            }
        }
    }

    if desired.is_empty() && current.is_empty() {
        lines.push("    (no secrets configured)".dimmed().to_string());
    }

    let has_changes = !changes.is_empty();

    SecretsPlanResult {
        changes,
        has_changes,
        lines,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_secret_config(
        events: Option<Vec<WebhookEvent>>,
        images: Option<Vec<String>>,
    ) -> SecretConfig {
        SecretConfig {
            events,
            images,
            value: "encrypted".to_string(),
        }
    }

    fn make_secret(events: Option<Vec<WebhookEvent>>, images: Option<Vec<String>>) -> Secret {
        Secret {
            events,
            id: Some(1),
            images,
            name: Some("TEST".to_string()),
            note: None,
            org_id: None,
            repo_id: Some(1),
            value: None,
        }
    }

    #[test]
    fn secrets_match_with_same_events() {
        let desired = make_secret_config(Some(vec![WebhookEvent::Push, WebhookEvent::Tag]), None);
        let current = make_secret(Some(vec![WebhookEvent::Push, WebhookEvent::Tag]), None);
        assert!(secrets_match(&desired, &current));
    }

    #[test]
    fn secrets_match_with_different_events() {
        let desired = make_secret_config(Some(vec![WebhookEvent::Push, WebhookEvent::Tag]), None);
        let current = make_secret(Some(vec![WebhookEvent::Push]), None);
        assert!(!secrets_match(&desired, &current));
    }

    #[test]
    fn secrets_match_with_reordered_events() {
        let desired = make_secret_config(Some(vec![WebhookEvent::Tag, WebhookEvent::Push]), None);
        let current = make_secret(Some(vec![WebhookEvent::Push, WebhookEvent::Tag]), None);
        assert!(secrets_match(&desired, &current));
    }

    #[test]
    fn secrets_match_with_same_images() {
        let desired = make_secret_config(
            Some(vec![WebhookEvent::Push]),
            Some(vec!["alpine".to_string()]),
        );
        let current = make_secret(
            Some(vec![WebhookEvent::Push]),
            Some(vec!["alpine".to_string()]),
        );
        assert!(secrets_match(&desired, &current));
    }

    #[test]
    fn secrets_match_with_different_images() {
        let desired = make_secret_config(
            Some(vec![WebhookEvent::Push]),
            Some(vec!["alpine".to_string(), "ubuntu".to_string()]),
        );
        let current = make_secret(
            Some(vec![WebhookEvent::Push]),
            Some(vec!["alpine".to_string()]),
        );
        assert!(!secrets_match(&desired, &current));
    }

    #[test]
    fn secrets_match_with_none_events() {
        let desired = make_secret_config(None, None);
        let current = make_secret(None, None);
        assert!(secrets_match(&desired, &current));
    }

    #[test]
    fn secrets_match_desired_none_current_some() {
        let desired = make_secret_config(None, None);
        let current = make_secret(Some(vec![WebhookEvent::Push]), None);
        assert!(!secrets_match(&desired, &current));
    }
}
