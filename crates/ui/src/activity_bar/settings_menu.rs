use gpui::{AnyElement, Context, MenuItem, Pixels, Point, div, prelude::*};

use crate::{icon, menu, popup, workspace::Workspace};

const CHECK: &[u8] = include_bytes!("../../../../assets/icons/interface/svgs/check.svg");

pub fn render(position: Point<Pixels>, cx: &mut Context<Workspace>) -> AnyElement {
    let mut list = div()
        .id("settings-menu")
        .debug_selector(|| "settings-menu".into())
        .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_settings(cx)));
    for item in menu::settings_items(cx) {
        let MenuItem::Action {
            name,
            action,
            checked,
            ..
        } = item
        else {
            list = list.child(popup::render_separator());
            continue;
        };
        let check = checked.then(|| icon::render("setting-on", CHECK));
        let row = popup::render_item(name.to_string())
            .flex()
            .items_center()
            .justify_between()
            .gap_4()
            .children(check)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.close_settings(cx);
                window.dispatch_action(action.boxed_clone(), cx);
            }));
        list = list.child(row);
    }
    popup::render(position, list)
}
