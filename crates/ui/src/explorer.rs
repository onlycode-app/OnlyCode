use gpui::{Context, Div, div, prelude::*};
use project::Project;

use crate::{
    entry_list, island,
    menu::OpenFolder,
    pane::Pane,
    reveal::Frame,
    scale::{LINE_HEIGHT, PADDING},
    sidebar::{self, Header},
    theme,
    workspace::Workspace,
};

pub fn render(
    workspace: &Workspace,
    header: Header,
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> Div {
    let title = sidebar::render_title(Pane::Files.label().into());
    let panel = island::render()
        .debug_selector(|| "explorer".into())
        .pb_2()
        .child(header.render(Pane::Files).child(title));
    let Some(project) = &workspace.project else {
        return panel.child(render_empty(cx));
    };
    panel
        .on_scroll(cx.listener(|this, _, _, cx| this.reset_full_name(cx)))
        .child(render_name(project))
        .child(entry_list::render(
            project.entries().len(),
            frame,
            &workspace.scroll,
            cx,
        ))
}

fn render_name(project: &Project) -> Div {
    sidebar::render_title(project.name().to_owned())
        .flex_none()
        .px(PADDING)
        .pb_1()
        .min_h(LINE_HEIGHT)
        .truncate()
        .text_color(theme::line_number_on_change())
}

fn render_empty(cx: &mut Context<Workspace>) -> Div {
    let button = div()
        .id("explorer-open-folder")
        .debug_selector(|| "explorer-open-folder".into())
        .py_1()
        .rounded_md()
        .flex()
        .justify_center()
        .bg(theme::accent())
        .text_color(theme::background())
        .cursor_pointer()
        .hover(|style| style.opacity(0.9))
        .on_click(cx.listener(|this, _, window, cx| this.choose_folder(&OpenFolder, window, cx)))
        .child("Open Folder");
    div()
        .px(PADDING)
        .pt_1()
        .flex()
        .flex_col()
        .gap_2()
        .child("You have not opened a folder yet.")
        .child(button)
}
