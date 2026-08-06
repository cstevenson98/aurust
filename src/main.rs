// Copyright (c) Conor Stevenson 2026 all rights reserved.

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
use rodio::{Decoder, MixerDeviceSink, Player};
use std::io;
use std::{fs::File, io::BufReader};

fn main() -> io::Result<()> {
    ratatui::run(|terminal| {
        let mut app = App::new().map_err(|e| io::Error::other(e.to_string()))?;
        app.run(terminal)
    })
}

// ------------------------------------------------------------

pub struct SoundFilePlayer {
    player: Player,
    source_path: Option<String>,
    _stream_handle: MixerDeviceSink,
}

impl SoundFilePlayer {
    fn new(source_path: Option<String>) -> Result<Self, Box<dyn std::error::Error>> {
        let stream_handle = rodio::DeviceSinkBuilder::open_default_sink()?;
        let player = Player::connect_new(stream_handle.mixer());
        player.set_volume(0.6);

        if let Some(path) = source_path.as_ref() {
            let file = File::open(path)?;
            let source = Decoder::try_from(file)?;
            player.append(source);
        }

        Ok(Self {
            player,
            source_path,
            _stream_handle: stream_handle,
        })
    }
}

// ------------------------------------------------------------

pub struct App {
    counter: u8,
    exit: bool,
    sound_file_player: SoundFilePlayer,
}

impl App {
    pub fn new() -> Result<Self, Box<dyn std::error::Error>> {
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

        let status = if self.sound_file_player.player.is_paused() {
            "paused"
        } else {
            "playing"
        };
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
                if self.sound_file_player.player.is_paused() {
                    self.sound_file_player.player.play();
                } else {
                    self.sound_file_player.player.pause();
                }
            }
            KeyCode::Char('c') if modifiers.contains(event::KeyModifiers::CONTROL) => {
                self.exit = true;
            }
            _ => {}
        }
        Ok(())
    }
}
