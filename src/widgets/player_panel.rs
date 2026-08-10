use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    text::{Line, Text},
    widgets::{Block, Paragraph},
};

/// Panel showing playback status / controls.
pub struct PlayerPanel;

impl PlayerPanel {
    pub fn new() -> Self {
        Self
    }

    pub fn render(&self, frame: &mut Frame, area: Rect, status: &str) {
        let instructions = Line::from(vec![
            " Pause/Play ".into(),
            "<Space>".blue().bold(),
            " Quit ".into(),
            "<Ctrl-C> ".blue().bold(),
        ]);

        let body = Text::from(vec![Line::from(vec![
            "Status: ".into(),
            status.yellow(),
        ])]);

        let paragraph = Paragraph::new(body).centered().block(
            Block::bordered()
                .title("Player")
                .title_bottom(instructions.centered()),
        );

        frame.render_widget(paragraph, area);
    }
}
