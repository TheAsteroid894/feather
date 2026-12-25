//! `feather-node` defines the Node.js and npm compatibility boundary for Feather.
//!
//! Phase 1 establishes capability-based security policies and runtime traits so
//! Phase 3 can plug in either lightweight JS/Node shims or a managed Node.js host
//! without bloating baseline applications that do not require Node.js.

use std::path::PathBuf;

use serde::{Deserialize, Serialize};
use thiserror::Error;

/// Result type for `feather-node` operations.
pub type NodeResult<T> = Result<T, NodeError>;

/// Errors produced by `feather-node`.
#[derive(Debug, Error)]
pub enum NodeError {
    #[error("Node.js integration is disabled by security policy")]
    Disabled,

    #[error("capability denied: {0}")]
    CapabilityDenied(String),

    #[error("Node.js runtime not yet attached: {0}")]
    NotAttached(&'static str),
}

/// Least-privilege capability flags for Node.js APIs.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct NodeCapabilities {
    pub fs_read: bool,
    pub fs_write: bool,
    pub network: bool,
    pub child_process: bool,
}

/// Configuration for the `feather-node` host.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NodeHostConfig {
    pub enabled: bool,
    pub working_dir: Option<PathBuf>,
    pub capabilities: NodeCapabilities,
}

impl Default for NodeHostConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            working_dir: None,
            capabilities: NodeCapabilities::default(),
        }
    }
}

/// Abstraction over a Node.js execution host (in-process shim or worker bridge).
pub trait NodeRuntime {
    fn is_enabled(&self) -> bool;
    fn capabilities(&self) -> NodeCapabilities;
    fn eval_module(&mut self, specifier: &str) -> NodeResult<serde_json::Value>;
}

/// Phase 1 stub implementation enforcing security policy before Phase 3 integration.
#[derive(Debug, Default)]
pub struct PolicyNodeHost {
    config: NodeHostConfig,
}

impl PolicyNodeHost {
    pub fn new(config: NodeHostConfig) -> Self {
        Self { config }
    }
}

impl NodeRuntime for PolicyNodeHost {
    fn is_enabled(&self) -> bool {
        self.config.enabled
    }

    fn capabilities(&self) -> NodeCapabilities {
        self.config.capabilities
    }

    fn eval_module(&mut self, _specifier: &str) -> NodeResult<serde_json::Value> {
        if !self.config.enabled {
            return Err(NodeError::Disabled);
        }
        Err(NodeError::NotAttached(
            "Node.js module execution is scheduled for Phase 3",
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn disabled_node_host_blocks_module_execution() {
        let mut host = PolicyNodeHost::new(NodeHostConfig::default());
        assert!(!host.is_enabled());
        let err = host.eval_module("fs").unwrap_err();
        assert!(matches!(err, NodeError::Disabled));
    }
}
