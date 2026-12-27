use super::*;
use crate::menu::ToggleChat;

const STEP: Duration = Duration::from_millis(40);

pub fn open_with_chats(cx: &mut TestAppContext) -> (TempDir, VisualTestContext) {
    let (folder, mut window) = open_changes(&[("a.md", "a\n", "b\n")], 1400., cx);
    window.dispatch_action(ToggleChat);
    rest(&mut window);
    (folder, window)
}

#[gpui::test]
fn drags_a_pane_to_another_place(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_with_chats(cx);
    let cx = &mut window;
    let (sidebar, column) = (bounds("left-column", cx), bounds("right-column", cx));

    let above = column.origin + point(px(40.), px(20.));
    hold("header-Git", above, cx);
    rest(cx);
    let lifted = bounds("lifted-pane", cx);
    assert_eq!(lifted.origin, above - point(px(35.), px(17.)));
    assert_eq!(lifted.size.width, sidebar.size.width);
    let landing = bounds("landing", cx);
    assert_eq!(landing.origin, column.origin);
    release(above, cx);
    next_frame(STEP, cx);
    assert!(bounds("changes", cx).bottom() < landing.bottom());
    rest(cx);
    assert!(!is_shown("lifted-pane", cx) && !is_shown("landing", cx));
    assert_eq!(bounds("changes", cx), landing);
    assert!(is_near(
        bounds("chat-sidebar", cx).bottom(),
        column.bottom()
    ));
    assert_eq!(bounds("explorer", cx), sidebar);

    for header in ["header-Git", "header-Chats"] {
        hold(header, sidebar.center(), cx);
        rest(cx);
        assert_eq!(bounds("landing", cx), sidebar);
        release(sidebar.center(), cx);
        rest(cx);
    }
    assert_eq!(bounds("chat-sidebar", cx), sidebar);
    assert!(!is_shown("right-column", cx) && !is_shown("changes", cx));
    assert!(is_shown("active-activity-Chats", cx) && is_shown("activity-Git", cx));

    let right_edge = point(px(1380.), px(300.));
    hold("header-Chats", right_edge, cx);
    release(right_edge, cx);
    rest(cx);
    assert!(is_shown("right-column", cx) && is_shown("explorer", cx));
}

#[gpui::test]
fn reorders_the_icons_of_the_sidebar(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_with_chats(cx);
    let cx = &mut window;
    let sidebar = bounds("changes", cx);
    let (first, second) = (
        bounds("activity-Explorer", cx),
        bounds("active-activity-Git", cx),
    );
    let below = second.center() + point(px(0.), px(10.));

    hold(
        "activity-Explorer",
        second.center() - point(px(0.), px(4.)),
        cx,
    );
    assert!(is_shown("lifted-icon", cx) && !is_shown("bar-landing", cx));
    hold("activity-Explorer", below, cx);
    assert!(top("bar-landing", cx) >= second.bottom() && !is_shown("landing", cx));
    keys("escape", cx);
    release(below, cx);
    assert_eq!(bounds("activity-Explorer", cx), first);

    hold("activity-Explorer", below, cx);
    release(below, cx);
    assert_eq!(bounds("active-activity-Git", cx), first);
    assert_eq!(bounds("activity-Explorer", cx), second);
    assert_eq!(bounds("changes", cx), sidebar);

    let above = first.origin + point(px(16.), px(4.));
    hold("header-Chats", above, cx);
    assert!(top("bar-landing", cx) < first.top());
    release(above, cx);
    rest(cx);
    assert_eq!(bounds("active-activity-Chats", cx), first);
    assert_eq!(bounds("activity-Git", cx), second);
    assert!(!is_shown("right-column", cx));

    let right_edge = point(px(1380.), px(300.));
    hold("activity-Git", right_edge, cx);
    assert!(is_shown("landing", cx) && !is_shown("bar-landing", cx));
    release(right_edge, cx);
    rest(cx);
    assert!(bounds("changes", cx).left() > px(700.) && !is_shown("activity-Git", cx));
}

#[gpui::test]
fn puts_a_pane_back_when_the_drag_is_cancelled(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_with_chats(cx);
    let cx = &mut window;
    let panes = |cx: &mut VisualTestContext| [bounds("changes", cx), bounds("chat-sidebar", cx)];
    let start = panes(cx);
    let above = start[1].origin + point(px(40.), px(20.));
    hold("header-Git", above, cx);
    assert!(is_shown("landing", cx));
    keys("escape", cx);
    assert!(!is_shown("lifted-pane", cx) && !is_shown("landing", cx));
    release(above, cx);
    rest(cx);
    assert_eq!(panes(cx), start);

    for nowhere in [bounds("main-area", cx).center(), start[0].center()] {
        hold("header-Git", nowhere, cx);
        assert!(is_shown("lifted-pane", cx) && !is_shown("landing", cx));
        release(nowhere, cx);
        rest(cx);
        assert_eq!(panes(cx), start);
    }
}
