use gpui::{Action, Div, Pixels, Rgba, Stateful, div, prelude::*, px};

use crate::{theme, tooltip};

const PADDING: Pixels = px(3.);

pub fn render_labeled(name: String, label: &'static str) -> Stateful<Div> {
    render_shape(name, theme::hover()).tooltip(tooltip::for_label(label))
}

pub fn render_on_row(name: String, label: &'static str) -> Stateful<Div> {
    render_shape(name, theme::hover_on_row()).tooltip(tooltip::for_label(label))
}

pub fn render(name: &'static str, label: &'static str, action: &dyn Action) -> Stateful<Div> {
    render_shape(name.to_owned(), theme::hover()).tooltip(tooltip::for_action(label, action))
}

fn render_shape(name: String, hovered: Rgba) -> Stateful<Div> {
    div()
        .id(name.clone())
        .debug_selector(|| name)
        .flex_none()
        .p(PADDING)
        .rounded_md()
        .cursor_pointer()
        .hover(move |style| style.bg(hovered))
        .active(|style| style.bg(theme::border()))
}
