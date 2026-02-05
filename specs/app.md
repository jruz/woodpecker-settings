# App

## Overview

A CLI tool that applies declarative repository settings to Woodpecker CI using a TOML configuration file. The tool interacts directly with the Woodpecker API.

## Configuration File

The configuration file must be named `woodpecker-settings.toml` in the current directory.

## Available Settings

Settings map directly to the Woodpecker API schema.

For the authoritative list of available fields, types, and enum values, consult the Swagger documentation:

```
{WOODPECKER_SERVER}/swagger/doc.json
```

## Global flags

- `--check-version`: Compare embedded API version with live server
- `--list-settings`: Show available settings
- `--show-age-pubkey`: Display the age public key for encrypting secrets

## Environment Variables

- `WOODPECKER_SERVER` - Woodpecker server URL
- `WOODPECKER_TOKEN` - API token for authentication
- `SOPS_AGE_KEY` - Age secret key (takes precedence over key file)
- `SOPS_AGE_KEY_FILE` - Path to age key file (default: `~/.config/sops/age/keys.txt`)

## Shared Behavior

- Reads `woodpecker-settings.toml` from current directory for commands that need configuration.
- Uses `GET /api/repos/lookup/{owner}/{repo}` to resolve repo ID before repo-scoped actions.

## Error Handling

- Missing configuration file (apply mode)
- Invalid TOML syntax
- Unknown settings
- Invalid enum values (visibility, require_approval, cancel_previous_pipeline_events)
- Invalid trusted configuration structure
- API request failures (network errors, authentication errors, server errors)
- Missing git remote (init mode)
- Repo not found on Woodpecker server (init mode)

## Dependencies

- `git` must be available for `--init` mode
- `age` key file at `~/.config/sops/age/keys.txt` (or via environment variable) for secrets management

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
