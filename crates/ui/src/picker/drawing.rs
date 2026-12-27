use gpui::{Context, Div, MouseButton, Stateful, Window, div, prelude::*, px};

use super::{Dismiss, Event, Item, Picker};
use crate::{keymap::PICKER_CONTEXT, theme};

impl Picker {
    fn render_items(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let items = self.matches(cx);
        let message = match (&self.items, items.is_empty()) {
            (None, _) => Some("Loading…"),
            (Some(_), true) => Some("Nothing found"),
            (Some(_), false) => None,
        };
        let message = message.map(|message| {
            div()
                .px_2()
                .py_1()
                .text_color(theme::line_number_on_change())
                .child(message)
        });
        let items: Vec<_> = items
            .into_iter()
            .enumerate()
            .map(|(index, item)| self.render_item(index, item, cx))
            .collect();
        div()
            .id("picker-items")
            .track_scroll(&self.scroll)
            .max_h(px(320.))
            .overflow_y_scroll()
            .pt_2()
            .children(items)
            .children(message)
    }

    fn render_item(&self, index: usize, item: Item, cx: &mut Context<Self>) -> Stateful<Div> {
        let label = item.label.clone();
        div()
            .id(index)
            .debug_selector(|| format!("pick-{label}"))
            .flex()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .cursor_pointer()
            .when(index == self.selected, |row| row.bg(theme::border()))
            .hover(|style| style.bg(theme::hover()))
            .on_click(cx.listener(move |picker, _, _, cx| picker.choose(index, cx)))
            .child(div().flex_1().min_w_0().truncate().child(item.label))
            .child(
                div()
                    .flex_none()
                    .text_color(theme::line_number_on_change())
                    .child(item.detail),
            )
    }
}

impl Render for Picker {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let panel = div()
            .debug_selector(|| "picker".into())
            .w(px(480.))
            .max_w_full()
            .p_2()
            .rounded(px(10.))
            .border_1()
            .border_color(theme::border())
            .bg(theme::raised())
            .shadow_lg()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(self.field.clone())
            .child(self.render_items(cx));
        div()
            .key_context(PICKER_CONTEXT)
            .on_action(cx.listener(|_, _: &Dismiss, _, cx| cx.emit(Event::Dismissed)))
            .on_action(cx.listener(Self::select_next))
            .on_action(cx.listener(Self::select_previous))
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|_, _, _, cx| cx.emit(Event::Dismissed)),
            )
            .occlude()
            .absolute()
            .inset_0()
            .flex()
            .justify_center()
            .items_start()
            .pt(px(80.))
            .bg(theme::scrim())
            .child(panel)
    }
}
