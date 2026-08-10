// Copyright (c) Conor Stevenson 2026 all rights reserved.

use std::io;

mod app;
mod sound_file_player;
mod widgets;

fn main() -> io::Result<()> {
    ratatui::run(|terminal| {
        let mut app = app::App::new()?;
        app.run(terminal)
    })
}

// ------------------------------------------------------------
