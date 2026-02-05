# Woodpecker Settings

- CLI tool that applies declarative repository settings to Woodpecker CI
- Config file: `woodpecker-settings.toml`

## Documentation

- Specs are split across `specs/app.md`, `specs/codegen.md`, and `specs/features/*`

## Binaries

### woodpecker-settings

- Main CLI tool
- Reads `woodpecker-settings.toml` and syncs settings to Woodpecker CI
- Run: `cargo run --bin woodpecker-settings`

### codegen

- Generates Rust types from Woodpecker Swagger API
- Requires `WOODPECKER_SERVER` environment variable
- Run: `cargo run --bin codegen`
- Outputs:
  - `src/schema.rs` - Rust enums/structs with `API_VERSION` and `SETTINGS_HELP` constants
  - `src/settings-schema.toml` - Structured schema for user documentation

## Environment Variables

- `WOODPECKER_SERVER` - Woodpecker server URL
- `WOODPECKER_TOKEN` - API token for authentication
- `SOPS_AGE_KEY` - Age secret key (takes precedence over key file)
- `SOPS_AGE_KEY_FILE` - Path to age key file (default: `~/.config/sops/age/keys.txt`)

## Project Structure

```
src/
  bin/
    woodpecker-settings.rs  # CLI entry point
    codegen.rs              # Type generator from Swagger API
  lib.rs                    # Library exports
  api.rs                    # HTTP client and API types
  config.rs                 # TOML config types and parsing
  crypto.rs                 # Age encryption/decryption
  git.rs                    # Git remote URL parsing
  init.rs                   # init subcommand implementation
  plan.rs                   # Diff calculation and display
  schema.rs                 # Auto-generated API types (from codegen)
  secrets_edit.rs           # secrets edit subcommand
  settings-schema.toml      # Auto-generated settings schema (from codegen)
  validation.rs             # Config validation
```
