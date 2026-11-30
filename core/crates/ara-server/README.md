# ara-server

Rust version of the ARA proxy for self-hosting on Windows, Linux or macOS. The Cloudflare Worker is unchanged.

Run: set `ARA_ADMIN_TOKEN` and `ARA_REG_SECRET` (24+ chars each) and `GROQ_KEY` / `OR_KEY` / `GEMINI_KEY`, then `ara-server`. Listens on 127.0.0.1:8787 (`ARA_BIND`). State file: `ARA_STATE`.

Same contract and limits as the Worker for GET /health, GET /challenge, POST /register, POST / (chat). Admin: /admin plus /admin/api/stats and /admin/api/flags (Bearer token).

Not done: orders (/order), custom providers, audit log, 2FA, Workers AI. Client IP is the socket peer; set `ARA_TRUST_PROXY=1` only behind your own reverse proxy. The desktop app's core only talks https, so put a TLS proxy in front before pointing `ARA_CLOUD_URL` at it.

Privacy: the state file stores only salted hashes of install ids and IPs (never raw), no chat text. Daily counters reset each UTC day; registrations are forgotten after 30 days. On Windows the state file is DPAPI-protected like the secrets file. `ara-server --purge-state` deletes it. Admin token: `ara-server --show-admin-token` (local, same user).
