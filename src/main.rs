mod api;
mod config;
mod crypto;
mod git;
mod init;
mod plan;
mod schema;
mod secrets_edit;
mod validation;

use std::path::Path;

use color_eyre::Result;
use color_eyre::eyre::eyre;
use colored::Colorize as _;

const CONFIG_FILE: &str = "woodpecker-settings.toml";

const SECRETS_HELP: &str = r#"
Secrets are encrypted with age and stored in woodpecker-settings.toml.

Setup:
  1. Create an age key: age-keygen -o ~/.config/sops/age/keys.txt
  2. Add secrets using 'secrets set' or 'secrets edit'
  3. Run 'plan' to preview or 'apply' to sync secrets to Woodpecker

Examples:
  secrets set MY_TOKEN "ghp_xxxx"    Add or update a secret
  secrets edit                       Edit all secrets in $EDITOR

Environment variables:
  SOPS_AGE_KEY       Age secret key (takes precedence over key file)
  SOPS_AGE_KEY_FILE  Path to age key file (default: ~/.config/sops/age/keys.txt)
  EDITOR             Editor for 'secrets edit' (default: vi)

Config format:
  [secrets.MY_SECRET]
  value = "-----BEGIN AGE ENCRYPTED FILE-----..."
  events = ["push", "tag"]   # required
  images = ["alpine"]        # optional
"#;

#[derive(clap::Parser)]
#[command(name = "woodpecker-settings")]
#[command(about = "Apply declarative settings to Woodpecker CI repositories")]
#[command(after_help = build_after_help())]
struct Cli {
    #[arg(long, help = "Compare embedded API version with live server")]
    check_version: bool,

    #[command(subcommand)]
    command: Option<Command>,

    #[arg(long, help = "Show available settings")]
    list_settings: bool,

    #[arg(long, help = "Show age public key for encrypting secrets")]
    show_age_pubkey: bool,
}

#[derive(clap::Subcommand)]
enum Command {
    #[command(about = "Apply settings from configuration file")]
    Apply,

    #[command(about = "Initialize config from current Woodpecker settings")]
    Init,

    #[command(about = "Show planned changes without applying")]
    Plan,

    #[command(about = "Manage repository secrets", after_help = SECRETS_HELP)]
    Secrets {
        #[command(subcommand)]
        action: SecretsAction,
    },
}

#[derive(clap::Subcommand)]
enum SecretsAction {
    #[command(about = "Edit secrets in $EDITOR")]
    Edit,

    #[command(about = "Set a secret value (encrypts and saves to config)")]
    Set {
        #[arg(help = "Secret name")]
        name: String,

        #[arg(help = "Secret value (will be encrypted)")]
        value: String,
    },
}

struct InitResult {
    repo_name: String,
}

struct PlanOutput {
    has_changes: bool,
    lines: Vec<String>,
    repo_name: String,
}

struct ApplyOutput {
    has_changes: bool,
    lines: Vec<String>,
    repo_name: String,
}

fn build_after_help() -> String {
    format!("Built for Woodpecker API v{}", schema::API_VERSION)
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let cli = <Cli as clap::Parser>::parse();

    if cli.list_settings {
        println!("{}", config::settings_help());
        return Ok(());
    }

    if cli.check_version {
        let embedded_version = schema::API_VERSION;
        let server_version = api::get_server_version()?;

        println!("Built for: {embedded_version}");
        println!("Server:    {server_version}");

        if embedded_version != server_version {
            println!();
            println!("Run `just codegen` to update");
        }
        return Ok(());
    }

    if cli.show_age_pubkey {
        let identity = crypto::load_identity()?;
        println!("{}", crypto::get_public_key(&identity));
        return Ok(());
    }

    let config_path = Path::new(CONFIG_FILE);

    match cli.command {
        Some(Command::Init) => {
            println!("Initializing {CONFIG_FILE}...");
            let result = run_init(config_path)?;
            println!("Created {CONFIG_FILE} for {}", result.repo_name);
        }
        Some(Command::Plan) => {
            let output = run_plan(config_path)?;
            println!("Fetching repository: {}", output.repo_name);
            for line in &output.lines {
                println!("{line}");
            }
            println!();
            if output.has_changes {
                println!("{}", "Run 'apply' to apply these changes".yellow());
            } else {
                println!(
                    "{}",
                    "No changes needed. Configuration is up to date.".green()
                );
            }
        }
        Some(Command::Apply) => {
            let output = run_apply(config_path)?;
            println!("Fetching repository: {}", output.repo_name);
            for line in &output.lines {
                println!("{line}");
            }
            println!();
            if output.has_changes {
                println!("{}", "Applying changes...".cyan().bold());
                println!("{}", "Settings applied successfully".green());
            } else {
                println!(
                    "{}",
                    "No changes needed. Configuration is up to date.".green()
                );
            }
        }
        Some(Command::Secrets { action }) => match action {
            SecretsAction::Edit => {
                let result = secrets_edit::run(config_path)?;
                println!(
                    "{}",
                    format!("Updated {} secret(s)", result.updated_count).green()
                );
            }
            SecretsAction::Set { name, value } => {
                let result = secrets_edit::set(config_path, &name, &value)?;
                let verb = if result.created { "Created" } else { "Updated" };
                println!("{}", format!("{verb} secret '{}'", result.name).green());
            }
        },
        None => {
            println!("No command specified. Use --help for usage information.");
        }
    }

    Ok(())
}

fn run_init(config_path: &Path) -> Result<InitResult> {
    let repo_name = init::run(config_path)?;
    Ok(InitResult { repo_name })
}

fn run_plan(config_path: &Path) -> Result<PlanOutput> {
    let cfg = config::load_config(config_path)?;
    validation::validate_config(&cfg)?;
    let client = api::new_client()?;
    let repo = api::get_repo(&client, &cfg.repo.name)?;
    let repo_id = repo
        .id
        .ok_or_else(|| eyre!("Repository response missing required field: id"))?;
    let current_settings = api::repo_to_settings(&repo);
    let settings_result = plan::plan_settings(&cfg.settings, &current_settings);

    let current_secrets = api::get_secrets(&client, repo_id)?;
    let secrets_result = plan::plan_secrets(&cfg.secrets, &current_secrets);

    let mut lines = settings_result.lines;
    lines.extend(secrets_result.lines);

    let has_changes = settings_result.has_changes || secrets_result.has_changes;

    Ok(PlanOutput {
        has_changes,
        lines,
        repo_name: cfg.repo.name,
    })
}

fn run_apply(config_path: &Path) -> Result<ApplyOutput> {
    let cfg = config::load_config(config_path)?;
    validation::validate_config(&cfg)?;
    let client = api::new_client()?;
    let repo = api::get_repo(&client, &cfg.repo.name)?;
    let repo_id = repo
        .id
        .ok_or_else(|| eyre!("Repository response missing required field: id"))?;

    let current_settings = api::repo_to_settings(&repo);
    let settings_result = plan::plan_settings(&cfg.settings, &current_settings);

    let current_secrets = api::get_secrets(&client, repo_id)?;
    let secrets_result = plan::plan_secrets(&cfg.secrets, &current_secrets);

    if settings_result.has_changes {
        let patch = api::settings_to_patch(&cfg.settings);
        api::update_repo(&client, repo_id, &patch)?;
    }

    if secrets_result.has_changes {
        let identity = crypto::load_identity()?;
        apply_secrets(
            &client,
            repo_id,
            &cfg.secrets,
            &secrets_result.changes,
            &identity,
        )?;
    }

    let mut lines = settings_result.lines;
    lines.extend(secrets_result.lines);

    let has_changes = settings_result.has_changes || secrets_result.has_changes;

    Ok(ApplyOutput {
        has_changes,
        lines,
        repo_name: cfg.repo.name,
    })
}

fn apply_secrets(
    client: &api::Client,
    repo_id: i64,
    secrets: &std::collections::HashMap<String, config::SecretConfig>,
    changes: &[plan::SecretChange],
    identity: &age::x25519::Identity,
) -> Result<()> {
    for change in changes {
        match change {
            plan::SecretChange::Create { name } | plan::SecretChange::Update { name } => {
                if let Some(secret_config) = secrets.get(name) {
                    let decrypted_value = if crypto::is_encrypted(&secret_config.value) {
                        crypto::decrypt_value(&secret_config.value, identity)?
                    } else {
                        secret_config.value.clone()
                    };

                    let patch = schema::SecretPatch {
                        events: secret_config
                            .events
                            .as_ref()
                            .map(|events| events.iter().map(config_event_to_schema).collect()),
                        images: secret_config.images.clone(),
                        name: Some(name.clone()),
                        note: None,
                        value: Some(decrypted_value),
                    };

                    match change {
                        plan::SecretChange::Create { .. } => {
                            api::create_secret(client, repo_id, &patch)?;
                        }
                        plan::SecretChange::Update { .. } => {
                            api::update_secret(client, repo_id, name, &patch)?;
                        }
                    }
                }
            }
        }
    }

    Ok(())
}

fn config_event_to_schema(event: &config::WebhookEvent) -> schema::WebhookEvent {
    match event {
        config::WebhookEvent::Cron => schema::WebhookEvent::Cron,
        config::WebhookEvent::Deployment => schema::WebhookEvent::Deploy,
        config::WebhookEvent::Manual => schema::WebhookEvent::Manual,
        config::WebhookEvent::PullRequest => schema::WebhookEvent::Pull,
        config::WebhookEvent::PullRequestClosed => schema::WebhookEvent::PullClosed,
        config::WebhookEvent::PullRequestMetadata => schema::WebhookEvent::PullMetadata,
        config::WebhookEvent::Push => schema::WebhookEvent::Push,
        config::WebhookEvent::Release => schema::WebhookEvent::Release,
        config::WebhookEvent::Tag => schema::WebhookEvent::Tag,
    }
}
