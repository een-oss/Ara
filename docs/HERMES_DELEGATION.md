# Delegating a task to Hermes Agent

ARA can hand one task to a Hermes Agent running on the user's own machine and
bring the answer back with the evidence behind it. This document records the
design, what it enforces, and the security trade-off that comes with it.

## Shape

```
ARA (Rust core, ara-tools)
  └── hermes_delegate(task, task_id)         tool, permission DelegateRemote
        └── HTTPS  ──────────────────────►  hermes-proxy (TLS, its own bearer token,
                                            IP allowlist, POST-only, rate limit,
                                            1 MiB body cap, timeouts, access log)
                                              └── HTTP on 127.0.0.1:8642
                                                    └── Hermes Agent (its own agent loop,
                                                        tools, subagents, cron)
```

Hermes is an agent, not an inference provider: it is not wired into the API Hub
and it is not treated as another model. The two agent loops stay separate - ARA
owns the conversation, permissions and presentation; Hermes owns execution on the
machine it runs on.

## Why a result is "verified" and not just "returned"

A delegated answer is an untrusted claim. The tool asks Hermes for one JSON
object carrying the task id it was given, the commands it ran, the exit code and
the raw stdout, then judges it:

* `verified` - task id matches, at least one command or raw output is present,
  every command exited 0.
* `unverified` - the reply was prose, the task id did not match, or there was no
  evidence to check the answer against.
* `failed` - a command exited non-zero.

`verified` means the evidence is complete and self-consistent. It is **not** an
independent reproduction: ARA runs on the phone, the commands run on the user's
machine, and ARA cannot re-run them. The tool says exactly that in its `note`
field rather than implying more than it did. (Observed in practice: a first run
answered 50 for a count that is 51; the evidence block showed the command, and a
second run returned 51.)

## What the proxy enforces

* TLS on the listener; Hermes itself stays bound to `127.0.0.1:8642`.
* A bearer token of the proxy's own, independent of Hermes' `API_SERVER_KEY`.
* Source-IP allowlist, default loopback plus RFC1918 and link-local.
* `POST` only, and only `/v1/chat/completions`.
* Sliding-window rate limit and a cap on concurrent connections.
* 1 MiB request-body cap, short connect/read timeouts.
* One JSON log line per request: time, request id, client, status, duration,
  bytes. Never the token, never the task text.

## The trade-off, written down

The hop from ARA to the proxy is TLS, but the certificate is issued by a **local
CA** the user creates, not by a public one, and the app must pin that CA. If the
user skips pinning and the app falls back to plain `http`, the bearer token and
the task text cross the LAN in clear and any device able to observe that network
can read them.

So:

* Plain `http` is accepted **only** on the loopback address - the case where ARA
  and Hermes run on the same machine.
* The proxy is for a trusted network. It must not be exposed to the internet;
  for remote use, put a public TLS endpoint (a tunnel) in front of it and keep
  the local hop as it is.
* Rotating the proxy token means updating both the proxy and the app's settings.

## Not built yet

* The FFI method and the settings screen (endpoint, token, timeout, CA, and a
  "test connection" action). The Rust side takes its settings through
  `ara_tools::hermes::configure`. The three methods below were written against
  `ara-ffi`'s `Core` but could not be compiled here - that crate builds
  llama.cpp through `llama-cpp-sys-2`, whose native build fails in this
  environment - so they were removed rather than committed unverified:

  ```rust
  pub fn hermes_configure(&self, endpoint: String, api_key: String,
                          ca_pem: Option<String>) -> Result<(), FfiError>;
  pub fn hermes_disable(&self);
  pub fn hermes_delegate(&self, task: String, task_id: String) -> Result<String, FfiError>;
  ```

  `endpoint` is what the user pastes (`https://192.168.1.20:8443` for the
  proxy, `http://127.0.0.1:8642` when both run on one machine); the key is the
  proxy token. `hermes_delegate` returns the judged JSON and must be refused
  under Strict Offline Mode before any socket opens, like the other cloud calls
  in that file.
* A LAN test from a second device.
* Supervising the Hermes gateway so a reboot does not silently stop the cron
  jobs.
