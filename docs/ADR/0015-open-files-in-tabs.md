# 0015: Open files in tabs

- Status: Accepted
- Date: 2026-12-22

## Context

The app opened one file at a time. Moving between two files meant finding them again in the explorer, and lost the position in each file.

## Decision

Each open file has a tab above the code, with its icon from the explorer. `OpenTabs`, in `ui`, holds the list and which tab is active.

- Clicking a file in the explorer opens a tab just after the active one. If the file already has a tab, that tab becomes active and the file is read again.
- Clicking a tab does not read the file again.
- Each tab keeps its scroll position.
- Closing the active tab shows the one on its right, or on its left if it was the last.
- Tabs with the same file name also show enough parent folders to tell them apart, such as `ui/src`.
- Opening another folder closes all tabs.
- Changes open in their own tab, marked "(Working Tree)", apart from the tab of the file. This works like VS Code. Before, changes were shown over the tabs.
- A tab of changes starts as a preview, with its name in italics. The next changes opened take its place, so reviewing many files does not open many tabs. A double click on the tab or in the list of changes keeps the tab.
- Files never open as previews.
- The buttons for the active tab are at the right of the tab bar.

| Action | macOS | Linux and Windows |
|---|---|---|
| Close the active tab | Cmd+W | Ctrl+W |
| Close any tab | Middle click | Middle click |
| Next tab | Ctrl+Tab | Ctrl+Tab |
| Previous tab | Ctrl+Shift+Tab | Ctrl+Shift+Tab |

Highlighting of ADR 0009 continues in tabs that are not active. A path has only one file tab, so the path tells which tab receives the colors. Closing a tab stops its work.

## Consequences

- Every open file, and the changes in every tab, stay in memory. Changes in a tab that is not active are read again when it becomes active.
- Tabs are not restored when the app starts again.
- Closing a tab will need to ask about unsaved changes, once files can be edited.
