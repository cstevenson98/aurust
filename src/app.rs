use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind};
use ratatui::{
    layout::{Constraint, Layout},
    DefaultTerminal, Frame,
};
use std::{env, io::Result, path::Path};

use crate::widgets::{FileBrowser, PlayerPanel};
use crate::{sound_file_player::SoundFilePlayer, widgets::file_manager};

fn is_sound_file(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|e| e.to_str()),
        Some("wav" | "flac" | "mp3" | "ogg")
    )
}

pub struct App {
    /// whether the application should exit
    exit: bool,
    sound_file_player: SoundFilePlayer,
    files: FileBrowser,
}

impl App {
    pub fn new() -> Result<Self> {
        Ok(Self {
            exit: false,
            sound_file_player: SoundFilePlayer::new(None)?,
            files: FileBrowser::new(env::current_dir()?, is_sound_file)?,
        })
    }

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

        // Have to borrow on a separate line to avoid mixing borrow types in a single statement
        // Q: Is this avoidable idiomatically?
        let (list, list_state) = self.files.list_widget();
        frame.render_stateful_widget(list, file_area, list_state);

        frame.render_widget(
            PlayerPanel {
                status: self.sound_file_player.status(),
            },
            player_area,
        );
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
            KeyCode::Down => self.files.select_next(),
            KeyCode::Up => self.files.select_previous(),
            KeyCode::Backspace => self.files.go_up()?,
            KeyCode::Char('c') if modifiers.contains(event::KeyModifiers::CONTROL) => {
                self.exit = true;
            }
            KeyCode::Enter => match self.files.activate_selected()? {
                file_manager::ActivateResult::File(path) => {
                    self.sound_file_player.switch_file(path)?;
                }
                _ => {}
            },
            _ => {}
        }
        Ok(())
    }
}
