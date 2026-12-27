# 0020: Lay out panes as data

- Status: Accepted
- Date: 2026-12-27

## Context

The chats, the files and git are shown and hidden, resized, reordered and moved between two columns. The sidebar itself changes side. When each of these had its own state, its own animation and its own kind of drag, every new gesture had to agree with all the others.

## Decision

**A `Layout` is a plain value.** It says which side the sidebar is on and, for each column, its width, whether it is hidden, and its panes in order. It holds no animation and no drag. Changing it means making another value, so cancelling is keeping the old one.

**A column is known by its role, not by its side.** The sidebar shows one pane at a time beside a bar of icons, as in VS Code. The stack shows its panes one above the other. The side is one field, so moving the sidebar changes that field and nothing else.

**`solve` turns a layout into rectangles.** It is the only code that knows where things go. A drop, its preview, the resting place and the drawing all use it, so they cannot disagree.

**`propose` turns a drag into the layout it would give.** Every drag goes through it: a pane, an icon, the bar and both kinds of handle. A resize shows its proposal while it is held. The others show where they would land. Releasing adopts the proposal, and Esc drops it.

**`Motion` knows only rectangles.** Each side of each rectangle keeps its distance to its target, and a spring brings it to zero. A change moves the target and not what is on screen, so any movement can be reversed or caught halfway. What a pane shows slides with it only when the pane appears or leaves. Otherwise it stays in place and is uncovered.

**`Panes::adopt` is the only way to replace the layout.** The workspace saves, updates the menu and moves the focus from one place, after it.

**`Pane` is a closed enum.** All our panes are known when the app is compiled, so a trait and a registry would add nothing. The compiler points at what each pane must define, except its entry in `Pane::ALL`.

**The code is not a pane.** It takes the room that is left. Splitting it would be a separate tree inside the main area.

**The layout is changed by moving the thing itself.** There is no setting for it. Panes can also be shown or hidden from the bar or the View menu.

## Consequences

- Adding a pane means a new variant of `Pane` and an entry in `Pane::ALL`. A saved layout that does not know it puts it in its default column.
- Everything is drawn at an absolute place in the window, so GPUI does not size the columns for us.
- Code is wrapped once, for its final width, when a column starts to move. Wrapping it at every frame would be slow in large files and make the text jump.
- On macOS, the room kept for the window buttons depends on how far something is under them, not on its side.
- The layout is saved for the whole app, in `layout.json`, each time it is adopted. Panes are saved by name.
- A pane in its own window is not covered: the panes are drawn by the `Workspace`, which belongs to one window.
