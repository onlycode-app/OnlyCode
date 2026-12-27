use super::*;

fn edges(placed: &[Placed]) -> [[Pixels; 2]; 4] {
    let layout_edges = [
        (Item::Bar, Item::Pane(Pane::Files)),
        (Item::Pane(Pane::Files), Item::Resize(Role::Sidebar)),
        (Item::Resize(Role::Sidebar), Item::Code),
        (Item::Code, Item::Resize(Role::Stack)),
    ];
    layout_edges.map(|(left, right)| [bounds(placed, left).right(), bounds(placed, right).left()])
}

#[test]
fn keeps_neighbours_joined_while_they_move() {
    let mut desk = Desk::new(AREA);
    for step in 0..120 {
        match step % 7 {
            0 => desk.change(|layout| layout.toggle(Pane::Files)),
            3 => desk.change(|layout| layout.toggle(Pane::Chats)),
            _ => {}
        }
        let placed = desk.frame();
        for [left, right] in edges(&placed) {
            assert!(is_near(left, right), "{left:?} {right:?}");
        }
        let files = find(&placed, Item::Pane(Pane::Files)).unwrap();
        assert!(files.is_pinned_right && files.content.width >= files.bounds.size.width);
    }
}

#[test]
fn lays_the_code_out_once() {
    let mut desk = Desk::new(AREA);
    let code = |placed: &[Placed]| *find(placed, Item::Code).unwrap();
    let start = code(&desk.frame());
    desk.change(|layout| layout.toggle(Pane::Files));
    let moving = code(&desk.frame());
    let end = code(&desk.rest());
    assert_eq!(moving.content, end.content);
    assert!(moving.bounds.size.width > start.bounds.size.width);
    assert!(moving.bounds.size.width < end.bounds.size.width);
}

#[test]
fn reverses_from_where_it_is() {
    let mut desk = Desk::new(AREA);
    let files = |placed: &[Placed]| bounds(placed, Item::Pane(Pane::Files)).right();
    let start = files(&desk.frame());
    desk.change(|layout| layout.toggle(Pane::Files));
    desk.frame();
    let before = files(&desk.frame());
    desk.change(|layout| layout.toggle(Pane::Files));
    assert_eq!(files(&desk.panes.motion.drawn()), before);
    assert_eq!(files(&desk.rest()), start);
}

#[test]
fn follows_a_handle_and_springs_back_when_cancelled() {
    let mut desk = Desk::new(AREA);
    let resting = desk.frame();
    let handle = Item::Resize(Role::Sidebar);
    desk.drag(handle, px(420.), px(300.));
    let held = desk.frame();
    assert_eq!(bounds(&held, handle).center().x, px(420.));
    desk.panes.cancel_drag(desk.now);
    let back = desk.frame();
    let edge = bounds(&back, handle).center().x;
    assert!(edge < px(420.) && edge > bounds(&resting, handle).center().x);
    assert_eq!(desk.rest(), resting);

    desk.drag(handle, px(420.), px(300.));
    assert!(desk.panes.lose_drag(desk.now));
    assert_eq!(bounds(&desk.rest(), handle).center().x, px(420.));
    desk.drag(Item::Bar, px(1200.), px(300.));
    assert!(!desk.panes.lose_drag(desk.now));
}

#[test]
fn opens_a_pane_where_it_was_dropped() {
    let mut desk = Desk::new(AREA);
    desk.change(|layout| layout.toggle(Pane::Git));
    desk.drag(Item::Pane(Pane::Git), px(1300.), px(890.));
    assert!(desk.panes.drop_dragged(desk.now));
    let placed = desk.frame();
    let (chats, git) = (
        bounds(&placed, Item::Pane(Pane::Chats)),
        bounds(&placed, Item::Pane(Pane::Git)),
    );
    assert_eq!(git.left(), chats.left());
    assert!(git.size.height > px(0.) && git.size.height < chats.size.height);
    let placed = desk.rest();
    let git = bounds(&placed, Item::Pane(Pane::Git));
    let chats = bounds(&placed, Item::Pane(Pane::Chats));
    assert!(is_near(git.size.height, chats.size.height));
}

#[test]
fn glides_the_sidebar_home_from_the_pointer() {
    let mut desk = Desk::new(AREA);
    desk.drag(Item::Bar, px(900.), px(330.));
    assert!(desk.panes.drop_dragged(desk.now));
    let released = desk.panes.motion.drawn();
    let bar = bounds(&released, Item::Bar);
    assert_eq!(bar.origin, point(px(895.), px(325.)));
    let files = bounds(&released, Item::Pane(Pane::Files));
    assert!(is_near(files.right(), bar.left()));
    let bar = bounds(&desk.rest(), Item::Bar);
    assert_eq!(bar.right(), AREA.width - px(6.));
    assert_eq!(desk.panes.layout().side_of(Role::Sidebar), Side::Right);
}

#[test]
fn keeps_what_a_staying_pane_shows_in_place() {
    let mut desk = Desk::new(AREA);
    desk.change(|layout| layout.move_pane(Pane::Git, Role::Stack, 1));
    desk.rest();
    for (leaving, staying, is_first) in [
        (Pane::Git, Pane::Chats, false),
        (Pane::Chats, Pane::Git, true),
    ] {
        desk.change(|layout| layout.toggle(leaving));
        let placed = desk.frame();
        let pane = |pane| *find(&placed, Item::Pane(pane)).unwrap();
        assert!(!pane(staying).is_pinned_bottom);
        assert_eq!(pane(leaving).is_pinned_bottom, is_first);
        desk.rest();
        desk.change(|layout| layout.toggle(leaving));
        desk.rest();
    }
    desk.change(|layout| layout.resize(Role::Sidebar, px(380.), AREA.width));
    let placed = desk.frame();
    let files = find(&placed, Item::Pane(Pane::Files)).unwrap();
    assert!(files.bounds.size.width < px(380.) && !files.is_pinned_right);
}

#[test]
fn slides_only_the_pane_that_is_shown() {
    let mut desk = Desk::new(AREA);
    let shown = |placed: &[Placed], pane| *find(placed, Item::Pane(pane)).unwrap();
    desk.change(|layout| layout.move_pane(Pane::Git, Role::Stack, 1));
    desk.change(|layout| layout.toggle(Pane::Git));
    desk.change(|layout| layout.toggle(Pane::Chats));
    desk.rest();
    desk.change(|layout| layout.toggle(Pane::Git));
    let height = AREA.height - px(12.);
    for _ in 0..30 {
        let placed = desk.frame();
        assert!(!shown(&placed, Pane::Chats).is_visible());
        assert!(is_near(
            shown(&placed, Pane::Git).bounds.size.height,
            height
        ));
    }
    desk.rest();
    desk.change(|layout| layout.move_pane(Pane::Git, Role::Sidebar, 0));
    for _ in 0..30 {
        assert!(!shown(&desk.frame(), Pane::Chats).is_visible());
    }
}

#[test]
fn keeps_its_width_when_hidden_while_resized() {
    let mut desk = Desk::new(AREA);
    desk.drag(Item::Resize(Role::Sidebar), px(420.), px(300.));
    desk.frame();
    desk.change(|layout| layout.toggle(Pane::Files));
    desk.panes.drop_dragged(desk.now);
    desk.change(|layout| layout.toggle(Pane::Files));
    let files = bounds(&desk.rest(), Item::Pane(Pane::Files));
    assert_eq!(files.size.width, px(240.));
}

#[test]
fn replaces_the_pane_of_the_sidebar_at_once() {
    let mut desk = Desk::new(AREA);
    desk.change(|layout| layout.move_pane(Pane::Chats, Role::Sidebar, 0));
    let chats = bounds(&desk.frame(), Item::Pane(Pane::Chats));
    assert_eq!(chats.size.width, px(240.));
}

#[test]
fn keeps_its_header_when_the_pane_above_leaves_too() {
    let mut desk = Desk::new(AREA);
    desk.change(|layout| layout.move_pane(Pane::Git, Role::Stack, 1));
    desk.change(|layout| layout.toggle(Pane::Git));
    desk.rest();
    desk.change(|layout| layout.toggle(Pane::Git));
    desk.frame();
    desk.change(|layout| layout.toggle(Pane::Chats));
    let placed = desk.frame();
    assert!(
        !find(&placed, Item::Pane(Pane::Git))
            .unwrap()
            .is_pinned_bottom
    );
}
