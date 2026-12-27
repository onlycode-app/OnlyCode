use project::Library;

use super::*;
use crate::menu::ToggleSidebar;

#[gpui::test]
fn restores_the_layout_of_the_last_time(cx: &mut TestAppContext) {
    let settings = tempfile::tempdir().unwrap();
    let folder = sample_folder();
    let open = |cx: &mut TestAppContext| {
        let library = Library::new(settings.path());
        open_window_with(Some(folder.path().into()), Some(library), cx).1
    };
    let file = settings.path().join("layout.json");
    let shown = |cx: &mut VisualTestContext| [bounds("explorer", cx), bounds("chat-sidebar", cx)];

    let mut window = open(cx);
    show_git(&mut window);
    stack_git_below_chats(&mut window);
    let edge = bounds("resize-right-column", &mut window).center();
    drag(edge, edge - point(px(50.), px(0.)), &mut window);
    rest(&mut window);
    let last = shown(&mut window);

    let mut window = open(cx);
    assert_eq!(shown(&mut window), last);
    window.dispatch_action(menu::TogglePane(Pane::Chats));
    window.dispatch_action(ToggleSidebar);
    rest(&mut window);
    let mut window = open(cx);
    assert!(is_shown("changes", &mut window) && !is_shown("chat-sidebar", &mut window));
    assert!(!is_shown("explorer", &mut window));

    let start = bounds("activity-bar", &mut window).center();
    let right = start + point(px(900.), px(0.));
    hold_at(start, right, &mut window);
    release(right, &mut window);
    rest(&mut window);
    let bar = bounds("activity-bar", &mut window);
    let mut window = open(cx);
    assert_eq!(bounds("activity-bar", &mut window), bar);
    assert!(bar.left() > px(200.) && is_shown("activity-Explorer", &mut window));

    let partial = r#"{
        "left": {"width": 1, "is_hidden": false, "panes": [
            {"name": "git", "is_open": true, "share": 0},
            {"name": "gone", "is_open": true, "share": 1},
            {"name": "git", "is_open": true, "share": 1}
        ]},
        "right": {"width": 300, "is_hidden": false, "panes": []}
    }"#;
    fs::write(&file, partial).unwrap();
    let mut window = open(cx);
    assert!(is_shown("changes", &mut window) && !is_shown("explorer", &mut window));
    assert_eq!(sidebar_width(&mut window), px(160.));
    assert!(is_shown("activity-Explorer", &mut window));
    assert_eq!(
        column(Side::Right, &mut window).unwrap().size.width,
        px(300.)
    );
    assert!(is_shown("chat-sidebar", &mut window));

    fs::write(&file, "broken").unwrap();
    let mut window = open(cx);
    assert!(is_shown("error", &mut window) && is_shown("explorer", &mut window));
}
