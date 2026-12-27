use gpui::{Action, App, Menu, MenuItem, actions};
use project::Whitespace;

use crate::{pane::Pane, panes::layout::Layout, settings};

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
        ToggleAutosave,
        ToggleFolds,
        ToggleReviewed,
        ToggleSecondarySidebar,
        ToggleSidebar,
        ToggleWhitespace,
        ToggleWrap,
        Undo,
        UndoRevert,
        ZoomIn,
        ZoomOut
    ]
);

#[derive(Clone, PartialEq, Action)]
#[action(namespace = onlycode, no_json)]
pub struct TogglePane(pub Pane);

pub fn update(layout: &Layout, cx: &mut App) {
    cx.set_menus([
        Menu::new("OnlyCode").items([MenuItem::action("Quit OnlyCode", Quit)]),
        Menu::new("File").items([
            MenuItem::action("New Project…", NewProject),
            MenuItem::action("Open Folder…", OpenFolder),
            MenuItem::action("Save", Save),
            autosave(cx),
            MenuItem::action("Close Tab", CloseTab),
        ]),
        Menu::new("Edit").items([
            MenuItem::action("Undo", Undo),
            MenuItem::action("Undo Revert", UndoRevert),
            MenuItem::separator(),
            MenuItem::action("Copy", Copy),
            MenuItem::action("Find…", Find),
        ]),
        view_menu(layout),
        review_menu(cx),
        Menu::new("Window").items([
            MenuItem::action("Next Tab", NextTab),
            MenuItem::action("Previous Tab", PreviousTab),
        ]),
    ]);
}

fn view_menu(layout: &Layout) -> Menu {
    let toggles = Pane::ALL.map(|pane| MenuItem::Action {
        name: pane.label().into(),
        action: Box::new(TogglePane(pane)),
        os_action: None,
        checked: layout.is_shown(pane),
        disabled: false,
    });
    let others = [
        MenuItem::separator(),
        MenuItem::action("Show or Hide Sidebar", ToggleSidebar),
        MenuItem::action("Show or Hide Secondary Sidebar", ToggleSecondarySidebar),
        MenuItem::separator(),
    ];
    let items = toggles.into_iter().chain(others).chain(code_sizes());
    Menu::new("View").items(items)
}

pub fn settings_items(cx: &App) -> Vec<MenuItem> {
    let mut items = vec![autosave(cx)];
    items.extend(code_toggles(cx));
    items.push(MenuItem::separator());
    items.extend(code_sizes());
    items
}

fn autosave(cx: &App) -> MenuItem {
    MenuItem::action("Autosave", ToggleAutosave).checked(settings::get(cx).autosaves)
}

fn code_sizes() -> [MenuItem; 3] {
    [
        MenuItem::action("Bigger Code", ZoomIn),
        MenuItem::action("Smaller Code", ZoomOut),
        MenuItem::action("Default Code Size", ResetZoom),
    ]
}

fn code_toggles(cx: &App) -> [MenuItem; 3] {
    let settings = settings::get(cx);
    let ignores_whitespace = settings.whitespace == Whitespace::Ignored;
    [
        MenuItem::action("Hide Unchanged Lines", ToggleFolds).checked(settings.folds_lines),
        MenuItem::action("Wrap Long Lines", ToggleWrap).checked(settings.wraps_lines),
        MenuItem::action("Ignore Whitespace", ToggleWhitespace).checked(ignores_whitespace),
    ]
}

fn review_menu(cx: &App) -> Menu {
    let items = [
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
    ];
    Menu::new("Review").items(items.into_iter().chain(code_toggles(cx)))
}
