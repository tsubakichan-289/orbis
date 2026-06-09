//! Game lifecycle interface used by the engine runtime.

use crate::{Context, Frame};

/// A game that can be executed by the engine.
///
/// The engine owns the lifecycle order. Implementors provide behavior without
/// exposing game-specific concepts to the engine.
pub trait Game {
    /// Called once before the first update.
    fn init(&mut self, _context: &mut Context) {}

    /// Called once per engine tick while the context is running.
    fn update(&mut self, _context: &mut Context) {}

    /// Called after each update while the context is running.
    fn render(&mut self, _context: &mut Context, _frame: &mut Frame) {}

    /// Called once after the main loop exits.
    fn shutdown(&mut self, _context: &mut Context) {}
}
