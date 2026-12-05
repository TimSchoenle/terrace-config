| Variable | Role | Default | Purpose |
|---|---|---|---|
| `SESSION_CONFIG` | config | `config.toml` | Names the TOML layer: a file, or a directory whose `*.toml` files are all merged in name order. |
| `SESSION_SECRETS_DIR` | secrets dir | — | Names a directory of key-named files — a mounted Kubernetes `Secret` volume. Each file supplies the key its name spells. |

| TOML | Type | Environment | Default | Flags | Purpose |
|---|---|---|---|---|---|
| `ttl` | `duration`, matches `^[0-9]+s$` | `SESSION_TTL` | `900s` | — | How long a session lives. |
| `slots` | `slots` | `SESSION_SLOTS` | `3` | — | Concurrent sessions per user. |
