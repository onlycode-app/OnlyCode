mod acting;
mod branches;
mod chats;
mod diffs;
mod editing;
mod file_tabs;
mod folders;
mod layouts;
mod names;
mod painting;
mod pane_drags;
mod panes;
mod projects;
mod reading;
mod reviews;
mod sidebar_drags;
mod source_control;
mod support;

use std::{fs, process::Command, time::Duration};

use gpui::{
    Entity, Modifiers, MouseButton, Pixels, ScrollDelta, ScrollEvent, TestAppContext,
    VisualTestContext, point, px, size,
};
use highlight::Token;
use tempfile::TempDir;

use super::*;
use crate::{
    island, keymap, menu,
    pane::Pane,
    panes::layout::{DEFAULT_WIDTH, Side},
    scale::ROW_HEIGHT,
    sidebar,
};
use support::*;

#[gpui::test]
fn opens_a_folder_and_toggles_its_directories(cx: &mut TestAppContext) {
    let folder = sample_folder();
    let (workspace, window) = open_window(Some("/missing-folder".into()), cx);
    assert!(error(&workspace, &window).is_some());

    let (workspace, mut window) = open_window(None, cx);
    let cx = &mut window;
    let failure = Err(std::io::Error::other("no file picker").into());
    workspace.update(cx, |workspace, cx| workspace.open_choice(failure, cx));
    assert_eq!(error(&workspace, cx).as_deref(), Some("no file picker"));

    assert_eq!(
        cx.debug_bounds("activity-bar").unwrap().left(),
        island::MARGIN
    );
    click("open-folder", cx);
    choose(&folder, cx);
    assert_eq!(error(&workspace, cx), None);
    assert!(cx.debug_bounds("open-folder").is_none());
    assert_eq!(names(&workspace, cx), ["app", "README.md"]);
    let folder_icon = cx.debug_bounds("icon-folder-app").unwrap();
    let file_icon = cx.debug_bounds("icon-readme").unwrap();
    assert_eq!(file_icon.left(), folder_icon.left());
    assert_eq!(file_icon.size, folder_icon.size);
    assert_eq!(file_icon.size.width, px(16.));
    click("entry-0", cx);
    assert!(cx.debug_bounds("icon-folder-app-open").is_some());
    click("entry-0", cx);
    assert!(cx.debug_bounds("icon-chevron").is_none());
    assert!(cx.debug_bounds("icon-folder-open").is_none());

    let bar = cx.debug_bounds("activity-bar").unwrap().size.width;
    let window_width = cx.update(|window, _| window.viewport_size().width);
    assert_eq!(
        cx.debug_bounds("entry-0").unwrap().right(),
        column(Side::Left, cx).unwrap().right() - sidebar::ROW_MARGIN
    );

    assert_eq!(sidebar_width(cx), DEFAULT_WIDTH);
    let island = column(Side::Left, cx).unwrap();
    let window_height = cx.update(|window, _| window.viewport_size().height);
    assert_eq!(island.top(), menu_bar_height(cx) + island::MARGIN);
    assert_eq!(island.bottom(), window_height - island::MARGIN);
    let handle = cx.debug_bounds("resize-left-column").unwrap();
    let sidebar_edge = column(Side::Left, cx).unwrap().right();
    let main_edge = cx.debug_bounds("main-area").unwrap().left();
    assert_eq!([handle.left(), handle.right()], [sidebar_edge, main_edge]);
    drag_sidebar_to(px(400.), cx);
    assert_eq!(sidebar_width(cx), px(400.) - bar - island::MARGIN * 1.5);
    drag_sidebar_to(px(20.), cx);
    assert_eq!(sidebar_width(cx), px(160.));
    drag_sidebar_to(window_width - px(10.), cx);
    assert_eq!(
        sidebar_width(cx),
        window_width - bar - px(160.) - px(200.) - island::MARGIN * 4.
    );
    cx.simulate_resize(size(px(800.), px(600.)));
    cx.run_until_parked();
    assert_eq!(
        sidebar_width(cx),
        px(800.) - bar - px(160.) - px(200.) - island::MARGIN * 4.
    );
    let long_failure = Err(std::io::Error::other("long error ".repeat(100)).into());
    workspace.update(cx, |workspace, cx| workspace.open_choice(long_failure, cx));
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("entry-0").unwrap().right(),
        column(Side::Left, cx).unwrap().right() - sidebar::ROW_MARGIN
    );

    click("entry-0", cx);
    assert_eq!(names(&workspace, cx), ["app", "main.rs", "README.md"]);
    assert!(cx.debug_bounds("icon-folder-app").is_none());
    let icon = cx.debug_bounds("icon-folder-app-open").unwrap();
    let guide = cx.debug_bounds("guide-1-0").unwrap();
    assert_eq!(guide.center().x, icon.center().x);
    let row = cx.debug_bounds("entry-0").unwrap();
    assert_eq!(icon.left(), row.left() + sidebar::ROW_PADDING);
    let sidebar = column(Side::Left, cx).unwrap();
    assert_eq!(row.left() - sidebar.left(), sidebar::ROW_MARGIN);
    let (folder_name, file_name) = (cx.debug_bounds("name-0"), cx.debug_bounds("name-1"));
    let indent = file_name.unwrap().left() - folder_name.unwrap().left();
    assert_eq!(indent, px(16.));
    let row = cx.debug_bounds("entry-1").unwrap();
    assert_eq!(guide.top() - row.top(), px(4.));
    assert_eq!(row.bottom() - guide.bottom(), px(4.));
    assert!(cx.debug_bounds("guide-0-0").is_none());

    cx.simulate_keystrokes(keymap::OPEN_FOLDER);
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| None);
    cx.run_until_parked();
    assert_eq!(names(&workspace, cx), ["app", "main.rs", "README.md"]);

    click("entry-0", cx);
    assert_eq!(names(&workspace, cx), ["app", "README.md"]);

    fs::remove_dir_all(folder.path().join("app")).unwrap();
    click("entry-0", cx);
    assert!(error(&workspace, cx).is_some());

    let repository = sample_folder();
    git(&repository, &["init"]);
    git(&repository, &["add", "README.md", "app"]);
    cx.simulate_keystrokes(keymap::OPEN_FOLDER);
    choose(&repository, cx);
    assert!(cx.debug_bounds("file-view").is_none());
    click("entry-1", cx);
    assert!(cx.debug_bounds("file-view").is_some());
    assert!(cx.debug_bounds("line-0").is_some());
    assert!(cx.debug_bounds("line-1").is_none());
    let readme = repository.path().canonicalize().unwrap().join("README.md");
    workspace.read_with(cx, |workspace, cx| {
        assert!(workspace.is_open(&readme, cx));
        assert!(!workspace.is_open(repository.path(), cx));
    });

    let text = format!("{}\t`b`\t`c`", "- a\n".repeat(600));
    fs::write(&readme, text).unwrap();
    click("entry-1", cx);
    let highlights = highlights(&workspace, cx);
    assert_eq!(highlights.len(), 601);
    let strings = ["`b`", "`c`"].map(|text| (text.to_owned(), Token::String));
    assert_eq!(highlights[600], strings);

    fs::write(&readme, [0xff]).unwrap();
    click("entry-1", cx);
    assert!(cx.debug_bounds("error").is_some());
    assert!(cx.debug_bounds("file-view").is_some());

    cx.simulate_keystrokes(keymap::OPEN_FOLDER);
    choose(&repository, cx);
    assert!(cx.debug_bounds("error").is_none());
    assert!(cx.debug_bounds("file-view").is_none());
}
