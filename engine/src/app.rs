//! Application lifecycle entry points.

use std::io;

use crate::{Game, game_loop};

/// Starts the engine runtime for a game.
pub fn run<G>(game: G) -> io::Result<()>
where
    G: Game,
{
    game_loop::run(game)
}

#[cfg(test)]
mod tests {
    use crate::{Context, Game};
    use std::{cell::RefCell, rc::Rc};

    struct LifecycleGame {
        events: Rc<RefCell<Vec<&'static str>>>,
    }

    impl Game for LifecycleGame {
        fn init(&mut self, _context: &mut Context) {
            self.events.borrow_mut().push("init");
        }

        fn update(&mut self, context: &mut Context) {
            self.events.borrow_mut().push("update");
            context.quit();
        }

        fn render(&mut self, _context: &mut Context, _frame: &mut crate::Frame) {
            self.events.borrow_mut().push("render");
        }

        fn shutdown(&mut self, _context: &mut Context) {
            self.events.borrow_mut().push("shutdown");
        }
    }

    #[test]
    fn run_executes_the_game_lifecycle() {
        let events = Rc::new(RefCell::new(Vec::new()));

        super::run(LifecycleGame {
            events: Rc::clone(&events),
        })
        .expect("app should run");

        assert_eq!(*events.borrow(), ["init", "update", "render", "shutdown"]);
    }
}
