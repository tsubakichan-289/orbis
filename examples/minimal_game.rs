use std::{
    io::{self, IsTerminal},
    time::Duration,
};

use orbis_engine::{Context, Frame, Game, InputEvent, run};

struct MinimalGame {
    interactive: bool,
}

impl Game for MinimalGame {
    fn update(&mut self, context: &mut Context) {
        if !self.interactive {
            context.quit();
            return;
        }

        if context.input_events().is_empty() {
            std::thread::sleep(Duration::from_millis(16));
        }

        let should_quit = context.input_events().iter().any(|event| {
            matches!(
                event,
                InputEvent::Key(key)
                    if matches!(
                        key.code,
                        orbis_engine::KeyCode::Char('q')
                            | orbis_engine::KeyCode::Char('Q')
                            | orbis_engine::KeyCode::Esc
                    )
            )
        });

        if should_quit {
            context.quit();
        }
    }

    fn render(&mut self, _context: &mut Context, frame: &mut Frame) {
        frame.draw_text(0, 0, "Minimal Orbis game");
        frame.draw_text(0, 1, "Press q to quit");
    }
}

fn main() {
    run(MinimalGame {
        interactive: io::stdin().is_terminal(),
    })
    .expect("minimal game should run");
}
