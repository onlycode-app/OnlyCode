# 0017: Projects of several folders

- Status: Accepted
- Date: 2026-12-27

## Context

The app could only open one folder. Work often spans several, such as an API and its website, and the user wants to give that group a name and find it again.

## Decision

**A project is a name, one or more folders, and its chats.** The left pane lists the projects, and each one opens like a folder to show its chats. A chat always belongs to a project, so "New chat" first asks to create one when no project is open.

Opening a folder without creating a project still works, and saves nothing.

**Projects are saved in the settings of the user, in `projects.json`, not in the folders.** A file in a folder would show up in git, and none of the folders owns the others.

| System | Folder |
|---|---|
| macOS | `~/Library/Application Support/OnlyCode` |
| Windows | `%APPDATA%\OnlyCode` |
| Linux | `$XDG_CONFIG_HOME/onlycode`, or `~/.config/onlycode` |

- Two projects cannot have the same name, because the name is how the user finds one.
- A folder cannot be added next to a folder that contains it, because its files and changes would be listed twice.
- With several folders, each one is a row at the top of the file tree, and paths start with its name.
- Changes are read in each folder, so the folders can belong to different git repositories.

**On Windows and Linux, the app draws its own menu bar.** GPUI only shows menus on macOS. Both use the same list of menus.

## Consequences

- If one folder of a project is missing, the project does not open and the error names the folder.
- A chat only has a title until agents exist.
- Projects and chats cannot be renamed, edited or deleted in the app yet.
- The app does not reopen the last project when it starts.
