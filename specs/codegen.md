# Codegen

## Purpose

Generates Rust API types and the settings schema file from the Woodpecker Swagger doc.

## Command

```
cargo run --bin codegen
```

## Inputs

- `WOODPECKER_SERVER` environment variable (base URL for the server).

## Outputs

- `src/schema.rs` (Rust enums/structs + `API_VERSION` and `SETTINGS_HELP`)
- `src/settings-schema.yaml` (settings schema in structured YAML format)

## Behavior

1. Reads `WOODPECKER_SERVER` from the environment.
2. Fetches server version from `{WOODPECKER_SERVER}/version`.
3. Fetches Swagger JSON from `{WOODPECKER_SERVER}/swagger/doc.json`.
4. Parses all definitions from swagger and generates corresponding Rust types.
5. Writes:
   - `src/schema.rs` with generated Rust types and constants
   - `src/settings-schema.yaml` with a structured YAML schema
6. Prints a summary of parsed enums/structs and generated file paths.

## Mermaid (Codegen Flow)

- See `specs/codegen-flow.md`.

## Type Name Mapping

Swagger definition names are converted to valid Rust identifiers:
- Non-alphanumeric characters (like `.`) become word boundaries for PascalCase
- Example: `model.ApprovalMode` → `ModelApprovalMode`

All types from swagger are generated without filtering. The rest of the codebase uses these generated types directly.

## Enum Resolution

When parsing struct properties, codegen looks for enum types in two ways:

1. **Explicit references**: Properties with `$ref` to an enum type use that enum directly
2. **Inline enum values**: Properties with inline `enum` arrays are matched to existing enum types by comparing serde values

This ensures that fields with enum constraints use proper enum types for validation, even when swagger defines them as strings with inline enum values.

## Settings Schema Format

The `settings-schema.yaml` file provides a **user-friendly** schema for configuration:

### Writable Types Only

Only types that can be configured are included:
- Types ending with `Patch` in the API (RepoPatch, SecretPatch, CronPatch)
- Nested struct types they reference (e.g., ModelTrustedConfigurationPatch)

This keeps the schema focused on what users can actually configure, while `schema.rs` contains all API types for the Rust code.

### Friendly Display Names

The `Patch` suffix is stripped for cleaner display:
- `RepoPatch` → `Repo:`
- `SecretPatch` → `Secret:`
- `CronPatch` → `Cron:`
- `ModelTrustedConfigurationPatch` → `ModelTrustedConfiguration:`

Type references in fields also use friendly names (e.g., `type: ModelTrustedConfiguration`).

### API Version Header

The schema header includes the API version for reference:
```yaml
# woodpecker-settings.yaml schema
# API version: 3.13.0
```

### Field Format

```yaml
StructName:
  field_name:
    type: Type
    default: "value"
    values:
      - variant1
```

### Field Properties

| Property  | Description                                      | Required |
|-----------|--------------------------------------------------|----------|
| `type`    | Rust type (`String`, `bool`, `i64`, `Vec<...>`)  | Yes      |
| `default` | Default value (`"false"` for bool, `"vec![]"`)   | No       |
| `values`  | Enum variants (when field references an enum)    | No       |

### Example Output

```yaml
# woodpecker-settings.yaml schema
# API version: 3.13.0

Cron:
  branch:
    type: String
  enabled:
    type: bool
    default: "false"
  name:
    type: String
  schedule:
    type: String

ModelTrustedConfiguration:
  network:
    type: bool
    default: "false"
  security:
    type: bool
    default: "false"
  volumes:
    type: bool
    default: "false"

Repo:
  allow_deploy:
    type: bool
    default: "false"
  cancel_previous_pipeline_events:
    type: "Vec<WebhookEvent>"
    default: "vec![]"
    values:
      - push
      - tag
  config_file:
    type: String
  timeout:
    type: i64
  trusted:
    type: ModelTrustedConfiguration
  visibility:
    type: String

Secret:
  events:
    type: "Vec<WebhookEvent>"
    default: "vec![]"
    values:
      - push
      - tag
  images:
    type: "Vec<String>"
    default: "vec![]"
  name:
    type: String
  value:
    type: String
```

## Notes

- `schema.rs` includes a header with the API version and generation timestamp.
- `schema.rs` contains all API types (read and write) for Rust code.
- `settings-schema.yaml` contains only writable types with friendly names for user documentation.
- Enum values are shown inline when a field references an enum type.
