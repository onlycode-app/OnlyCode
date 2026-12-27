use std::path::Path;

use gpui::{
    ClickEvent, Context, Div, FontWeight, MouseButton, MouseDownEvent, Stateful, div, prelude::*,
    px,
};
use project::{Change, Status};

use super::{MARK_COLUMN, MARK_HEIGHT, render_action};
use crate::{
    checkbox::{self, Mark},
    entry_list::ROW_HEIGHT,
    file_icon,
    menu::ToggleReviewed,
    sidebar::ROW_PADDING,
    source_control::{menus, rows::Group},
    theme, tooltip,
    workspace::Workspace,
};

const LETTER_SIZE: gpui::Pixels = px(11.35);

pub fn render(
    root: &Path,
    group: Group,
    change: &Change,
    index: usize,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let is_open = workspace.is_open(&change.path, cx);
    let progress = find_progress(&change.path, workspace, cx);
    let is_read = progress.is_some_and(|(reviewed, count)| reviewed == count);
    let checkbox = progress.map(|progress| render_checkbox(&change.path, index, progress, cx));
    let actions = menus::for_changes(group, std::slice::from_ref(change)).into_iter();
    let actions: Vec<_> = actions
        .map(|(label, choice)| render_action(root, label, choice, &index.to_string(), cx))
        .collect();
    let (path, menu_root) = (change.path.clone(), root.to_path_buf());
    let sections = menus::for_file(group, change);
    let name = format!("change-{index}");
    div()
        .id(name.clone())
        .debug_selector(|| name.clone())
        .group(name.clone())
        .relative()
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
        .when(is_open, |row| row.bg(theme::hover()))
        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            this.open_diff_at_last_place(&path, cx);
            if event.click_count() > 1 {
                this.keep_active_tab(cx);
            }
        }))
        .on_mouse_down(
            MouseButton::Right,
            cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                this.open_menu(menu_root.clone(), event.position, sections.clone(), cx);
            }),
        )
        .children(checkbox)
        .child(render_name(root, change, cx).when(is_read, |name| name.opacity(0.7)))
        .child(render_badge(change.status, index))
        .child(
            div()
                .absolute()
                .right(ROW_PADDING + MARK_COLUMN + px(4.))
                .flex()
                .rounded_md()
                .bg(theme::hover())
                .invisible()
                .group_hover(name, |style| style.visible())
                .children(actions),
        )
}

fn find_progress(
    path: &Path,
    workspace: &Workspace,
    cx: &Context<Workspace>,
) -> Option<(usize, usize)> {
    let review = workspace.review.read(cx);
    let file = review.files.get(review.position(path)?)?;
    Some((review.reviewed_count(file), file.changes.len()))
}

fn render_checkbox(
    path: &Path,
    index: usize,
    (reviewed, count): (usize, usize),
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let path = path.to_path_buf();
    let mark = Mark::new(reviewed, count);
    checkbox::render("reviewed", &index.to_string(), mark, false)
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.toggle_file_reviewed(&path, cx);
        }))
        .tooltip(tooltip::for_action(
            "Mark File as Reviewed",
            &ToggleReviewed,
        ))
}

fn render_badge(status: Status, index: usize) -> Div {
    let letter = match status {
        Status::Added => "A",
        Status::Modified => "M",
        Status::Deleted => "D",
        Status::Untracked => "U",
        Status::Conflicted => "!",
    };
    let badge = div()
        .debug_selector(|| format!("status-{index}-{status:?}"))
        .flex_none()
        .size(MARK_HEIGHT)
        .pb(px(1.5))
        .line_height(MARK_HEIGHT)
        .rounded(px(5.))
        .flex()
        .items_center()
        .justify_center()
        .bg(theme::status(status))
        .text_color(theme::background())
        .text_size(LETTER_SIZE)
        .font_weight(FontWeight::BOLD)
        .child(letter);
    div()
        .flex_none()
        .w(MARK_COLUMN)
        .flex()
        .justify_center()
        .child(badge)
}

fn render_name(root: &Path, change: &Change, cx: &Context<Workspace>) -> Div {
    let is_deleted = change.status == Status::Deleted;
    let color = if is_deleted {
        theme::line_number_on_change()
    } else {
        theme::text()
    };
    let path = change.path.strip_prefix(root).unwrap_or(&change.path);
    let folder = path.parent().unwrap_or(Path::new(""));
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .gap_2()
        .child(file_icon::render_file(&change.path, cx))
        .child(
            div()
                .min_w_0()
                .truncate()
                .text_color(color)
                .when(is_deleted, |name| name.line_through())
                .child(name.into_owned()),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_color(theme::line_number())
                .child(folder.display().to_string()),
        )
}
