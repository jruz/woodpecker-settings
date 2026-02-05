use std::collections::HashMap;
use std::path::Path;

use color_eyre::eyre::{Result, WrapErr as _, eyre};

use crate::schema::{RepoPatch, WebhookEvent};

const SETTINGS_SCHEMA: &str = include_str!("settings-schema.toml");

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

pub type Settings = RepoPatch;

#[derive(Debug, serde::Deserialize)]
pub struct SchemaField {
    #[serde(default)]
    pub default: Option<String>,
    #[serde(rename = "type")]
    pub field_type: String,
    #[serde(default)]
    pub values: Option<Vec<String>>,
}

pub type Schema = HashMap<String, HashMap<String, SchemaField>>;

pub fn load_schema() -> Result<Schema> {
    toml::from_str(SETTINGS_SCHEMA).wrap_err("embedded schema is invalid TOML")
}

fn expected_toml_type(schema_type: &str) -> &'static str {
    match schema_type {
        "bool" => "boolean",
        "i64" => "integer",
        "String" => "string",
        other if other.starts_with("Vec<") => "array",
        _ => "table",
    }
}

fn actual_toml_type(value: &toml::Value) -> &'static str {
    match value {
        toml::Value::Boolean(_) => "boolean",
        toml::Value::Integer(_) => "integer",
        toml::Value::Float(_) => "float",
        toml::Value::String(_) => "string",
        toml::Value::Array(_) => "array",
        toml::Value::Table(_) => "table",
        toml::Value::Datetime(_) => "datetime",
    }
}

pub fn validate_settings(settings: &toml::Value, schema: &Schema) -> Result<()> {
    let settings_table = settings
        .as_table()
        .ok_or_else(|| eyre!("[settings] must be a table"))?;

    let repo_schema = schema
        .get("Repo")
        .ok_or_else(|| eyre!("schema missing Repo type"))?;

    for (field_name, field_value) in settings_table {
        if let Some(field_schema) = repo_schema.get(field_name) {
            validate_field(field_name, field_value, field_schema, schema)?;
        }
    }

    Ok(())
}

fn validate_field(
    field_name: &str,
    value: &toml::Value,
    field_schema: &SchemaField,
    schema: &Schema,
) -> Result<()> {
    let expected = expected_toml_type(&field_schema.field_type);
    let actual = actual_toml_type(value);

    if expected != actual {
        return Err(build_type_error(
            field_name,
            expected,
            actual,
            &field_schema.field_type,
            schema,
        ));
    }

    if expected == "table" {
        validate_nested_table(field_name, value, &field_schema.field_type, schema)?;
    }

    Ok(())
}

fn validate_nested_table(
    field_name: &str,
    value: &toml::Value,
    type_name: &str,
    schema: &Schema,
) -> Result<()> {
    let table = value
        .as_table()
        .ok_or_else(|| eyre!("'{field_name}' must be a table"))?;

    let Some(type_schema) = schema.get(type_name) else {
        return Err(eyre!(
            "schema missing type '{type_name}' for field '{field_name}'"
        ));
    };

    for (nested_field, nested_value) in table {
        if let Some(nested_schema) = type_schema.get(nested_field) {
            validate_field(
                &format!("{field_name}.{nested_field}"),
                nested_value,
                nested_schema,
                schema,
            )?;
        }
    }

    Ok(())
}

fn build_type_error(
    field_name: &str,
    expected: &str,
    actual: &str,
    type_name: &str,
    schema: &Schema,
) -> color_eyre::eyre::Error {
    let example = build_example_format(field_name, expected, type_name, schema);
    let hint = "\nRun 'woodpecker-settings --list-settings' for available options.";

    eyre!("'{field_name}' expects {expected}, got {actual}{example}{hint}")
}

fn build_example_format(
    field_name: &str,
    expected: &str,
    type_name: &str,
    schema: &Schema,
) -> String {
    if expected != "table" {
        return String::new();
    }

    let Some(type_schema) = schema.get(type_name) else {
        return String::new();
    };

    let mut fields: Vec<_> = type_schema.iter().collect();
    fields.sort_by_key(|(name, _)| *name);

    let field_lines: Vec<String> = fields
        .into_iter()
        .map(|(nested_field, nested_schema)| {
            let value = nested_schema
                .default
                .as_deref()
                .map_or("<value>", |val| val);
            format!("  {nested_field} = {value}")
        })
        .collect();

    format!(
        "\n\nExpected format:\n  [settings.{field_name}]\n{}",
        field_lines.join("\n")
    )
}

pub fn load_config_raw(path: &Path) -> Result<toml::Value> {
    let content = std::fs::read_to_string(path)
        .wrap_err_with(|| format!("failed to read config file {}", path.display()))?;

    let value: toml::Value = toml::from_str(&content)
        .wrap_err_with(|| format!("failed to parse config file {}", path.display()))?;

    Ok(value)
}

pub fn load_config(path: &Path) -> Result<Config> {
    let content = std::fs::read_to_string(path)
        .wrap_err_with(|| format!("failed to read config file {}", path.display()))?;

    let raw: toml::Value = toml::from_str(&content)
        .wrap_err_with(|| format!("failed to parse config file {}", path.display()))?;

    if let Some(settings) = raw.get("settings") {
        let schema = load_schema()?;
        validate_settings(settings, &schema)?;
    }

    let config: Config = toml::from_str(&content)
        .wrap_err_with(|| format!("failed to parse config file {}", path.display()))?;

    Ok(config)
}
