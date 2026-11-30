//! The desktop app's cloud client (ProxyModel, as used by ara-desktop)
//! talking to a real ara-server process over loopback http, with a fake
//! upstream provider. No real provider or key is used.

use ara_cloud::{
    proxy::{ProxyInfo, ProxyModel},
    NetworkPolicy,
};
use ara_core_api::CancellationToken;
use ara_inference::{ChatMessage, GenerationParams, LoadedModel, Role};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};

struct Kill(Child);
impl Drop for Kill {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn free_port() -> u16 {
    std::net::TcpListener::bind("127.0.0.1:0")
        .unwrap()
        .local_addr()
        .unwrap()
        .port()
}

#[test]
fn desktop_client_chats_through_local_server() {
    // Fake upstream that records what it received.
    let up_port = free_port();
    let seen = Arc::new(Mutex::new(String::new()));
    let up = tiny_http::Server::http(format!("127.0.0.1:{up_port}")).unwrap();
    let seen2 = seen.clone();
    std::thread::spawn(move || {
        for mut r in up.incoming_requests() {
            let mut b = String::new();
            std::io::Read::read_to_string(r.as_reader(), &mut b).unwrap();
            *seen2.lock().unwrap() = b;
            let _ = r.respond(tiny_http::Response::from_string(
                r#"{"choices":[{"message":{"content":"مرحبا من السيرفر"}}]}"#,
            ));
        }
    });
    let port = free_port();
    let dir = std::env::temp_dir().join(format!("ara-link-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let child = Command::new(env!("CARGO_BIN_EXE_ara-server"))
        .env("ARA_BIND", format!("127.0.0.1:{port}"))
        .env("ARA_STATE", dir.join("state.json"))
        .env("GROQ_KEY", "test-key")
        .env(
            "GROQ_URL",
            format!("http://127.0.0.1:{up_port}/v1/chat/completions"),
        )
        .env("POW_BITS", "8")
        .env("REQUIRE_REG", "1")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let _guard = Kill(child);
    for _ in 0..50 {
        if std::net::TcpStream::connect(("127.0.0.1", port)).is_ok() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    // Secrets were created automatically (no env needed for local use).
    assert!(dir.join("state.json.secrets").exists());

    let url = format!("http://127.0.0.1:{port}");
    // https-only rule stays for the normal constructor.
    assert!(ProxyModel::new(
        &url,
        "0123456789abcdef",
        NetworkPolicy::Online,
        Default::default()
    )
    .is_err());
    let info = Arc::new(Mutex::new(ProxyInfo::default()));
    let mut m =
        ProxyModel::new_local(&url, "0123456789abcdef", NetworkPolicy::Online, info).unwrap();
    let mut out = String::new();
    let msgs = [ChatMessage::new(Role::User, "اهلا، ايميلي a.b@example.com")];
    m.generate_chat(
        &msgs,
        &GenerationParams::default(),
        &CancellationToken::new(),
        &mut |t| out.push_str(t),
    )
    .unwrap();
    assert_eq!(out, "مرحبا من السيرفر");
    let upstream = seen.lock().unwrap().clone();
    assert!(upstream.contains("اهلا"), "{upstream}");
    assert!(
        !upstream.contains("a.b@example.com"),
        "shield should mask the email before it leaves the app: {upstream}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn local_client_does_not_follow_redirects() {
    // A "local server" that redirects to another loopback port. The client
    // must not follow it (a real attack would redirect off the machine).
    let hit = Arc::new(Mutex::new(false));
    let target_port = free_port();
    let target = tiny_http::Server::http(format!("127.0.0.1:{target_port}")).unwrap();
    let hit2 = hit.clone();
    std::thread::spawn(move || {
        for r in target.incoming_requests() {
            *hit2.lock().unwrap() = true;
            let _ = r.respond(tiny_http::Response::from_string(r#"{"text":"followed"}"#));
        }
    });
    let port = free_port();
    let srv = tiny_http::Server::http(format!("127.0.0.1:{port}")).unwrap();
    std::thread::spawn(move || {
        for r in srv.incoming_requests() {
            let h = tiny_http::Header::from_bytes(
                &b"Location"[..],
                format!("http://127.0.0.1:{target_port}/").as_bytes(),
            )
            .unwrap();
            let _ = r.respond(tiny_http::Response::empty(307).with_header(h));
        }
    });
    let mut m = ProxyModel::new_local(
        &format!("http://127.0.0.1:{port}"),
        "0123456789abcdef",
        NetworkPolicy::Online,
        Default::default(),
    )
    .unwrap();
    let r = m.generate_chat(
        &[ChatMessage::new(Role::User, "hi")],
        &GenerationParams::default(),
        &CancellationToken::new(),
        &mut |_| {},
    );
    assert!(r.is_err());
    assert!(!*hit.lock().unwrap(), "redirect was followed");
}
