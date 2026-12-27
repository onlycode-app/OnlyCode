use gpui::{Context, Div, Entity, div, prelude::*};
use project::Whitespace;

use crate::{
    button,
    diff_view::DiffView,
    entry_icon,
    file_view::FileView,
    icon,
    menu::{NextChange, OpenFile, PreviousChange, ShowChanges, ToggleFolds, ToggleWhitespace},
    open_tabs::Tab,
    settings::{self, Settings},
    theme,
    workspace::Workspace,
};

const UP: f32 = -1.;
const DOWN: f32 = 1.;
const FILE: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/file.svg");
const COMPARE: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/git-compare.svg");
const FOLD: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/fold.svg");
const SPACE: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/space.svg");

pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Option<Div> {
    match workspace.tabs.active()? {
        Tab::File(view) => render_file_actions(view, workspace, cx),
        Tab::Diff { view, .. } => Some(render_diff_actions(view, cx)),
    }
}

fn render_file_actions(
    view: &FileView,
    workspace: &Workspace,
    cx: &mut Context<Workspace>,
) -> Option<Div> {
    let path = view.file.path.clone();
    let has_changes = workspace.review.read(cx).has_changes(&path);
    has_changes.then(|| {
        render_group().child(
            button::render("open-changes", "Open Changes", &ShowChanges)
                .on_click(
                    cx.listener(move |this, _, _, cx| this.open_diff_at_last_place(&path, cx)),
                )
                .child(icon::render("open-changes", COMPARE)),
        )
    })
}

fn render_diff_actions(diff: &Entity<DiffView>, cx: &mut Context<Workspace>) -> Div {
    let view = diff.read(cx);
    let progress = view.progress(cx);
    let can_open = view.has_file();
    render_group()
        .children(progress.map(|progress| render_changes(progress, cx)))
        .child(render_options(cx))
        .children(can_open.then(|| {
            button::render("open-file", "Open File", &OpenFile)
                .on_click(cx.listener(|this, _, _, cx| this.open_shown_file(cx)))
                .child(icon::render("open-file", FILE))
        }))
}

fn render_group() -> Div {
    div().flex_none().flex().items_center().gap_2().px_2()
}

fn render_changes((reviewed, count): (usize, usize), cx: &mut Context<Workspace>) -> Div {
    let progress = div()
        .debug_selector(|| format!("reviewed-{reviewed}-{count}"))
        .mr_1()
        .text_color(theme::line_number_on_change())
        .child(format!("{reviewed} of {count} reviewed"));
    div()
        .flex_none()
        .flex()
        .items_center()
        .child(progress)
        .child(
            button::render("previous-change", "Previous Change", &PreviousChange)
                .on_click(cx.listener(|this, _, _, cx| this.go_to_previous_change(cx)))
                .child(entry_icon::render_chevron(UP)),
        )
        .child(
            button::render("next-change", "Next Change", &NextChange)
                .on_click(cx.listener(|this, _, _, cx| this.go_to_next_change(cx)))
                .child(entry_icon::render_chevron(DOWN)),
        )
}

fn render_options(cx: &mut Context<Workspace>) -> Div {
    let settings = settings::get(cx);
    let ignores_whitespace = settings.whitespace == Whitespace::Ignored;
    let folds = button::render("toggle-folds", "Hide Unchanged Lines", &ToggleFolds)
        .when(settings.folds_lines, |button| button.bg(theme::hover()))
        .on_click(cx.listener(|this, _, _, cx| {
            this.change_settings(cx, Settings::toggle_folds);
        }))
        .child(icon::render("fold", FOLD));
    let spaces = button::render("toggle-whitespace", "Ignore Whitespace", &ToggleWhitespace)
        .when(ignores_whitespace, |button| button.bg(theme::hover()))
        .on_click(cx.listener(|this, _, _, cx| {
            this.change_settings(cx, Settings::toggle_whitespace);
        }))
        .child(icon::render("space", SPACE));
    div()
        .flex_none()
        .flex()
        .items_center()
        .gap_1()
        .child(folds)
        .child(spaces)
}
