use std::path::PathBuf;

use gpui::{App, ClickEvent, Context, Div, Pixels, Stateful, div, prelude::*, px};

use crate::{
    file_icon, icon, island::MARGIN, open_tabs::Tab, panes::Side, tab_actions, tab_folder, theme,
    window_drag, workspace::Workspace,
};

const WINDOW_BUTTONS_WIDTH: Pixels = px(84.);
const MAX_NAME_WIDTH: Pixels = px(200.);
const UNSAVED_SIZE: Pixels = px(8.);
const CLOSE: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/x.svg");

pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let open = &workspace.tabs;
    let paths: Vec<_> = open.all().iter().map(|tab| tab.path(cx)).collect();
    let folders: Vec<_> = paths
        .iter()
        .map(|path| tab_folder::find(path, paths.iter().copied()))
        .collect();
    let tabs = open.all().iter().zip(folders).enumerate();
    let tabs = tabs.map(|(index, (tab, folder))| {
        let is_unsaved = tab.file().is_some_and(|view| !view.file.is_saved());
        render_tab(index, index == open.active_index(), cx)
            .child(file_icon::render_file(tab.path(cx), cx))
            .child(render_name(index, tab, folder, cx))
            .children(is_unsaved.then(|| render_unsaved(index)))
            .child(render_close(index, cx))
    });
    let tabs = div()
        .id("tabs")
        .debug_selector(|| "tabs".into())
        .flex()
        .flex_1()
        .min_w_0()
        .gap_1()
        .p_1()
        .overflow_x_scroll()
        .track_scroll(&open.scroll)
        .children(tabs)
        .child(window_drag::render().flex_1());

    let panes = &workspace.panes;
    let has_window_buttons = cfg!(target_os = "macos");
    let room = if has_window_buttons {
        let bar = panes.bar_width(Side::Left);
        let covered = if bar > Pixels::ZERO {
            bar + MARGIN
        } else {
            bar
        };
        (WINDOW_BUTTONS_WIDTH - covered) * (1. - panes.presence(Side::Left))
    } else {
        Pixels::ZERO
    };

    div()
        .flex_none()
        .flex()
        .child(window_drag::render().flex_none().w(room))
        .child(tabs)
        .children(tab_actions::render(workspace, cx))
}

fn render_tab(index: usize, is_active: bool, cx: &mut Context<Workspace>) -> Stateful<Div> {
    div()
        .id(("tab", index))
        .debug_selector(|| {
            let state = if is_active { "active-" } else { "" };
            format!("{state}tab-{index}")
        })
        .flex()
        .flex_none()
        .items_center()
        .gap_2()
        .pl_3()
        .pr_1()
        .py_1()
        .rounded_md()
        .cursor_pointer()
        .text_color(theme::icon())
        .hover(|style| style.bg(theme::hover()))
        .when(is_active, |tab| {
            tab.bg(theme::hover()).text_color(theme::text())
        })
        .on_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            this.activate_tab(index, cx);
            if event.click_count() > 1 {
                this.keep_active_tab(cx);
            }
        }))
        .on_aux_click(cx.listener(move |this, event: &ClickEvent, _, cx| {
            if event.is_middle_click() {
                this.close_tab(index, cx);
            }
        }))
}

fn render_name(index: usize, tab: &Tab, folder: Option<PathBuf>, cx: &App) -> Div {
    let name = tab.path(cx).file_name().unwrap_or_default();
    let name = name.to_string_lossy().into_owned();
    let folder = folder.map(|folder| folder.display().to_string());
    div()
        .flex()
        .gap_2()
        .child(
            div()
                .flex()
                .gap_2()
                .max_w(MAX_NAME_WIDTH)
                .when(tab.is_preview(), |label| {
                    label
                        .italic()
                        .debug_selector(|| format!("preview-tab-{index}"))
                })
                .child(div().min_w_0().truncate().child(name))
                .children(folder.map(render_folder)),
        )
        .children(tab.diff().map(|_| render_diff_mark(index)))
}

fn render_diff_mark(index: usize) -> Div {
    div()
        .debug_selector(|| format!("diff-tab-{index}"))
        .flex_none()
        .text_color(theme::line_number())
        .child("(Working Tree)")
}

fn render_folder(folder: String) -> Div {
    div()
        .debug_selector(|| format!("tab-folder-{folder}"))
        .min_w_0()
        .truncate()
        .text_color(theme::line_number())
        .child(folder)
}

fn render_unsaved(index: usize) -> Div {
    div()
        .debug_selector(|| format!("unsaved-{index}"))
        .flex_none()
        .size(UNSAVED_SIZE)
        .rounded_full()
        .bg(theme::text())
}

fn render_close(index: usize, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
    div()
        .id(("close-tab", index))
        .debug_selector(|| format!("close-tab-{index}"))
        .p_0p5()
        .rounded_sm()
        .hover(|style| style.bg(theme::border()))
        .on_click(cx.listener(move |this, _, _, cx| {
            cx.stop_propagation();
            this.close_tab(index, cx);
        }))
        .child(icon::render("x", CLOSE))
}
