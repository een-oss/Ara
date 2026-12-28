//! Live end-to-end check of the `hermes_delegate` tool through ARA's real
//! registry: schema validation, the permission grant, dispatch, and the
//! evidence judgement on the way back.
use ara_tools::hermes::{configure, HermesSettings};
use ara_tools::policy::{Grant, PermissionStore};
use ara_tools::{Permission, ToolCall, ToolRegistry};
use serde_json::json;

fn main() {
    let key = std::env::var("HERMES_TOKEN").expect("set HERMES_TOKEN (proxy token or API_SERVER_KEY)");
    let task = std::env::args().skip(1).collect::<Vec<_>>().join(" ");
    let task = if task.trim().is_empty() {
        "In /home/sandbox/ara-src count the files ending in .kt and report the number.".to_string()
    } else {
        task
    };

    let scheme = std::env::var("HERMES_SCHEME").unwrap_or_else(|_| "http".into());
    let host = std::env::var("HERMES_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port: u16 = std::env::var("HERMES_PORT").ok().and_then(|p| p.parse().ok()).unwrap_or(8642);
    let ca_pem = std::env::var("HERMES_CA")
        .ok()
        .and_then(|p| std::fs::read_to_string(p).ok());
    configure(HermesSettings { enabled: true, scheme, host, port, api_key: key, ca_pem, ..Default::default() });

    let mut grants = PermissionStore::default();
    grants.set(Permission::DelegateRemote, Grant::Always);

    let registry = ToolRegistry::with_builtins();
    let call = ToolCall {
        tool: "hermes_delegate".into(),
        arguments: json!({ "task": task, "task_id": "ara-live-1" }),
    };
    let out = registry.dispatch(&call, &grants, true);
    println!("{}", serde_json::to_string_pretty(&out).unwrap());
}
