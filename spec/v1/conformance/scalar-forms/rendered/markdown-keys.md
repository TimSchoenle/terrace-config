| TOML | Type | Environment | Default | Flags | Purpose |
|---|---|---|---|---|---|
| `ttl` | `duration`, matches `^[0-9]+s$` | `SESSION_TTL` | `900s` | — | How long a session lives. |
| `slots` | `slots` | `SESSION_SLOTS` | `3` | — | Concurrent sessions per user. |
