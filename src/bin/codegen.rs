use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;
use std::path::PathBuf;

use color_eyre::Result;
use color_eyre::eyre::eyre;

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
    #[serde(rename = "enum")]
    enum_values: Option<Vec<serde_json::Value>>,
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

fn parse_swagger(swagger_json: &str) -> Result<SwaggerDoc> {
    serde_json::from_str(swagger_json).map_err(|err| eyre!("Failed to parse swagger JSON: {err}"))
}

fn sanitize_name(name: &str) -> String {
    name.split(|char: char| !char.is_alphanumeric())
        .filter(|part| !part.is_empty())
        .map(snake_to_pascal_case)
        .collect()
}

fn resolve_ref(ref_path: &str) -> String {
    let swagger_name = match ref_path.strip_prefix("#/definitions/") {
        Some(stripped) => stripped,
        None => ref_path,
    };
    sanitize_name(swagger_name)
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

fn find_enum_by_values<'enums>(
    enums: &'enums [ParsedEnum],
    values: &[serde_json::Value],
) -> Option<&'enums ParsedEnum> {
    let value_strs: Vec<&str> = values
        .iter()
        .filter_map(serde_json::Value::as_str)
        .collect();

    enums.iter().find(|parsed_enum| {
        if parsed_enum.variants.len() != value_strs.len() {
            return false;
        }
        parsed_enum
            .variants
            .iter()
            .all(|variant| value_strs.contains(&variant.serde_name.as_str()))
    })
}

fn parse_property_type(prop: &SwaggerProperty, enums: &[ParsedEnum]) -> ParsedType {
    if let Some(ref_path) = &prop.ref_path {
        return ParsedType::Reference(resolve_ref(ref_path));
    }

    // Check for inline enum values and try to match to a known enum
    if let Some(enum_values) = &prop.enum_values
        && let Some(matching_enum) = find_enum_by_values(enums, enum_values)
    {
        return ParsedType::Reference(matching_enum.name.clone());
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

fn extract_struct(
    name: &str,
    def: &SwaggerDefinition,
    enums: &[ParsedEnum],
) -> Option<ParsedStruct> {
    let properties = def.properties.as_ref()?;

    let fields = properties
        .iter()
        .map(|(field_name, prop)| ParsedField {
            field_type: parse_property_type(prop, enums),
            name: field_name.clone(),
        })
        .collect();

    Some(ParsedStruct {
        fields,
        name: name.to_string(),
    })
}

fn extract_definitions(swagger: &SwaggerDoc) -> (Vec<ParsedEnum>, Vec<ParsedStruct>) {
    let mut enums = Vec::new();
    for (swagger_name, def) in &swagger.definitions {
        let rust_name = sanitize_name(swagger_name);
        if let Some(parsed) = extract_enum(&rust_name, def) {
            enums.push(parsed);
        }
    }

    enums.sort_by(|lhs, rhs| lhs.name.cmp(&rhs.name));

    let mut structs = Vec::new();
    for (swagger_name, def) in &swagger.definitions {
        let rust_name = sanitize_name(swagger_name);
        if def.enum_values.is_none()
            && let Some(parsed) = extract_struct(&rust_name, def, &enums)
        {
            structs.push(parsed);
        }
    }

    structs.sort_by(|lhs, rhs| lhs.name.cmp(&rhs.name));

    (enums, structs)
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
    code.push_str("#[derive(Debug, Clone, PartialEq, Eq, AsRefStr, Deserialize, Serialize)]\n");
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

fn is_rust_keyword(name: &str) -> bool {
    matches!(
        name,
        "as" | "break"
            | "const"
            | "continue"
            | "crate"
            | "else"
            | "enum"
            | "extern"
            | "false"
            | "fn"
            | "for"
            | "if"
            | "impl"
            | "in"
            | "let"
            | "loop"
            | "match"
            | "mod"
            | "move"
            | "mut"
            | "pub"
            | "ref"
            | "return"
            | "self"
            | "Self"
            | "static"
            | "struct"
            | "super"
            | "trait"
            | "true"
            | "type"
            | "unsafe"
            | "use"
            | "where"
            | "while"
            | "async"
            | "await"
            | "dyn"
            | "abstract"
            | "become"
            | "box"
            | "do"
            | "final"
            | "macro"
            | "override"
            | "priv"
            | "typeof"
            | "unsized"
            | "virtual"
            | "yield"
            | "try"
    )
}

fn write_struct(code: &mut String, parsed_struct: &ParsedStruct) -> Result<()> {
    code.push('\n');
    code.push_str("#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize)]\n");
    writeln!(code, "pub struct {} {{", parsed_struct.name)
        .map_err(|err| eyre!("Failed to write struct: {err}"))?;
    for field in &parsed_struct.fields {
        let rust_type = parsed_type_to_rust(&field.field_type);
        let field_name = if is_rust_keyword(&field.name) {
            format!("r#{}", field.name)
        } else {
            field.name.clone()
        };
        code.push_str("    #[serde(skip_serializing_if = \"Option::is_none\")]\n");
        writeln!(code, "    pub {field_name}: Option<{rust_type}>,")
            .map_err(|err| eyre!("Failed to write struct field: {err}"))?;
    }
    code.push_str("}\n");
    Ok(())
}

fn find_enum<'enums>(enums: &'enums [ParsedEnum], name: &str) -> Option<&'enums ParsedEnum> {
    enums.iter().find(|parsed| parsed.name == name)
}

/// User-friendly type display (strips Patch suffix)
fn parsed_type_to_friendly_schema(parsed_type: &ParsedType) -> String {
    match parsed_type {
        ParsedType::Array(inner) => format!("Vec<{}>", parsed_type_to_friendly_schema(inner)),
        ParsedType::Boolean => "bool".to_string(),
        ParsedType::Integer => "i64".to_string(),
        ParsedType::Reference(name) => friendly_type_name(name).to_string(),
        ParsedType::String => "String".to_string(),
    }
}

fn get_default_value(parsed_type: &ParsedType) -> Option<String> {
    match parsed_type {
        ParsedType::Array(_) => Some("vec![]".to_string()),
        ParsedType::Boolean => Some("false".to_string()),
        ParsedType::Integer | ParsedType::Reference(_) | ParsedType::String => None,
    }
}

fn write_enum_values(help: &mut String, parsed_enum: &ParsedEnum) -> Result<()> {
    writeln!(help, "values = [").map_err(|err| eyre!("Failed to write values: {err}"))?;
    for variant in &parsed_enum.variants {
        writeln!(help, "  \"{}\",", variant.serde_name)
            .map_err(|err| eyre!("Failed to write variant: {err}"))?;
    }
    write!(help, "]").map_err(|err| eyre!("Failed to write values end: {err}"))?;
    Ok(())
}

fn write_struct_fields(
    help: &mut String,
    parsed_struct: &ParsedStruct,
    enums: &[ParsedEnum],
) -> Result<()> {
    for field in &parsed_struct.fields {
        let type_str = parsed_type_to_friendly_schema(&field.field_type);
        let default_value = get_default_value(&field.field_type);

        let enum_ref = match &field.field_type {
            ParsedType::Reference(name) => find_enum(enums, name),
            ParsedType::Array(inner) => match inner.as_ref() {
                ParsedType::Reference(name) => find_enum(enums, name),
                ParsedType::Array(_)
                | ParsedType::Boolean
                | ParsedType::Integer
                | ParsedType::String => None,
            },
            ParsedType::Boolean | ParsedType::Integer | ParsedType::String => None,
        };

        if let Some(parsed_enum) = enum_ref {
            // Field with enum values - use multiline format
            write!(help, "{} = {{ type = \"{}\"", field.name, type_str)
                .map_err(|err| eyre!("Failed to write field: {err}"))?;
            if let Some(default) = default_value {
                write!(help, ", default = \"{default}\"")
                    .map_err(|err| eyre!("Failed to write default: {err}"))?;
            }
            write!(help, ", ").map_err(|err| eyre!("Failed to write comma: {err}"))?;
            write_enum_values(help, parsed_enum)?;
            writeln!(help, " }}").map_err(|err| eyre!("Failed to write field end: {err}"))?;
        } else {
            // Regular field - use inline format
            write!(help, "{} = {{ type = \"{}\"", field.name, type_str)
                .map_err(|err| eyre!("Failed to write field: {err}"))?;
            if let Some(default) = default_value {
                write!(help, ", default = \"{default}\"")
                    .map_err(|err| eyre!("Failed to write default: {err}"))?;
            }
            writeln!(help, " }}").map_err(|err| eyre!("Failed to write field end: {err}"))?;
        }
    }
    Ok(())
}

fn collect_referenced_structs(
    parsed_struct: &ParsedStruct,
    structs: &[ParsedStruct],
    collected: &mut std::collections::HashSet<String>,
) {
    for field in &parsed_struct.fields {
        let ref_name = match &field.field_type {
            ParsedType::Reference(name) => Some(name.clone()),
            ParsedType::Array(inner) => match inner.as_ref() {
                ParsedType::Reference(name) => Some(name.clone()),
                ParsedType::Array(_)
                | ParsedType::Boolean
                | ParsedType::Integer
                | ParsedType::String => None,
            },
            ParsedType::Boolean | ParsedType::Integer | ParsedType::String => None,
        };

        if let Some(name) = ref_name
            && let Some(referenced) = structs.iter().find(|item| item.name == name)
            && collected.insert(name)
        {
            collect_referenced_structs(referenced, structs, collected);
        }
    }
}

fn get_writable_types(structs: &[ParsedStruct]) -> Vec<&ParsedStruct> {
    let mut needed: std::collections::HashSet<String> = std::collections::HashSet::new();

    for parsed_struct in structs {
        if parsed_struct.name.ends_with("Patch") {
            needed.insert(parsed_struct.name.clone());
            collect_referenced_structs(parsed_struct, structs, &mut needed);
        }
    }

    structs
        .iter()
        .filter(|item| needed.contains(&item.name))
        .collect()
}

fn friendly_type_name(name: &str) -> &str {
    match name.strip_suffix("Patch") {
        Some(stripped) => stripped,
        None => name,
    }
}

fn generate_settings_help(
    enums: &[ParsedEnum],
    structs: &[ParsedStruct],
    version: &str,
) -> Result<String> {
    let mut help = String::from("# woodpecker-settings.toml schema\n");
    writeln!(help, "# API version: {version}")
        .map_err(|err| eyre!("Failed to write version: {err}"))?;
    help.push('\n');

    // Only include Patch types and their struct dependencies
    let writable_types = get_writable_types(structs);

    for parsed_struct in writable_types {
        let display_name = friendly_type_name(&parsed_struct.name);
        writeln!(help, "[{display_name}]")
            .map_err(|err| eyre!("Failed to write struct header: {err}"))?;
        write_struct_fields(&mut help, parsed_struct, enums)?;
        help.push('\n');
    }

    Ok(help)
}

fn write_settings_schema_file(
    enums: &[ParsedEnum],
    structs: &[ParsedStruct],
    version: &str,
    path: &PathBuf,
) -> Result<()> {
    let help = generate_settings_help(enums, structs, version)?;
    let mut file = std::fs::File::create(path)
        .map_err(|err| eyre!("Failed to create {}: {err}", path.display()))?;
    file.write_all(help.as_bytes())
        .map_err(|err| eyre!("Failed to write {}: {err}", path.display()))?;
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

    if let Some(webhook_event) = enums.iter().find(|parsed| parsed.name == "WebhookEvent") {
        write_enum_names_const(&mut code, webhook_event)?;
    }

    code.push('\n');
    code.push_str("pub const SETTINGS_HELP: &str = include_str!(\"settings-schema.toml\");\n");

    for parsed_enum in enums {
        write_enum(&mut code, parsed_enum)?;
    }

    for parsed_struct in structs {
        write_struct(&mut code, parsed_struct)?;
    }

    Ok(code)
}

fn get_src_dir() -> PathBuf {
    let manifest_dir = std::env::var("CARGO_MANIFEST_DIR").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(manifest_dir).join("src")
}

fn get_schema_rs_path() -> PathBuf {
    get_src_dir().join("schema.rs")
}

fn get_settings_schema_path() -> PathBuf {
    get_src_dir().join("settings-schema.toml")
}

fn write_file(content: &str, path: &PathBuf) -> Result<()> {
    let mut file = std::fs::File::create(path)
        .map_err(|err| eyre!("Failed to create {}: {err}", path.display()))?;

    file.write_all(content.as_bytes())
        .map_err(|err| eyre!("Failed to write {}: {err}", path.display()))?;

    Ok(())
}

fn get_server_url() -> Result<String> {
    std::env::var("WOODPECKER_SERVER")
        .map_err(|err| eyre!("Missing environment variable WOODPECKER_SERVER: {err}"))
}

fn fetch_version(server: &str) -> Result<String> {
    let url = format!("{}/version", server.trim_end_matches('/'));
    let http = reqwest::blocking::Client::new();
    let response = http.get(&url).send()?;

    if !response.status().is_success() {
        return Err(eyre!("API request failed: {}", response.status()));
    }

    let version_response: VersionResponse = response.json()?;
    Ok(version_response.version)
}

fn fetch_swagger(server: &str) -> Result<String> {
    let url = format!("{}/swagger/doc.json", server.trim_end_matches('/'));
    let http = reqwest::blocking::Client::new();
    let response = http.get(&url).send()?;

    if !response.status().is_success() {
        return Err(eyre!("API request failed: {}", response.status()));
    }

    response
        .text()
        .map_err(|err| eyre!("Failed to read swagger response: {err}"))
}

fn main() -> Result<()> {
    color_eyre::install()?;

    let _cli = <Cli as clap::Parser>::parse();

    let server = get_server_url()?;

    let version = fetch_version(&server)?;
    println!("Server version: {version}");

    let swagger_json = fetch_swagger(&server)?;
    println!("Swagger document: {} bytes", swagger_json.len());

    let swagger = parse_swagger(&swagger_json)?;
    println!("Definitions found: {}", swagger.definitions.len());

    let (enums, structs) = extract_definitions(&swagger);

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

    let schema_rs_path = get_schema_rs_path();
    let code = generate_rust_code(&enums, &structs, &version, &server)?;
    write_file(&code, &schema_rs_path)?;
    println!("\nGenerated: {}", schema_rs_path.display());

    let settings_schema_path = get_settings_schema_path();
    write_settings_schema_file(&enums, &structs, &version, &settings_schema_path)?;
    println!("Generated: {}", settings_schema_path.display());

    Ok(())
}
