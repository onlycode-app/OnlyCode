use super::*;

const STEP: Duration = Duration::from_millis(40);

pub fn open_with_chats(cx: &mut TestAppContext) -> (TempDir, VisualTestContext) {
    let (folder, mut window) = open_changes(&[("a.md", "a\n", "b\n")], 1400., cx);
    window.dispatch_action(menu::TogglePane(Pane::Chats));
    rest(&mut window);
    (folder, window)
}

#[gpui::test]
fn drags_a_pane_to_another_place(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_with_chats(cx);
    let cx = &mut window;
    let (sidebar, stack) = (
        column(Side::Left, cx).unwrap(),
        column(Side::Right, cx).unwrap(),
    );

    let above = stack.origin + point(px(40.), px(20.));
    hold("header-Git", above, cx);
    rest(cx);
    let lifted = bounds("lifted-pane", cx);
    assert_eq!(lifted.origin, above - point(px(35.), px(17.)));
    assert_eq!(lifted.size.width, sidebar.size.width);
    let landing = bounds("landing", cx);
    assert_eq!(landing.origin, stack.origin);
    release(above, cx);
    next_frame(STEP, cx);
    assert!(bounds("changes", cx).bottom() < landing.bottom());
    rest(cx);
    assert!(!is_shown("lifted-pane", cx) && !is_shown("landing", cx));
    assert_eq!(bounds("changes", cx), landing);
    assert!(is_near(bounds("chat-sidebar", cx).bottom(), stack.bottom()));
    assert_eq!(bounds("explorer", cx), sidebar);

    for header in ["header-Git", "header-Chats"] {
        hold(header, sidebar.center(), cx);
        rest(cx);
        assert_eq!(bounds("landing", cx), sidebar);
        release(sidebar.center(), cx);
        rest(cx);
    }
    assert_eq!(bounds("chat-sidebar", cx), sidebar);
    assert!(column(Side::Right, cx).is_none() && !is_shown("changes", cx));
    assert!(is_shown("active-activity-Chats", cx) && is_shown("activity-Git", cx));

    let right_edge = point(px(1380.), px(300.));
    hold("header-Chats", right_edge, cx);
    release(right_edge, cx);
    rest(cx);
    assert!(column(Side::Right, cx).is_some() && is_shown("explorer", cx));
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
    rest(cx);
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
    assert!(column(Side::Right, cx).is_none());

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

#[gpui::test]
fn restores_the_sizes_when_a_resize_is_cancelled(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_with_chats(cx);
    let cx = &mut window;
    stack_git_below_chats(cx);
    let shown = |cx: &mut VisualTestContext| {
        ["chat-sidebar", "changes", "main-area"].map(|it| bounds(it, cx))
    };
    let start = shown(cx);
    keys("secondary-f a", cx);
    assert!(is_shown("search-1-1", cx));
    for (handle, by) in [
        ("resize-right-column", point(px(-90.), px(0.))),
        ("resize-panes", point(px(0.), px(80.))),
    ] {
        let from = bounds(handle, cx).center();
        hold_at(from, from + by, cx);
        assert!(shown(cx) != start);
        keys("escape", cx);
        release(from + by, cx);
        rest(cx);
        assert_eq!(shown(cx), start);
    }
    assert!(is_shown("search-1-1", cx));

    let from = bounds("resize-right-column", cx).center();
    hold_at(from, from - point(px(90.), px(0.)), cx);
    cx.dispatch_action(menu::TogglePane(Pane::Files));
    rest(cx);
    assert_eq!(
        bounds("resize-right-column", cx).center().x,
        from.x - px(90.)
    );
    keys("escape", cx);
    rest(cx);
    assert!(!is_shown("explorer", cx));
    assert_eq!(bounds("chat-sidebar", cx), start[0]);
}
