use gpui::{ClickEvent, Context, Div, Stateful, div, prelude::*, px};
use project::Repository;

use super::{choice::Choice, menus};
use crate::{
    button, icon,
    pane::Pane,
    picker::Purpose,
    sidebar::{self, Header},
    theme,
    workspace::Workspace,
};

const BRANCH: &[u8] = include_bytes!("../../../../assets/icons/interface/svgs/git-branch.svg");
const DOTS: &[u8] = include_bytes!("../../../../assets/icons/interface/svgs/dots.svg");

pub fn render(
    repository: Option<&Repository>,
    header: Header,
    cx: &mut Context<Workspace>,
) -> Stateful<Div> {
    let buttons = repository.map(|repository| render_buttons(repository, cx));
    header
        .render(Pane::Git)
        .gap_2()
        .child(sidebar::render_title("Git".into()).flex_none())
        .children(buttons)
}

fn render_buttons(repository: &Repository, cx: &mut Context<Workspace>) -> Div {
    let root = repository.root.clone();
    let more = button::render_labeled("source-control-more".into(), "More Actions")
        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            if let Some(repository) = this.source_control.find(&root) {
                let sections = menus::for_repository(repository);
                this.open_menu(root.clone(), event.position(), sections, cx);
            }
        }))
        .mr(px(-6.))
        .child(icon::render("dots", DOTS));
    div()
        .flex_1()
        .min_w_0()
        .flex()
        .items_center()
        .justify_end()
        .child(render_branch(repository, cx))
        .child(more)
}

fn render_branch(repository: &Repository, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    let root = repository.root.clone();
    let name = repository.branch.clone().unwrap_or("detached".into());
    button::render_labeled("branch".into(), "Switch or Create Branch")
        .flex_shrink(1.)
        .min_w_0()
        .h(px(22.))
        .py_0()
        .flex()
        .items_center()
        .gap_1()
        .text_color(theme::line_number_on_change())
        .on_click(cx.listener(move |this, _, window, cx| {
            this.choose(&root, Choice::Pick(Purpose::Switch), window, cx);
        }))
        .child(icon::render("branch", BRANCH))
        .child(
            div()
                .debug_selector(|| format!("branch-{name}"))
                .min_w_0()
                .truncate()
                .child(name.clone()),
        )
}
