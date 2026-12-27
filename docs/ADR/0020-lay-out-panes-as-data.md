# 0020: Lay out panes as data

- Status: Accepted
- Date: 2026-12-27

## Context

The chats, the files and git were placed by hand around the code, each with its own flag, width and rendering. We want to show and hide each one, move them later, and add new ones cheaply.

Zed and VS Code both keep tools in fixed areas at the edges and split only the editors freely. In Zed, each tool is an object behind a trait, because extensions of the app register them at run time.

## Decision

**`Pane` is a closed enum.** One file says what each pane is called, which action shows or hides it, its icon and how it is drawn. All our panes are known when the app is compiled, so a trait and a registry would add nothing. The compiler points at everything a new pane must define.

**`Panes` is the only owner of the layout.** It holds a column on each side of the code, and each column holds a list of panes with their share of the height. It knows sizes, what is shown and how far each movement is. It knows nothing about the content of a pane.

**`dock` draws any column** from that data, on either side. No pane knows where it is.

**One column is a sidebar, as in VS Code.** It shows one pane at a time, and a bar of icons beside it chooses which. The files and git start there, and the gear at the bottom of the bar opens the settings. The other column stacks its panes, and starts with the chats. The bar lists the panes of the sidebar in their order, so it needs no list of its own, and dragging an icon moves its pane in that list.

**The sidebar starts on the left, and is dragged by its bar to the other side.** The two columns then swap places. There is no command for it: the layout is changed by moving the thing itself, as for a pane. The column itself knows that it is the sidebar, so nothing else stores the side.

**A pane is dragged by its header, and shown or hidden from the bar or the View menu.** On macOS, the app moves the window itself, from the space around the window buttons and the tabs, because the system would otherwise take the drag of a header at the top.

**The code is not a pane.** It takes the room that is left. Splitting it would be a separate tree inside the main area, not a change to the columns.

## Consequences

- Adding a pane means a new variant of `Pane` and its place in the default layout.
- The files and git are not visible together, unless one of them is dragged to the other column.
- Moving a pane means moving its entry from one list to another. The old entry stays, empty, until it has shrunk away.
- Code is wrapped once, for its final width, when a column starts to move. Wrapping it at every frame would be slow in large files and make the text jump.
- Shortcuts slide panes too: an action does not know if it comes from a key or from the menu.
- The layout is saved for the whole app, in `layout.json` beside the saved projects, once a change is finished. Panes are saved by name: an unknown one is ignored and a new one takes its default place.
- A pane in its own window is not covered: the panes are drawn by the `Workspace`, which belongs to one window.
