use std::sync::{Arc, Mutex};

/// Execution phase of a Feather application.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AppState {
    Initializing,
    Ready,
    Running,
    Quitting,
    Terminated,
}

impl AppState {
    /// Checks whether transitioning from `self` to `next` is valid.
    pub fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Initializing, Self::Ready)
                | (Self::Ready, Self::Running)
                | (Self::Initializing | Self::Ready | Self::Running, Self::Quitting)
                | (Self::Quitting, Self::Terminated)
        )
    }
}

/// High-level lifecycle events emitted by [`crate::FeatherApp`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LifecycleEvent {
    Ready,
    Started,
    WindowAllClosed,
    BeforeQuit,
    WillQuit,
}

type Listener = Box<dyn Fn(&LifecycleEvent) + Send + Sync>;

/// Lightweight thread-safe event bus for runtime lifecycle notifications.
#[derive(Default)]
pub struct EventBus {
    listeners: Mutex<Vec<Listener>>,
    history: Mutex<Vec<LifecycleEvent>>,
}

impl std::fmt::Debug for EventBus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let count = self.listeners.lock().map(|l| l.len()).unwrap_or(0);
        f.debug_struct("EventBus")
            .field("listener_count", &count)
            .finish()
    }
}

impl EventBus {
    /// Creates an empty [`EventBus`].
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a listener invoked whenever an event is emitted.
    pub fn subscribe(&self, listener: impl Fn(&LifecycleEvent) + Send + Sync + 'static) {
        if let Ok(mut guard) = self.listeners.lock() {
            guard.push(Box::new(listener));
        }
    }

    /// Emits a lifecycle event to all registered listeners and records it in history.
    pub fn emit(&self, event: LifecycleEvent) {
        if let Ok(mut history) = self.history.lock() {
            history.push(event.clone());
        }
        let listeners = self.listeners.lock();
        if let Ok(guard) = listeners {
            for listener in guard.iter() {
                listener(&event);
            }
        }
    }

    /// Returns a snapshot of emitted events in chronological order.
    pub fn history(&self) -> Vec<LifecycleEvent> {
        self.history
            .lock()
            .map(|h| h.clone())
            .unwrap_or_default()
    }
}

/// Shared handle to an [`EventBus`].
pub type SharedEventBus = Arc<EventBus>;
