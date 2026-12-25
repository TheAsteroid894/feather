//! `feather-core` provides runtime configuration, lifecycle state management,
//! error types, and an internal event bus for the Feather desktop runtime.

pub mod config;
pub mod error;
pub mod lifecycle;

pub use config::{AppConfig, SecurityConfig};
pub use error::{CoreError, CoreResult};
pub use lifecycle::{AppState, EventBus, LifecycleEvent};

/// Core application coordinator managing configuration and lifecycle transitions.
#[derive(Debug)]
pub struct FeatherApp {
    config: AppConfig,
    state: AppState,
    events: EventBus,
}

impl FeatherApp {
    /// Creates a new `FeatherApp` with the provided configuration.
    pub fn new(config: AppConfig) -> CoreResult<Self> {
        config.validate()?;
        Ok(Self {
            config,
            state: AppState::Initializing,
            events: EventBus::new(),
        })
    }

    /// Returns the active application configuration.
    pub fn config(&self) -> &AppConfig {
        &self.config
    }

    /// Returns the current lifecycle state.
    pub fn state(&self) -> AppState {
        self.state
    }

    /// Returns a reference to the lifecycle event bus.
    pub fn events(&self) -> &EventBus {
        &self.events
    }

    /// Transitions the runtime to [`AppState::Ready`] and emits [`LifecycleEvent::Ready`].
    pub fn mark_ready(&mut self) -> CoreResult<()> {
        self.transition_to(AppState::Ready)?;
        self.events.emit(LifecycleEvent::Ready);
        Ok(())
    }

    /// Transitions the runtime to [`AppState::Running`] and emits [`LifecycleEvent::Started`].
    pub fn mark_running(&mut self) -> CoreResult<()> {
        self.transition_to(AppState::Running)?;
        self.events.emit(LifecycleEvent::Started);
        Ok(())
    }

    /// Requests application shutdown, transitioning to [`AppState::Quitting`].
    pub fn request_quit(&mut self) -> CoreResult<()> {
        if self.state == AppState::Terminated || self.state == AppState::Quitting {
            return Ok(());
        }
        self.transition_to(AppState::Quitting)?;
        self.events.emit(LifecycleEvent::BeforeQuit);
        Ok(())
    }

    /// Marks the runtime as [`AppState::Terminated`].
    pub fn mark_terminated(&mut self) -> CoreResult<()> {
        if self.state == AppState::Terminated {
            return Ok(());
        }
        self.transition_to(AppState::Terminated)?;
        self.events.emit(LifecycleEvent::WillQuit);
        Ok(())
    }

    fn transition_to(&mut self, next: AppState) -> CoreResult<()> {
        if !self.state.can_transition_to(next) {
            return Err(CoreError::InvalidLifecycleTransition {
                from: self.state,
                to: next,
            });
        }
        self.state = next;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_lifecycle_transitions_cleanly() {
        let mut app = FeatherApp::new(AppConfig::new("TestApp")).expect("valid config");
        assert_eq!(app.state(), AppState::Initializing);

        app.mark_ready().expect("ready transition");
        assert_eq!(app.state(), AppState::Ready);

        app.mark_running().expect("running transition");
        assert_eq!(app.state(), AppState::Running);

        app.request_quit().expect("quit transition");
        assert_eq!(app.state(), AppState::Quitting);

        app.mark_terminated().expect("terminated transition");
        assert_eq!(app.state(), AppState::Terminated);
        assert_eq!(app.events().history().len(), 4);
    }

    #[test]
    fn invalid_transition_is_rejected() {
        let mut app = FeatherApp::new(AppConfig::new("TestApp")).expect("valid config");
        let err = app.mark_running().unwrap_err();
        assert!(matches!(err, CoreError::InvalidLifecycleTransition { .. }));
    }
}
