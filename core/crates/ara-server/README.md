# ara-server

Rust version of the ARA proxy for self-hosting on Windows, Linux or macOS. The Cloudflare Worker is unchanged.

Run: set `ARA_ADMIN_TOKEN` and `ARA_REG_SECRET` (24+ chars each) and `GROQ_KEY` / `OR_KEY` / `GEMINI_KEY`, then `ara-server`. Listens on 127.0.0.1:8787 (`ARA_BIND`). State file: `ARA_STATE`.

Same contract and limits as the Worker for GET /health, GET /challenge, POST /register, POST / (chat). Admin: /admin plus /admin/api/stats and /admin/api/flags (Bearer token).

Orders: POST /order and GET /order/status as in the Worker, plus admin API /admin/api/orders (list), /orders/decide, /orders/delete, /orders/pubkey. Order text is stored in a separate protected file and wiped 90 days after close.

Not done: custom providers, audit log, admin 2FA, orders section in the admin page (API only), Workers AI. Client IP is the socket peer; set `ARA_TRUST_PROXY=1` only behind your own reverse proxy. The desktop app reaches a server on this PC with `ARA_CLOUD_URL=http://127.0.0.1:8787` (loopback http only, no redirects, no system proxy). Any other address needs https, so put your own TLS proxy in front.

Privacy: the state file stores only salted hashes of install ids and IPs (never raw), no chat text. Daily counters reset each UTC day; registrations are forgotten after 30 days. On Windows the state file is DPAPI-protected like the secrets file. `ara-server --purge-state` deletes it. Admin token: `ara-server --show-admin-token` (local, same user).

Paid add-on activation trust boundary: approving an order needs an activation code signed with the seller's Ed25519 key. This server only holds the PUBLIC key (`ARA_ORDERS_PUBKEY`, or set it through /admin/api/orders/pubkey). It never holds a signing key. With no public key set, approval is refused (`no_pubkey`) because anyone with the admin token could otherwise type a well-formed code. `ARA_ALLOW_UNSIGNED_CODES=1` turns that check off (format only, like the Cloudflare Worker); use it only for testing.
