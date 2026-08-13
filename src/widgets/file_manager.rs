use std::{
    fs,
    path::{Path, PathBuf},
};

use ratatui::widgets::ListState;

use super::file_list::FileList;

/// Selectable list of files in a directory.
pub struct FileBrowser {
    files: Vec<PathBuf>,
    root: PathBuf,
    list_state: ListState,
}

impl FileBrowser {
    pub fn new(root: PathBuf) -> std::io::Result<Self> {
        let mut browser = Self {
            files: fs::read_dir(&root)?.map(|e| e.unwrap().path()).collect(),
            root,
            list_state: ListState::default(),
        };
        browser.refresh()?;
        Ok(browser)
    }

    pub fn refresh(&mut self) -> std::io::Result<()> {
        // read dir into self.files, sort, etc.
        self.list_state.select(Some(0));
        Ok(())
    }

    /// Borrow a draw-time widget and its selection state together.
    pub fn list_widget(&mut self) -> (FileList<'_>, &mut ListState) {
        (
            FileList {
                root: &self.root,
                files: &self.files,
            },
            &mut self.list_state,
        )
    }

    pub fn select_next(&mut self) {
        self.list_state.select_next();
    }
    pub fn select_previous(&mut self) {
        self.list_state.select_previous();
    }

    #[allow(dead_code)]
    pub fn selected_path(&self) -> Option<&Path> {
        self.list_state
            .selected()
            .and_then(|idx| self.files.get(idx))
            .map(|p| p.as_path())
    }
}
