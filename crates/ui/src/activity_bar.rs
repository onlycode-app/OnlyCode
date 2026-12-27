pub mod lifted;
pub mod order;
mod settings_menu;

use gpui::{
    AnimationExt, ClickEvent, Context, Div, Pixels, Point, Rgba, SpringAnimation, Stateful, Window,
    div, prelude::*, px,
};

use lifted::{DraggedSidebar, LiftedBar, LiftedIcon};

use crate::{
    dragging::DraggedPane,
    icon,
    island::{CORNER_RADIUS, MARGIN},
    motion::GENTLE,
    pane::Pane,
    panes::Side,
    theme, tooltip, window_drag,
    workspace::Workspace,
};

pub const WIDTH: Pixels = px(44.);
const BUTTON_SIZE: Pixels = px(32.);
const GAP: Pixels = px(4.);
const ICON_SIZE: Pixels = px(20.);
const GEAR: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/settings.svg");

pub fn render(
    workspace: &Workspace,
    window: &Window,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    let side = workspace.panes.sidebar_side();
    let is_alone = workspace.panes.presence(side) == 0.;
    let panes: Vec<_> = workspace.panes.on(side).collect();
    let buttons = panes
        .into_iter()
        .map(|pane| render_pane_button(pane, workspace, cx));
    let buttons: Vec<_> = buttons.collect();
    let menu = workspace
        .settings_menu
        .map(|at| settings_menu::render(at, cx));
    let height = workspace.column_height(window);
    let lifted: Vec<_> = workspace.panes.on(side).collect();
    let from = workspace.settling.from;
    let start = if from == Point::default() { 0. } else { 1. };
    let bar = div()
        .id("activity-bar")
        .debug_selector(|| "activity-bar".into())
        .absolute()
        .w(WIDTH)
        .h(height)
        .cursor_grab()
        .when(workspace.is_sidebar_dragged(), |bar| bar.opacity(0.4))
        .on_drag(
            DraggedSidebar::default(),
            move |dragged, grabbed_at, _, cx| {
                dragged.grabbed_at.set(grabbed_at);
                let panes = lifted.clone();
                cx.new(|_| LiftedBar {
                    panes,
                    side,
                    height,
                })
            },
        )
        .on_drag_move(cx.listener(Workspace::drag_sidebar))
        .map(|bar| match side {
            Side::Left => bar.rounded_l(CORNER_RADIUS),
            Side::Right => bar.rounded_r(CORNER_RADIUS),
        })
        .when(is_alone, |bar| bar.rounded(CORNER_RADIUS))
        .bg(theme::raised())
        .flex()
        .flex_col()
        .items_center()
        .gap(GAP)
        .pb(MARGIN)
        .child(
            window_drag::render()
                .flex_none()
                .w_full()
                .h(order::top(side)),
        )
        .children(buttons)
        .child(div().flex_1())
        .child(render_gear(cx))
        .children(
            workspace
                .bar_landing()
                .map(|(pane, index)| order::render_line(&workspace.panes, pane, index)),
        )
        .children(menu);
    bar.with_spring(
        ("settle", workspace.settling.count),
        SpringAnimation::new(GENTLE).to(0.).from(start),
        move |bar, distance: f32| {
            let bar = bar.top(MARGIN + from.y * distance);
            match side {
                Side::Left => bar.left(MARGIN + from.x * distance),
                Side::Right => bar.right(MARGIN - from.x * distance),
            }
        },
    )
}

pub fn render_room(workspace: &Workspace, side: Side) -> Option<Div> {
    let has_bar = workspace.panes.sidebar_side() == side;
    has_bar.then(|| div().flex_none().w(MARGIN + WIDTH))
}

fn render_pane_button(
    pane: Pane,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let is_shown = workspace.panes.is_shown(pane);
    render_button(pane.label(), pane.icon(), is_shown)
        .when(workspace.dragged_pane() == Some(pane), |it| it.opacity(0.4))
        .on_drag(DraggedPane(pane), move |_, _, _, cx| {
            cx.new(|_| LiftedIcon { pane })
        })
        .tooltip(tooltip::for_action(pane.label(), pane.action().as_ref()))
        .on_click(cx.listener(move |this, _, window, cx| this.toggle_pane(pane, window, cx)))
}

fn render_gear(cx: &mut Context<Workspace>) -> Stateful<Div> {
    render_button("Settings", GEAR, false)
        .tooltip(tooltip::for_label("Settings"))
        .on_click(cx.listener(|this, event: &ClickEvent, _, cx| {
            this.settings_menu = Some(event.position());
            cx.notify();
        }))
}

fn render_button(label: &'static str, data: &[u8], is_shown: bool) -> Stateful<Div> {
    let color = if is_shown {
        theme::text()
    } else {
        theme::icon()
    };
    render_icon(label, data, color)
        .id(label)
        .debug_selector(|| {
            let state = if is_shown { "active-" } else { "" };
            format!("{state}activity-{label}")
        })
        .cursor_pointer()
        .when(is_shown, |button| button.bg(theme::hover()))
        .hover(|style| style.bg(theme::hover()))
        .active(|style| style.bg(theme::border()))
}

fn render_icon(label: &str, data: &[u8], color: Rgba) -> Div {
    div()
        .flex_none()
        .size(BUTTON_SIZE)
        .flex()
        .items_center()
        .justify_center()
        .rounded_md()
        .child(icon::render(label, data).size(ICON_SIZE).text_color(color))
}
