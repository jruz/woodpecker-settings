use std::collections::HashMap;
use std::path::Path;

use color_eyre::eyre::{Result, WrapErr as _, eyre};

use crate::schema::{RepoPatch, WebhookEvent};

const SETTINGS_SCHEMA: &str = include_str!("settings-schema.yaml");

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
    serde_yml::from_str(SETTINGS_SCHEMA).wrap_err("embedded schema is invalid YAML")
}

fn expected_yaml_type(schema_type: &str) -> &'static str {
    match schema_type {
        "bool" => "boolean",
        "i64" => "number",
        "String" => "string",
        other if other.starts_with("Vec<") => "sequence",
        _ => "mapping",
    }
}

fn actual_yaml_type(value: &serde_yml::Value) -> &'static str {
    match value {
        serde_yml::Value::Null => "null",
        serde_yml::Value::Bool(_) => "boolean",
        serde_yml::Value::Number(_) => "number",
        serde_yml::Value::String(_) => "string",
        serde_yml::Value::Sequence(_) => "sequence",
        serde_yml::Value::Mapping(_) => "mapping",
        serde_yml::Value::Tagged(_) => "tagged",
    }
}

pub fn validate_settings(settings: &serde_yml::Value, schema: &Schema) -> Result<()> {
    let settings_mapping = settings
        .as_mapping()
        .ok_or_else(|| eyre!("'settings' must be a mapping"))?;

    let repo_schema = schema
        .get("Repo")
        .ok_or_else(|| eyre!("schema missing Repo type"))?;

    for (key, field_value) in settings_mapping {
        let field_name = key
            .as_str()
            .ok_or_else(|| eyre!("settings key must be a string"))?;
        if let Some(field_schema) = repo_schema.get(field_name) {
            validate_field(field_name, field_value, field_schema, schema)?;
        }
    }

    Ok(())
}

fn validate_field(
    field_name: &str,
    value: &serde_yml::Value,
    field_schema: &SchemaField,
    schema: &Schema,
) -> Result<()> {
    let expected = expected_yaml_type(&field_schema.field_type);
    let actual = actual_yaml_type(value);

    if expected != actual {
        return Err(build_type_error(
            field_name,
            expected,
            actual,
            &field_schema.field_type,
            schema,
        ));
    }

    if expected == "mapping" {
        validate_nested_mapping(field_name, value, &field_schema.field_type, schema)?;
    }

    Ok(())
}

fn validate_nested_mapping(
    field_name: &str,
    value: &serde_yml::Value,
    type_name: &str,
    schema: &Schema,
) -> Result<()> {
    let mapping = value
        .as_mapping()
        .ok_or_else(|| eyre!("'{field_name}' must be a mapping"))?;

    let Some(type_schema) = schema.get(type_name) else {
        return Err(eyre!(
            "schema missing type '{type_name}' for field '{field_name}'"
        ));
    };

    for (key, nested_value) in mapping {
        let nested_field = key
            .as_str()
            .ok_or_else(|| eyre!("key in '{field_name}' must be a string"))?;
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
    if expected != "mapping" {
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
            format!("    {nested_field}: {value}")
        })
        .collect();

    format!(
        "\n\nExpected format:\n  settings:\n    {field_name}:\n{}",
        field_lines.join("\n")
    )
}

pub fn load_config_raw(path: &Path) -> Result<serde_yml::Value> {
    let content = std::fs::read_to_string(path)
        .wrap_err_with(|| format!("failed to read config file {}", path.display()))?;

    let value: serde_yml::Value = serde_yml::from_str(&content)
        .wrap_err_with(|| format!("failed to parse config file {}", path.display()))?;

    Ok(value)
}

pub fn load_config(path: &Path) -> Result<Config> {
    let content = std::fs::read_to_string(path)
        .wrap_err_with(|| format!("failed to read config file {}", path.display()))?;

    let raw: serde_yml::Value = serde_yml::from_str(&content)
        .wrap_err_with(|| format!("failed to parse config file {}", path.display()))?;

    if let Some(settings) = raw.get("settings") {
        let schema = load_schema()?;
        validate_settings(settings, &schema)?;
    }

    let config: Config = serde_yml::from_str(&content)
        .wrap_err_with(|| format!("failed to parse config file {}", path.display()))?;

    Ok(config)
}
