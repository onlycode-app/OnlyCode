use gpui::{AnyElement, ClickEvent, Context, Div, Empty, Stateful, div, prelude::*};

use crate::{
    activity_bar,
    dragging::{Dragged, place},
    island::CORNER_RADIUS,
    main_area,
    pane::Pane,
    panes::{
        layout::{Role, Side},
        solve::{Item, Placed},
    },
    reveal::Frame,
    sidebar::Header,
    theme, window_drag,
    workspace::Workspace,
};

pub fn render(
    workspace: &Workspace,
    placed: &[Placed],
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> Vec<AnyElement> {
    let visible = placed.iter().rev().filter(|it| it.is_visible());
    let elements = visible.filter_map(|it| match it.item {
        Item::Code => Some(main_area::render(workspace, it, cx).into_any_element()),
        Item::Bar => Some(activity_bar::render(workspace, placed, it, cx).into_any_element()),
        Item::Pane(pane) => Some(render_pane(workspace, pane, it, frame, cx).into_any_element()),
        Item::Resize(role) => Some(render_edge(workspace, role, it, cx).into_any_element()),
        Item::Divide(_) => Some(render_split(it).into_any_element()),
        Item::Icon(_) => None,
    });
    elements.collect()
}

fn render_pane(
    workspace: &Workspace,
    pane: Pane,
    placed: &Placed,
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> Div {
    let clearance = window_drag::clearance(placed.bounds);
    let header = Header {
        clearance,
        width: placed.content.width,
    };
    let layout = workspace.panes.layout();
    let role = layout.role_of(pane);
    let is_dragged = workspace.panes.is_dragged(pane);
    let content = pane
        .render(workspace, header, frame, cx)
        .absolute()
        .w(placed.content.width)
        .h(placed.content.height)
        .when(is_dragged, |content| content.opacity(0.4));
    let content = if placed.is_pinned_right {
        content.right_0()
    } else {
        content.left_0()
    };
    let content = if placed.is_pinned_bottom {
        content.bottom_0()
    } else {
        content.top_0()
    };
    let top = window_drag::render().absolute().top_0().w_full();
    place(div(), placed.bounds)
        .overflow_hidden()
        .when(role == Role::Sidebar, |body| {
            let body = body.bg(theme::sidebar());
            match layout.side_of(role) {
                Side::Left => body.rounded_r(CORNER_RADIUS),
                Side::Right => body.rounded_l(CORNER_RADIUS),
            }
        })
        .child(content)
        .child(top.h(clearance))
}

fn render_split(placed: &Placed) -> Stateful<Div> {
    render_handle("resize-panes", placed).cursor_row_resize()
}

fn render_edge(
    workspace: &Workspace,
    role: Role,
    placed: &Placed,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let name = match workspace.panes.layout().side_of(role) {
        Side::Left => "resize-left-column",
        Side::Right => "resize-right-column",
    };
    render_handle(name, placed)
        .cursor_col_resize()
        .on_click(cx.listener(move |this, event: &ClickEvent, window, cx| {
            if event.click_count() == 2 {
                this.fit_column(role, window, cx);
            }
        }))
}

fn render_handle(name: &'static str, placed: &Placed) -> Stateful<Div> {
    place(div(), placed.bounds)
        .id(format!("{:?}", placed.item))
        .debug_selector(|| name.into())
        .occlude()
        .on_drag(Dragged::new(placed.item), |_, _, _, cx| cx.new(|_| Empty))
}
