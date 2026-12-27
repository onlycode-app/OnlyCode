use gpui::{Action, Context, Div, OwnedMenuItem, Stateful, Window, div, prelude::*, px};

use super::MenuBar;
use crate::{icon, shortcut, theme};

const CHECK: &[u8] = include_bytes!("../../../../assets/icons/interface/svgs/check.svg");

impl MenuBar {
    pub(super) fn render_items(
        items: Vec<OwnedMenuItem>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let items = items.into_iter();
        let items: Vec<_> = items
            .filter_map(|item| match item {
                OwnedMenuItem::Separator => Some(render_separator().into_any_element()),
                OwnedMenuItem::Action {
                    name,
                    action,
                    checked,
                    ..
                } => {
                    let row = render_row(&name, checked);
                    let row = render_action(row, action, window, cx);
                    Some(row.into_any_element())
                }
                OwnedMenuItem::Submenu(_) | OwnedMenuItem::SystemMenu(_) => None,
            })
            .collect();
        div()
            .absolute()
            .occlude()
            .min_w(px(220.))
            .p_1()
            .rounded_md()
            .border_1()
            .border_color(theme::border())
            .bg(theme::background())
            .shadow_lg()
            .children(items)
    }
}

fn render_action(
    row: Stateful<Div>,
    action: Box<dyn Action>,
    window: &Window,
    cx: &mut Context<MenuBar>,
) -> Stateful<Div> {
    let keys = shortcut::describe(action.as_ref(), window);
    row.on_click(cx.listener(move |bar, _, window, cx| {
        bar.close(cx);
        window.dispatch_action(action.boxed_clone(), cx);
    }))
    .children(keys.map(|keys| {
        div()
            .flex_none()
            .text_color(theme::line_number_on_change())
            .child(keys)
    }))
}

fn render_row(name: &str, is_checked: bool) -> Stateful<Div> {
    let name = name.to_owned();
    let check = is_checked.then(|| icon::render("checked", CHECK));
    div()
        .id(name.clone())
        .debug_selector(|| format!("menu-item-{name}"))
        .flex()
        .items_center()
        .gap_2()
        .px_2()
        .py_1()
        .rounded_md()
        .hover(|style| style.bg(theme::hover()))
        .child(div().flex_none().size(icon::SIZE).children(check))
        .child(div().flex_1().min_w_0().truncate().child(name))
}

fn render_separator() -> Div {
    div().my_1().h(px(1.)).bg(theme::border())
}
