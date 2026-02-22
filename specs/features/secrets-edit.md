# Edit secrets

```
woodpecker-settings secrets edit
```

Opens `$EDITOR` with decrypted secrets in a temporary file.
On save, encrypts values with age and updates `woodpecker-settings.toml`.

The editor format uses `###` section headers to support multiline values:

```
### SECRET_NAME
secret value

### SSH_KEY
-----BEGIN OPENSSH PRIVATE KEY-----
b3BlbnNzaC1rZXktdjEAAAAA...
-----END OPENSSH PRIVATE KEY-----

### API_TOKEN
my-simple-token
```

Each `### NAME` line starts a new secret. Everything between sections is the value.
Trailing newlines within a value are trimmed.
