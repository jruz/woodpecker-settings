# Edit secrets

```
woodpecker-settings secrets edit
```

Opens `$EDITOR` with decrypted secrets in a temporary file.
On save, encrypts values with age and updates `woodpecker-settings.toml`.

The editor format uses YAML syntax:

```yaml
API_TOKEN: my-simple-token
SSH_KEY: |
  -----BEGIN OPENSSH PRIVATE KEY-----
  b3BlbnNzaC1rZXktdjEAAAAA...
  -----END OPENSSH PRIVATE KEY-----
```

Single-line values use `KEY: value`. Multiline values use `KEY: |` with 2-space indented lines.
