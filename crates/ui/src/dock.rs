use gpui::{
    AnyElement, ClickEvent, Context, Div, Empty, Pixels, Stateful, Window, div, prelude::*,
};

use crate::{
    island::{CORNER_RADIUS, MARGIN},
    pane::Pane,
    panes::{Side, column::Placement},
    reveal::Frame,
    sidebar::Header,
    theme, window_drag,
    workspace::Workspace,
};

pub struct ResizeColumn(pub Side);
pub struct ResizePanes {
    pub below: Pane,
}

pub fn render(
    workspace: &Workspace,
    side: Side,
    frame: Frame,
    window: &Window,
    cx: &mut Context<Workspace>,
) -> Option<Div> {
    let panes = &workspace.panes;
    let presence = panes.presence(side);
    if presence == 0. {
        return None;
    }
    let width = panes.width(side, window.viewport_size().width);
    let height = workspace.column_height(window);
    let placements = panes.place(side, height).into_iter();
    let slots: Vec<_> = placements
        .flat_map(|placement| render_slot(workspace, placement, (side, width), frame, cx))
        .collect();
    let column = div()
        .debug_selector(|| name(side).into())
        .on_drag_move(cx.listener(Workspace::split_panes))
        .absolute()
        .top_0()
        .h_full()
        .w(width)
        .flex()
        .flex_col()
        .children(slots);
    let area = div().absolute().top(MARGIN).h(height).w(width * presence);
    let is_sidebar = panes.sidebar_side() == side;
    let area = area.when(is_sidebar, |area| {
        area.overflow_hidden().bg(theme::sidebar())
    });
    let area = match side {
        Side::Left => area
            .right_0()
            .when(is_sidebar, |area| area.rounded_r(CORNER_RADIUS))
            .child(column.right_0()),
        Side::Right => area
            .left_0()
            .when(is_sidebar, |area| area.rounded_l(CORNER_RADIUS))
            .child(column.left_0()),
    };
    let edge = render_edge(side, cx).top(MARGIN).h(height);
    let room = (width + panes.outer_margin(side)) * presence;
    let dock = div().relative().flex_none().w(room);
    Some(dock.child(area).child(edge))
}

fn name(side: Side) -> &'static str {
    match side {
        Side::Left => "left-column",
        Side::Right => "right-column",
    }
}

fn render_slot(
    workspace: &Workspace,
    placement: Placement,
    (side, width): (Side, Pixels),
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> Vec<AnyElement> {
    let clearance = window_drag::clearance(side) * placement.corner;
    let header = Header { clearance, width };
    let pane = if placement.is_leaving {
        div()
    } else {
        let is_dragged = workspace.dragged_pane() == Some(placement.pane);
        let pane = placement.pane.render(workspace, header, frame, cx);
        pane.when(is_dragged, |pane| pane.opacity(0.4))
    };
    let top = window_drag::render().absolute().top_0().w_full();
    let top = top.h(clearance);
    let pane = match placement.moving_height {
        None => pane.size_full(),
        Some(height) if placement.is_first => pane.absolute().bottom_0().w_full().h(height),
        Some(height) => pane.absolute().top_0().w_full().h(height),
    };
    let slot = div()
        .relative()
        .w_full()
        .flex_basis(placement.height)
        .flex_shrink(1.)
        .min_h(placement.min_height)
        .overflow_hidden()
        .child(pane)
        .child(top);
    let has_gap = placement.gap > Pixels::ZERO;
    let handle = has_gap.then(|| render_split(placement.pane, placement.gap));
    handle
        .into_iter()
        .chain([slot.into_any_element()])
        .collect()
}

fn render_split(below: Pane, height: Pixels) -> AnyElement {
    div()
        .id(("resize-panes", below as usize))
        .debug_selector(|| "resize-panes".into())
        .flex_none()
        .h(height)
        .occlude()
        .cursor_row_resize()
        .on_drag(ResizePanes { below }, |_, _, _, cx| cx.new(|_| Empty))
        .into_any_element()
}

fn render_edge(side: Side, cx: &mut Context<Workspace>) -> Stateful<Div> {
    let edge = div()
        .id(("resize-column", side as usize))
        .debug_selector(|| format!("resize-{}", name(side)))
        .absolute()
        .w(MARGIN)
        .occlude()
        .cursor_col_resize()
        .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
            if event.click_count() == 2 {
                this.fit_column(side, window, cx);
            }
        }))
        .on_drag(ResizeColumn(side), |_, _, _, cx| cx.new(|_| Empty));
    match side {
        Side::Left => edge.right(-MARGIN),
        Side::Right => edge.left(-MARGIN),
    }
}
