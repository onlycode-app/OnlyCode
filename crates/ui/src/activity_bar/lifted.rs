use gpui::{Context, Pixels, Point, Render, Window, div, prelude::*};

use super::{GEAR, WIDTH, render_icon};
use crate::{
    island::{CORNER_RADIUS, MARGIN},
    pane::Pane,
    theme,
};

pub struct LiftedIcon {
    pub pane: Pane,
}

pub struct LiftedBar {
    pub icons: Vec<(Pane, Point<Pixels>)>,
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
        let icons = self.icons.iter().map(|(pane, at)| {
            let icon = render_icon(pane.label(), pane.icon(), theme::text());
            icon.absolute().left(at.x).top(at.y)
        });
        div()
            .debug_selector(|| "lifted-sidebar".into())
            .relative()
            .w(WIDTH)
            .h(self.height)
            .rounded(CORNER_RADIUS)
            .bg(theme::raised())
            .shadow_lg()
            .flex()
            .flex_col()
            .items_center()
            .pb(MARGIN)
            .children(icons)
            .child(div().flex_1())
            .child(render_icon("Settings", GEAR, theme::icon()))
    }
}
