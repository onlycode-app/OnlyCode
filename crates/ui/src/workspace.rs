mod actions;
mod changes;
mod chats;
mod commands;
mod pane_drag;

mod diffs;
mod editing;
mod entries;
mod file_tabs;
mod names;
mod notices;
mod opening;
mod panes;
mod reverts;
mod reviews;
mod source_control;

use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
    path::PathBuf,
    time::Instant,
};

pub use chats::OpenChat;
use futures::channel::mpsc::{self, Sender};
use gpui::{
    App, Context, Entity, FocusHandle, Focusable, Pixels, Point, Subscription, Task,
    UniformListScrollHandle, Window, div, prelude::*,
};
use names::FullName;
pub use names::Part;
use notices::Notice;

use project::Project;
use reverts::Undo;

use crate::{
    diff_view::{Folding, Start},
    dock,
    island::MARGIN,
    menu_bar::MenuBar,
    open_tabs::OpenTabs,
    panes::Panes,
    picker::Picker,
    project_sheet::ProjectSheet,
    reveal::Reveal,
    review::Review,
    scale,
    source_control::SourceControl,
    theme, window_drag,
};

pub struct Workspace {
    pub project: Option<Project>,
    pub tabs: OpenTabs,
    pub review: Entity<Review>,
    pub panes: Panes,
    pub settings_menu: Option<Point<Pixels>>,
    escape: Option<Subscription>,

    pub changes_scroll: UniformListScrollHandle,
    places: HashMap<PathBuf, (Start, Folding)>,
    reverts: Vec<Undo>,
    pub source_control: SourceControl,
    picker: Option<(PathBuf, Entity<Picker>)>,
    notice: Option<Notice>,
    pub selected_chat: Option<OpenChat>,
    saved_project: Option<String>,
    expanded_projects: HashSet<String>,
    pub scroll: UniformListScrollHandle,
    reveal: Option<Reveal>,
    full_name: Option<FullName>,
    full_name_hidden_at: Option<Instant>,
    pub error: Option<String>,
    project_sheet: Option<Entity<ProjectSheet>>,
    leaving_sheet: Option<(Entity<ProjectSheet>, Task<()>)>,
    menu_bar: Option<Entity<MenuBar>>,
    focus_handle: FocusHandle,
    signals: Sender<()>,
    watcher: Task<()>,
}

impl Workspace {
    pub fn new(folder: Option<PathBuf>, cx: &mut Context<Self>) -> Self {
        let (sender, signals) = mpsc::channel(0);
        let mut workspace = Self {
            project: None,
            tabs: OpenTabs::default(),
            review: cx.new(|_| Review::default()),
            panes: Panes::default(),
            settings_menu: None,
            escape: None,
            changes_scroll: UniformListScrollHandle::new(),
            places: HashMap::new(),
            reverts: Vec::new(),
            source_control: SourceControl::new(cx),
            picker: None,
            notice: None,
            selected_chat: None,
            saved_project: None,
            expanded_projects: HashSet::new(),
            scroll: UniformListScrollHandle::new(),
            reveal: None,
            full_name: None,
            full_name_hidden_at: None,
            error: None,
            project_sheet: None,
            leaving_sheet: None,
            menu_bar: (!cfg!(target_os = "macos")).then(|| cx.new(|_| MenuBar::default())),
            focus_handle: cx.focus_handle(),
            signals: sender,
            watcher: Task::ready(()),
        };
        workspace.restore_layout(cx);
        if let Some(folder) = folder {
            workspace.open_folder(folder, cx);
        }
        workspace.watch_escape(cx);
        Self::watch_review(&workspace.review, cx);
        Self::watch_changes(signals, cx);
        workspace
    }

    fn show_result<E: Display>(&mut self, result: Result<(), E>, cx: &mut Context<Self>) {
        self.error = result.err().map(|error| error.to_string());
        cx.notify();
    }
}

impl Focusable for Workspace {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus_handle.clone()
    }
}

impl Render for Workspace {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(view) = self.tabs.active_file_mut() {
            view.arrange(cx);
        }
        let frame = self.next_frame(window, cx);
        let placed = self.place_panes(window, cx);
        let panes = div()
            .relative()
            .flex_1()
            .min_h_0()
            .flex()
            .children(dock::render(self, &placed, frame, cx));
        let edge = window_drag::render().absolute().top_0().w_full().h(MARGIN);

        let leaving_sheet = self.leaving_sheet.as_ref().map(|(sheet, _)| sheet.clone());
        let root = if self.project_sheet.is_some() || self.picker.is_some() {
            div()
        } else {
            self.handle_actions(div(), window, cx)
        };
        scale::apply(root)
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .track_focus(&self.focus_handle)
            .on_drag_move(cx.listener(Self::drag_item))
            .bg(theme::background())
            .text_color(theme::text())
            .child(edge)
            .children(self.menu_bar.clone())
            .child(panes)
            .children(self.render_drag(cx))
            .children(self.picker.as_ref().map(|(_, picker)| picker.clone()))
            .children(leaving_sheet)
            .children(self.project_sheet.clone())
    }
}

#[cfg(test)]
mod tests;
