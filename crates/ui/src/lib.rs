mod activity_bar;
mod button;
mod change_list;
mod chat_sidebar;
mod checkbox;
mod code;
mod diff_view;
mod dock;
mod dragging;

mod entry_icon;
mod entry_list;
mod entry_name;
mod explorer;
mod file_icon;
mod file_view;
mod highlighting;
mod icon;
mod island;
mod keymap;
mod main_area;
mod menu;
mod menu_bar;
mod motion;
mod open_tabs;
#[cfg(test)]
mod painting;
mod pane;
mod panes;
mod picker;
mod popup;
mod project_sheet;
mod projects;
mod reveal;
mod review;
mod scale;
mod settings;
mod shortcut;
mod sidebar;
mod source_control;
mod tab_actions;
mod tab_bar;
mod tab_characters;
mod tab_folder;
mod text_field;
mod theme;
mod tooltip;

mod watching;
mod window_drag;
mod window_options;
mod workspace;

use std::{io, path::PathBuf};

use gpui::{App, AppContext, Focusable, QuitMode, TaskExt};
use gpui_platform::application;
use project::Library;
use workspace::Workspace;

pub fn run(folder: Option<PathBuf>) {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx| {
            motion::init(cx);
            watching::init(cx);
            start(folder, Library::of_user(), cx);
        });
}

fn start(folder: Option<PathBuf>, library: Option<Library>, cx: &mut App) {
    keymap::init(cx);
    file_icon::init(cx);
    let loading = projects::init(library, cx);
    open_main_window(folder, loading, cx);
    cx.activate(true);
}

fn open_main_window(folder: Option<PathBuf>, loading: io::Result<()>, cx: &mut App) {
    cx.open_window(window_options::main_window(), |window, cx| {
        let workspace = cx.new(|cx| {
            let mut workspace = Workspace::new(folder, cx);
            if let Err(error) = loading {
                workspace.error = Some(error.to_string());
            }
            workspace
        });
        workspace.focus_handle(cx).focus(window, cx);
        workspace
    })
    .detach_and_log_err(cx);
}
