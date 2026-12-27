use project::last_message;

use super::*;

#[gpui::test]
fn stages_and_commits_from_the_panel(cx: &mut TestAppContext) {
    let (folder, mut window) = open_repository(cx);
    let cx = &mut window;
    assert!(is_shown("group-Changes-3", cx) && is_shown("status-2-Untracked", cx));
    assert!(is_shown("branch-main", cx) && is_shown("commit-Commit All", cx));
    let bounds = |name, cx: &mut VisualTestContext| cx.debug_bounds(name).unwrap();
    let button = bounds("commit", cx).size.height;
    assert_eq!(bounds("commit-message", cx).size.height, button);
    let field = bounds("commit-message", cx);
    assert_eq!(bounds("title-Git", cx).left(), field.left());
    let group = bounds("group-Changes-3", cx);
    assert_eq!([group.left(), group.right()], [field.left(), field.right()]);
    let (count, letter) = (bounds("count-Changes", cx), bounds("status-0-Modified", cx));
    assert_eq!((count.left(), count.size), (letter.left(), letter.size));
    press("commit", cx);
    assert!(is_shown("error", cx));

    press_hidden("change-1", "Stage-1", cx);
    assert!(is_shown("group-Staged-1", cx) && is_shown("group-Changes-2", cx));
    assert!(is_shown("commit-Commit", cx) && !is_shown("error", cx));
    press_hidden("change-0", "Unstage-0", cx);
    assert!(!is_shown("group-Staged-1", cx));
    press_hidden("group-Changes-3", "Stage-Changes", cx);
    assert!(is_shown("group-Staged-3", cx));
    press("group-Staged-3", cx);
    assert!(!is_shown("change-0", cx));
    press_hidden("group-Staged-3", "Unstage-Staged", cx);
    press_hidden("change-1", "Stage-1", cx);

    press("commit-message", cx);
    cx.simulate_input("Edit b");
    keys("enter enter space", cx);
    cx.simulate_input("Why");
    keys("secondary-enter", cx);
    let root = folder.path().canonicalize().unwrap();
    assert_eq!(last_message(&root).unwrap(), "Edit b\n\n Why");
    assert_eq!(message(cx), "");
    assert_eq!(state(&folder).unstaged.len(), 2);

    cx.simulate_input("All");
    press("commit", cx);
    draw(cx);
    assert!(is_shown("no-changes", cx) && !state(&folder).has_changes());
    choose_in("source-control-more", "choice-Undo Last Commit", cx);
    assert_eq!(message(cx), "All");
    assert!(is_shown("group-Staged-2", cx));
    choose_in("commit-more", "choice-Amend Last Commit", cx);
    assert_eq!(last_message(&root).unwrap(), "All");
    assert!(!state(&folder).has_changes());
}

#[gpui::test]
fn keeps_typed_messages_out_of_the_open_file(cx: &mut TestAppContext) {
    let (folder, mut window) = open_repository(cx);
    let cx = &mut window;
    show_files(cx);
    press("entry-0", cx);
    show_git(cx);
    press("commit-message", cx);
    cx.simulate_input("a b");
    keys("backspace", cx);
    press("change-0", cx);
    draw(cx);
    press("commit-message", cx);
    keys("space secondary-z", cx);
    cx.simulate_input("c");
    assert_eq!(message(cx), "a  c");
    assert!(is_shown("reviewed-0-2", cx));
    keys("escape space", cx);
    assert!(is_shown("reviewed-1-2", cx));
    assert_eq!(message(cx), "a  c");
    let text = fs::read_to_string(folder.path().join("a.md")).unwrap();
    assert_eq!(text, "one\n2\nthree\n");
}

#[gpui::test]
fn discards_files_and_stages_single_changes(cx: &mut TestAppContext) {
    let (folder, mut window) = open_repository(cx);
    let cx = &mut window;
    let read = |name: &str| fs::read_to_string(folder.path().join(name)).ok();
    show_files(cx);
    press("entry-1", cx);
    show_git(cx);
    press_hidden("group-Changes-3", "Discard-Changes", cx);
    assert!(is_shown("no-changes", cx) && is_shown("notice-Reverted", cx));
    assert_eq!(
        (read("b.md").as_deref(), read("new.md")),
        (Some("1\n"), None)
    );
    let workspace = cx.update(|window, _| window.root::<Workspace>().unwrap().unwrap());
    let shown = |cx: &mut VisualTestContext| {
        workspace.read_with(cx, |it, _| it.tabs.active_file().unwrap().file.text.clone())
    };
    assert_eq!(shown(cx), "1\n");
    press("undo-revert", cx);
    draw(cx);
    assert_eq!(read("new.md").as_deref(), Some("new\n"));
    assert_eq!(shown(cx), "2\n");
    refresh_changes(cx);

    press("change-0", cx);
    draw(cx);
    for (item, staged) in [("menu-Stage", 1), ("menu-Unstage", 0)] {
        let line = cx.debug_bounds("new-line-0").unwrap().center();
        cx.simulate_mouse_down(line, MouseButton::Right, Modifiers::default());
        draw(cx);
        press(item, cx);
        draw(cx);
        assert_eq!(state(&folder).staged.len(), staged);
        assert_eq!(state(&folder).unstaged.len(), 3);
    }

    let row = cx.debug_bounds("change-2").unwrap().center();
    cx.simulate_mouse_down(row, MouseButton::Right, Modifiers::default());
    draw(cx);
    press("choice-Add to .gitignore", cx);
    draw(cx);
    assert_eq!(read(".gitignore").as_deref(), Some("/new.md\n"));
    refresh_changes(cx);
    assert!(is_shown("group-Changes-3", cx));

    fs::write(folder.path().join("later.md"), "later").unwrap();
    workspace.update(cx, |workspace, _| workspace.signals.try_send(()).unwrap());
    cx.run_until_parked();
    assert!(is_shown("group-Changes-3", cx));
    cx.executor().advance_clock(changes::SETTLE_DELAY);
    cx.run_until_parked();
    assert!(is_shown("group-Changes-4", cx));
}
