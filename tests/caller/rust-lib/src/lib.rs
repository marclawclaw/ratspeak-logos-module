//! Test only. Asks the Ratspeak node module what `logosctl` tells it to, as that one answers modules. It ships nowhere.

pub trait RatspeakNodeTestCallerModule: Send + Sync + 'static {
    fn node(&self, method: String) -> String;
    /// "yes" once the module has said that its status changed.
    fn heard(&self) -> String;
    fn on_context_ready(&self, _ctx: &RustModuleContext) {}
}

include!(concat!(env!("CARGO_MANIFEST_DIR"), "/generated/provider_gen.rs"));

static HEARD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[derive(Default)]
struct Caller;

impl RatspeakNodeTestCallerModule for Caller {
    fn on_context_ready(&self, _ctx: &RustModuleContext) {
        std::thread::spawn(|| {
            for _ in modules().ratspeak_node_module.on_status_changed().into_iter().flatten() {
                HEARD.store(true, std::sync::atomic::Ordering::SeqCst);
            }
        });
    }

    fn node(&self, method: String) -> String {
        match logos_rust_sdk::LogosModuleSDK::new().plugin("ratspeak_node_module").call_json(&method, &serde_json::json!([])) {
            Ok(reply) => reply.as_str().unwrap_or_default().into(),
            Err(e) => format!("no reply: {e}"),
        }
    }

    fn heard(&self) -> String {
        if HEARD.load(std::sync::atomic::Ordering::SeqCst) { "yes" } else { "no" }.into()
    }
}

#[no_mangle]
pub extern "Rust" fn logos_module_install() {
    install::<Caller>();
}
