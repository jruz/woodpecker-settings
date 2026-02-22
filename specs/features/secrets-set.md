# Set secret

```
woodpecker-settings secrets set <NAME>
woodpecker-settings secrets set <NAME> --from-file <PATH>
cat file | woodpecker-settings secrets set <NAME>
```

Adds or updates a single secret.
The value is encrypted with age and saved to `woodpecker-settings.toml`.

Input sources (in priority order):
1. `--from-file` flag reads value from a file (supports multiline values like SSH keys)
2. Piped stdin is read automatically when stdin is not a terminal
3. Interactive prompt (not echoed to terminal) for single-line values
