# Woodpecker Settings

CLI tool that applies declarative repository settings to Woodpecker CI using a TOML configuration file.

## Documentation

- [Specification](specs/woodpecker-settings.md) - Full spec with API details

## Quick Reference

```sh
# Show planned changes without applying
woodpecker-settings plan

# Apply settings from woodpecker-settings.toml
woodpecker-settings apply

# Initialize config from current server settings
woodpecker-settings init

# Add or update a secret (encrypts and saves to config)
woodpecker-settings secrets set SECRET_NAME "secret value"

# Edit secrets in $EDITOR (decrypts, opens editor, re-encrypts)
woodpecker-settings secrets edit

# Show age public key for encrypting secrets
woodpecker-settings --show-age-pubkey

# Show available settings
woodpecker-settings --list-settings
```

## Environment Variables

- `WOODPECKER_SERVER` - Woodpecker server URL
- `WOODPECKER_TOKEN` - API token for authentication
- `SOPS_AGE_KEY` - Age secret key (takes precedence over key file)
- `SOPS_AGE_KEY_FILE` - Path to age key file (default: `~/.config/sops/age/keys.txt`)

## Project Structure

```
src/
  main.rs         # CLI entry point
  api.rs          # HTTP client and API types
  config.rs       # TOML config types and parsing
  crypto.rs       # Age encryption/decryption
  error.rs        # Error types
  git.rs          # Git remote URL parsing
  init.rs         # init subcommand implementation
  plan.rs         # Diff calculation and display
  schema.rs       # Auto-generated API types
  secrets_edit.rs # secrets edit subcommand
```
