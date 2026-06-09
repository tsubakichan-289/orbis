//! Reusable UI building blocks.

use crate::{Frame, Rect};

/// Helpers for splitting terminal areas into common layouts.
pub struct Layout;

impl Layout {
    /// Creates a top content area and a one-line status area.
    pub fn with_status_bar(area: Rect) -> (Rect, Rect) {
        if area.height == 0 {
            return (area, Rect::new(area.x, area.y, area.width, 0));
        }

        let content_height = area.height.saturating_sub(1);
        (
            Rect::new(area.x, area.y, area.width, content_height),
            Rect::new(
                area.x,
                area.y.saturating_add(content_height),
                area.width,
                area.height.min(1),
            ),
        )
    }

    /// Creates a main content area and a right-side panel.
    pub fn with_right_panel(area: Rect, panel_width: u16) -> (Rect, Rect) {
        let panel_width = panel_width.min(area.width);
        let main_width = area.width.saturating_sub(panel_width);

        (
            Rect::new(area.x, area.y, main_width, area.height),
            Rect::new(
                area.x.saturating_add(main_width),
                area.y,
                panel_width,
                area.height,
            ),
        )
    }
}

/// A bordered content area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Panel {
    area: Rect,
    title: Option<String>,
}

impl Panel {
    /// Creates a panel for the given area.
    pub fn new(area: Rect) -> Self {
        Self { area, title: None }
    }

    /// Sets a panel title.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = Some(title.into());
        self
    }

    /// Returns the area inside the border.
    pub fn inner_area(&self) -> Rect {
        if self.area.width < 2 || self.area.height < 2 {
            return Rect::new(self.area.x, self.area.y, 0, 0);
        }

        Rect::new(
            self.area.x.saturating_add(1),
            self.area.y.saturating_add(1),
            self.area.width.saturating_sub(2),
            self.area.height.saturating_sub(2),
        )
    }

    /// Draws this panel.
    pub fn render(&self, frame: &mut Frame) {
        frame.draw_panel(self.area, self.title.as_deref());
    }
}

/// A compact one-line status area.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatusBar {
    area: Rect,
    text: String,
}

impl StatusBar {
    /// Creates a status bar.
    pub fn new(area: Rect, text: impl Into<String>) -> Self {
        Self {
            area,
            text: text.into(),
        }
    }

    /// Draws this status bar.
    pub fn render(&self, frame: &mut Frame) {
        frame.draw_text(
            self.area.x,
            self.area.y,
            fit_text(&self.text, self.area.width),
        );
    }
}

/// A bounded list of message lines.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MessageLog {
    area: Rect,
    messages: Vec<String>,
}

impl MessageLog {
    /// Creates a message log.
    pub fn new<I, S>(area: Rect, messages: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
    {
        Self {
            area,
            messages: messages.into_iter().map(Into::into).collect(),
        }
    }

    /// Draws the latest messages that fit inside the log area.
    pub fn render(&self, frame: &mut Frame) {
        let visible_rows = usize::from(self.area.height);
        let start = self.messages.len().saturating_sub(visible_rows);

        for (row, message) in self.messages.iter().skip(start).enumerate() {
            let y = self
                .area
                .y
                .saturating_add(u16::try_from(row).unwrap_or(u16::MAX));
            frame.draw_text(self.area.x, y, fit_text(message, self.area.width));
        }
    }
}

fn fit_text(text: &str, width: u16) -> String {
    text.chars().take(usize::from(width)).collect()
}

#[cfg(test)]
mod tests {
    use crate::{Frame, Rect, frame::DrawCommand};

    use super::{Layout, MessageLog, Panel, StatusBar};

    #[test]
    fn layout_creates_content_and_status_areas() {
        let (content, status) = Layout::with_status_bar(Rect::new(0, 0, 80, 24));

        assert_eq!(content, Rect::new(0, 0, 80, 23));
        assert_eq!(status, Rect::new(0, 23, 80, 1));
    }

    #[test]
    fn layout_creates_main_and_right_panel_areas() {
        let (main, panel) = Layout::with_right_panel(Rect::new(0, 0, 80, 24), 20);

        assert_eq!(main, Rect::new(0, 0, 60, 24));
        assert_eq!(panel, Rect::new(60, 0, 20, 24));
    }

    #[test]
    fn panel_draws_border_and_exposes_inner_area() {
        let panel = Panel::new(Rect::new(1, 2, 10, 5)).title("Info");
        let mut frame = Frame::new();

        panel.render(&mut frame);

        assert_eq!(panel.inner_area(), Rect::new(2, 3, 8, 3));
        assert_eq!(
            frame.commands(),
            &[DrawCommand::Panel {
                area: Rect::new(1, 2, 10, 5),
                title: Some("Info".to_string()),
            }]
        );
    }

    #[test]
    fn status_bar_draws_truncated_text() {
        let mut frame = Frame::new();

        StatusBar::new(Rect::new(0, 10, 5, 1), "ready now").render(&mut frame);

        assert_eq!(
            frame.commands(),
            &[DrawCommand::Text {
                x: 0,
                y: 10,
                text: "ready".to_string(),
            }]
        );
    }

    #[test]
    fn message_log_draws_latest_messages_that_fit() {
        let mut frame = Frame::new();

        MessageLog::new(Rect::new(2, 3, 4, 2), ["first", "second", "third"]).render(&mut frame);

        assert_eq!(
            frame.commands(),
            &[
                DrawCommand::Text {
                    x: 2,
                    y: 3,
                    text: "seco".to_string(),
                },
                DrawCommand::Text {
                    x: 2,
                    y: 4,
                    text: "thir".to_string(),
                },
            ]
        );
    }
}
