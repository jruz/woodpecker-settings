# Woodpecker Settings CLI Specification

## Overview

A CLI tool that applies declarative repository settings to Woodpecker CI using a TOML configuration file. The tool interacts directly with the Woodpecker API.

## Configuration File

The configuration file must be named `woodpecker-settings.toml` in the current directory.

## TOML Configuration Format

```toml
[repo]
name = "owner/repo-name"

[settings]
config = ".woodpecker/"
timeout = 60
visibility = "internal"
require_approval = "forks"
allow_pr = true
allow_deploy = true
netrc_trusted = ["woodpeckerci/plugin-git"]
cancel_previous_pipeline_events = ["push", "pull_request"]

[settings.trusted]
network = false
volumes = false
security = false

[secrets.MY_SECRET]
value = """-----BEGIN AGE ENCRYPTED FILE-----
YWdlLWVuY3J5cHRpb24...encrypted content...
-----END AGE ENCRYPTED FILE-----"""
events = ["push", "pull_request"]
images = ["alpine"]

[secrets.ANOTHER_SECRET]
value = """-----BEGIN AGE ENCRYPTED FILE-----
...
-----END AGE ENCRYPTED FILE-----"""
```

## Available Settings

Settings map directly to the Woodpecker API `RepoPatch` schema. The `config` field maps to `config_file` in the API.

For the authoritative list of available fields, types, and enum values, consult the Swagger documentation:

```
{WOODPECKER_SERVER}/swagger/doc.json
```

Query the `RepoPatch` schema definition:

```sh
curl -s "${WOODPECKER_SERVER}/swagger/doc.json" | jq '.definitions.RepoPatch'
```

## CLI Interface

### Plan changes

```
woodpecker-settings plan
```

Shows a diff of intended changes without applying them. Compares local configuration with current server state and displays colored output:
- Green (`+`) for new values
- Red (`-`) for values being changed from
- Cyan for section headers

### Apply settings

```
woodpecker-settings apply
```

Shows the planned changes (same as `plan`) then applies them to the server. If no changes are needed, reports that configuration is up to date.

### Initialize configuration

```
woodpecker-settings init
```

Creates `woodpecker-settings.toml` by:
1. Inferring repo name from `git remote get-url origin`
2. Fetching current settings from Woodpecker API via repo lookup and `GET /api/repos/{repo-id}`

### Set secret

```
woodpecker-settings secrets set <NAME> <VALUE>
```

Adds or updates a single secret. The value is encrypted with age and saved to `woodpecker-settings.toml`. Useful for non-interactive environments (CI, automation, Claude).

### Edit secrets

```
woodpecker-settings secrets edit
```

Opens `$EDITOR` with decrypted secrets in a temporary file. On save, encrypts values with age and updates `woodpecker-settings.toml`. The editor format is simple key-value pairs:

```
SECRET_NAME = "secret value"
ANOTHER_SECRET = "another value"
```

### Global flags

- `--check-version`: Compare embedded API version with live server
- `--list-settings`: Show available settings
- `--show-age-pubkey`: Display the age public key for encrypting secrets

## Environment Variables

- `WOODPECKER_SERVER`: Woodpecker server URL (e.g., `https://ci.example.com`)
- `WOODPECKER_TOKEN`: API token for authentication
- `SOPS_AGE_KEY`: Age secret key (takes precedence over key file)
- `SOPS_AGE_KEY_FILE`: Path to age key file (default: `~/.config/sops/age/keys.txt`)
- `EDITOR`: Editor for `secrets edit` command (default: `vi`)

## Behavior

### Plan mode (`plan`)

1. Read `woodpecker-settings.toml` from current directory
2. Lookup repo via `GET /api/repos/lookup/{owner}/{repo}`
3. Compare local settings with current server state
4. Display colored diff showing changes
5. Report whether changes are needed

### Apply mode (`apply`)

1. Read `woodpecker-settings.toml` from current directory
2. Lookup repo via `GET /api/repos/lookup/{owner}/{repo}`
3. Compare local settings with current server state
4. Display colored diff showing changes
5. If settings changes exist, send `PATCH /api/repos/{repo-id}` with settings payload
6. If secrets changes exist:
   - Load age identity from key file
   - Decrypt secret values
   - Create new secrets via `POST /api/repos/{repo-id}/secrets`
   - Update existing secrets via `PATCH /api/repos/{repo-id}/secrets/{name}`
7. Report success or that no changes were needed

Note: Secrets that exist on the server but are not in the config file are NOT deleted (additive only for safety).

### Init mode (`init`)

1. Parse git remote URL to extract `owner/repo`
2. Lookup repo ID via `GET /api/repos/lookup/{owner}/{repo}`
3. Fetch current settings via `GET /api/repos/{repo-id}`
4. Generate `woodpecker-settings.toml` with current values
5. Report success

## Error Handling

- Missing configuration file (apply mode)
- Invalid TOML syntax
- Unknown settings
- Invalid enum values (visibility, require_approval, cancel_previous_pipeline_events)
- Invalid trusted configuration structure
- API request failures (network errors, authentication errors, server errors)
- Missing git remote (init mode)
- Repo not found on Woodpecker server (init mode)

## Woodpecker API

### Endpoints

The API endpoints `/api/repos/{owner}/{repo}/...` were replaced by new endpoints using the repo ID `/api/repos/{repo-id}`. Use `/api/repos/lookup/{repo-full-name}` to find the repo ID.

- `GET /api/repos/lookup/{owner}/{repo}` - Lookup repository ID by full name
- `GET /api/repos/{repo-id}` - Fetch repository settings
- `PATCH /api/repos/{repo-id}` - Update repository settings
- `GET /api/repos/{repo-id}/secrets` - List repository secrets
- `POST /api/repos/{repo-id}/secrets` - Create a secret
- `PATCH /api/repos/{repo-id}/secrets/{name}` - Update a secret

### Authentication

All API requests require the `Authorization: Bearer {token}` header.

### Versioning

The server version is available at `{WOODPECKER_SERVER}/version` (no `/api` prefix, no auth required):

```sh
curl -s "${WOODPECKER_SERVER}/version"
# {"source":"https://github.com/woodpecker-ci/woodpecker","version":"3.13.0"}
```

The swagger doc also contains the version at `.info.version`.

### Schema Reference

The authoritative API schema is the OpenAPI/Swagger documentation served by the Woodpecker server:

- **Swagger UI**: `{WOODPECKER_SERVER}/swagger/index.html`
- **OpenAPI JSON**: `{WOODPECKER_SERVER}/swagger/doc.json`

Query specific schemas:

```sh
curl -s "${WOODPECKER_SERVER}/swagger/doc.json" | jq '.definitions.RepoPatch'
curl -s "${WOODPECKER_SERVER}/swagger/doc.json" | jq '.definitions.Repo'
curl -s "${WOODPECKER_SERVER}/swagger/doc.json" | jq '.definitions.WebhookEvent'
curl -s "${WOODPECKER_SERVER}/swagger/doc.json" | jq '.definitions.ApprovalMode'
```

## Dependencies

- `git` must be available for `--init` mode
- `age` key file at `~/.config/sops/age/keys.txt` (or via environment variable) for secrets management
