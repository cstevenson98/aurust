use std::path::{Path, PathBuf};

use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, List, ListItem, ListState, StatefulWidget},
};

pub struct FileList<'a> {
    pub root: &'a Path,
    pub files: &'a [PathBuf],
}

impl StatefulWidget for FileList<'_> {
    type State = ListState;

    fn render(self, area: Rect, buffer: &mut Buffer, state: &mut Self::State) {
        let items = self.files.iter().map(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            ListItem::new(name)
        });
        let list = List::new(items)
            .highlight_symbol("> ")
            .block(Block::bordered().title(format!("Files: {}", self.root.display())));
        list.render(area, buffer, state);
    }
}
