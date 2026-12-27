mod drawing;
mod input;
mod lines;
mod mouse;
pub mod text;

use gpui::{
    Action, ClipboardItem, Context, EventEmitter, FocusHandle, Focusable, MouseButton,
    SharedString, Window, div, prelude::*, px,
};

use crate::{
    keymap::TEXT_FIELD_CONTEXT,
    menu::{Copy, Paste},
    theme,
};
use drawing::TextArea;
use lines::Layout;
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

    pub fn multiline(placeholder: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            text: Text::multiline(),
            focus_handle: cx.focus_handle(),
            ..Self::new(placeholder, cx)
        }
    }

    pub fn set_placeholder(&mut self, placeholder: String, cx: &mut Context<Self>) {
        if placeholder != self.placeholder {
            self.placeholder = placeholder.into();
            cx.notify();
        }
    }

    pub fn content(&self) -> &str {
        self.text.content()
    }

    pub fn set_content(&mut self, content: &str, cx: &mut Context<Self>) {
        if content != self.content() {
            self.text.reset(content);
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

    fn submit(&mut self, _: &Submit, _: &mut Window, cx: &mut Context<Self>) {
        if self.text.is_multiline() {
            self.text.replace(None, "\n");
            self.change(cx);
        } else {
            cx.emit(Event::Submitted);
        }
    }
}

impl Render for TextField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let border = if self.focus_handle.is_focused(window) {
            theme::accent()
        } else {
            theme::border()
        };
        let name = if self.text.is_multiline() {
            "commit-message"
        } else {
            "text-field"
        };
        div()
            .debug_selector(|| name.into())
            .key_context(TEXT_FIELD_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(Self::go))
            .on_action(cx.listener(Self::erase))
            .on_action(cx.listener(Self::select_all))
            .on_action(cx.listener(Self::copy))
            .on_action(cx.listener(Self::cut))
            .on_action(cx.listener(Self::paste))
            .on_action(cx.listener(Self::submit))
            .on_mouse_down(MouseButton::Left, cx.listener(Self::press))
            .on_mouse_move(cx.listener(Self::drag))
            .w_full()
            .px(px(10.))
            .py(px(7.))
            .rounded(px(8.))
            .when(self.text.is_multiline(), |field| {
                field.py(px(2.)).rounded(px(7.)).line_height(px(20.))
            })
            .border_1()
            .border_color(border)
            .bg(theme::background())
            .cursor_text()
            .child(TextArea { field: cx.entity() })
    }
}

#[cfg(test)]
mod tests;
