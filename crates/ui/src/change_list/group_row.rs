use std::path::Path;

use gpui::{Context, Div, FontWeight, Stateful, div, prelude::*};
use project::Change;

use super::{MARK_COLUMN, MARK_HEIGHT, render_action};
use crate::{
    entry_icon,
    entry_list::ROW_HEIGHT,
    sidebar::ROW_PADDING,
    source_control::{menus, rows::Group},
    theme,
    workspace::Workspace,
};

pub fn render(
    root: &Path,
    group: Group,
    changes: &[Change],
    is_open: bool,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let name = format!("group-{}-{group:?}", root.display());
    let actions = menus::for_changes(group, changes).into_iter();
    let actions: Vec<_> = actions
        .map(|(label, choice)| render_action(root, label, choice, &format!("{group:?}"), cx))
        .collect();
    let toggled_root = root.to_path_buf();
    render_line(name.clone())
        .debug_selector(|| format!("group-{group:?}-{}", changes.len()))
        .group(name.clone())
        .on_click(cx.listener(move |this, _, _, cx| {
            this.toggle_group(&toggled_root, group, cx);
        }))
        .child(entry_icon::render_chevron(if is_open { 1. } else { 0. }))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::SEMIBOLD)
                .child(group.title()),
        )
        .child(
            div()
                .flex_none()
                .flex()
                .invisible()
                .group_hover(name, |style| style.visible())
                .children(actions),
        )
        .child(
            div()
                .debug_selector(|| format!("count-{group:?}"))
                .flex_none()
                .min_w(MARK_COLUMN)
                .h(MARK_HEIGHT)
                .line_height(MARK_HEIGHT)
                .px_1()
                .flex()
                .justify_center()
                .rounded_full()
                .bg(theme::border())
                .text_xs()
                .child(changes.len().to_string()),
        )
}

pub fn render_repository(
    root: &Path,
    name: &str,
    branch: Option<&str>,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let selected = workspace.source_control.selected();
    let is_selected = selected.is_some_and(|repository| repository.root == root);
    let color = if is_selected {
        theme::accent()
    } else {
        theme::text()
    };
    let selected_root = root.to_path_buf();
    render_line(format!("repository-{}", root.display()))
        .debug_selector(|| format!("repository-{name}"))
        .on_click(cx.listener(move |this, _, _, cx| this.select_repository(&selected_root, cx)))
        .child(
            div()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .text_color(color)
                .child(name.to_owned()),
        )
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(theme::line_number())
                .child(branch.unwrap_or("detached").to_owned()),
        )
}

fn render_line(id: String) -> Stateful<Div> {
    div()
        .id(id)
        .w_full()
        .h(ROW_HEIGHT)
        .flex()
        .items_center()
        .gap_2()
        .pl_2()
        .pr(ROW_PADDING)
        .rounded_md()
        .cursor_pointer()
        .hover(|style| style.bg(theme::hover()))
}
