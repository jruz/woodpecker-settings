# Initialize configuration

```
woodpecker-settings init
```

Creates `woodpecker-settings.yaml` by:

1. Inferring repo name from `git remote get-url origin`
2. Fetching current settings from Woodpecker API via repo lookup and `GET /api/repos/{repo-id}`

Flow:

1. Parse git remote URL to extract `owner/repo`
2. Lookup repo ID via `GET /api/repos/lookup/{owner}/{repo}`
3. Fetch current settings via `GET /api/repos/{repo-id}`
4. Generate `woodpecker-settings.yaml` with current values
5. Report success
