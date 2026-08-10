use std::path::{Path, PathBuf};

use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, ListState, Paragraph},
};

/// Selectable list of files in a directory.
pub struct DirFileList {
    dir: PathBuf,
    #[allow(dead_code)]
    files: Vec<PathBuf>,
    #[allow(dead_code)]
    list_state: ListState,
}

#[allow(dead_code)]
impl DirFileList {
    pub fn new(dir: PathBuf) -> Self {
        Self {
            dir,
            files: Vec::new(),
            list_state: ListState::default(),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.dir
    }

    pub fn select_next(&mut self) {}

    pub fn select_previous(&mut self) {}

    pub fn selected_path(&self) -> Option<&Path> {
        None
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        let block = Block::bordered().title(format!("Files: {}", self.dir.display()));
        frame.render_widget(Paragraph::new("").block(block), area);
    }
}
