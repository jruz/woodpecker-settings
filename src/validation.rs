use color_eyre::eyre::{Result, eyre};

use crate::config::Config;
use crate::schema::WEBHOOK_EVENT_NAMES;

fn format_events_hint() -> String {
    WEBHOOK_EVENT_NAMES
        .iter()
        .map(|event| format!("\"{event}\""))
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn validate_config(config: &Config) -> Result<()> {
    let mut secrets: Vec<_> = config.secrets.iter().collect();
    secrets.sort_by_key(|(name, _)| *name);

    for (name, secret) in secrets {
        match &secret.events {
            None => {
                return Err(eyre!(
                    "Secret '{}' is missing required 'events' field.\n\
                     Add events to specify when the secret is available:\n\n\
                     secrets:\n\
                     \x20 {}:\n\
                     \x20   value: \"...\"\n\
                     \x20   events:\n\
                     \x20     - push\n\n\
                     Available events: {}",
                    name,
                    name,
                    format_events_hint()
                ));
            }
            Some(events) if events.is_empty() => {
                return Err(eyre!(
                    "Secret '{}' has empty 'events' field.\n\
                     At least one event is required:\n\n\
                     secrets:\n\
                     \x20 {}:\n\
                     \x20   value: \"...\"\n\
                     \x20   events:\n\
                     \x20     - push\n\n\
                     Available events: {}",
                    name,
                    name,
                    format_events_hint()
                ));
            }
            Some(_) => {}
        }
    }

    Ok(())
}
