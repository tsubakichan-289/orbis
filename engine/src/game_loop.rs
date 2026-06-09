//! Minimal engine loop implementation.

use std::io;

use crate::{Context, Frame, Game, input, renderer::Renderer};

/// Runs a game through the engine lifecycle.
pub fn run<G>(mut game: G) -> io::Result<()>
where
    G: Game,
{
    let mut context = Context::new();
    let mut renderer = Renderer::new()?;

    game.init(&mut context);

    while context.is_running() {
        context.set_input_events(input::poll_events()?);
        game.update(&mut context);
        let mut frame = Frame::new();
        game.render(&mut context, &mut frame);
        renderer.present(&frame)?;
        context.advance_tick();
    }

    game.shutdown(&mut context);
    Ok(())
}

#[cfg(test)]
mod tests {
    use crate::{Context, Game};
    use std::{cell::RefCell, rc::Rc};

    struct RecordingGame {
        events: Rc<RefCell<Vec<&'static str>>>,
        observed_render_tick: Rc<RefCell<Option<u64>>>,
        shutdown_running: Rc<RefCell<Option<bool>>>,
        rendered_commands: Rc<RefCell<usize>>,
    }

    impl Game for RecordingGame {
        fn init(&mut self, context: &mut Context) {
            self.events.borrow_mut().push("init");
            assert_eq!(context.tick(), 0);
        }

        fn update(&mut self, context: &mut Context) {
            self.events.borrow_mut().push("update");
            context.quit();
        }

        fn render(&mut self, context: &mut Context, frame: &mut crate::Frame) {
            self.events.borrow_mut().push("render");
            *self.observed_render_tick.borrow_mut() = Some(context.tick());
            frame.draw_text(0, 0, "recording");
            *self.rendered_commands.borrow_mut() = frame.commands().len();
        }

        fn shutdown(&mut self, context: &mut Context) {
            self.events.borrow_mut().push("shutdown");
            *self.shutdown_running.borrow_mut() = Some(context.is_running());
        }
    }

    #[test]
    fn run_executes_lifecycle_in_order() {
        let events = Rc::new(RefCell::new(Vec::new()));
        let observed_render_tick = Rc::new(RefCell::new(None));
        let shutdown_running = Rc::new(RefCell::new(None));
        let rendered_commands = Rc::new(RefCell::new(0));

        super::run(RecordingGame {
            events: Rc::clone(&events),
            observed_render_tick: Rc::clone(&observed_render_tick),
            shutdown_running: Rc::clone(&shutdown_running),
            rendered_commands: Rc::clone(&rendered_commands),
        })
        .expect("game loop should run");

        assert_eq!(*events.borrow(), ["init", "update", "render", "shutdown"]);
        assert_eq!(*observed_render_tick.borrow(), Some(0));
        assert_eq!(*shutdown_running.borrow(), Some(false));
        assert_eq!(*rendered_commands.borrow(), 1);
    }
}
