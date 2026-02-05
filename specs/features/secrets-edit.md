# Edit secrets

```
woodpecker-settings secrets edit
```

Opens `$EDITOR` with decrypted secrets in a temporary file.
On save, encrypts values with age and updates `woodpecker-settings.toml`.
The editor format is simple key-value pairs:

```
SECRET_NAME = "secret value"
ANOTHER_SECRET = "another value"
```
