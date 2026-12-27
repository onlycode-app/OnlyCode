use gpui::{Div, Pixels, div, prelude::*, px};

use super::{BUTTON_SIZE, GAP};
use crate::{
    pane::Pane,
    panes::{Panes, Side},
    theme, window_drag,
};

const LINE_HEIGHT: Pixels = px(2.);

pub fn top(side: Side) -> Pixels {
    window_drag::clearance(side).max(px(2.))
}

pub fn index_at(panes: &Panes, pane: Pane, y: Pixels) -> usize {
    let side = panes.sidebar_side();
    let icons = panes.on(side).enumerate();
    let others = icons.filter(|(_, it)| *it != pane);
    others
        .filter(|(index, _)| icon_top(side, *index) + BUTTON_SIZE / 2. < y)
        .count()
}

pub fn render_line(panes: &Panes, pane: Pane, index: usize) -> Div {
    let side = panes.sidebar_side();
    let icons = panes.on(side).enumerate();
    let mut others = icons.filter(|(_, it)| *it != pane);
    let below = others.nth(index).map(|(index, _)| index);
    let below = below.unwrap_or_else(|| panes.on(side).count());
    div()
        .debug_selector(|| "bar-landing".into())
        .absolute()
        .left(px(6.))
        .right(px(6.))
        .top(icon_top(side, below) - (GAP + LINE_HEIGHT) / 2.)
        .h(LINE_HEIGHT)
        .rounded_full()
        .bg(theme::accent())
}

fn icon_top(side: Side, index: usize) -> Pixels {
    top(side) + GAP + (BUTTON_SIZE + GAP) * index as f32
}
