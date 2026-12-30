//! With scripts in Ratspeak's place, for what a real node seldom does.

use ratspeak_node::{Node, State, Status};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicUsize, Ordering},
    },
    thread::sleep,
    time::{Duration, Instant},
};

/// An archive with this script as the program.
fn archive(dir: &Path, script: &str) -> PathBuf {
    fs::write(dir.join("ratspeakd"), format!("#!/bin/sh\n{script}\n")).unwrap();
    let archive = dir.join("ratspeakd.tar.gz");
    assert!(Command::new("tar").arg("-czf").arg(&archive).arg("-C").arg(dir).arg("ratspeakd").status().unwrap().success());
    archive
}

fn until(node: &Node, what: &str, ok: impl Fn(&Status) -> bool) -> Status {
    let end = Instant::now() + Duration::from_secs(15);
    loop {
        let status = node.status();
        if ok(&status) {
            return status;
        }
        assert!(Instant::now() < end, "never {what}: {status:?}");
        sleep(Duration::from_millis(20));
    }
}

fn alive(pid: &str) -> bool {
    Command::new("kill").args(["-0", pid]).status().unwrap().success()
}

#[test]
fn runs_only_while_somebody_needs_it() {
    let dir = tempfile::tempdir().unwrap();
    let archive = archive(dir.path(), "echo $$ > pid; echo \"$HOME $*\" > call; exec sleep 100");
    let events = Arc::new(AtomicUsize::new(0));
    let node = Node::new(&archive, dir.path(), {
        let events = events.clone();
        move || {
            events.fetch_add(1, Ordering::SeqCst);
        }
    });
    sleep(Duration::from_millis(300));
    assert_eq!(node.status().state, State::Stopped);
    assert!(!dir.path().join("pid").exists());

    node.start("chat");
    node.start("other");
    until(&node, "starting", |s| s.state == State::Starting);
    let pid = loop {
        match fs::read_to_string(dir.path().join("pid")) {
            Ok(pid) if pid.ends_with('\n') => break pid.trim().to_owned(),
            _ => sleep(Duration::from_millis(20)),
        }
    };
    sleep(Duration::from_millis(100));
    let call = fs::read_to_string(dir.path().join("call")).unwrap();
    let place = dir.path().display();
    assert_eq!(call.trim(), format!("{place}/home --data-dir {place}/profile"));
    // It answers nobody, so there is no socket yet.
    assert_eq!(node.status().socket, None);

    node.stop("chat");
    sleep(Duration::from_millis(500));
    assert!(alive(&pid));
    node.stop("other");
    let status = until(&node, "stopped", |s| s.state == State::Stopped);
    assert_eq!((status.problem, status.users.len()), (None, 0));
    assert!(!alive(&pid));
    assert!(events.load(Ordering::SeqCst) >= 4);
}

#[test]
fn tries_again_and_says_why() {
    let dir = tempfile::tempdir().unwrap();
    let archive = archive(dir.path(), "echo x >> tries; echo 'no way in' >&2; exit 1");
    let node = Node::new(&archive, dir.path(), || ());
    let tries = || fs::read_to_string(dir.path().join("tries")).unwrap_or_default().lines().count();
    node.start("chat");
    let status = until(&node, "failed", |s| s.problem.is_some());
    assert_eq!(status.problem.as_deref(), Some("Ratspeak ended with exit status: 1: no way in"));
    assert_eq!(status.state, State::Starting);
    sleep(Duration::from_millis(4500));
    // After 1, 2 and 4 seconds.
    assert!((2..=3).contains(&tries()), "{}", tries());
    // Somebody who asks for it doesn't have to wait.
    let before = tries();
    node.start("chat");
    until(&node, "tried again", |_| tries() > before);
    // Nor does it stay "starting" when nobody does any more.
    sleep(Duration::from_millis(500));
    node.stop("chat");
    until(&node, "stopped", |s| s.state == State::Stopped);
    let last = tries();
    sleep(Duration::from_millis(1500));
    assert_eq!(tries(), last);
}

#[test]
fn says_when_the_program_is_missing() {
    let dir = tempfile::tempdir().unwrap();
    let node = Node::new(&dir.path().join("nowhere"), dir.path(), || ());
    node.start("chat");
    let status = until(&node, "failed", |s| s.problem.is_some());
    assert!(status.problem.unwrap().contains("nowhere"));
}

#[test]
fn a_new_version_takes_the_place_of_the_old() {
    let dir = tempfile::tempdir().unwrap();
    let archive = archive(dir.path(), "echo new > ran; exec sleep 100");
    fs::create_dir_all(dir.path().join("program/0.0.1")).unwrap();
    fs::write(dir.path().join("program/0.0.1/ratspeakd"), "old").unwrap();
    let node = Node::new(&archive, dir.path(), || ());
    node.start("chat");
    until(&node, "ran", |_| dir.path().join("ran").exists());
    let versions: Vec<_> = fs::read_dir(dir.path().join("program")).unwrap().map(|e| e.unwrap().file_name()).collect();
    assert_eq!(versions, [ratspeak_node::VERSION]);
}

#[test]
fn ends_one_that_does_not_listen() {
    let dir = tempfile::tempdir().unwrap();
    let archive = archive(dir.path(), "trap '' TERM; echo $$ > pid; while :; do sleep 1; done");
    let node = Node::new(&archive, dir.path(), || ());
    node.start("chat");
    sleep(Duration::from_millis(500));
    let pid = fs::read_to_string(dir.path().join("pid")).unwrap().trim().to_owned();
    let began = Instant::now();
    node.close();
    assert!(began.elapsed() < Duration::from_secs(3), "unloading waits too long");
    drop(node);
    assert!(began.elapsed() < Duration::from_secs(13));
    assert!(!alive(&pid));
}
