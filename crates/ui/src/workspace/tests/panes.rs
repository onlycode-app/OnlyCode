use super::*;
use crate::menu::{ToggleChat, ToggleFiles, ToggleGit, ToggleSecondarySidebar, ToggleSidebar};
use crate::settings;

const STEP: Duration = Duration::from_millis(40);

fn is_checked(name: &str, cx: &mut VisualTestContext) -> bool {
    let menus = cx.update(|_, cx| cx.get_menus().unwrap());
    let mut items = menus.into_iter().flat_map(|menu| menu.items);
    items.any(|item| match item {
        gpui::OwnedMenuItem::Action {
            name: item,
            checked,
            ..
        } => item == name && checked,
        _ => false,
    })
}

#[gpui::test]
fn slides_a_column_and_reverses_it(cx: &mut TestAppContext) {
    let text = "word ".repeat(300);
    let (_folder, mut window) = open_changes(&[("a.md", "", &text)], 1400., cx);
    let cx = &mut window;
    let shown = bounds("left-column", cx);
    let narrow = bounds("new-line-0", cx).size;
    cx.dispatch_action(ToggleSidebar);
    rest(cx);
    let wide = bounds("new-line-0", cx).size;
    assert!(narrow.width < wide.width && !is_shown("left-column", cx));
    assert!(!is_checked("Explorer", cx) && !is_checked("Git", cx));
    cx.dispatch_action(ToggleSidebar);
    rest(cx);

    cx.dispatch_action(ToggleSidebar);
    assert_eq!(bounds("left-column", cx), shown);
    draw(cx);
    draw(cx);
    let leaving = bounds("left-column", cx);
    assert!(leaving.left() < shown.left() && leaving.size == shown.size);
    assert_eq!(bounds("new-line-0", cx).size, wide);
    cx.dispatch_action(ToggleSidebar);
    assert!(is_near(bounds("left-column", cx).left(), leaving.left()));
    rest(cx);
    assert_eq!(bounds("left-column", cx), shown);
    assert_eq!(bounds("new-line-0", cx).size, narrow);

    cx.update(|_, cx| cx.set_reduce_motion(true));
    cx.dispatch_action(ToggleSidebar);
    assert!(!is_shown("left-column", cx));
}

#[gpui::test]
fn shows_and_hides_each_pane_of_a_column(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_changes(&[("a.md", "a\n", "b\n")], 1400., cx);
    let cx = &mut window;
    cx.dispatch_action(ToggleChat);
    rest(cx);
    stack_git_below_chats(cx);
    assert!(is_shown("explorer", cx) && !is_shown("activity-Git", cx));
    let column = bounds("right-column", cx);
    let (chats, git) = (bounds("chat-sidebar", cx), bounds("changes", cx));

    cx.dispatch_action(ToggleGit);
    next_frame(STEP, cx);
    let leaving = bounds("changes", cx);
    assert!(leaving.top() > git.top() && is_near(leaving.size.height, git.size.height));
    assert!(bounds("chat-sidebar", cx).size.height > chats.size.height);
    rest(cx);
    assert!(!is_shown("changes", cx) && !is_checked("Git", cx) && is_checked("Chats", cx));
    assert_eq!(bounds("chat-sidebar", cx), column);

    cx.dispatch_action(ToggleGit);
    rest(cx);
    cx.dispatch_action(ToggleChat);
    next_frame(STEP, cx);
    assert!(bounds("chat-sidebar", cx).top() < chats.top());
    rest(cx);
    assert!(!is_shown("chat-sidebar", cx));
    assert_eq!(bounds("changes", cx), column);

    cx.dispatch_action(ToggleGit);
    rest(cx);
    assert!(!is_shown("right-column", cx));
    cx.dispatch_action(ToggleSecondarySidebar);
    rest(cx);
    assert!(is_shown("changes", cx) && !is_shown("chat-sidebar", cx));
    cx.dispatch_action(ToggleSecondarySidebar);
    rest(cx);
    cx.dispatch_action(ToggleChat);
    rest(cx);
    assert!(is_shown("chat-sidebar", cx) && !is_shown("changes", cx));
    cx.dispatch_action(ToggleGit);
    rest(cx);
    assert_eq!(
        [bounds("chat-sidebar", cx), bounds("changes", cx)],
        [chats, git]
    );

    press("commit-message", cx);
    cx.dispatch_action(ToggleGit);
    rest(cx);
    keys("space", cx);
    assert!(is_shown("reviewed-1-1", cx));
}

#[gpui::test]
fn shows_one_pane_at_a_time_in_the_sidebar(cx: &mut TestAppContext) {
    let (_, mut window) = open_window(None, cx);
    let cx = &mut window;
    press("explorer-open-folder", cx);
    choose(&sample_folder(), cx);
    assert!(is_shown("entry-0", cx) && is_shown("active-activity-Explorer", cx));
    let sidebar = bounds("explorer", cx);

    press("activity-Git", cx);
    assert!(!is_shown("explorer", cx) && is_shown("active-activity-Git", cx));
    assert_eq!(bounds("changes", cx), sidebar);
    assert!(is_checked("Git", cx) && !is_checked("Explorer", cx));
    press("active-activity-Git", cx);
    rest(cx);
    assert!(!is_shown("left-column", cx) && is_shown("activity-bar", cx));
    press("activity-Explorer", cx);
    rest(cx);
    assert_eq!(bounds("explorer", cx), sidebar);
    cx.dispatch_action(ToggleFiles);
    rest(cx);
    assert!(!is_shown("left-column", cx));
    cx.dispatch_action(ToggleFiles);
    rest(cx);

    let edge = bounds("resize-left-column", cx).center();
    let bar = bounds("activity-bar", cx);
    assert!(is_near(
        edge.x,
        bar.right() + DEFAULT_WIDTH + island::MARGIN * 0.5
    ));
    drag(edge, point(px(320.), edge.y), cx);
    assert!(is_near(
        bounds("resize-left-column", cx).center().x,
        px(320.)
    ));
}

#[gpui::test]
fn changes_settings_from_the_gear(cx: &mut TestAppContext) {
    let (_, mut window) = open_window(None, cx);
    let cx = &mut window;
    let gear = bounds("activity-Settings", cx);
    assert!(gear.bottom() > bounds("activity-bar", cx).bottom() - px(20.));
    let wraps = |cx: &mut VisualTestContext| cx.update(|_, cx| settings::get(cx).wraps_lines);
    let before = wraps(cx);
    press("activity-Settings", cx);
    draw(cx);
    let menu = bounds("settings-menu", cx);
    let height = cx.update(|window, _| window.viewport_size().height);
    assert!(menu.bottom() <= height);
    press("choice-Wrap Long Lines", cx);
    draw(cx);
    assert!(!is_shown("settings-menu", cx) && wraps(cx) != before);

    press("activity-Settings", cx);
    draw(cx);
    press("main-area", cx);
    draw(cx);
    assert!(!is_shown("settings-menu", cx));
}
