use std::io;

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    DefaultTerminal, Frame,
    buffer::Buffer,
    layout::Rect,
    style::Stylize,
    symbols::border,
    text::{Line, Text},
    widgets::{Block, Paragraph, Widget},
};

use crate::sound_file_player::SoundFilePlayer;

pub struct App {
    counter: u8,
    exit: bool,
    sound_file_player: SoundFilePlayer,
}

impl App {
    pub fn new() -> io::Result<Self> {
        Ok(Self {
            counter: 2,
            exit: false,
            sound_file_player: SoundFilePlayer::new(Some(
                "wavs/hindrance-of-a-fish.wav".to_string(),
            ))?,
        })
    }
}

impl Widget for &App {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let title = Line::from(" Counter App Tutorial ".bold());
        let instructions = Line::from(vec![
            " Pause/Play ".into(),
            "<Space>".blue().bold(),
            " Quit ".into(),
            "<Ctrl-C> ".blue().bold(),
        ]);
        let block = Block::bordered()
            .title(title.centered())
            .title_bottom(instructions.centered())
            .border_set(border::THICK);

        let status = self.sound_file_player.status();

        let counter_text = Text::from(vec![Line::from(vec![
            "Value: ".into(),
            self.counter.to_string().yellow(),
            "  ".into(),
            status.yellow(),
        ])]);

        Paragraph::new(counter_text)
            .centered()
            .block(block)
            .render(area, buf);
    }
}

impl App {
    /// runs the application's main loop until the user quits
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }

    fn handle_events(&mut self) -> io::Result<()> {
        let Event::Key(KeyEvent {
            code,
            modifiers,
            kind: KeyEventKind::Press,
            ..
        }) = event::read()?
        else {
            return Ok(());
        };

        match code {
            KeyCode::Char(' ') => {
                self.sound_file_player.toggle();
            }
            KeyCode::Char('c') if modifiers.contains(event::KeyModifiers::CONTROL) => {
                self.exit = true;
            }
            _ => {}
        }
        Ok(())
    }
}
