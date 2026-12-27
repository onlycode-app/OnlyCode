mod lifted;
mod settings_menu;

use gpui::{
    Bounds, ClickEvent, Context, Div, Pixels, Rgba, Stateful, div, point, prelude::*, px, size,
};

use lifted::{LiftedBar, LiftedIcon};

use crate::{
    dragging::{Dragged, place},
    icon,
    island::{CORNER_RADIUS, MARGIN},
    menu::TogglePane,
    pane::Pane,
    panes::{
        layout::{Role, Side},
        solve::{Item, Placed, find},
    },
    theme, tooltip, window_drag,
    workspace::Workspace,
};

pub const WIDTH: Pixels = px(44.);
pub const BUTTON_SIZE: Pixels = px(32.);
pub const GAP: Pixels = px(4.);
const LINE_HEIGHT: Pixels = px(2.);
const ICON_SIZE: Pixels = px(20.);
const GEAR: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/settings.svg");

pub fn render(
    workspace: &Workspace,
    placed: &[Placed],
    bar: &Placed,
    cx: &mut Context<Workspace>,
) -> impl IntoElement + use<> {
    let layout = workspace.panes.layout();
    let column = layout.column(Role::Sidebar);
    let panes: Vec<_> = column.slots.iter().map(|it| it.pane).collect();
    let is_visible = |pane: &Pane| find(placed, Item::Pane(*pane)).is_some_and(Placed::is_visible);
    let is_alone = !panes.iter().any(is_visible);
    let top = top(bar.bounds);
    let height = bar.bounds.size.height;
    let icons = panes.iter().filter_map(|pane| {
        let icon = find(placed, Item::Icon(*pane))?;
        Some((*pane, icon.bounds.origin - bar.bounds.origin))
    });
    let icons: Vec<_> = icons.collect();
    let buttons = icons.iter().map(|(pane, at)| {
        let button = render_pane_button(*pane, workspace, cx);
        button.absolute().left(at.x).top(at.y)
    });
    let buttons: Vec<_> = buttons.collect();
    let menu = workspace.settings_menu;
    let menu = menu.map(|at| settings_menu::render(at, cx));
    place(div(), bar.bounds)
        .id("activity-bar")
        .debug_selector(|| "activity-bar".into())
        .cursor_grab()
        .when(workspace.panes.dragged() == Some(Item::Bar), |bar| {
            bar.opacity(0.4)
        })
        .on_drag(
            Dragged::new(Item::Bar),
            move |dragged, grabbed_at, _, cx| {
                dragged.grabbed_at.set(grabbed_at);
                let icons = icons.clone();
                cx.new(|_| LiftedBar { icons, height })
            },
        )
        .map(|bar| match layout.side_of(Role::Sidebar) {
            _ if is_alone => bar.rounded(CORNER_RADIUS),
            Side::Left => bar.rounded_l(CORNER_RADIUS),
            Side::Right => bar.rounded_r(CORNER_RADIUS),
        })
        .bg(theme::raised())
        .flex()
        .flex_col()
        .items_center()
        .pb(MARGIN)
        .child(window_drag::render().flex_none().w_full().h(top))
        .children(buttons)
        .child(div().flex_1())
        .child(render_gear(cx))
        .children(menu)
}

pub fn top(bar: Bounds<Pixels>) -> Pixels {
    window_drag::clearance(bar).max(px(2.))
}

pub fn line(icon: Bounds<Pixels>, is_lower: bool) -> Bounds<Pixels> {
    let middle = if is_lower {
        icon.bottom() + GAP / 2.
    } else {
        icon.top() - GAP / 2.
    };
    Bounds::new(
        point(icon.left(), middle - LINE_HEIGHT / 2.),
        size(icon.size.width, LINE_HEIGHT),
    )
}

fn render_pane_button(
    pane: Pane,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let is_shown = workspace.panes.layout().is_shown(pane);
    render_button(pane.label(), pane.icon(), is_shown)
        .when(workspace.panes.is_dragged(pane), |it| it.opacity(0.4))
        .on_drag(Dragged::new(Item::Icon(pane)), move |_, _, _, cx| {
            cx.new(|_| LiftedIcon { pane })
        })
        .tooltip(tooltip::for_action(pane.label(), &TogglePane(pane)))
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
