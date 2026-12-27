use super::*;

struct Random(u32);

impl Random {
    fn below(&mut self, limit: usize) -> usize {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 16) as usize % limit
    }
}

const ITEMS: [Item; 12] = [
    Item::Bar,
    Item::Pane(Pane::Files),
    Item::Pane(Pane::Git),
    Item::Pane(Pane::Chats),
    Item::Icon(Pane::Files),
    Item::Icon(Pane::Git),
    Item::Icon(Pane::Chats),
    Item::Resize(Role::Sidebar),
    Item::Resize(Role::Stack),
    Item::Divide(Pane::Files),
    Item::Divide(Pane::Git),
    Item::Divide(Pane::Chats),
];

fn check_layout(layout: &Layout) {
    let columns = Role::ALL.map(|role| layout.column(role));
    let mut panes: Vec<_> = columns
        .iter()
        .flat_map(|it| &it.slots)
        .map(|it| it.pane)
        .collect();
    panes.sort_by_key(|it| *it as usize);
    let mut all = Pane::ALL.to_vec();
    all.sort_by_key(|it| *it as usize);
    assert_eq!(panes, all);
    let [sidebar, stack] = columns;
    assert_eq!(
        sidebar.open_panes().count(),
        sidebar.slots.len().min(1),
        "{layout:?}"
    );
    assert!(stack.slots.is_empty() || stack.open_panes().count() > 0);
    assert_eq!(Layout::restore(&layout.save()), *layout);
}

fn check_places(placed: &[Placed], area: Size<Pixels>) {
    let window = Bounds::new(point(px(0.), px(0.)), area).dilate(px(0.1));
    let visible = placed.iter().filter(|it| it.is_visible());
    let solid = visible.filter(|it| !matches!(it.item, Item::Icon(_)));
    let solid: Vec<_> = solid.collect();
    for (index, it) in solid.iter().enumerate() {
        let is_inside = it.bounds.union(&window) == window;
        assert!(is_inside, "{it:?}");
        for other in &solid[index + 1..] {
            let shared = it.bounds.intersect(&other.bounds).size;
            let is_apart = shared.width < px(0.1) || shared.height < px(0.1);
            assert!(is_apart, "{it:?} {other:?}");
        }
        let (width, height) = (it.bounds.size.width, it.bounds.size.height);
        match it.item {
            Item::Code => assert!(width >= px(199.9)),
            Item::Pane(_) => assert!(width >= px(159.9) && height >= px(99.9)),
            _ => {}
        }
    }
}

#[test]
fn keeps_every_rule_through_random_changes() {
    let mut random = Random(7);
    for _ in 0..200 {
        let area = size(
            px(660. + random.below(1400) as f32),
            px(400. + random.below(900) as f32),
        );
        let mut desk = Desk::new(area);
        for _ in 0..100 {
            let item = ITEMS[random.below(ITEMS.len())];
            let pane = Pane::ALL[random.below(3)];
            let role = Role::ALL[random.below(2)];
            let at = [area.width, area.height]
                .map(|limit| px(random.below(limit.as_f32() as usize + 80) as f32 - 40.));
            match random.below(6) {
                0 => desk.change(|layout| layout.toggle(pane)),
                1 => desk.change(|layout| layout.toggle_column(role)),
                2 => {
                    let before = desk.panes.layout().clone();
                    desk.drag(item, at[0], at[1]);
                    desk.frame();
                    desk.panes.cancel_drag(desk.now);
                    assert_eq!(*desk.panes.layout(), before);
                }
                _ => {
                    desk.drag(item, at[0], at[1]);
                    desk.panes.drop_dragged(desk.now);
                }
            }
            check_layout(desk.panes.layout());
            desk.panes.finish();
            check_places(&desk.frame(), area);
        }
    }
}

#[test]
fn repairs_a_broken_layout() {
    let slot = |pane, share| Slot {
        share,
        ..Slot::new(pane)
    };
    let broken = [
        Column::new(px(f32::NAN), false, vec![slot(Pane::Files, 1.)]),
        Column::new(
            px(-20.),
            false,
            vec![
                slot(Pane::Git, f32::INFINITY),
                slot(Pane::Files, 1.),
                slot(Pane::Chats, 0.),
            ],
        ),
    ];
    let layout = Layout::new(Side::Right, broken);
    check_layout(&layout);
    let placed = solve(&layout, AREA);
    check_places(&placed, AREA);
    for pane in [Pane::Git, Pane::Chats] {
        assert!(bounds(&placed, Item::Pane(pane)).size.height >= px(99.9));
    }
    assert!(layout.is_shown(Pane::Git) && layout.is_shown(Pane::Chats));
}

#[test]
fn shows_a_landing_where_the_pane_ends() {
    let mut desk = Desk::new(AREA);
    for (item, x, y) in [
        (Item::Pane(Pane::Files), 1390., 20.),
        (Item::Icon(Pane::Git), 1390., 880.),
        (Item::Pane(Pane::Chats), 100., 400.),
        (Item::Bar, 900., 400.),
    ] {
        desk.drag(item, px(x), px(y));
        let Some(Landing::Area(_, landing)) = desk.panes.landing() else {
            panic!("{item:?} lands nowhere");
        };
        assert!(desk.panes.drop_dragged(desk.now));
        let placed = desk.rest();
        let bar = bounds(&placed, Item::Bar);
        match item {
            Item::Pane(pane) | Item::Icon(pane) => {
                assert_eq!(bounds(&placed, Item::Pane(pane)), landing);
            }
            _ => assert_eq!(landing.right(), bar.right()),
        }
    }
}

#[test]
fn stays_the_same_when_a_pane_lands_where_it_was() {
    let mut desk = Desk::new(AREA);
    desk.change(|layout| layout.move_pane(Pane::Git, Role::Stack, 0));
    desk.change(|layout| layout.toggle(Pane::Git));
    desk.rest();
    for y in [10., 890.] {
        desk.drag(Item::Pane(Pane::Chats), px(1300.), px(y));
        assert_eq!(desk.panes.landing(), None);
        assert!(!desk.panes.drop_dragged(desk.now));
    }
}

#[test]
fn moves_one_divider_at_a_time() {
    let area = size(px(1400.), px(424.));
    let mut desk = Desk::new(area);
    let slot = |pane, share| Slot {
        share,
        ..Slot::new(pane)
    };
    let stack = vec![
        slot(Pane::Files, 1.),
        slot(Pane::Git, 1.658),
        slot(Pane::Chats, 0.342),
    ];
    let columns = [
        Column::new(px(240.), false, Vec::new()),
        Column::new(px(240.), false, stack),
    ];
    desk.change(|layout| *layout = Layout::new(Side::Left, columns));
    let before = desk.rest();
    let divider = Item::Divide(Pane::Chats);
    let y = bounds(&before, divider).center().y - px(60.);
    desk.drag(divider, px(1300.), y);
    let after = desk.frame();
    let files = |placed: &[Placed]| bounds(placed, Item::Pane(Pane::Files)).size.height;
    assert!(is_near(bounds(&after, divider).center().y, y));
    assert!(is_near(files(&after), files(&before)));
}
