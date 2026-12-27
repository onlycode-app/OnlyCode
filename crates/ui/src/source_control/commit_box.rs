use gpui::{ClickEvent, Context, Div, FontWeight, Stateful, div, prelude::*, px};
use project::Repository;

use super::{SourceControl, menus, primary::Primary};
use crate::{entry_icon, theme, workspace::Workspace};

const DOWN: f32 = 1.;

pub fn render(
    control: &SourceControl,
    repository: &Repository,
    cx: &mut Context<Workspace>,
) -> Div {
    let has_message = !control.message.read(cx).content().trim().is_empty();
    let primary = Primary::find(repository, has_message);
    let is_ready = primary.choice.is_some() && !control.is_running;
    let color = if is_ready {
        theme::accent()
    } else {
        theme::border()
    };
    let text = if is_ready {
        theme::background()
    } else {
        theme::line_number_on_change()
    };
    let buttons = div()
        .flex()
        .gap(px(1.))
        .text_color(text)
        .font_weight(FontWeight::SEMIBOLD)
        .child(render_primary(primary, control, repository, cx).bg(color))
        .child(render_more(repository, cx).bg(color));
    div()
        .flex_none()
        .px_3()
        .pb_2()
        .flex()
        .flex_col()
        .gap_2()
        .child(control.message.clone())
        .child(buttons)
}

fn render_primary(
    primary: Primary,
    control: &SourceControl,
    repository: &Repository,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let root = repository.root.clone();
    let label = control.progress.map_or(primary.label, str::to_owned);
    let name = label.clone();
    div()
        .id("commit")
        .debug_selector(|| "commit".into())
        .flex_1()
        .min_w_0()
        .h(px(26.))
        .items_center()
        .rounded_l(px(7.))
        .flex()
        .justify_center()
        .child(
            div()
                .debug_selector(|| format!("commit-{name}"))
                .truncate()
                .child(label),
        )
        .when_some(primary.choice, |button, choice| {
            button
                .cursor_pointer()
                .hover(|style| style.opacity(0.9))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.choose(&root, choice.clone(), window, cx);
                }))
        })
}

fn render_more(repository: &Repository, cx: &mut Context<Workspace>) -> Stateful<Div> {
    let root = repository.root.clone();
    div()
        .id("commit-more")
        .debug_selector(|| "commit-more".into())
        .flex_none()
        .px_2()
        .rounded_r(px(7.))
        .flex()
        .items_center()
        .cursor_pointer()
        .hover(|style| style.opacity(0.9))
        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            this.open_menu(root.clone(), event.position(), menus::for_commit(), cx);
        }))
        .child(entry_icon::render_chevron(DOWN).text_color(theme::background()))
}
