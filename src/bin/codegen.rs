use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;

use color_eyre::Result;
use color_eyre::eyre::eyre;

const TARGET_TYPES: &[&str] = &[
    "ApprovalMode",
    "Repo",
    "RepoPatch",
    "Secret",
    "SecretPatch",
    "TrustedConfiguration",
    "TrustedConfigurationPatch",
    "WebhookEvent",
];

#[derive(clap::Parser)]
#[command(name = "codegen")]
#[command(about = "Generate Rust types from Woodpecker API swagger.json")]
struct Cli;

enum ParsedType {
    Array(Box<Self>),
    Boolean,
    Integer,
    Reference(String),
    String,
}

struct ParsedEnum {
    name: String,
    variants: Vec<String>,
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
    enum_values: Option<Vec<String>>,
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

fn get_woodpecker_server() -> Result<String> {
    std::env::var("WOODPECKER_SERVER")
        .map_err(|_env_err| eyre!("Missing environment variable: WOODPECKER_SERVER"))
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

fn resolve_ref(ref_path: &str) -> &str {
    ref_path
        .strip_prefix("#/definitions/")
        .map_or(ref_path, |name| name)
}

fn parse_items_type(items: &SwaggerItems) -> ParsedType {
    items.ref_path.as_ref().map_or_else(
        || match items.type_name.as_deref() {
            Some("integer") => ParsedType::Integer,
            Some("boolean") => ParsedType::Boolean,
            _ => ParsedType::String,
        },
        |ref_path| ParsedType::Reference(resolve_ref(ref_path).to_string()),
    )
}

fn parse_property_type(prop: &SwaggerProperty) -> ParsedType {
    if let Some(ref_path) = &prop.ref_path {
        return ParsedType::Reference(resolve_ref(ref_path).to_string());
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

    let variants = def
        .enum_varnames
        .as_ref()
        .map_or_else(|| enum_values.clone(), Clone::clone);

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

    for target in TARGET_TYPES {
        let def = swagger
            .definitions
            .get(*target)
            .ok_or_else(|| eyre!("Definition not found: {target}"))?;

        if let Some(parsed) = extract_enum(target, def) {
            enums.push(parsed);
        } else if let Some(parsed) = extract_struct(target, def) {
            structs.push(parsed);
        } else {
            return Err(eyre!("Definition {target} is neither enum nor struct"));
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
            chars.next().map_or_else(String::new, |first| {
                first.to_uppercase().chain(chars).collect()
            })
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

pub const API_VERSION: &str = "{version}";
"#
    )
    .map_err(|err| eyre!("Failed to write header: {err}"))
}

fn write_enum(code: &mut String, parsed_enum: &ParsedEnum) -> Result<()> {
    code.push('\n');
    code.push_str("#[derive(Debug, Clone, Deserialize, Serialize)]\n");
    code.push_str("#[serde(rename_all = \"snake_case\")]\n");
    writeln!(code, "pub enum {} {{", parsed_enum.name)
        .map_err(|err| eyre!("Failed to write enum: {err}"))?;
    for variant in &parsed_enum.variants {
        let pascal_variant = snake_to_pascal_case(variant);
        writeln!(code, "    {pascal_variant},")
            .map_err(|err| eyre!("Failed to write enum variant: {err}"))?;
    }
    code.push_str("}\n");
    Ok(())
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

fn generate_rust_code(
    enums: &[ParsedEnum],
    structs: &[ParsedStruct],
    version: &str,
    server: &str,
) -> Result<String> {
    let mut code = String::new();

    write_header(&mut code, version, server)?;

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
            println!("    - {variant}");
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
