use gpui::{Div, FontWeight, Pixels, Stateful, div, prelude::*, px};

use crate::{
    dragging::{Dragged, LiftedPane},
    pane::Pane,
    panes::solve::Item,
    scale::PADDING,
};

pub const ROW_MARGIN: Pixels = px(8.);
pub const ROW_PADDING: Pixels = px(8.);

#[derive(Clone, Copy)]
pub struct Header {
    pub clearance: Pixels,
    pub width: Pixels,
}

impl Header {
    pub fn render(self, pane: Pane) -> Stateful<Div> {
        let width = self.width;
        render_line()
            .id(pane.label())
            .debug_selector(|| format!("header-{}", pane.label()))
            .mt(self.clearance)
            .on_drag(Dragged::new(Item::Pane(pane)), move |_, _, _, cx| {
                let title = pane.label().into();
                cx.new(|_| LiftedPane { title, width })
            })
    }
}

pub fn render_title(title: String) -> Div {
    div()
        .debug_selector(|| format!("title-{title}"))
        .font_weight(FontWeight::BOLD)
        .child(title.clone())
}

pub fn render_line() -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .px(PADDING)
        .pt(px(8.))
        .pb(px(4.))
}
