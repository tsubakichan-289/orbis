//! Drawing target used by games.

/// A rectangular terminal area.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rect {
    pub x: u16,
    pub y: u16,
    pub width: u16,
    pub height: u16,
}

impl Rect {
    /// Creates a rectangular area.
    pub fn new(x: u16, y: u16, width: u16, height: u16) -> Self {
        Self {
            x,
            y,
            width,
            height,
        }
    }

    /// Splits this area into vertical rows with fixed heights.
    pub fn split_vertical(&self, heights: &[u16]) -> Vec<Rect> {
        let mut y = self.y;

        heights
            .iter()
            .map(|height| {
                let remaining = self.y.saturating_add(self.height).saturating_sub(y);
                let height = (*height).min(remaining);
                let rect = Rect::new(self.x, y, self.width, height);
                y = y.saturating_add(height);
                rect
            })
            .collect()
    }

    /// Splits this area into horizontal columns with fixed widths.
    pub fn split_horizontal(&self, widths: &[u16]) -> Vec<Rect> {
        let mut x = self.x;

        widths
            .iter()
            .map(|width| {
                let remaining = self.x.saturating_add(self.width).saturating_sub(x);
                let width = (*width).min(remaining);
                let rect = Rect::new(x, self.y, width, self.height);
                x = x.saturating_add(width);
                rect
            })
            .collect()
    }
}

/// A single draw operation collected by a frame.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum DrawCommand {
    Text { x: u16, y: u16, text: String },
    Glyph { x: u16, y: u16, glyph: char },
    Panel { area: Rect, title: Option<String> },
}

/// The primary rendering interface exposed to games.
#[derive(Debug, Default)]
pub struct Frame {
    commands: Vec<DrawCommand>,
}

impl Frame {
    /// Creates an empty frame.
    pub fn new() -> Self {
        Self::default()
    }

    /// Queues text at a terminal position.
    pub fn draw_text(&mut self, x: u16, y: u16, text: impl Into<String>) {
        self.commands.push(DrawCommand::Text {
            x,
            y,
            text: text.into(),
        });
    }

    /// Queues one glyph at a terminal position.
    pub fn draw_glyph(&mut self, x: u16, y: u16, glyph: char) {
        self.commands.push(DrawCommand::Glyph { x, y, glyph });
    }

    /// Queues an ASCII bordered panel.
    pub fn draw_panel(&mut self, area: Rect, title: Option<impl Into<String>>) {
        self.commands.push(DrawCommand::Panel {
            area,
            title: title.map(Into::into),
        });
    }

    /// Returns queued draw operations.
    pub(crate) fn commands(&self) -> &[DrawCommand] {
        &self.commands
    }
}

#[cfg(test)]
mod tests {
    use super::{DrawCommand, Frame, Rect};

    #[test]
    fn frame_collects_draw_commands() {
        let mut frame = Frame::new();

        frame.draw_text(1, 2, "hello");
        frame.draw_glyph(3, 4, '@');
        frame.draw_panel(Rect::new(0, 0, 10, 5), Some("status"));

        assert_eq!(
            frame.commands(),
            &[
                DrawCommand::Text {
                    x: 1,
                    y: 2,
                    text: "hello".to_string(),
                },
                DrawCommand::Glyph {
                    x: 3,
                    y: 4,
                    glyph: '@',
                },
                DrawCommand::Panel {
                    area: Rect::new(0, 0, 10, 5),
                    title: Some("status".to_string()),
                },
            ]
        );
    }

    #[test]
    fn rect_splits_into_rows_and_columns() {
        let area = Rect::new(2, 3, 20, 10);

        assert_eq!(
            area.split_vertical(&[2, 4, 20]),
            [
                Rect::new(2, 3, 20, 2),
                Rect::new(2, 5, 20, 4),
                Rect::new(2, 9, 20, 4),
            ]
        );
        assert_eq!(
            area.split_horizontal(&[5, 7, 20]),
            [
                Rect::new(2, 3, 5, 10),
                Rect::new(7, 3, 7, 10),
                Rect::new(14, 3, 8, 10),
            ]
        );
    }
}
