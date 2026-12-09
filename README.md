# woodpecker-settings

CLI tool that applies declarative repository settings to [Woodpecker CI](https://woodpecker-ci.org/) using a YAML configuration file.

## Usage

### Initialize

Pull current settings from the server into `woodpecker-settings.yaml`:

```
woodpecker-settings init
```

This infers the repo from `git remote get-url origin` and fetches the current configuration. Secrets are not pulled.

### Plan

Preview changes between local config and server state:

```
woodpecker-settings plan
```

```
Fetching repository: jruz/woodpecker-settings

Repository Settings:
    allow_deploy: false
    allow_pr: true
    cancel_previous_pipeline_events: ["push", "pull_request"]
    require_approval: forks
    timeout: 60
    trusted:
        network: false
        security: false
        volumes: false
    visibility: public

Secrets:
    +   CODEBERG_TOKEN: ***

Server-only (not in config):
    TEST_SECRET: *** (events: ["push", "tag"])

Run 'apply' to apply these changes
```

Settings not in the config file are shown under "Server-only" for visibility but are not modified.

### Apply

Apply the planned changes to the server:

```
woodpecker-settings apply
```

Secrets that exist on the server but are not in the config file are never deleted (additive only).

### Secrets

Secrets are encrypted with [age](https://age-encryption.org/) and stored in `woodpecker-settings.yaml`.

Set a single secret (prompts for value):

```
woodpecker-settings secrets set MY_TOKEN
```

Edit all secrets in `$EDITOR`:

```
woodpecker-settings secrets edit
```

### Flags

```
--list-settings     Show available settings and their types
--check-version     Compare embedded API version with live server
--show-age-pubkey   Display age public key for encrypting secrets
```

## Configuration

The config file must be named `woodpecker-settings.yaml` in the current directory:

```yaml
repo:
  name: owner/repo

settings:
  allow_deploy: false
  allow_pr: true
  timeout: 60
  visibility: public
  trusted:
    network: false
    security: false
    volumes: false

secrets:
  MY_TOKEN:
    value: "-----BEGIN AGE ENCRYPTED FILE-----..."
    events:
      - push
      - tag
    images: # optional
      - alpine
```

Run `--list-settings` to see all available fields, types, and enum values.

## Environment Variables

| Variable            | Description                                                   |
| ------------------- | ------------------------------------------------------------- |
| `WOODPECKER_SERVER` | Woodpecker server URL                                         |
| `WOODPECKER_TOKEN`  | API token for authentication                                  |
| `SOPS_AGE_KEY`      | Age secret key (takes precedence over key file)               |
| `SOPS_AGE_KEY_FILE` | Path to age key file (default: `~/.config/sops/age/keys.txt`) |
| `EDITOR`            | Editor for `secrets edit` (default: `vi`)                     |
