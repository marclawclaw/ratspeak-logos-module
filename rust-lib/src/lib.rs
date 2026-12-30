//! A Ratspeak node as a Logos module. `module.lidl` is what other modules can ask of it.

use ratspeak_node::Node;
use logos_rust_sdk::{current_caller, LogosCaller, Shutdown};
use serde_json::json;
use std::{path::Path, sync::OnceLock};

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated/provider_gen.rs"));

#[derive(Default)]
struct Module(OnceLock<Node>);

impl Module {
    /// Runs `f` with the node and the calling module's name.
    fn for_module(&self, f: impl FnOnce(&Node, &str)) -> String {
        match (current_caller(), self.0.get()) {
            (LogosCaller::Module { name, .. }, Some(node)) => {
                f(node, &name);
                json!({ "ok": null }).to_string()
            }
            _ => json!({ "error": { "code": "not_allowed", "message": "only a module may ask this" } }).to_string(),
        }
    }
}

impl RatspeakNodeModule for Module {
    fn on_context_ready(&self, ctx: &RustModuleContext) {
        let place = Path::new(&ctx.module_path);
        // The host gives the plugin's directory, or the plugin itself.
        let place = if place.is_file() { place.parent().unwrap_or(place) } else { place };
        let _ = self.0.set(Node::new(&place.join("ratspeakd.tar.gz"), Path::new(&ctx.instance_persistence_path), emit_status_changed));
    }

    fn about_to_unload(&self) -> Shutdown {
        if let Some(node) = self.0.get() {
            node.close();
        }
        Shutdown::Synchronous
    }

    fn start(&self) -> String {
        self.for_module(|node, caller| node.start(caller))
    }

    fn stop(&self) -> String {
        self.for_module(|node, caller| node.stop(caller))
    }

    fn status(&self) -> String {
        match self.0.get() {
            Some(node) => json!({ "ok": node.status() }).to_string(),
            None => json!({ "error": { "code": "unavailable", "message": "the module is still starting" } }).to_string(),
        }
    }
}

#[no_mangle]
pub extern "Rust" fn logos_module_install() {
    install::<Module>();
}
