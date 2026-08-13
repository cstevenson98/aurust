use ratatui::{
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};

/// Panel showing playback status / controls.
pub struct PlayerPanel<'a> {
    pub status: &'a str,
}

impl Widget for PlayerPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let instructions = Line::from(vec![
            " Pause/Play ".into(),
            "<Space>".blue().bold(),
            " Quit ".into(),
            "<Ctrl-C> ".blue().bold(),
        ]);

        let body = Text::from(vec![Line::from(vec![
            "Status: ".into(),
            self.status.yellow(),
        ])]);

        Paragraph::new(body)
            .centered()
            .block(
                Block::bordered()
                    .title("Player")
                    .title_bottom(instructions.centered()),
            )
            .render(area, buf);
    }
}
