use gpui::{ClipboardItem, OwnedMenuItem};

use super::*;
use crate::workspace::editing::AUTOSAVE_DELAY;

fn open_text(
    text: &str,
    cx: &mut TestAppContext,
) -> (TempDir, Entity<Workspace>, VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    fs::write(folder.path().join("a.md"), text).unwrap();
    let (workspace, mut window) = open_window(Some(folder.path().into()), cx);
    click("entry-0", &mut window);
    draw(&mut window);
    (folder, workspace, window)
}

fn text(workspace: &Entity<Workspace>, cx: &VisualTestContext) -> String {
    workspace.read_with(cx, |workspace, _| {
        workspace.tabs.active_file().unwrap().file.text.clone()
    })
}

fn is_autosave_checked(cx: &mut VisualTestContext) -> bool {
    let menus = cx.update(|_, cx| cx.get_menus()).unwrap();
    let mut items = menus.into_iter().flat_map(|menu| menu.items);
    items.any(|item| {
        matches!(item, OwnedMenuItem::Action { name, checked, .. } if name == "Autosave" && checked)
    })
}

#[gpui::test]
fn edits_with_the_keyboard(cx: &mut TestAppContext) {
    let (_folder, workspace, mut window) = open_text("`é`\r\n\ttwo\r\n", cx);
    let (workspace, cx) = (&workspace, &mut window);
    let cases = [
        ("a b", "a b`é`\r\n\ttwo\r\n"),
        ("backspace right right backspace", "a ``\r\n\ttwo\r\n"),
        ("right right x", "a ``\r\nx\ttwo\r\n"),
        ("backspace backspace", "a ``\ttwo\r\n"),
        ("enter up tab", "    a ``\r\n\ttwo\r\n"),
        ("down down down z left up y", "    a ``\r\ny\ttwo\r\nz"),
        ("secondary-z secondary-z", "    a ``\r\n\ttwo\r\n"),
        ("secondary-z secondary-z", "a ``\ttwo\r\n"),
        ("secondary-z secondary-z x", "a ``\r\nxx\ttwo\r\n"),
    ];
    for (keystrokes, expected) in cases {
        if keystrokes == "a b" {
            cx.simulate_input(keystrokes);
        } else {
            keys(keystrokes, cx);
        }
        assert_eq!(text(workspace, cx), expected, "{keystrokes}");
    }
}

#[gpui::test]
fn selects_with_the_mouse(cx: &mut TestAppContext) {
    let (_folder, workspace, mut window) = open_text("\tone\ntwo\nthree\n", cx);
    let (workspace, cx) = (&workspace, &mut window);
    let start = cx.debug_bounds("caret").unwrap().origin + point(px(1.), px(5.));
    let select = |lines: f32, cx: &mut VisualTestContext| {
        let none = Modifiers::default();
        let end = start + point(px(500.), line_height(cx) * lines);
        cx.simulate_mouse_down(start, MouseButton::Left, none);
        cx.simulate_mouse_move(end, MouseButton::Left, none);
        cx.simulate_mouse_up(end, MouseButton::Left, none);
        cx.simulate_mouse_move(start, None, none);
    };
    select(1., cx);
    keys("tab", cx);
    assert_eq!(text(workspace, cx), "    \tone\n    two\nthree\n");
    select(1., cx);
    cx.write_to_clipboard(ClipboardItem::new_string("new".into()));
    keys("secondary-v", cx);
    assert_eq!(text(workspace, cx), "new\nthree\n");
    select(1., cx);
    keys("backspace", cx);
    assert_eq!(text(workspace, cx), "\n");
    assert!(!is_shown("selected-empty-line-0", cx));
    select(1., cx);
    draw(cx);
    let selected = cx.debug_bounds("selected-empty-line-0").unwrap();
    assert!(selected.size.width > px(0.) && selected.size.height == line_height(cx));
    assert!(!is_shown("selected-empty-line-1", cx));
    for expected in [
        "new\nthree\n",
        "    \tone\n    two\nthree\n",
        "\tone\ntwo\nthree\n",
        "\tone\ntwo\nthree\n",
    ] {
        keys("secondary-z", cx);
        assert_eq!(text(workspace, cx), expected);
    }
}

#[gpui::test]
fn keeps_the_caret_in_sight(cx: &mut TestAppContext) {
    let long = "word ".repeat(100);
    let (_folder, _workspace, mut window) =
        open_text(&format!("{long}\n{}", numbered("same", 60)), cx);
    let cx = &mut window;
    let first = top("caret", cx);
    for _ in 0..70 {
        keys("down", cx);
    }
    draw(cx);
    assert!(is_shown("line-60", cx) && !is_shown("line-0", cx));
    let (caret, area) = (top("caret", cx), cx.debug_bounds("file-view").unwrap());
    assert!(caret > area.top() && caret < area.bottom());
    for _ in 0..70 {
        keys("up", cx);
    }
    draw(cx);
    assert_eq!(top("caret", cx), first);
}

#[gpui::test]
fn saves_on_request_or_by_itself(cx: &mut TestAppContext) {
    let (folder, workspace, mut window) = open_text("one\n", cx);
    let cx = &mut window;
    let read = || fs::read_to_string(folder.path().join("a.md")).unwrap();
    assert!(!is_shown("unsaved-0", cx));
    cx.simulate_input("a");
    assert!(is_shown("unsaved-0", cx));
    keys("backspace", cx);
    assert!(!is_shown("unsaved-0", cx));
    cx.simulate_input("a");
    cx.executor().advance_clock(AUTOSAVE_DELAY);
    click("entry-0", cx);
    assert!(is_shown("unsaved-0", cx));
    assert_eq!(read(), "one\n");
    let other = sample_folder();
    let open_other = |cx: &mut VisualTestContext| {
        workspace.update(cx, |workspace, cx| {
            workspace.open_folder(other.path().into(), cx);
        });
    };
    open_other(cx);
    assert!(error(&workspace, cx).unwrap().contains("a.md"));
    assert_eq!(text(&workspace, cx), "aone\n");
    keys(keymap::SAVE, cx);
    assert!(!is_shown("unsaved-0", cx));
    assert_eq!(read(), "aone\n");
    click("entry-0", cx);
    keys("secondary-z", cx);
    assert_eq!(text(&workspace, cx), "one\n");
    cx.simulate_input("a");
    keys(keymap::SAVE, cx);
    fs::write(folder.path().join("a.md"), "").unwrap();
    click("entry-0", cx);
    keys("secondary-z", cx);
    assert_eq!(text(&workspace, cx), "");
    cx.simulate_input("one");
    keys("enter up a", cx);
    keys(keymap::SAVE, cx);

    assert!(!is_autosave_checked(cx));
    cx.dispatch_action(menu::ToggleAutosave);
    assert!(is_autosave_checked(cx));
    for letter in ["b", "c"] {
        cx.simulate_input(letter);
        cx.executor().advance_clock(AUTOSAVE_DELAY / 2);
        cx.run_until_parked();
        assert_eq!(read(), "aone\n");
    }
    cx.executor().advance_clock(AUTOSAVE_DELAY / 2);
    cx.run_until_parked();
    assert_eq!(read(), "abcone\n");
    assert!(!is_shown("unsaved-0", cx));
    cx.simulate_input("d");
    open_other(cx);
    assert_eq!(read(), "abcdone\n");
    assert_eq!(names(&workspace, cx), ["app", "README.md"]);
}
