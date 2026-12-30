//! Asks a node over its socket whether it is ready, in Ratspeak's host protocol: frames of a length, a kind and JSON.

use serde_json::{Value, json};
use std::{
    io::{self, Read as _, Write as _},
    os::unix::net::UnixStream,
    path::Path,
    time::Duration,
};

const WAIT: Duration = Duration::from_secs(5);
const JSON: u8 = 1;
/// The longest that the protocol allows.
const LONGEST: usize = 4 << 20;

pub fn ready(socket: &Path) -> bool {
    stage(socket).is_ok_and(|stage| stage == "ready")
}

fn stage(socket: &Path) -> io::Result<String> {
    let mut stream = UnixStream::connect(socket)?;
    stream.set_read_timeout(Some(WAIT))?;
    stream.set_write_timeout(Some(WAIT))?;
    let version = json!({ "major": 1, "minor": 0 });
    // As the command line's tool, which the node doesn't list among the apps that were here.
    send(
        &mut stream,
        &json!({ "type": "hello", "protocol": version, "app_version": crate::VERSION, "client": "cli",
                 "api": { "min": version, "max": { "major": 1, "minor": 1 } } }),
    )?;
    let welcome = receive(&mut stream)?;
    if welcome["type"] != "welcome" {
        return Err(io::Error::other("not welcome"));
    }
    send(&mut stream, &json!({ "type": "call", "id": 1, "name": "host_info", "payload": {} }))?;
    Ok(receive(&mut stream)?["result"]["stage"].as_str().unwrap_or_default().into())
}

fn send(stream: &mut UnixStream, message: &Value) -> io::Result<()> {
    let body = message.to_string();
    let mut frame = (body.len() as u32 + 1).to_be_bytes().to_vec();
    frame.push(JSON);
    frame.extend(body.as_bytes());
    stream.write_all(&frame)
}

fn receive(stream: &mut UnixStream) -> io::Result<Value> {
    let mut length = [0; 4];
    stream.read_exact(&mut length)?;
    let length = u32::from_be_bytes(length) as usize;
    if length > LONGEST {
        return Err(io::Error::other("a frame that is too long"));
    }
    let mut frame = vec![0; length];
    stream.read_exact(&mut frame)?;
    match frame.split_first() {
        Some((&JSON, body)) => serde_json::from_slice(body).map_err(io::Error::other),
        _ => Err(io::Error::other("not JSON")),
    }
}
