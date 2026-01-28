use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;

use color_eyre::Result;
use color_eyre::eyre::eyre;

const REPO_PATCH_META: &[FieldMeta] = &[
    FieldMeta {
        description: "Allow deployment pipelines",
        example: "true",
        name: "allow_deploy",
    },
    FieldMeta {
        description: "Allow pull request pipelines",
        example: "true",
        name: "allow_pr",
    },
    FieldMeta {
        description: "Cancel running pipelines on new events",
        example: "[\"push\", \"pull_request\"]",
        name: "cancel_previous_pipeline_events",
    },
    FieldMeta {
        description: "Pipeline configuration path",
        example: "\".woodpecker/\"",
        name: "config_file",
    },
    FieldMeta {
        description: "Plugins receiving git credentials",
        example: "[\"plugin/git\"]",
        name: "netrc_trusted",
    },
    FieldMeta {
        description: "Approval mode for pipelines",
        example: "\"forks\"",
        name: "require_approval",
    },
    FieldMeta {
        description: "Pipeline timeout in minutes",
        example: "60",
        name: "timeout",
    },
    FieldMeta {
        description: "Repository visibility",
        example: "\"public\"",
        name: "visibility",
    },
];

const SECRET_META: &[FieldMeta] = &[
    FieldMeta {
        description: "Events when secret is available (required)",
        example: "[\"push\", \"tag\"]",
        name: "events",
    },
    FieldMeta {
        description: "Limit secret to specific images",
        example: "[\"alpine\"]",
        name: "images",
    },
    FieldMeta {
        description: "Secret value (plaintext or age-encrypted)",
        example: "\"plaintext or encrypted\"",
        name: "value",
    },
];

const TARGET_TYPES: &[(&str, &str)] = &[
    ("model.ApprovalMode", "ApprovalMode"),
    ("Repo", "Repo"),
    ("RepoPatch", "RepoPatch"),
    ("RepoVisibility", "RepoVisibility"),
    ("Secret", "Secret"),
    ("SecretPatch", "SecretPatch"),
    ("model.TrustedConfiguration", "TrustedConfiguration"),
    (
        "model.TrustedConfigurationPatch",
        "TrustedConfigurationPatch",
    ),
    ("WebhookEvent", "WebhookEvent"),
];

const TRUSTED_CONFIG_META: &[FieldMeta] = &[
    FieldMeta {
        description: "Allow network access",
        example: "false",
        name: "network",
    },
    FieldMeta {
        description: "Allow security escalation",
        example: "false",
        name: "security",
    },
    FieldMeta {
        description: "Allow volume mounting",
        example: "false",
        name: "volumes",
    },
];

#[derive(clap::Parser)]
#[command(name = "codegen")]
#[command(about = "Generate Rust types from Woodpecker API swagger.json")]
struct Cli;

struct FieldMeta {
    description: &'static str,
    example: &'static str,
    name: &'static str,
}

enum ParsedType {
    Array(Box<Self>),
    Boolean,
    Integer,
    Reference(String),
    String,
}

struct ParsedEnumVariant {
    rust_name: String,
    serde_name: String,
}

struct ParsedEnum {
    name: String,
    variants: Vec<ParsedEnumVariant>,
}

struct ParsedField {
    field_type: ParsedType,
    name: String,
}

struct ParsedStruct {
    fields: Vec<ParsedField>,
    name: String,
}

#[derive(serde::Deserialize)]
struct SwaggerDefinition {
    #[serde(rename = "enum")]
    enum_values: Option<Vec<serde_json::Value>>,
    #[serde(rename = "x-enum-varnames")]
    enum_varnames: Option<Vec<String>>,
    properties: Option<BTreeMap<String, SwaggerProperty>>,
}

#[derive(serde::Deserialize)]
struct SwaggerDoc {
    definitions: BTreeMap<String, SwaggerDefinition>,
}

#[derive(serde::Deserialize)]
struct SwaggerItems {
    #[serde(rename = "$ref")]
    ref_path: Option<String>,
    #[serde(rename = "type")]
    type_name: Option<String>,
}

#[derive(serde::Deserialize)]
struct SwaggerProperty {
    items: Option<SwaggerItems>,
    #[serde(rename = "$ref")]
    ref_path: Option<String>,
    #[serde(rename = "type")]
    type_name: Option<String>,
}

#[derive(serde::Deserialize)]
struct VersionResponse {
    version: String,
}

fn find_common_prefix(variants: &[String]) -> Option<String> {
    let first = variants.first()?;
    if variants.len() < 2 {
        return None;
    }

    let mut prefix_len = 0;

    for (char_idx, character) in first.char_indices() {
        let candidate_prefix: String = first.chars().take(char_idx + 1).collect();
        if variants
            .iter()
            .all(|variant| variant.starts_with(&candidate_prefix))
        {
            prefix_len = char_idx + character.len_utf8();
        } else {
            break;
        }
    }

    (prefix_len > 0 && prefix_len < first.len())
        .then(|| first.chars().take(prefix_len).collect::<String>())
}

fn get_woodpecker_server() -> Result<String> {
    std::env::var("WOODPECKER_SERVER")
        .map_err(|env_err| eyre!("Missing environment variable WOODPECKER_SERVER: {env_err}"))
}

fn fetch_version(http: &reqwest::blocking::Client, server: &str) -> Result<String> {
    let url = format!("{}/version", server.trim_end_matches('/'));

    let response = http.get(&url).send()?;

    if !response.status().is_success() {
        return Err(eyre!(
            "Failed to fetch version: status {}",
            response.status()
        ));
    }

    let version_response: VersionResponse = response.json()?;

    Ok(version_response.version)
}

fn fetch_swagger(http: &reqwest::blocking::Client, server: &str) -> Result<String> {
    let url = format!("{}/swagger/doc.json", server.trim_end_matches('/'));

    let response = http.get(&url).send()?;

    if !response.status().is_success() {
        return Err(eyre!(
            "Failed to fetch swagger: status {}",
            response.status()
        ));
    }

    let body = response.text()?;

    Ok(body)
}

fn parse_swagger(swagger_json: &str) -> Result<SwaggerDoc> {
    serde_json::from_str(swagger_json).map_err(|err| eyre!("Failed to parse swagger JSON: {err}"))
}

fn resolve_ref(ref_path: &str) -> String {
    let swagger_name = ref_path
        .strip_prefix("#/definitions/")
        .map_or(ref_path, |name| name);
    for (swagger, rust) in TARGET_TYPES {
        if *swagger == swagger_name {
            return rust.to_string();
        }
    }
    swagger_name.to_string()
}

fn parse_items_type(items: &SwaggerItems) -> ParsedType {
    match items.ref_path.as_ref() {
        Some(ref_path) => ParsedType::Reference(resolve_ref(ref_path)),
        None => match items.type_name.as_deref() {
            Some("integer") => ParsedType::Integer,
            Some("boolean") => ParsedType::Boolean,
            _ => ParsedType::String,
        },
    }
}

fn parse_property_type(prop: &SwaggerProperty) -> ParsedType {
    if let Some(ref_path) = &prop.ref_path {
        return ParsedType::Reference(resolve_ref(ref_path));
    }

    match prop.type_name.as_deref() {
        Some("integer") => ParsedType::Integer,
        Some("boolean") => ParsedType::Boolean,
        Some("array") => {
            let item_type = prop
                .items
                .as_ref()
                .map_or(ParsedType::String, parse_items_type);
            ParsedType::Array(Box::new(item_type))
        }
        _ => ParsedType::String,
    }
}

fn extract_enum(name: &str, def: &SwaggerDefinition) -> Option<ParsedEnum> {
    let enum_values = def.enum_values.as_ref()?;
    let raw_variants = def.enum_varnames.as_ref()?.clone();

    let prefix = find_common_prefix(&raw_variants);

    let mut variants: Vec<ParsedEnumVariant> = raw_variants
        .iter()
        .zip(enum_values.iter())
        .map(|(varname, value)| {
            let rust_name = match prefix.as_ref() {
                Some(pref) => match varname.strip_prefix(pref) {
                    Some(stripped) => stripped.to_string(),
                    None => varname.clone(),
                },
                None => varname.clone(),
            };
            let serde_name = match value.as_str() {
                Some(string) => string.to_string(),
                None => rust_name.to_lowercase(),
            };
            ParsedEnumVariant {
                rust_name,
                serde_name,
            }
        })
        .collect();

    variants.sort_by(|lhs, rhs| lhs.rust_name.cmp(&rhs.rust_name));

    Some(ParsedEnum {
        name: name.to_string(),
        variants,
    })
}

fn extract_struct(name: &str, def: &SwaggerDefinition) -> Option<ParsedStruct> {
    let properties = def.properties.as_ref()?;

    let fields = properties
        .iter()
        .map(|(field_name, prop)| ParsedField {
            field_type: parse_property_type(prop),
            name: field_name.clone(),
        })
        .collect();

    Some(ParsedStruct {
        fields,
        name: name.to_string(),
    })
}

fn extract_definitions(swagger: &SwaggerDoc) -> Result<(Vec<ParsedEnum>, Vec<ParsedStruct>)> {
    let mut enums = Vec::new();
    let mut structs = Vec::new();

    for (swagger_name, rust_name) in TARGET_TYPES {
        let def = swagger
            .definitions
            .get(*swagger_name)
            .ok_or_else(|| eyre!("Definition not found: {swagger_name}"))?;

        if let Some(parsed) = extract_enum(rust_name, def) {
            enums.push(parsed);
        } else if let Some(parsed) = extract_struct(rust_name, def) {
            structs.push(parsed);
        } else {
            return Err(eyre!(
                "Definition {swagger_name} is neither enum nor struct"
            ));
        }
    }

    Ok((enums, structs))
}

fn parsed_type_to_rust(parsed_type: &ParsedType) -> String {
    match parsed_type {
        ParsedType::Array(inner) => format!("Vec<{}>", parsed_type_to_rust(inner)),
        ParsedType::Boolean => "bool".to_string(),
        ParsedType::Integer => "i64".to_string(),
        ParsedType::Reference(name) => name.clone(),
        ParsedType::String => "String".to_string(),
    }
}

fn snake_to_pascal_case(snake: &str) -> String {
    snake
        .split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().chain(chars).collect(),
                None => String::new(),
            }
        })
        .collect()
}

fn write_header(code: &mut String, version: &str, server: &str) -> Result<()> {
    let timestamp = chrono::Utc::now().format("%Y-%m-%d %H:%M:%S UTC");
    write!(
        code,
        r#"// Auto-generated from Woodpecker API swagger.json
// API version: {version}
// Source: {server}/swagger/doc.json
// Generated: {timestamp}
//
// Do not edit manually. Run `cargo run --bin codegen` to regenerate.

use serde::{{Deserialize, Serialize}};
use strum::AsRefStr;

pub const API_VERSION: &str = "{version}";
"#
    )
    .map_err(|err| eyre!("Failed to write header: {err}"))
}

fn write_enum(code: &mut String, parsed_enum: &ParsedEnum) -> Result<()> {
    code.push('\n');
    code.push_str("#[derive(Debug, Clone, AsRefStr, Deserialize, Serialize)]\n");
    writeln!(code, "pub enum {} {{", parsed_enum.name)
        .map_err(|err| eyre!("Failed to write enum: {err}"))?;
    for variant in &parsed_enum.variants {
        let pascal_variant = snake_to_pascal_case(&variant.rust_name);
        writeln!(
            code,
            "    #[serde(rename = \"{}\")]\n    #[strum(serialize = \"{}\")]",
            variant.serde_name, variant.serde_name
        )
        .map_err(|err| eyre!("Failed to write attrs: {err}"))?;
        writeln!(code, "    {pascal_variant},")
            .map_err(|err| eyre!("Failed to write enum variant: {err}"))?;
    }
    code.push_str("}\n");

    Ok(())
}

fn write_enum_names_const(code: &mut String, parsed_enum: &ParsedEnum) -> Result<()> {
    let const_name = pascal_to_screaming_snake(&parsed_enum.name);
    code.push('\n');
    writeln!(code, "pub const {const_name}_NAMES: &[&str] = &[")
        .map_err(|err| eyre!("Failed to write const: {err}"))?;
    for variant in &parsed_enum.variants {
        writeln!(code, "    \"{}\",", variant.serde_name)
            .map_err(|err| eyre!("Failed to write variant name: {err}"))?;
    }
    code.push_str("];\n");
    Ok(())
}

fn pascal_to_screaming_snake(pascal: &str) -> String {
    let mut result = String::new();
    for (idx, character) in pascal.chars().enumerate() {
        if character.is_uppercase() && idx > 0 {
            result.push('_');
        }
        result.push(character.to_ascii_uppercase());
    }
    result
}

fn write_struct(code: &mut String, parsed_struct: &ParsedStruct) -> Result<()> {
    code.push('\n');
    code.push_str("#[derive(Debug, Clone, Deserialize, Serialize)]\n");
    writeln!(code, "pub struct {} {{", parsed_struct.name)
        .map_err(|err| eyre!("Failed to write struct: {err}"))?;
    for field in &parsed_struct.fields {
        let rust_type = parsed_type_to_rust(&field.field_type);
        code.push_str("    #[serde(skip_serializing_if = \"Option::is_none\")]\n");
        writeln!(code, "    pub {}: Option<{rust_type}>,", field.name)
            .map_err(|err| eyre!("Failed to write struct field: {err}"))?;
    }
    code.push_str("}\n");
    Ok(())
}

fn collect_enum_values(enums: &[ParsedEnum], name: &str) -> String {
    match enums.iter().find(|parsed| parsed.name == name) {
        Some(parsed) => parsed
            .variants
            .iter()
            .map(|variant| variant.serde_name.as_str())
            .collect::<Vec<_>>()
            .join(", "),
        None => String::new(),
    }
}

fn write_field_line(help: &mut String, field: &FieldMeta) -> Result<()> {
    let column_width: usize = 34;
    let padding = column_width.saturating_sub(field.name.len() + field.example.len() + 3);
    writeln!(
        help,
        "{} = {}{:padding$}# {}",
        field.name, field.example, "", field.description
    )
    .map_err(|err| eyre!("Failed to write field line: {err}"))
}

fn generate_settings_help(enums: &[ParsedEnum]) -> Result<String> {
    let approval_modes = collect_enum_values(enums, "ApprovalMode");
    let visibilities = collect_enum_values(enums, "RepoVisibility");
    let events = collect_enum_values(enums, "WebhookEvent");

    let mut help = String::from("Available settings for woodpecker-settings.toml:\n\n");

    help.push_str("[repo]\n");
    help.push_str("full_name = \"owner/repo\"         # Repository full name (required)\n\n");

    help.push_str("[settings]\n");
    for field in REPO_PATCH_META {
        write_field_line(&mut help, field)?;
    }

    write!(help, "\n# require_approval values: {approval_modes}\n")
        .map_err(|err| eyre!("Failed to write help: {err}"))?;
    writeln!(help, "# visibility values: {visibilities}")
        .map_err(|err| eyre!("Failed to write help: {err}"))?;
    writeln!(help, "# cancel_previous_pipeline_events values: {events}")
        .map_err(|err| eyre!("Failed to write help: {err}"))?;

    help.push_str("\n[settings.trusted]               # Requires admin privileges\n");
    for field in TRUSTED_CONFIG_META {
        write_field_line(&mut help, field)?;
    }

    help.push_str("\n[secrets.MY_SECRET]              # Secret name becomes the key\n");
    for field in SECRET_META {
        write_field_line(&mut help, field)?;
    }
    write!(help, "\n# events values: {events}\n")
        .map_err(|err| eyre!("Failed to write help: {err}"))?;

    Ok(help)
}

fn write_settings_help(code: &mut String, enums: &[ParsedEnum]) -> Result<()> {
    let help = generate_settings_help(enums)?;
    code.push('\n');
    writeln!(code, "pub const SETTINGS_HELP: &str = r#\"{help}\"#;")
        .map_err(|err| eyre!("Failed to write settings help: {err}"))
}

fn generate_rust_code(
    enums: &[ParsedEnum],
    structs: &[ParsedStruct],
    version: &str,
    server: &str,
) -> Result<String> {
    let mut code = String::new();

    write_header(&mut code, version, server)?;

    if let Some(webhook_event) = enums.iter().find(|parsed| parsed.name == "WebhookEvent") {
        write_enum_names_const(&mut code, webhook_event)?;
    }

    write_settings_help(&mut code, enums)?;

    for parsed_enum in enums {
        write_enum(&mut code, parsed_enum)?;
    }

    for parsed_struct in structs {
        write_struct(&mut code, parsed_struct)?;
    }

    Ok(code)
}

fn get_output_path() -> PathBuf {
    let manifest_dir = match std::env::var("CARGO_MANIFEST_DIR") {
        Ok(dir) => dir,
        Err(_env_err) => ".".to_string(),
    };
    PathBuf::from(manifest_dir).join("src").join("schema.rs")
}

fn write_schema(code: &str, path: &PathBuf) -> Result<()> {
    let mut file = std::fs::File::create(path)
        .map_err(|err| eyre!("Failed to create {}: {err}", path.display()))?;

    file.write_all(code.as_bytes())
        .map_err(|err| eyre!("Failed to write {}: {err}", path.display()))?;

    Ok(())
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let _cli = <Cli as clap::Parser>::parse();

    let server = get_woodpecker_server()?;
    let http = reqwest::blocking::Client::new();

    let version = fetch_version(&http, &server)?;
    println!("Server version: {version}");

    let swagger_json = fetch_swagger(&http, &server)?;
    println!("Swagger document: {} bytes", swagger_json.len());

    let swagger = parse_swagger(&swagger_json)?;
    println!("Definitions found: {}", swagger.definitions.len());

    let (enums, structs) = extract_definitions(&swagger)?;

    println!("\nParsed enums:");
    for parsed_enum in &enums {
        println!(
            "  {} ({} variants)",
            parsed_enum.name,
            parsed_enum.variants.len()
        );
        for variant in &parsed_enum.variants {
            println!("    - {} -> \"{}\"", variant.rust_name, variant.serde_name);
        }
    }

    println!("\nParsed structs:");
    for parsed_struct in &structs {
        println!(
            "  {} ({} fields)",
            parsed_struct.name,
            parsed_struct.fields.len()
        );
        for field in &parsed_struct.fields {
            let type_str = parsed_type_to_rust(&field.field_type);
            println!("    - {}: {type_str}", field.name);
        }
    }

    let code = generate_rust_code(&enums, &structs, &version, &server)?;
    let output_path = get_output_path();

    write_schema(&code, &output_path)?;
    println!("\nGenerated: {}", output_path.display());

    Ok(())
}
