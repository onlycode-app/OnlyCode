mod projects;

use gpui::{Context, Div, Pixels, Stateful, div, prelude::*, px};

use crate::{
    icon, island,
    pane::Pane,
    sidebar::{self, Header},
    theme,
    workspace::Workspace,
};

const ROW_HEIGHT: Pixels = px(24.);
const NEW_CHAT: Action = Action {
    label: "New chat",
    icon: (
        "edit",
        include_bytes!("../../../assets/icons/interface/svgs/edit.svg"),
    ),
};
const ACTIONS: [Action; 2] = [
    Action {
        label: "Search",
        icon: (
            "search",
            include_bytes!("../../../assets/icons/interface/svgs/search.svg"),
        ),
    },
    Action {
        label: "Plugins",
        icon: (
            "puzzle",
            include_bytes!("../../../assets/icons/interface/svgs/puzzle.svg"),
        ),
    },
];
struct Action {
    label: &'static str,
    icon: (&'static str, &'static [u8]),
}

pub fn render(workspace: &Workspace, header: Header, cx: &mut Context<Workspace>) -> Div {
    island::render()
        .debug_selector(|| "chat-sidebar".into())
        .child(
            header
                .render(Pane::Chats)
                .child(sidebar::render_title("Chats".into())),
        )
        .child(
            div()
                .px_2()
                .child(render_new_chat(cx))
                .children(ACTIONS.map(render_action)),
        )
        .child(projects::render_heading(cx))
        .child(projects::render(workspace, cx))
}

fn render_row(id: impl Into<gpui::ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .px_2()
        .h(ROW_HEIGHT)
        .rounded_md()
        .hover(|style| style.bg(theme::hover()))
}

fn pressable(row: Stateful<Div>) -> Stateful<Div> {
    row.cursor_pointer()
        .active(|style| style.bg(theme::border()))
}

fn render_new_chat(cx: &mut Context<Workspace>) -> Stateful<Div> {
    pressable(render_action(NEW_CHAT))
        .on_click(cx.listener(|this, _, window, cx| this.start_chat(window, cx)))
}

fn render_action(action: Action) -> Stateful<Div> {
    let (icon_name, icon_data) = action.icon;
    render_row(action.label)
        .debug_selector(|| format!("action-{}", action.label))
        .child(icon::render(icon_name, icon_data))
        .child(action.label)
}
