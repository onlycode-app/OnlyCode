use super::{pane_drags::open_with_chats, *};

const STEP: Duration = Duration::from_millis(40);

#[gpui::test]
fn moves_the_sidebar_to_the_other_side(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_with_chats(cx);
    let cx = &mut window;
    let gap = island::MARGIN;
    let code = bounds("main-area", cx).size;
    let start = bounds("activity-bar", cx);
    let sidebar = column(Side::Left, cx).unwrap().size.width + start.size.width;
    let grabbed = start.center();
    let right = point(px(900.), grabbed.y + px(30.));
    hold_at(grabbed, right, cx);
    let lifted = bounds("lifted-sidebar", cx);
    assert_eq!(lifted.size, start.size);
    let landing = bounds("landing", cx);
    assert_eq!(
        (landing.right(), landing.size.width),
        (px(1400.) - gap, sidebar)
    );
    release(right, cx);
    let released = bounds("activity-bar", cx);
    assert!(is_near(released.left(), lifted.left()) && is_near(released.top(), lifted.top()));
    next_frame(STEP, cx);
    assert!(bounds("activity-bar", cx).left() > released.left());
    rest(cx);

    let bar = bounds("activity-bar", cx);
    assert_eq!(bar.right(), px(1400.) - gap);
    assert_eq!(bounds("changes", cx).right(), bar.left());
    assert_eq!(bounds("chat-sidebar", cx).left(), gap);
    let main = bounds("main-area", cx);
    assert_eq!(main.size, code);
    assert_eq!(main.left() - bounds("chat-sidebar", cx).right(), gap);
    assert_eq!(bounds("changes", cx).left() - main.right(), gap);

    let edge = bounds("resize-right-column", cx).center();
    drag(edge, point(px(1000.), edge.y), cx);
    assert!(is_near(
        bounds("resize-right-column", cx).center().x,
        px(1000.)
    ));
    let below = bounds("active-activity-Git", cx).center() + point(px(0.), px(10.));
    hold("activity-Explorer", below, cx);
    release(below, cx);
    rest(cx);
    assert!(top("activity-Explorer", cx) > top("active-activity-Git", cx));

    keys("secondary-b secondary-alt-b", cx);
    rest(cx);
    assert!(column(Side::Right, cx).is_none() && column(Side::Left, cx).is_none());
    #[cfg(target_os = "macos")]
    assert!(bounds("active-tab-0", cx).left() > px(80.));
    cx.update(|_, cx| cx.set_reduce_motion(true));
    let left = point(px(300.), bar.center().y);
    hold_at(bar.center(), left, cx);
    release(left, cx);
    assert_eq!(bounds("activity-bar", cx), start);
}

#[gpui::test]
fn puts_the_sidebar_back_when_the_drag_stops_short(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_with_chats(cx);
    let cx = &mut window;
    let start = bounds("activity-bar", cx);
    let short = point(px(600.), start.center().y);
    hold_at(start.center(), short, cx);
    assert!(is_shown("lifted-sidebar", cx) && !is_shown("landing", cx));
    release(short, cx);
    assert!(bounds("activity-bar", cx).left() > start.left());
    rest(cx);
    assert_eq!(bounds("activity-bar", cx), start);

    let right = point(px(900.), start.center().y);
    hold_at(start.center(), right, cx);
    assert!(is_shown("landing", cx));
    keys("escape", cx);
    assert!(!is_shown("lifted-sidebar", cx) && !is_shown("landing", cx));
    release(right, cx);
    rest(cx);
    assert_eq!(bounds("activity-bar", cx), start);
}
