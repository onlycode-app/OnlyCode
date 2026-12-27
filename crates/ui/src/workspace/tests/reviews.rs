use super::*;

fn open_mixed_changes(cx: &mut TestAppContext) -> (TempDir, VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    let write = |file: &str, text: &str| fs::write(folder.path().join(file), text).unwrap();
    let same = numbered("same", 60);
    fs::create_dir(folder.path().join("gone")).unwrap();
    write("a.md", &format!("1\n{same}2\n"));
    write("gone/b.md", "b\n");
    commit(&folder);
    let (_, mut window) = open_window(Some(folder.path().into()), cx);
    window.simulate_resize(size(px(1400.), px(900.)));
    assert!(is_shown("entry-0", &mut window) && is_shown("no-changes", &mut window));

    write("a.md", &format!("x\n{same}y\n"));
    fs::remove_dir_all(folder.path().join("gone")).unwrap();
    write("new.md", "new\n");
    refresh_changes(&mut window);
    (folder, window)
}

#[gpui::test]
fn reviews_changes_with_the_keyboard(cx: &mut TestAppContext) {
    let (folder, mut window) = open_mixed_changes(cx);
    let cx = &mut window;
    assert!(
        is_shown("check-0-Empty", cx)
            && is_shown("check-1-Empty", cx)
            && is_shown("check-2-Empty", cx)
    );
    let sidebar = cx.debug_bounds("sidebar").unwrap();
    let explorer = cx.debug_bounds("explorer").unwrap();
    let changes = cx.debug_bounds("changes").unwrap();
    assert_eq!(explorer.size, changes.size);
    assert_eq!(changes.top() - explorer.bottom(), island::MARGIN);
    assert_eq!(changes.bottom(), sidebar.bottom());
    let row = cx.debug_bounds("change-0").unwrap();
    let field = cx.debug_bounds("commit-message").unwrap();
    assert_eq!(field.left() - sidebar.left(), sidebar::PADDING);
    assert_eq!(row.left(), field.left());
    assert_eq!(row.right(), field.right());
    press("change-0", cx);
    draw(cx);
    assert!(is_shown("reviewed-0-2", cx));

    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("reviewed-1-2", cx));
    assert!(is_shown("check-0-Partial", cx) && is_shown("new-line-61", cx));
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("check-0-Full", cx) && is_shown("reviewed-0-1", cx));
    assert!(is_shown("old-line-0", cx) && !is_shown("new-line-0", cx));
    assert!(!is_shown("open-file", cx));

    cx.simulate_keystrokes("alt-right alt-right");
    draw(cx);
    assert!(is_shown("new-line-0", cx) && !is_shown("old-line-0", cx));
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(
        is_shown("check-1-Empty", cx) && is_shown("check-2-Full", cx) && is_shown("old-line-0", cx)
    );
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(
        is_shown("check-0-Full", cx)
            && is_shown("check-1-Full", cx)
            && is_shown("check-2-Full", cx)
    );
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("check-1-Empty", cx) && is_shown("check-2-Full", cx));

    let same = numbered("same", 60);
    let edited = format!("x\n{same}edited again\n");
    fs::write(folder.path().join("a.md"), edited).unwrap();
    refresh_changes(cx);
    assert!(
        is_shown("check-0-Partial", cx)
            && is_shown("check-1-Empty", cx)
            && is_shown("check-2-Full", cx)
    );
    cx.simulate_keystrokes("alt-left");
    draw(cx);
    assert!(is_shown("reviewed-1-2", cx));
}

#[gpui::test]
fn reviews_whole_files(cx: &mut TestAppContext) {
    let (folder, mut window) = open_mixed_changes(cx);
    let cx = &mut window;
    press("check-0-Empty", cx);
    assert!(
        is_shown("check-0-Full", cx)
            && is_shown("check-1-Empty", cx)
            && is_shown("check-2-Empty", cx)
    );
    assert!(!is_shown("diff-view", cx));
    press("check-0-Full", cx);
    assert!(is_shown("check-0-Empty", cx));

    fs::write(folder.path().join("new.md"), [0xff]).unwrap();
    refresh_changes(cx);
    press("change-2", cx);
    draw(cx);
    assert!(is_shown("diff-message", cx));
    cx.simulate_keystrokes("space");
    draw(cx);
    assert!(is_shown("check-2-Full", cx) && is_shown("reviewed-0-2", cx));

    assert!(is_shown("entry-1", cx) && is_shown("change-0", cx));
    press("entry-1", cx);
    assert!(is_shown("line-0", cx) && !is_shown("diff-view", cx));
    cx.simulate_keystrokes("space");
    assert!(
        is_shown("check-0-Empty", cx)
            && is_shown("check-1-Empty", cx)
            && is_shown("check-2-Full", cx)
    );
    git(&folder, &["add", "."]);
    git(&folder, &["reset", "--hard"]);
    refresh_changes(cx);
    assert!(is_shown("no-changes", cx));
}

#[gpui::test]
fn resizes_the_explorer_and_the_changes(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_mixed_changes(cx);
    let cx = &mut window;
    let bounds = |name, cx: &mut VisualTestContext| cx.debug_bounds(name).unwrap();
    let sidebar = bounds("sidebar", cx);
    let is_near = |a: Pixels, b: Pixels| (a - b).abs() <= px(1.);

    let target = sidebar.top() + px(180.);
    drag_split_to(target, cx);
    assert!(is_near(bounds("resize-panels", cx).center().y, target));
    assert!(is_near(bounds("changes", cx).bottom(), sidebar.bottom()));
    assert_eq!(sidebar_width(cx), sidebar.size.width);

    let share = |cx: &mut VisualTestContext| {
        let explorer = bounds("explorer", cx).size.height;
        explorer / (explorer + bounds("changes", cx).size.height)
    };
    let before = share(cx);
    cx.simulate_resize(size(px(1400.), px(900.)));
    cx.run_until_parked();
    assert!((share(cx) - before).abs() < 0.01);

    drag_split_to(px(0.), cx);
    assert!(is_near(bounds("explorer", cx).size.height, px(100.)));
    drag_split_to(px(2000.), cx);
    assert!(is_near(bounds("changes", cx).size.height, px(100.)));
}
