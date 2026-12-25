use std::collections::HashMap;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

/// Message routed between renderer (`ipcRenderer`) and main (`ipcMain`).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct IpcMessage {
    pub channel: String,
    pub payload: serde_json::Value,
}

type IpcHandler = Box<dyn Fn(&serde_json::Value) -> serde_json::Value + Send + Sync>;

/// In-memory IPC router backing `ipcMain.handle` and `ipcRenderer.invoke` in Phase 1.
#[derive(Default)]
pub struct IpcBus {
    handlers: Mutex<HashMap<String, IpcHandler>>,
}

impl std::fmt::Debug for IpcBus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let count = self.handlers.lock().map(|h| h.len()).unwrap_or(0);
        f.debug_struct("IpcBus")
            .field("handler_count", &count)
            .finish()
    }
}

impl IpcBus {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a synchronous request/response handler (`ipcMain.handle` equivalent).
    pub fn handle(
        &self,
        channel: impl Into<String>,
        handler: impl Fn(&serde_json::Value) -> serde_json::Value + Send + Sync + 'static,
    ) {
        if let Ok(mut guard) = self.handlers.lock() {
            guard.insert(channel.into(), Box::new(handler));
        }
    }

    /// Invokes a registered channel (`ipcRenderer.invoke` equivalent).
    pub fn invoke(&self, channel: &str, payload: serde_json::Value) -> Option<serde_json::Value> {
        let guard = self.handlers.lock().ok()?;
        guard.get(channel).map(|handler| handler(&payload))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ipc_bus_routes_invoke_to_handler() {
        let bus = IpcBus::new();
        bus.handle("ping", |val| {
            serde_json::json!({ "pong": val })
        });
        let res = bus.invoke("ping", serde_json::json!("hello")).unwrap();
        assert_eq!(res["pong"], "hello");
    }
}
