use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    layout::{Constraint, Layout},
    DefaultTerminal, Frame,
};
use std::io::{self, Error, Result};

use crate::sound_file_player::SoundFilePlayer;
use crate::widgets::{FileManager, FileWidget, PlayerPanel};

pub struct App {
    exit: bool,
    sound_file_player: SoundFilePlayer,
    file_widget: FileWidget,
    player_panel: PlayerPanel,
}

impl App {
    pub fn new() -> Result<Self> {
        Ok(Self {
            exit: false,
            sound_file_player: SoundFilePlayer::new(Some(
                "wavs/hindrance-of-a-fish.wav".to_string(),
            ))
            .map_err(|e| io::Error::new(e.kind()))?,
            file_widget: FileWidget::new("wavs".into()),
            player_panel: PlayerPanel::new(),
        })
    }

    /// runs the application's main loop until the user quits
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [file_area, player_area] =
            Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
                .areas(frame.area());

        self.file_widget.render(frame, file_area);
        self.player_panel
            .render(frame, player_area, self.sound_file_player.status());
    }

    fn handle_events(&mut self) -> Result<()> {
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
            // KeyCode::Down => self.file_widget.select_next(),
            // KeyCode::Up => self.file_widget.select_previous(),
            KeyCode::Char('c') if modifiers.contains(event::KeyModifiers::CONTROL) => {
                self.exit = true;
            }
            _ => {}
        }
        Ok(())
    }
}
