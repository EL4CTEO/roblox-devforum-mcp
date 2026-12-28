//! The built server over real stdio: only messages that need no network.

use std::io::Write;
use std::process::{Command, Stdio};

use serde_json::Value;

fn session(input: &[u8]) -> Vec<Value> {
    let mut server = Command::new(env!("CARGO_BIN_EXE_roblox-devforum-mcp"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    server.stdin.take().unwrap().write_all(input).unwrap();
    let out = server.wait_with_output().unwrap();
    assert!(out.status.success());
    String::from_utf8(out.stdout).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()
}

#[test]
fn one_bad_line_does_not_end_the_session() {
    let mut input = br#"{"jsonrpc":"2.0","id":1,"method":"ping"}"#.to_vec();
    input.extend_from_slice(b"\n\xff\xfe broken\n\n");
    input.extend_from_slice(br#"{"jsonrpc":"2.0","id":2,"method":"ping"}"#);
    // No newline after the last message: stdin just closes.
    let replies = session(&input);
    assert_eq!(replies.len(), 3);
    assert_eq!(replies[0]["id"], 1);
    assert_eq!(replies[1]["error"]["code"], -32700);
    assert_eq!(replies[2]["id"], 2);
}

#[test]
fn answers_are_complete_when_the_client_hangs_up_early() {
    let replies = session(
        concat!(
            r#"{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18"}}"#,
            "\n",
            r#"{"jsonrpc":"2.0","method":"notifications/initialized"}"#,
            "\n",
            r#"{"jsonrpc":"2.0","id":2,"method":"tools/list"}"#,
            "\n"
        )
        .as_bytes(),
    );
    assert_eq!(replies[0]["result"]["protocolVersion"], "2025-06-18");
    let list = &replies[1]["result"];
    assert_eq!(list["tools"].as_array().unwrap().len(), 11);
    let size = list.to_string().len();
    assert!(size < 14_000, "the tool list is {size} characters, and every conversation pays for it");
}
