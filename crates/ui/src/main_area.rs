use gpui::{Context, Div, Pixels, div, prelude::*, px};

use crate::{
    dragging::place, island, menu::OpenFolder, open_tabs::Tab, panes::solve::Placed, tab_bar,
    theme, window_drag, workspace::Workspace,
};

const TOP: Pixels = px(36.);

pub fn render(workspace: &Workspace, placed: &Placed, cx: &mut Context<Workspace>) -> Div {
    let content = if workspace.project.is_none() {
        render_open_folder(cx)
    } else if let Some(tab) = workspace.tabs.active() {
        render_tab_content(tab, cx)
    } else {
        div().flex_1()
    };
    let has_tabs = !workspace.tabs.all().is_empty();
    let tabs = has_tabs.then(|| tab_bar::render(workspace, window_drag::inset(placed.bounds), cx));
    let top = window_drag::render().absolute().top_0().w_full().h(TOP);
    place(island::render(), placed.bounds)
        .debug_selector(|| "main-area".into())
        .overflow_hidden()
        .children((!has_tabs).then_some(top))
        .children(tabs)
        .child(content.min_h_0().w(placed.content.width))
        .children(workspace.render_notice(cx))
        .children(workspace.error.clone().map(render_error))
}

fn render_tab_content(tab: &Tab, cx: &mut Context<Workspace>) -> Div {
    let content = match tab {
        Tab::File(view) => view.render(cx).into_any_element(),
        Tab::Diff { view, .. } => view.clone().into_any_element(),
    };
    div()
        .debug_selector(|| "file-view".into())
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .pt_1()
        .child(content)
}

fn render_error(error: String) -> Div {
    div()
        .debug_selector(|| "error".into())
        .flex_none()
        .px_5()
        .pb_4()
        .text_color(theme::error())
        .child(error)
}

fn render_open_folder(cx: &mut Context<Workspace>) -> Div {
    div()
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .child(render_open_button(cx))
}

fn render_open_button(cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    div()
        .id("open-folder")
        .debug_selector(|| "open-folder".into())
        .px_4()
        .py_2()
        .rounded_md()
        .bg(theme::hover())
        .cursor_pointer()
        .hover(|style| style.bg(theme::border()))
        .on_click(cx.listener(|this, _, window, cx| this.choose_folder(&OpenFolder, window, cx)))
        .child("Open Folder")
}
