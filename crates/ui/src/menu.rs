use gpui::{App, Menu, MenuItem, actions};
use project::Whitespace;

use crate::settings;

actions!(
    onlycode,
    [
        CloseSearch,
        CloseTab,
        CommitChanges,
        Copy,
        Find,
        FindNext,
        FindPrevious,
        HideFullName,
        NextChange,
        NextFile,
        NewProject,
        NextTab,
        OpenFile,
        OpenFolder,
        Paste,
        PreviousChange,
        PreviousFile,
        PreviousTab,
        Quit,
        ResetZoom,
        RevertChange,
        Save,
        ShowChanges,
        ShowFiles,
        ToggleAutosave,
        ToggleChat,
        ToggleFolds,
        ToggleReviewed,
        ToggleSidebar,
        ToggleWhitespace,
        ToggleWrap,
        Undo,
        UndoRevert,
        ZoomIn,
        ZoomOut
    ]
);

pub fn update(cx: &mut App) {
    cx.set_menus([
        Menu::new("OnlyCode").items([MenuItem::action("Quit OnlyCode", Quit)]),
        Menu::new("File").items([
            MenuItem::action("New Project…", NewProject),
            MenuItem::action("Open Folder…", OpenFolder),
            MenuItem::action("Save", Save),
            MenuItem::action("Autosave", ToggleAutosave).checked(settings::get(cx).autosaves),
            MenuItem::action("Close Tab", CloseTab),
        ]),
        Menu::new("Edit").items([
            MenuItem::action("Undo", Undo),
            MenuItem::action("Undo Revert", UndoRevert),
            MenuItem::separator(),
            MenuItem::action("Copy", Copy),
            MenuItem::action("Find…", Find),
        ]),
        view_menu(),
        review_menu(cx),
        Menu::new("Window").items([
            MenuItem::action("Next Tab", NextTab),
            MenuItem::action("Previous Tab", PreviousTab),
        ]),
    ]);
}

fn view_menu() -> Menu {
    Menu::new("View").items([
        MenuItem::action("Files", ShowFiles),
        MenuItem::action("Git", ShowChanges),
        MenuItem::action("Show or Hide Chats", ToggleChat),
        MenuItem::action("Show or Hide Files and Git", ToggleSidebar),
        MenuItem::separator(),
        MenuItem::action("Bigger Code", ZoomIn),
        MenuItem::action("Smaller Code", ZoomOut),
        MenuItem::action("Default Code Size", ResetZoom),
    ])
}

fn review_menu(cx: &App) -> Menu {
    let settings = settings::get(cx);
    let ignores_whitespace = settings.whitespace == Whitespace::Ignored;
    Menu::new("Review").items([
        MenuItem::action("Mark as Reviewed", ToggleReviewed),
        MenuItem::action("Revert Change", RevertChange),
        MenuItem::action("Commit", CommitChanges),
        MenuItem::separator(),
        MenuItem::action("Next Change", NextChange),
        MenuItem::action("Previous Change", PreviousChange),
        MenuItem::action("Next File", NextFile),
        MenuItem::action("Previous File", PreviousFile),
        MenuItem::action("Open File", OpenFile),
        MenuItem::separator(),
        MenuItem::action("Hide Unchanged Lines", ToggleFolds).checked(settings.folds_lines),
        MenuItem::action("Wrap Long Lines", ToggleWrap).checked(settings.wraps_lines),
        MenuItem::action("Ignore Whitespace", ToggleWhitespace).checked(ignores_whitespace),
    ])
}
