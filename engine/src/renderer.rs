//! Terminal rendering.

use std::io::{self, IsTerminal};

use crossterm::{
    execute,
    terminal::{self, EnterAlternateScreen, LeaveAlternateScreen},
};
use ratatui::{
    Terminal,
    backend::CrosstermBackend,
    layout::Rect as RatatuiRect,
    widgets::{Block, Borders, Paragraph},
};

use crate::{Frame, Rect, frame::DrawCommand};

/// Presents completed frames to the terminal.
pub struct Renderer {
    terminal: Option<Terminal<CrosstermBackend<io::Stdout>>>,
}

impl Renderer {
    /// Initializes terminal rendering.
    ///
    /// Non-terminal output is treated as an inactive renderer so automated
    /// checks can still execute the engine lifecycle.
    pub fn new() -> io::Result<Self> {
        let mut output = io::stdout();
        if !output.is_terminal() {
            return Ok(Self { terminal: None });
        }

        terminal::enable_raw_mode()?;
        execute!(output, EnterAlternateScreen)?;

        let backend = CrosstermBackend::new(output);
        let mut terminal = Terminal::new(backend)?;
        terminal.clear()?;
        terminal.hide_cursor()?;

        Ok(Self {
            terminal: Some(terminal),
        })
    }

    /// Presents a frame to the terminal.
    pub fn present(&mut self, frame: &Frame) -> io::Result<()> {
        if let Some(terminal) = self.terminal.as_mut() {
            terminal.draw(|ratatui_frame| {
                for command in frame.commands() {
                    render_command(ratatui_frame, command);
                }
            })?;
        }

        Ok(())
    }

    #[cfg(test)]
    fn inactive() -> Self {
        Self { terminal: None }
    }
}

impl Drop for Renderer {
    fn drop(&mut self) {
        if let Some(terminal) = self.terminal.as_mut() {
            let _ = terminal.show_cursor();
            let _ = execute!(terminal.backend_mut(), LeaveAlternateScreen);
            let _ = terminal::disable_raw_mode();
        }
    }
}

fn render_command(ratatui_frame: &mut ratatui::Frame<'_>, command: &DrawCommand) {
    match command {
        DrawCommand::Text { x, y, text } => {
            let area = RatatuiRect::new(*x, *y, text_width(text), 1);
            ratatui_frame.render_widget(Paragraph::new(text.as_str()), area);
        }
        DrawCommand::Glyph { x, y, glyph } => {
            let area = RatatuiRect::new(*x, *y, 1, 1);
            ratatui_frame.render_widget(Paragraph::new(glyph.to_string()), area);
        }
        DrawCommand::Panel { area, title } => {
            let mut block = Block::default().borders(Borders::ALL);
            if let Some(title) = title {
                block = block.title(title.as_str());
            }
            ratatui_frame.render_widget(block, to_ratatui_rect(*area));
        }
    }
}

fn text_width(text: &str) -> u16 {
    u16::try_from(text.chars().count())
        .unwrap_or(u16::MAX)
        .max(1)
}

fn to_ratatui_rect(rect: Rect) -> RatatuiRect {
    RatatuiRect::new(rect.x, rect.y, rect.width, rect.height)
}

#[cfg(test)]
mod tests {
    use super::Renderer;

    #[test]
    fn inactive_renderer_present_is_noop() {
        let mut renderer = Renderer::inactive();

        renderer
            .present(&crate::Frame::new())
            .expect("inactive renderer should not fail");
    }

    #[test]
    fn text_width_has_at_least_one_column() {
        assert_eq!(super::text_width(""), 1);
        assert_eq!(super::text_width("abc"), 3);
    }
}
