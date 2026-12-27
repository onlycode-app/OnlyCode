use gpui::{EntityInputHandler, Modifiers, MouseDownEvent, TestAppContext, VisualTestContext};

use super::*;
use crate::keymap;

fn open_field(cx: &mut TestAppContext) -> (gpui::Entity<TextField>, &mut VisualTestContext) {
    cx.update(keymap::init);
    cx.add_window_view(|window, cx| {
        let field = TextField::new("Name", cx);
        field.focus_handle.focus(window, cx);
        field
    })
}

fn content(field: &gpui::Entity<TextField>, cx: &VisualTestContext) -> String {
    field.read_with(cx, |field, _| field.content().to_owned())
}

#[gpui::test]
fn edits_text_with_the_keyboard(cx: &mut TestAppContext) {
    let (field, cx) = open_field(cx);
    let main = keymap::OPEN_FOLDER.trim_end_matches('o');
    let steps = [
        ("backspace delete", "été 👩‍💻 web"),
        ("left left left backspace backspace", "été web"),
        ("home delete shift-end", "té web"),
        ("left right right shift-left backspace", "t web"),
        ("end shift-left shift-left secondary-x", "t w"),
        ("home secondary-v", "ebt w"),
        ("secondary-a secondary-c end secondary-v", "ebt webt w"),
        ("secondary-a delete", ""),
    ];
    cx.simulate_input("été 👩‍💻 webs");
    for (keys, expected) in steps {
        cx.simulate_keystrokes(&keys.replace("secondary-", main));
        assert_eq!(content(&field, cx), expected, "{keys}");
    }
}

#[gpui::test]
fn edits_several_lines(cx: &mut TestAppContext) {
    let (field, cx) = open_field(cx);
    field.update(cx, |field, _| field.text = Text::multiline());
    let steps = [
        ("a b c enter d enter e f g", "abc\nd\nefg"),
        ("up x", "abc\ndx\nefg"),
        ("up end y up z", "zabcy\ndx\nefg"),
        ("end shift-down backspace", "zabcy\nefg"),
        ("down down w", "zabcy\nefgw"),
        ("home backspace", "zabcyefgw"),
    ];
    for (keys, expected) in steps {
        cx.simulate_keystrokes(keys);
        assert_eq!(content(&field, cx), expected, "{keys}");
    }
    cx.simulate_keystrokes("enter end 1");
    let bounds = cx
        .debug_bounds("text-field")
        .unwrap_or_else(|| cx.debug_bounds("commit-message").unwrap());
    cx.simulate_click(
        bounds.origin + gpui::point(px(11.), px(9.)),
        Modifiers::default(),
    );
    cx.simulate_keystrokes("2");
    assert!(content(&field, cx).starts_with('2'));
}

#[gpui::test]
fn composes_accents_and_reports_positions_in_utf16(cx: &mut TestAppContext) {
    let (field, cx) = open_field(cx);
    cx.simulate_input("🌞 ");
    field.update_in(cx, |field, window, cx| {
        field.replace_and_mark_text_in_range(None, "´", Some(1..1), window, cx);
        assert_eq!(field.marked_text_range(window, cx), Some(3..4));
        field.replace_text_in_range(None, "é\n", window, cx);
        assert_eq!(field.content(), "🌞 é");
        assert_eq!(field.marked_text_range(window, cx), None);
        let selected = field.selected_text_range(true, window, cx).unwrap();
        assert_eq!(selected.range, 4..4);
        let text = field.text_for_range(0..2, &mut None, window, cx);
        assert_eq!(text.as_deref(), Some("🌞"));
        field.replace_text_in_range(Some(0..3), "", window, cx);
        assert_eq!(field.content(), "é");
    });
}

#[gpui::test]
fn selects_text_with_the_mouse_and_follows_the_cursor(cx: &mut TestAppContext) {
    let (field, cx) = open_field(cx);
    cx.simulate_input(&"long name ".repeat(100));
    cx.run_until_parked();
    let bounds = cx.debug_bounds("text-field").unwrap();
    let scroll = |cx: &VisualTestContext| {
        field.read_with(cx, |field, _| field.layout.as_ref().unwrap().scroll.x)
    };
    assert!(scroll(cx) > px(0.));
    cx.simulate_keystrokes("home");
    assert_eq!(scroll(cx), px(0.));

    let none = Modifiers::default();
    let start = bounds.origin + gpui::point(px(1.), bounds.size.height / 2.);
    let end = start + gpui::point(px(100.), px(0.));
    cx.simulate_mouse_down(start, MouseButton::Left, none);
    cx.simulate_mouse_move(end, MouseButton::Left, none);
    cx.simulate_mouse_up(end, MouseButton::Left, none);
    let selected = field.read_with(cx, |field, _| field.text.selection());
    assert!(selected.start == 0 && selected.end > 0);
    cx.simulate_mouse_move(start, None, none);
    let kept = field.read_with(cx, |field, _| field.text.selection());
    assert_eq!(kept, selected);
    cx.simulate_event(MouseDownEvent {
        position: start,
        button: MouseButton::Left,
        click_count: 2,
        ..Default::default()
    });
    cx.simulate_keystrokes("backspace");
    assert_eq!(content(&field, cx), "");
}
