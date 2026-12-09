# Apply settings

```
woodpecker-settings apply
```

Shows the planned changes (same as `plan`) then applies them to the server. If no changes are needed, reports that configuration is up to date.

Flow:

1. Read `woodpecker-settings.yaml` from current directory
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
