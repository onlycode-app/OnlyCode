use gpui::{
    AnimationExt, ClickEvent, Context, Div, Pixels, SharedString, SpringAnimation, Stateful, div,
    prelude::*, px,
};
use project::SavedProject;

use super::{ROW_HEIGHT, pressable, render_row};
use crate::{
    button, icon,
    menu::NewProject,
    motion::QUICK,
    projects,
    scale::{PADDING, SMALL_TEXT},
    theme,
    workspace::{OpenChat, Workspace},
};

const FOLDER: &[u8] = include_bytes!("../../../../assets/icons/interface/svgs/folder.svg");
const OPEN_FOLDER: &[u8] =
    include_bytes!("../../../../assets/icons/interface/svgs/folder-open.svg");
const PLUS: &[u8] = include_bytes!("../../../../assets/icons/interface/svgs/plus.svg");
const HIDDEN: Pixels = px(0.5);

pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Stateful<Div> {
    let saved = projects::saved(cx).to_vec();
    let is_empty = saved.is_empty();
    let projects = saved.into_iter().enumerate();
    let projects: Vec<_> = projects
        .map(|(index, project)| render_project(index, project, workspace, cx))
        .collect();
    div()
        .id("projects")
        .flex_1()
        .min_h_0()
        .overflow_y_scroll()
        .px_2()
        .when(is_empty, |list| list.child(render_note("No projects yet")))
        .children(projects)
}

pub fn render_heading(cx: &mut Context<Workspace>) -> Div {
    div()
        .flex()
        .items_center()
        .justify_between()
        .pl(PADDING)
        .pr_2()
        .pt_3()
        .pb_1()
        .text_size(SMALL_TEXT)
        .text_color(theme::icon())
        .child("Projects")
        .child(
            button::render("new-project", "New Project", &NewProject)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.draft_project(&NewProject, window, cx);
                }))
                .child(icon::render("new-project", PLUS)),
        )
}

fn render_project(
    index: usize,
    project: SavedProject,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Div {
    let is_open = workspace.is_project_open(&project.name);
    let is_expanded = workspace.is_project_expanded(&project.name);
    let icon = if is_expanded { OPEN_FOLDER } else { FOLDER };
    let name = project.name.clone();
    let row = pressable(render_row(("project", index)))
        .debug_selector(|| {
            let state = if is_open { "open-" } else { "" };
            format!("{state}project-{index}")
        })
        .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| this.press_project(&name, cx)))
        .child(icon::render("project", icon))
        .child(
            div()
                .min_w_0()
                .truncate()
                .when(is_open, |name| name.font_weight(gpui::FontWeight::SEMIBOLD))
                .child(project.name.clone()),
        );
    let chats = project.chats.into_iter().enumerate().map(|(chat, saved)| {
        let place = OpenChat {
            project: project.name.clone(),
            chat,
        };
        render_chat(index, saved.title, place, workspace, cx)
    });
    div()
        .child(row)
        .child(render_chats(index, chats.collect(), is_expanded))
}

fn render_chats(
    project: usize,
    chats: Vec<Stateful<Div>>,
    is_expanded: bool,
) -> impl IntoElement + use<> {
    let rows = chats.len().max(1) as f32;
    let height = if is_expanded {
        ROW_HEIGHT * rows
    } else {
        Pixels::ZERO
    };
    let content = div()
        .flex_none()
        .when(chats.is_empty(), |list| {
            list.child(render_note("No chats yet").pl_8())
        })
        .children(chats);
    let list = div()
        .flex()
        .flex_col()
        .justify_end()
        .overflow_hidden()
        .with_spring(
            ("chats", project),
            SpringAnimation::new(QUICK).to(height),
            move |list, shown| {
                list.h(shown.max(Pixels::ZERO))
                    .when(is_expanded || shown > HIDDEN, |list| list.child(content))
            },
        );
    div().child(list).with_spring(
        ("fade", project),
        SpringAnimation::new(QUICK).to(if is_expanded { 1. } else { 0. }),
        |list, shown: f32| list.opacity(shown.clamp(0., 1.)),
    )
}

fn render_chat(
    project: usize,
    title: String,
    place: OpenChat,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let is_selected = workspace.selected_chat.as_ref() == Some(&place);
    let chat = place.chat;
    pressable(render_row(SharedString::from(format!(
        "chat-{project}-{chat}"
    ))))
    .debug_selector(|| {
        let state = if is_selected { "selected-" } else { "" };
        format!("{state}chat-{project}-{chat}")
    })
    .pl_8()
    .when(is_selected, |row| row.bg(theme::hover()))
    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
        this.select_chat(place.clone(), cx);
    }))
    .child(div().min_w_0().truncate().child(title))
}

fn render_note(note: &'static str) -> Div {
    div()
        .px_2()
        .flex()
        .items_center()
        .h(ROW_HEIGHT)
        .text_color(theme::line_number_on_change())
        .child(note)
}
