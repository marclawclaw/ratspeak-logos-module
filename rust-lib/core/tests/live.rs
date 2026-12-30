//! With the real programs, from the directory in RATSPEAK. `live.sh` runs these where only this computer can be reached.

use ratspeak_node::{Node, State, Status};
use serde_json::{Value, json};
use std::{
    os::unix::net::UnixStream,
    path::{Path, PathBuf},
    process::Command,
    thread::sleep,
    time::{Duration, Instant},
};

fn programs() -> PathBuf {
    std::env::var_os("RATSPEAK").expect("RATSPEAK").into()
}

/// As the package has it.
fn archive(dir: &Path) -> PathBuf {
    let archive = dir.join("ratspeakd.tar.gz");
    assert!(Command::new("tar").arg("-czf").arg(&archive).arg("-C").arg(programs()).arg("ratspeakd").status().unwrap().success());
    archive
}

fn within<T>(what: &str, mut look: impl FnMut() -> Result<T, String>) -> T {
    let end = Instant::now() + Duration::from_secs(40);
    loop {
        match look() {
            Ok(found) => return found,
            Err(now) => assert!(Instant::now() < end, "never {what}: {now}"),
        }
        sleep(Duration::from_millis(100));
    }
}

fn until(node: &Node, what: &str, ok: impl Fn(&Status) -> bool) -> Status {
    within(what, || {
        let status = node.status();
        if ok(&status) { Ok(status) } else { Err(format!("{status:?}")) }
    })
}

/// Ratspeak's own command line, which looks for the socket of a profile by itself.
fn ctl(dir: &Path, command: &str, arguments: Value) -> Result<Value, String> {
    let done = Command::new(programs().join("ratspeakctl"))
        .env_remove("TMPDIR")
        .arg("--data-dir")
        .arg(dir.join("profile"))
        .args([command, &arguments.to_string()])
        .output()
        .unwrap();
    if !done.status.success() {
        return Err(String::from_utf8_lossy(&done.stderr).into());
    }
    serde_json::from_slice(&done.stdout).map_err(|e| e.to_string())
}

/// A node with an identity, and its address.
fn person(dir: &Path, name: &str) -> (Node, String) {
    let node = Node::new(&archive(dir), dir, || ());
    node.start("test");
    until(&node, "running", |s| s.state == State::Running);
    let made = ctl(dir, "api_setup_create", json!({ "displayName": name })).unwrap();
    ctl(dir, "api_setup_restart", json!({})).unwrap();
    (node, made["lxmf_hash"].as_str().unwrap().into())
}

fn heard(dir: &Path, from: &str, text: &str) {
    within("heard", || {
        let messages = ctl(dir, "api_conversation", json!({ "destHash": from }))?;
        let got = messages.as_array().unwrap().iter().any(|m| m["content"] == text && m["direction"] == "inbound");
        if got { Ok(()) } else { Err(messages.to_string()) }
    });
}

fn say(dir: &Path, to: &str, text: &str) {
    within("sent", || ctl(dir, "send_lxmf_message", json!({ "args": { "dest_hash": to, "content": text } })));
}

#[test]
#[ignore = "needs the real programs"]
fn two_nodes_talk() {
    let (a, b) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let (alice, alices) = person(a.path(), "Alice");
    let (_pia, pias) = person(b.path(), "Pia");
    let port = std::net::TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
    ctl(b.path(), "add_tcp_server", json!({ "args": { "name": "server", "listen_ip": "127.0.0.1", "listen_port": port } })).unwrap();
    ctl(a.path(), "add_tcp_connection", json!({ "args": { "name": "pia", "host": "127.0.0.1", "port": port } })).unwrap();
    within("connected", || {
        let now = ctl(a.path(), "api_network_status", json!({}))?;
        if now["connected"] == true { Ok(()) } else { Err(now.to_string()) }
    });
    say(a.path(), &pias, "Hello Pia");
    heard(b.path(), &alices, "Hello Pia");
    say(b.path(), &alices, "Hello Alice");
    heard(a.path(), &pias, "Hello Alice");

    // Gone when nobody needs it, and the same person with the same messages when it comes back.
    let socket = alice.status().socket.unwrap();
    UnixStream::connect(&socket).unwrap();
    alice.stop("test");
    until(&alice, "stopped", |s| s.state == State::Stopped);
    UnixStream::connect(&socket).unwrap_err();
    alice.start("test");
    until(&alice, "running again", |s| s.state == State::Running);
    assert_eq!(ctl(a.path(), "api_identity", json!({})).unwrap()["lxmf_destination"], alices.as_str());
    heard(a.path(), &pias, "Hello Alice");

    // After a crash it is back by itself.
    let program = format!("^{}/program/", a.path().display());
    let pid = || String::from_utf8(Command::new("pgrep").args(["-f", &program]).output().unwrap().stdout).unwrap();
    let old = pid();
    assert!(Command::new("pkill").args(["-9", "-f", &program]).status().unwrap().success());
    until(&alice, "ended", |s| s.state != State::Running);
    until(&alice, "running after a crash", |s| s.state == State::Running && s.problem.is_none());
    assert_ne!(pid(), old);
    within("heard after the crash", || ctl(a.path(), "api_identity", json!({})));
}

/// Where a deep directory makes the socket's path too long, it is elsewhere.
#[test]
#[ignore = "needs the real programs"]
fn listens_where_we_look() {
    for deep in ["short", &"long".repeat(25)] {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join(deep);
        std::fs::create_dir(&dir).unwrap();
        let node = Node::new(&archive(&dir), &dir, || ());
        node.start("test");
        let socket = until(&node, "running", |s| s.state == State::Running).socket.unwrap();
        assert_eq!(socket.starts_with(root.path()), deep == "short", "{}", socket.display());
        assert_eq!(ctl(&dir, "host_info", json!({})).unwrap()["core_version"], ratspeak_node::VERSION);
    }
}
