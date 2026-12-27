use std::cell::Cell;

use gpui::{Context, Pixels, Point, Render, Window, div, prelude::*};

use super::{GAP, GEAR, WIDTH, order, render_icon};
use crate::{
    island::{CORNER_RADIUS, MARGIN},
    pane::Pane,
    panes::Side,
    theme,
};

#[derive(Default)]
pub struct DraggedSidebar {
    pub grabbed_at: Cell<Point<Pixels>>,
}

pub struct LiftedIcon {
    pub pane: Pane,
}

pub struct LiftedBar {
    pub panes: Vec<Pane>,
    pub side: Side,
    pub height: Pixels,
}

impl Render for LiftedIcon {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        render_icon(self.pane.label(), self.pane.icon(), theme::text())
            .debug_selector(|| "lifted-icon".into())
            .border_1()
            .border_color(theme::border())
            .bg(theme::raised())
            .shadow_lg()
    }
}

impl Render for LiftedBar {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let icons = self.panes.iter();
        let icons = icons.map(|pane| render_icon(pane.label(), pane.icon(), theme::text()));
        div()
            .debug_selector(|| "lifted-sidebar".into())
            .w(WIDTH)
            .h(self.height)
            .rounded(CORNER_RADIUS)
            .bg(theme::raised())
            .shadow_lg()
            .flex()
            .flex_col()
            .items_center()
            .gap(GAP)
            .pb(MARGIN)
            .child(div().flex_none().h(order::top(self.side)))
            .children(icons)
            .child(div().flex_1())
            .child(render_icon("Settings", GEAR, theme::icon()))
    }
}
