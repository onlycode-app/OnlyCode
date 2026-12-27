mod file_row;
mod group_row;

use std::{ops::Range, path::Path};

use gpui::{AnyElement, Context, Div, Pixels, Stateful, div, prelude::*, px, uniform_list};
use project::Command;

use crate::{
    button, icon,
    sidebar::PADDING,
    source_control::{choice::Choice, rows::Row},
    theme,
    workspace::Workspace,
};

const ROW_LEFT: Pixels = px(5.);
const MARK_SIZE: Pixels = px(18.);
const MARK_TEXT_SIZE: Pixels = px(11.35);
const DISCARD: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/arrow-back-up.svg");
const STAGE: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/plus.svg");
const UNSTAGE: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/minus.svg");

pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let control = &workspace.source_control;
    let list = div().flex_1().min_h_0().flex().flex_col();
    if control.rows.is_empty() {
        let is_outside = control.is_loaded && control.repositories.is_empty();
        return if is_outside {
            list.children(render_initialize(workspace, cx))
        } else {
            list.child(render_empty())
        };
    }
    list.child(
        uniform_list(
            "changes",
            control.rows.len(),
            cx.processor(|workspace, range: Range<usize>, _, cx| {
                let rows = workspace.source_control.rows.clone();
                range
                    .filter_map(|index| Some(render_row(rows.get(index)?, workspace, cx)))
                    .collect()
            }),
        )
        .track_scroll(&workspace.changes_scroll)
        .px(PADDING)
        .flex_1(),
    )
}

fn render_row(row: &Row, workspace: &Workspace, cx: &mut Context<Workspace>) -> AnyElement {
    match row {
        Row::Repository { root, name, branch } => {
            group_row::render_repository(root, name, branch.as_deref(), workspace, cx)
                .into_any_element()
        }
        Row::Group {
            root,
            group,
            changes,
            is_open,
        } => group_row::render(root, *group, changes, *is_open, cx).into_any_element(),
        Row::File {
            root,
            group,
            change,
            index,
        } => file_row::render(root, *group, change, *index, workspace, cx).into_any_element(),
    }
}

fn render_action(
    root: &Path,
    label: &'static str,
    choice: Choice,
    name: &str,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let root = root.to_path_buf();
    let data = match label {
        "Discard" => DISCARD,
        "Unstage" => UNSTAGE,
        _ => STAGE,
    };
    button::render_on_row(format!("{label}-{name}"), label)
        .on_click(cx.listener(move |this, _, window, cx| {
            cx.stop_propagation();
            this.choose(&root, choice.clone(), window, cx);
        }))
        .child(icon::render(label, data))
}

fn render_mark(text: String) -> Div {
    div()
        .flex_none()
        .min_w(MARK_SIZE)
        .h(MARK_SIZE)
        .px(px(1.5))
        .pb(px(1.5))
        .line_height(MARK_SIZE)
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .text_size(MARK_TEXT_SIZE)
        .child(text)
}

fn render_empty() -> Div {
    div()
        .debug_selector(|| "no-changes".into())
        .px(PADDING)
        .text_color(theme::line_number_on_change())
        .child("No changes since the last commit")
}

fn render_initialize(workspace: &Workspace, cx: &mut Context<Workspace>) -> Option<Div> {
    let root = workspace.project.as_ref()?.folders().first()?.clone();
    let button = div()
        .id("initialize")
        .debug_selector(|| "initialize".into())
        .py_1()
        .rounded_md()
        .flex()
        .justify_center()
        .bg(theme::hover())
        .cursor_pointer()
        .hover(|style| style.bg(theme::border()))
        .on_click(cx.listener(move |this, _, window, cx| {
            let choice = Choice::Run(vec![Command::Initialize]);
            this.choose(&root, choice, window, cx);
        }))
        .child("Initialize Repository");
    Some(
        div()
            .px(PADDING)
            .flex()
            .flex_col()
            .gap_2()
            .text_color(theme::line_number_on_change())
            .child("This folder has no git repository.")
            .child(button),
    )
}
