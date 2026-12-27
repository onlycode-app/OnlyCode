use gpui::{ClickEvent, Context, Div, Empty, FontWeight, Pixels, div, prelude::*, px, relative};
use project::Project;

use crate::{
    change_list, entry_list,
    island::{self, MARGIN},
    reveal::Frame,
    workspace::Workspace,
};

pub const DEFAULT_WIDTH: Pixels = px(260.);
const MIN_WIDTH: Pixels = px(160.);
const MIN_MAIN_AREA_WIDTH: Pixels = px(200.);
const MIN_PANEL_HEIGHT: Pixels = px(100.);
pub const PADDING: Pixels = px(20.);
pub const ROW_MARGIN: Pixels = px(8.);
pub const ROW_PADDING: Pixels = px(12.);

pub struct ResizeSidebar;
pub struct ResizePanels;

pub fn fit_width(width: Pixels, window_width: Pixels, chat_width: Pixels) -> Pixels {
    width
        .min(window_width - chat_width - MIN_MAIN_AREA_WIDTH - MARGIN * 4.)
        .max(MIN_WIDTH)
}

pub fn split_at(position: Pixels, height: Pixels) -> f32 {
    let room = height - MARGIN;
    let explorer = (position - MARGIN / 2.)
        .min(room - MIN_PANEL_HEIGHT)
        .max(MIN_PANEL_HEIGHT);
    explorer / room
}

pub fn render(
    workspace: &Workspace,
    width: Pixels,
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> Option<impl IntoElement + use<>> {
    let project = workspace.project.as_ref()?;
    Some(
        div()
            .debug_selector(|| "sidebar".into())
            .on_drag_move(cx.listener(Workspace::resize_panels))
            .relative()
            .w(width)
            .flex_none()
            .my(MARGIN)
            .mr(MARGIN)
            .flex()
            .flex_col()
            .child(render_explorer(project, workspace, frame, cx))
            .child(render_split_handle())
            .child(render_changes(workspace, cx))
            .child(render_resize_handle(cx)),
    )
}

fn render_explorer(
    project: &Project,
    workspace: &Workspace,
    frame: Frame,
    cx: &mut Context<Workspace>,
) -> Div {
    let count = project.entries().len();
    render_panel("explorer", workspace.panels.explorer_share)
        .on_scroll(cx.listener(|this, _, _, cx| this.reset_full_name(cx)))
        .child(render_header(project.name().to_owned()))
        .child(entry_list::render(count, frame, &workspace.scroll, cx))
}

fn render_changes(workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let count = workspace.review.read(cx).files.len();
    let header = render_header("Changes".into()).children((count > 0).then(|| count.to_string()));
    render_panel("changes", 1. - workspace.panels.explorer_share)
        .child(header)
        .child(change_list::render(workspace, cx))
}

fn render_panel(name: &'static str, share: f32) -> Div {
    island::render()
        .debug_selector(|| name.into())
        .my_0()
        .flex_shrink(1.)
        .flex_basis(relative(share))
        .min_h(MIN_PANEL_HEIGHT)
        .pb_4()
}

fn render_header(title: String) -> Div {
    div()
        .flex_none()
        .flex()
        .items_center()
        .px(PADDING)
        .pt(px(10.))
        .pb(px(6.))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .font_weight(FontWeight::BOLD)
                .child(title),
        )
}

fn render_split_handle() -> impl IntoElement {
    div()
        .id("resize-panels")
        .debug_selector(|| "resize-panels".into())
        .flex_none()
        .h(MARGIN)
        .occlude()
        .cursor_row_resize()
        .on_drag(ResizePanels, |_, _, _, cx| cx.new(|_| Empty))
}

fn render_resize_handle(cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    div()
        .id("resize-sidebar")
        .debug_selector(|| "resize-sidebar".into())
        .absolute()
        .top_0()
        .left(-MARGIN)
        .h_full()
        .w(MARGIN)
        .occlude()
        .cursor_col_resize()
        .on_click(cx.listener(|this, event: &ClickEvent, window, cx| {
            if event.click_count() == 2 {
                this.fit_sidebar(window, cx);
            }
        }))
        .on_drag(ResizeSidebar, |_, _, _, cx| cx.new(|_| Empty))
}
