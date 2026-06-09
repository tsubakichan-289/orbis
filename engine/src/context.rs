//! Runtime state shared with a running game.

use crate::InputEvent;

/// Engine-owned state passed to game lifecycle methods.
#[derive(Debug)]
pub struct Context {
    running: bool,
    tick: u64,
    input_events: Vec<InputEvent>,
}

impl Context {
    /// Creates a context for a newly started engine run.
    pub fn new() -> Self {
        Self {
            running: true,
            tick: 0,
            input_events: Vec::new(),
        }
    }

    /// Returns true while the engine should keep executing frames.
    pub fn is_running(&self) -> bool {
        self.running
    }

    /// Requests a clean shutdown after the current lifecycle step.
    pub fn quit(&mut self) {
        self.running = false;
    }

    /// Returns the number of completed update ticks.
    pub fn tick(&self) -> u64 {
        self.tick
    }

    /// Returns the input events collected for the current update tick.
    pub fn input_events(&self) -> &[InputEvent] {
        &self.input_events
    }

    pub(crate) fn set_input_events(&mut self, input_events: Vec<InputEvent>) {
        self.input_events = input_events;
    }

    pub(crate) fn advance_tick(&mut self) {
        self.tick += 1;
    }
}

impl Default for Context {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::Context;
    use crate::InputEvent;

    #[test]
    fn new_context_starts_running_at_tick_zero() {
        let context = Context::new();

        assert!(context.is_running());
        assert_eq!(context.tick(), 0);
        assert!(context.input_events().is_empty());
    }

    #[test]
    fn quit_stops_the_context() {
        let mut context = Context::new();

        context.quit();

        assert!(!context.is_running());
    }

    #[test]
    fn input_events_are_visible_for_current_tick() {
        let mut context = Context::new();

        context.set_input_events(vec![InputEvent::Resize {
            width: 80,
            height: 24,
        }]);

        assert_eq!(
            context.input_events(),
            &[InputEvent::Resize {
                width: 80,
                height: 24
            }]
        );
    }
}
