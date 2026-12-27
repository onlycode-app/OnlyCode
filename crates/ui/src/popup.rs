use gpui::{AnyElement, Div, Pixels, Point, Stateful, anchored, deferred, div, prelude::*, px};

use crate::theme;

pub fn render(position: Point<Pixels>, list: Stateful<Div>) -> AnyElement {
    let list = list
        .occlude()
        .min_w(px(200.))
        .max_h(px(560.))
        .overflow_y_scroll()
        .p_1()
        .rounded_md()
        .border_1()
        .border_color(theme::border())
        .bg(theme::background())
        .shadow_lg();
    let menu = anchored()
        .position(position)
        .snap_to_window_with_margin(px(8.))
        .child(list);
    deferred(menu).with_priority(1).into_any_element()
}

pub fn render_item(label: String) -> Stateful<Div> {
    div()
        .id(label.clone())
        .debug_selector(|| format!("choice-{label}"))
        .px_2()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(theme::hover()))
        .child(label)
}

pub fn render_separator() -> Div {
    div().my_1().h(px(1.)).bg(theme::border())
}
