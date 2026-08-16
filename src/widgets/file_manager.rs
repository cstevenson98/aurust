use std::{
    error,
    fmt::Error,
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
    filter: Box<dyn Fn(&Path) -> bool>,
}

pub enum ActivateResult {
    File(PathBuf),
    Navigated,
}

impl FileBrowser {
    pub fn new(root: PathBuf, filter: impl Fn(&Path) -> bool + 'static) -> std::io::Result<Self> {
        let mut browser = Self {
            files: fs::read_dir(&root)?.map(|e| e.unwrap().path()).collect(),
            root,
            list_state: ListState::default(),
            filter: Box::new(filter),
        };
        browser.refresh()?;
        Ok(browser)
    }

    pub fn refresh(&mut self) -> std::io::Result<()> {
        // read dir into self.files, sort, etc.
        self.list_state.select(Some(0));
        self.files = fs::read_dir(&self.root)?
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.is_dir() || (self.filter)(p))
            .collect();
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

    /// Navigate to the parent directory, if any.
    pub fn go_up(&mut self) -> std::io::Result<()> {
        if self.root.pop() {
            self.refresh()?;
        }
        Ok(())
    }

    pub fn activate_selected(&mut self) -> std::io::Result<ActivateResult> {
        let Some(path) = self.selected_path() else {
            return Err(std::io::Error::other("no selection"));
        };
        if path.is_dir() {
            self.root = path.to_path_buf();
            self.refresh()?;
            Ok(ActivateResult::Navigated)
        } else {
            Ok(ActivateResult::File(path.to_path_buf()))
        }
    }

    #[allow(dead_code)]
    pub fn selected_path(&self) -> Option<&Path> {
        self.list_state
            .selected()
            .and_then(|idx| self.files.get(idx))
            .map(|p| p.as_path())
    }
}
