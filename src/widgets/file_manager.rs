use std::path::{Path, PathBuf};

use ratatui::{
    Frame,
    layout::Rect,
    widgets::{Block, ListState, Paragraph},
};

/// Selectable list of files in a directory.
pub struct FileManager {
    root_path: PathBuf,
    #[allow(dead_code)]
    files: Vec<PathBuf>,
}

#[allow(dead_code)]
impl FileManager {
    pub fn new(root_path: PathBuf) -> Self {
        Self {
            root_path,
            files: Vec::new(),
        }
    }

    pub fn dir(&self) -> &Path {
        &self.root_path
    }

    pub fn select_next(&mut self) {}

    pub fn select_previous(&mut self) {}

    pub fn selected_path(&self) -> Option<&Path> {
        None
    }
}

#[allow(dead_code)]
pub struct FileWidget {
    list_state: ListState,
    file_manager: FileManager,
}

impl FileWidget {
    pub fn new(root_path: PathBuf) -> Self {
        Self {
            list_state: ListState::default(),
            file_manager: FileManager::new(root_path),
        }
    }

    pub fn render(&mut self, frame: &mut Frame, area: Rect) {
        let block =
            Block::bordered().title(format!("Files: {}", self.file_manager.root_path.display()));
        frame.render_widget(Paragraph::new("").block(block), area);
    }
}
