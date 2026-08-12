# FileBrowser pattern

Owned state that holds files + selection together, with a throwaway `StatefulWidget` for drawing.

## Shape

```text
App
 ├── FileBrowser          // owned state: files + selection
 ├── SoundFilePlayer
 └── exit

draw:
  FileList { .. }  + &mut file_browser.list_state  → render_stateful_widget
  PlayerPanel { status }                           → render_widget
```

## `FileBrowser` — owned state (not a widget)

```rust
use std::path::{Path, PathBuf};
use ratatui::widgets::ListState;

pub struct FileBrowser {
    root: PathBuf,
    files: Vec<PathBuf>,
    list_state: ListState,
}

impl FileBrowser {
    pub fn new(root: PathBuf) -> std::io::Result<Self> {
        let mut browser = Self {
            root,
            files: Vec::new(),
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

    pub fn files(&self) -> &[PathBuf] {
        &self.files
    }

    pub fn root(&self) -> &Path {
        &self.root
    }

    pub fn list_state_mut(&mut self) -> &mut ListState {
        &mut self.list_state
    }

    pub fn select_next(&mut self) {
        self.list_state.select_next();
    }

    pub fn select_previous(&mut self) {
        self.list_state.select_previous();
    }

    pub fn selected_path(&self) -> Option<&Path> {
        self.list_state
            .selected()
            .and_then(|i| self.files.get(i))
            .map(|p| p.as_path())
    }
}
```

One type answers: what’s on disk, what’s selected, move selection.

## `FileList` — throwaway view

```rust
use ratatui::{
    buffer::Buffer,
    layout::Rect,
    widgets::{Block, List, ListItem, ListState, StatefulWidget},
};
use std::path::{Path, PathBuf};

pub struct FileList<'a> {
    pub root: &'a Path,
    pub files: &'a [PathBuf],
}

impl StatefulWidget for FileList<'_> {
    type State = ListState;

    fn render(self, area: Rect, buf: &mut Buffer, state: &mut Self::State) {
        let items = self.files.iter().map(|p| {
            let name = p.file_name().unwrap_or_default().to_string_lossy();
            ListItem::new(name)
        });

        let list = List::new(items)
            .highlight_symbol("> ")
            .block(Block::bordered().title(format!("Files: {}", self.root.display())));

        StatefulWidget::render(list, area, buf, state);
    }
}
```

No ownership of paths or selection — just borrows for this frame.

## `App` wires it

```rust
pub struct App {
    exit: bool,
    sound_file_player: SoundFilePlayer,
    files: FileBrowser,
}

impl App {
    pub fn new() -> std::io::Result<Self> {
        Ok(Self {
            exit: false,
            sound_file_player: SoundFilePlayer::new(Some(
                "wavs/hindrance-of-a-fish.wav".into(),
            ))?,
            files: FileBrowser::new("wavs".into())?,
        })
    }

    fn draw(&mut self, frame: &mut Frame) {
        let [file_area, player_area] =
            Layout::horizontal([Constraint::Percentage(40), Constraint::Percentage(60)])
                .areas(frame.area());

        frame.render_stateful_widget(
            FileList {
                root: self.files.root(),
                files: self.files.files(),
            },
            file_area,
            self.files.list_state_mut(),
        );

        frame.render_widget(
            PlayerPanel {
                status: self.sound_file_player.status(),
            },
            player_area,
        );
    }

    fn handle_events(&mut self) -> std::io::Result<()> {
        // ... same key read as now ...
        match code {
            KeyCode::Char(' ') => self.sound_file_player.toggle(),
            KeyCode::Down => self.files.select_next(),
            KeyCode::Up => self.files.select_previous(),
            KeyCode::Enter => {
                if let Some(path) = self.files.selected_path() {
                    // load into player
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
```

## Mental model

| Type | Lives | Job |
|---|---|---|
| `FileBrowser` | On `App`, across frames | Files + selection + helpers |
| `FileList` | Built in `draw`, discarded | How to paint that state |
| `ListState` | Inside `FileBrowser` | Which row is highlighted |

Events mutate `FileBrowser`. Draw borrows from it into `FileList` and passes `&mut ListState` to `render_stateful_widget`. You don’t manage “files list” and “list state” as two loose `App` fields — the browser owns both; you only split **state object** vs **draw recipe**.
