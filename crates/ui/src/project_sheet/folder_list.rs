use std::{
    env,
    path::{Path, PathBuf},
};

use gpui::{
    AnimationExt, ClickEvent, Context, Div, Pixels, SpringAnimation, Stateful, div, prelude::*, px,
};

use super::ProjectSheet;
use crate::{icon, motion::QUICK, scale::SMALL_TEXT, theme};

const FOLDER: &[u8] = include_bytes!("../../../../assets/icons/interface/svgs/folder.svg");
const PLUS: &[u8] = include_bytes!("../../../../assets/icons/interface/svgs/plus.svg");
const REMOVE: &[u8] = include_bytes!("../../../../assets/icons/interface/svgs/x.svg");
const ROW_HEIGHT: Pixels = px(48.);
const VERBATIM_PREFIX: &str = r"\\?\";

impl ProjectSheet {
    pub(super) fn render_folders(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        let folders = self.draft.folders().iter().enumerate();
        let rows: Vec<_> = folders
            .map(|(index, folder)| render_folder(index, folder, cx))
            .collect();
        div()
            .id("project-folders")
            .debug_selector(|| "project-folders".into())
            .min_h(px(42.))
            .overflow_y_scroll()
            .track_scroll(&self.scroll)
            .rounded(px(8.))
            .border_1()
            .border_color(if cx.has_active_drag() {
                theme::accent()
            } else {
                theme::border()
            })
            .bg(theme::background())
            .child(self.render_rows(rows))
            .child(self.render_add(cx))
    }

    fn render_rows(&self, rows: Vec<Div>) -> impl IntoElement + use<> {
        let height = ROW_HEIGHT * rows.len() as f32;
        let scroll = self.scroll.clone();
        div().overflow_hidden().children(rows).with_spring(
            "rows",
            SpringAnimation::new(QUICK).to(height),
            move |list, shown| {
                if shown < height {
                    scroll.scroll_to_bottom();
                }
                list.h(shown.max(Pixels::ZERO))
            },
        )
    }

    fn render_add(&self, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let label = if self.draft.folders().is_empty() {
            "Add folders, or drop them here"
        } else {
            "Add Folder…"
        };
        div()
            .id("add-folder")
            .debug_selector(|| "add-folder".into())
            .track_focus(&self.add_button)
            .flex()
            .items_center()
            .gap(px(10.))
            .px_3()
            .py(px(8.))
            .rounded(px(7.))
            .border_1()
            .border_color(gpui::transparent_black())
            .focus_visible(|style| style.border_color(theme::accent()))
            .hover(|style| style.bg(theme::hover()))
            .cursor_pointer()
            .on_click(cx.listener(|sheet, _: &ClickEvent, _, cx| sheet.choose_folders(cx)))
            .child(icon::render("plus", PLUS))
            .child(label)
    }
}

fn render_folder(index: usize, folder: &Path, cx: &mut Context<ProjectSheet>) -> Div {
    let name = folder.file_name().unwrap_or(folder.as_os_str());
    let name = name.to_string_lossy().into_owned();
    div()
        .debug_selector(|| format!("project-folder-{index}"))
        .flex()
        .items_center()
        .gap(px(10.))
        .pl_3()
        .pr_2()
        .h(ROW_HEIGHT)
        .border_b_1()
        .border_color(theme::hover())
        .child(icon::render("project-folder", FOLDER))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(div().truncate().child(name))
                .child(
                    div()
                        .truncate()
                        .text_size(SMALL_TEXT)
                        .text_color(theme::line_number())
                        .child(describe(folder, env::home_dir().as_deref())),
                ),
        )
        .child(render_remove(index, folder.to_path_buf(), cx))
}

fn render_remove(
    index: usize,
    folder: PathBuf,
    cx: &mut Context<ProjectSheet>,
) -> impl IntoElement + use<> {
    div()
        .id(("remove-folder", index))
        .debug_selector(|| format!("remove-folder-{index}"))
        .tab_index(0)
        .flex_none()
        .p(px(3.))
        .rounded_md()
        .border_1()
        .border_color(gpui::transparent_black())
        .focus_visible(|style| style.border_color(theme::accent()))
        .hover(|style| style.bg(theme::border()))
        .cursor_pointer()
        .on_click(cx.listener(move |sheet, _: &ClickEvent, window, cx| {
            sheet.remove_folder(&folder, window, cx);
        }))
        .child(icon::render("remove-folder", REMOVE))
}

fn describe(folder: &Path, home: Option<&Path>) -> String {
    let inside_home = home
        .filter(|_| !cfg!(target_os = "windows"))
        .and_then(|home| folder.strip_prefix(home).ok());
    if let Some(folder) = inside_home {
        return Path::new("~").join(folder).display().to_string();
    }
    let path = folder.display().to_string();
    path.strip_prefix(VERBATIM_PREFIX)
        .unwrap_or(&path)
        .to_owned()
}
