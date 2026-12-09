# Plan changes

```
woodpecker-settings plan
```

Shows a diff of intended changes without applying them.
Compares local configuration with current server state and displays colored output:

- Green (`+`) for new values
- Red (`-`) for values being changed from
- Cyan for section headers

Flow:

1. Read `woodpecker-settings.yaml` from current directory
2. Lookup repo via `GET /api/repos/lookup/{owner}/{repo}`
3. Compare local settings with current server state
4. Display colored diff showing changes
5. Report whether changes are needed
