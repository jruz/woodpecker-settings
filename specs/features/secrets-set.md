# Set secret

```
woodpecker-settings secrets set <NAME>
```

Adds or updates a single secret.
The value is encrypted with age and saved to `woodpecker-settings.yaml`.
Prompts interactively for the value (not echoed to terminal).
