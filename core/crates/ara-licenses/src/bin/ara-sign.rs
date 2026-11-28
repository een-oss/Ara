//! Owner-side signing tool for paid add-ons (docs/ADDON_STORE_DESIGN.md).
//! Runs ONLY on the owner's own machine; its private key never enters the
//! repository or the app.
//!
//!   ara-sign genkey                     # prints a fresh keypair ONCE - save
//!                                       # the private half offline, put the
//!                                       # public half in the app
//!   ara-sign issue <keyfile> <device> <addon> [days]
//!                                       # prints the license code
//!   ara-sign seal  <keyfile> <code> <in> <out>
//!                                       # encrypts a pack with the code

use std::io::Read;

fn read_key(path: &str) -> Vec<u8> {
    let hexkey = std::fs::read_to_string(path).expect("key file unreadable");
    let hexkey = hexkey.trim();
    (0..hexkey.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&hexkey[i..i + 2], 16).expect("key file is not hex"))
        .collect()
}

fn now() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs()
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.get(1).map(String::as_str) {
        Some("genkey") => {
            let (sk, pk) = ara_crypto::generate_keypair().unwrap();
            println!("private (SAVE OFFLINE, never commit): {}", hex(&sk));
            println!("public  (goes in the app):           {}", hex(&pk));
        }
        Some("issue") => {
            if args.len() < 5 {
                eprintln!("usage: ara-sign issue <keyfile> <device> <addon> [days]");
                std::process::exit(2);
            }
            let expires = args.get(5).map(|d| now() + d.parse::<u64>().unwrap() * 86400);
            let nonce = hex(&ara_crypto::generate_key().unwrap()[..8]);
            let code = ara_licenses::issue(
                &read_key(&args[2]),
                &args[3],
                &args[4],
                now(),
                &nonce,
                expires,
            )
            .unwrap();
            println!("{code}");
        }
        Some("seal") => {
            if args.len() < 6 {
                eprintln!("usage: ara-sign seal <keyfile> <code> <in> <out>");
                std::process::exit(2);
            }
            let mut buf = Vec::new();
            std::fs::File::open(&args[4])
                .unwrap()
                .read_to_end(&mut buf)
                .unwrap();
            let sealed = ara_licenses::seal_pack(&args[3], &buf).unwrap();
            std::fs::write(&args[5], sealed).unwrap();
            println!("sealed -> {}", args[5]);
        }
        // Store spec A2: detached Ed25519 signature over the catalog
        // manifest. Same owner key that signs license codes.
        Some("sign-manifest") => {
            if args.len() < 5 {
                eprintln!("usage: ara-sign sign-manifest <keyfile> <manifest.json> <manifest.sig>");
                std::process::exit(2);
            }
            let body = std::fs::read(&args[3]).unwrap();
            let sig = ara_crypto::sign(&read_key(&args[2]), &body).unwrap();
            std::fs::write(&args[4], hex(&sig)).unwrap();
            println!("signed -> {}", args[4]);
        }
        Some("verify-manifest") => {
            if args.len() < 5 {
                eprintln!("usage: ara-sign verify-manifest <pubkey-hex> <manifest.json> <manifest.sig>");
                std::process::exit(2);
            }
            let pk = read_key(&args[2]);
            let body = std::fs::read(&args[3]).unwrap();
            let sig = read_key(&args[4]);
            if ara_crypto::verify_signature(&pk, &body, &sig) {
                println!("OK");
            } else {
                eprintln!("INVALID SIGNATURE");
                std::process::exit(1);
            }
        }
        _ => {
            eprintln!("usage: ara-sign genkey | issue <keyfile> <device> <addon> [days] | seal <keyfile> <code> <in> <out> | sign-manifest <keyfile> <manifest.json> <manifest.sig> | verify-manifest <pubkey-hex> <manifest.json> <manifest.sig>");
            std::process::exit(2);
        }
    }
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}
