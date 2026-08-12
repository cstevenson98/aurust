# Nested widgets / children

Nesting in ratatui is **layout + draw into smaller rectangles**, not a React-style tree that magically walks itself. You can build helpers, but full automatic recursion is awkward in Rust for type reasons.

## What “nested” means here

A parent gets an `area: Rect`. It **splits** that into child rects, then each child draws into its rect:

```text
┌──────── entire frame ────────┐
│ ┌─ files ─┐ ┌── player ────┐ │
│ │ list    │ │ status       │ │
│ │         │ │ ┌ waveform ┐ │ │  ← nested inside player
│ │         │ │ └──────────┘ │ │
│ └─────────┘ └──────────────┘ │
└──────────────────────────────┘
```

Parent does not “contain” child objects long-term. It **borrows data**, **computes sub-areas**, **calls render** on children.

## Manual nesting (the usual way)

Inside a widget’s `render` (or in `App::draw`):

```rust
fn render(self, area: Rect, buf: &mut Buffer) {
    // 1. split this area
    let [header, body] = Layout::vertical([
        Constraint::Length(3),
        Constraint::Fill(1),
    ])
    .areas(area);

    // 2. draw children into pieces
    Block::bordered().title("Player").render(header, buf);
    Waveform { samples: self.samples }.render(body, buf);
}
```

Same idea one level up in `App::draw`: split screen → file list area + player area → each child may split again.

**Mental model:** nesting = *rectangles inside rectangles*, not *owned component instances inside parent components*.

## Nested + stateful

State still lives outside the throwaway widgets. Nesting doesn’t change that:

```rust
struct App {
    files: FileBrowser,          // list_state inside
    player: PlayerState,         // maybe scroll, cursor, etc.
}

fn draw(&mut self, frame: &mut Frame) {
    let [file_area, player_area] = Layout::horizontal([...]).areas(frame.area());

    frame.render_stateful_widget(
        FileList { root: self.files.root(), files: self.files.files() },
        file_area,
        self.files.list_state_mut(),
    );

    // PlayerPanel can split player_area and draw nested bits itself
    frame.render_widget(
        PlayerPanel { status: self.player.status(), /* ... */ },
        player_area,
    );
}
```

If a *child* needs its own `ListState`, that state lives in `App` / `FileBrowser` / `PlayerState`, and you pass `&mut` down when you call `StatefulWidget::render`.

## Can a helper recurse automatically?

**Partially yes, fully “like React” not really.**

### What a helper *can* do easily

A helper that takes a **layout description** and a list of **already-built draw closures** (or similar):

```rust
// Pseudocode idea — not idiomatic ratatui core API
fn split_and_draw(
    area: Rect,
    buf: &mut Buffer,
    direction: Direction,
    constraints: &[Constraint],
    children: &mut [dyn FnMut(Rect, &mut Buffer)],
) {
    let areas = Layout::new(direction, constraints).split(area);
    for (child_area, child) in areas.iter().zip(children.iter_mut()) {
        child(*child_area, buf);
    }
}
```

That’s just “split, then call each child.” Recursion works if a child itself calls `split_and_draw` again. You’re still writing the tree explicitly; the helper only removes boilerplate.

### What’s hard to automate in Rust

A generic “component tree that recurses over itself” runs into Rust’s type system:

1. **Widgets are different types**  
   `FileList`, `PlayerPanel`, `Paragraph` are not the same type. A `Vec<Widget>` doesn’t work unless you erase types (`enum`, or `Box<dyn …>`).

2. **`Widget::render` takes `self` by value**  
   Trait objects (`dyn Widget`) don’t work the same way as owned `self` methods. Ratatui has `WidgetRef` for `&self` rendering partly for this.

3. **State types differ**  
   One child wants `ListState`, another wants something else. A recursive walker needs a place to put *heterogeneous* state — usually an enum or separate fields on `App`, not one recursive `State` blob.

4. **Borrow checker**  
   Parent wants `&mut` to several state pieces while building children. Deep automatic trees make those borrows painful; flat `App` state + explicit draw is easier.

So: **recursive layout helpers = fine.**  
**Automatic component framework that owns a tree of nested stateful widgets = fighting Rust / reinventing a UI framework.**

## Patterns that scale without a framework

**1. Explicit `draw` (best while learning)**  
`App::draw` is the tree. Clear and boring.

**2. Parent widget composites children**  
`PlayerPanel::render` splits and draws nested widgets. Nesting lives in one file.

**3. Screen / section structs**  
```rust
struct PlayerSection { /* state */ }
impl PlayerSection {
    fn draw(&mut self, frame: &mut Frame, area: Rect) { /* split + render_* */ }
}
```
Still manual, but groups nested UI.

**4. Enum “pages” or “focus”** (when UI modes differ)  
Not recursion — a match on what to show.

## Tiny nested example building on FileBrowser

```rust
// PlayerPanel nests a status line + a placeholder body
impl Widget for PlayerPanel<'_> {
    fn render(self, area: Rect, buf: &mut Buffer) {
        let [top, bottom] = Layout::vertical([
            Constraint::Length(3),
            Constraint::Fill(1),
        ])
        .areas(area);

        Paragraph::new(format!("Status: {}", self.status))
            .block(Block::bordered().title("Player"))
            .render(top, buf);

        Paragraph::new("waveform goes here")
            .render(bottom, buf);
    }
}
```

`App` still only does the top split (files | player). Player nests further **inside its own `render`**. No recursive engine required.

## Practical advice

- Think **areas**, not **component instances**.
- Put nested layout in the parent’s `render` / `draw`.
- Keep state in wrappers like `FileBrowser`, not in the nested draw structs.
- Use a small `split_and_draw` helper if repetition bugs you.
- Skip a recursive component tree until you actually need one — for a TUI player, you almost certainly don’t.

See also: [`file-browser-pattern.md`](file-browser-pattern.md).
