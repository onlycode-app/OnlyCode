mod drawing;
mod input;
pub mod text;

use gpui::{
    Action, Bounds, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, MouseButton,
    MouseDownEvent, MouseMoveEvent, Pixels, Point, ShapedLine, SharedString, Window, div,
    prelude::*, px,
};

use crate::{
    keymap::TEXT_FIELD_CONTEXT,
    menu::{Copy, Paste},
    theme,
};
use drawing::TextLine;
use text::{Place, Text};

gpui::actions!(text_field, [Cut, SelectAll, Submit]);

#[derive(Clone, PartialEq, Action)]
#[action(namespace = text_field, no_json)]
pub struct Go {
    pub place: Place,
    pub selects: bool,
}

#[derive(Clone, PartialEq, Action)]
#[action(namespace = text_field, no_json)]
pub struct Erase(pub Place);

pub enum Event {
    Changed,
    Submitted,
}

pub struct Layout {
    line: ShapedLine,
    bounds: Bounds<Pixels>,
    scroll: Pixels,
}

pub struct TextField {
    text: Text,
    placeholder: SharedString,
    focus_handle: FocusHandle,
    layout: Option<Layout>,
    is_selecting: bool,
}

impl EventEmitter<Event> for TextField {}

impl Focusable for TextField {
    fn focus_handle(&self, _: &gpui::App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl TextField {
    pub fn new(placeholder: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            text: Text::default(),
            placeholder: placeholder.into(),
            focus_handle: cx.focus_handle().tab_index(0).tab_stop(true),
            layout: None,
            is_selecting: false,
        }
    }

    pub fn content(&self) -> &str {
        self.text.content()
    }

    pub fn set_content(&mut self, content: &str, cx: &mut Context<Self>) {
        if content != self.content() {
            self.text = Text::new(content);
            cx.notify();
        }
    }

    fn change(&mut self, cx: &mut Context<Self>) {
        cx.emit(Event::Changed);
        cx.notify();
    }

    fn go(&mut self, action: &Go, _: &mut Window, cx: &mut Context<Self>) {
        self.text.go(action.place, action.selects);
        cx.notify();
    }

    fn erase(&mut self, action: &Erase, _: &mut Window, cx: &mut Context<Self>) {
        self.text.erase(action.0);
        self.change(cx);
    }

    fn select_all(&mut self, _: &SelectAll, _: &mut Window, cx: &mut Context<Self>) {
        self.text.select(0..self.content().len());
        cx.notify();
    }

    fn copy(&mut self, _: &Copy, _: &mut Window, cx: &mut Context<Self>) {
        let selected = self.text.selected();
        if !selected.is_empty() {
            cx.write_to_clipboard(ClipboardItem::new_string(selected.to_owned()));
        }
    }

    fn cut(&mut self, _: &Cut, window: &mut Window, cx: &mut Context<Self>) {
        if !self.text.selected().is_empty() {
            self.copy(&Copy, window, cx);
            self.text.replace(None, "");
            self.change(cx);
        }
    }

    fn paste(&mut self, _: &Paste, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
            self.text.replace(None, &text);
            self.change(cx);
        }
    }

    fn press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        window.focus(&self.focus_handle, cx);
        if event.click_count > 1 {
            return self.select_all(&SelectAll, window, cx);
        }
        self.is_selecting = true;
        self.text
            .move_to(self.offset_at(event.position), event.modifiers.shift);
        cx.notify();
    }

    fn drag(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.is_selecting &= event.pressed_button == Some(MouseButton::Left);
        if self.is_selecting {
            self.text.move_to(self.offset_at(event.position), true);
            cx.notify();
        }
    }

    fn offset_at(&self, position: Point<Pixels>) -> usize {
        let layout = self.layout.as_ref();
        layout.map_or(0, |layout| {
            let x = position.x - layout.bounds.left() + layout.scroll;
            let offset = layout.line.closest_index_for_x(x);
            offset.min(self.content().len())
        })
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let border = if self.focus_handle.is_focused(window) {
            theme::accent()
        } else {
            theme::border()
        };
        div()
            .debug_selector(|| "text-field".into())
            .key_context(TEXT_FIELD_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::go))
            .on_action(cx.listener(Self::erase))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(|_, _: &Submit, _, cx| cx.emit(Event::Submitted)))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::press))
            .on_mouse_move(cx.listener(Self::drag))
            .w_full()
            .px(px(10.))
            .py(px(7.))
            .rounded(px(8.))
            .border_1()
            .border_color(border)
            .bg(theme::background())
            .cursor_text()
            .child(TextLine { field: cx.entity() })
    }
}

#[cfg(test)]
mod tests;
