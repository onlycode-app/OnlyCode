mod actions;
mod changes;
mod chats;
mod diffs;
mod editing;
mod entries;
mod file_tabs;
mod names;
mod notices;
mod opening;
mod panels;
mod reverts;
mod reviews;

use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    path::PathBuf,
    time::Instant,
};

pub use chats::OpenChat;
use gpui::{
    App, Context, DragMoveEvent, Entity, FocusHandle, Focusable, Pixels, Task,
    UniformListScrollHandle, Window, div, prelude::*,
};
use names::FullName;
pub use names::Part;
use notices::Notice;
use panels::Panels;
use project::{Project, Revert};

use crate::{
    chat_sidebar,
    diff_view::{DiffView, Folding, Start},
    file_icon, island, main_area,
    menu::UseIconPack,
    menu_bar::MenuBar,
    open_files::OpenFiles,
    project_sheet::ProjectSheet,
    reveal::Reveal,
    review::Review,
    sidebar::{self, ResizeSidebar},
    theme,
};

pub struct Workspace {
    pub project: Option<Project>,
    pub open_files: OpenFiles,
    pub open_diff: Option<Entity<DiffView>>,
    pub review: Entity<Review>,
    pub panels: Panels,
    pub changes_scroll: UniformListScrollHandle,
    places: HashMap<PathBuf, (Start, Folding)>,
    reverts: Vec<Revert>,
    notice: Option<Notice>,
    pub selected_chat: Option<OpenChat>,
    saved_project: Option<String>,
    expanded_projects: HashSet<String>,
    sidebar_width: Pixels,
    pub scroll: UniformListScrollHandle,
    reveal: Option<Reveal>,
    full_name: Option<FullName>,
    full_name_hidden_at: Option<Instant>,
    pub error: Option<String>,
    project_sheet: Option<Entity<ProjectSheet>>,
    leaving_sheet: Option<(Entity<ProjectSheet>, Task<()>)>,
    menu_bar: Option<Entity<MenuBar>>,
    focus_handle: FocusHandle,
}

impl Workspace {
    pub fn new(folder: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let mut workspace = Self {
            project: None,
            open_files: OpenFiles::default(),
            open_diff: None,
            review: cx.new(|_| Review::default()),
            panels: Panels::default(),
            changes_scroll: UniformListScrollHandle::new(),
            places: HashMap::new(),
            reverts: Vec::new(),
            notice: None,
            selected_chat: None,
            saved_project: None,
            expanded_projects: HashSet::new(),
            sidebar_width: sidebar::DEFAULT_WIDTH,
            scroll: UniformListScrollHandle::new(),
            reveal: None,
            full_name: None,
            full_name_hidden_at: None,
            error: None,
            project_sheet: None,
            leaving_sheet: None,
            menu_bar: (!cfg!(target_os = "macos")).then(|| cx.new(|_| MenuBar::default())),
            focus_handle: cx.focus_handle(),
        };
        if let Some(folder) = folder {
            workspace.open_folder(folder, cx);
        }
        Self::watch_review(&workspace.review, cx);
        Self::watch_changes(cx);
        workspace
    }

    fn resize_sidebar(
        &mut self,
        drag: &DragMoveEvent<ResizeSidebar>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let width = window.viewport_size().width - island::MARGIN - drag.event.position.x;
        self.sidebar_width = self.limit_sidebar(width, window);
        cx.notify();
    }

    fn show_result<E: Display>(&mut self, result: Result<(), E>, cx: &mut Context<Self>) {
        self.error = result.err().map(|error| error.to_string());
        cx.notify();
    }

    fn use_icon_pack(&mut self, pack: &UseIconPack, _: &mut Window, cx: &mut Context<Self>) {
        let result = file_icon::use_pack(&pack.name, cx);
        self.show_result(result, cx);
    }
}

impl Focusable for Workspace {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(view) = self.open_files.active_mut() {
            view.arrange(cx);
        }
        let sidebar_width = self.limit_sidebar(self.sidebar_width, window);
        let frame = self.next_frame(window, cx);
        let chat = self.shows_chat().then(|| chat_sidebar::render(self, cx));
        let sidebar = self.panels.shows_sidebar;
        let sidebar = sidebar.then(|| sidebar::render(self, sidebar_width, frame, cx));
        let panels = div()
            .flex_1()
            .min_h_0()
            .flex()
            .children(chat)
            .child(main_area::render(self, cx))
            .children(sidebar.flatten());
        let leaving_sheet = self.leaving_sheet.as_ref().map(|(sheet, _)| sheet.clone());
        let root = if self.project_sheet.is_some() {
            div()
        } else {
            self.handle_actions(div(), cx)
        };
        root.relative()
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus_handle)
            .on_drag_move(cx.listener(Self::resize_sidebar))
            .bg(theme::background())
            .text_color(theme::text())
            .text_sm()
            .children(self.menu_bar.clone())
            .child(panels)
            .children(leaving_sheet)
            .children(self.project_sheet.clone())
    }
}

#[cfg(test)]
mod tests;
