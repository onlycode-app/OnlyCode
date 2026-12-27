use std::{io, path::Path};

use gpui::{App, AppContext, Context, ScrollStrategy};
use project::File;

use super::Workspace;
use crate::{
    diff_view::{DiffView, Start},
    file_view::FileView,
    open_tabs::Tab,
};

impl Workspace {
    pub(super) fn open_path<'a>(&'a self, cx: &'a App) -> Option<&'a Path> {
        self.tabs.active().map(|tab| tab.path(cx))
    }

    pub fn is_open(&self, path: &Path, cx: &App) -> bool {
        self.open_path(cx) == Some(path)
    }

    pub(super) fn open_file(&mut self, path: &Path, cx: &mut Context<Self>) -> io::Result<()> {
        if !self.tabs.activate_unsaved(path) {
            let file = File::read(path)?;
            self.tabs.open_file(FileView::new(file, cx), cx);
        }
        Ok(())
    }

    pub fn open_diff_at_last_place(&mut self, path: &Path, cx: &mut Context<Self>) {
        if self.tabs.activate_diff(path, cx) {
            self.show_open_diff(path, cx);
        } else {
            let place = self.places.get(path);
            let start = place.map_or(Start::First, |(start, _)| *start);
            self.open_diff(path, start, cx);
        }
    }

    pub fn open_diff(&mut self, path: &Path, start: Start, cx: &mut Context<Self>) {
        let is_shown = self.tabs.active_diff().is_some() && self.is_open(path, cx);
        if !is_shown {
            if self.tabs.activate_diff(path, cx) {
                self.update_diff(cx, |diff, cx| diff.go_to(start, cx));
            } else {
                self.preview_diff(path, start, cx);
            }
        }
        self.show_open_diff(path, cx);
    }

    fn preview_diff(&mut self, path: &Path, start: Start, cx: &mut Context<Self>) {
        let review = self.review.clone();
        let diff = cx.new(|cx| DiffView::new(path.to_path_buf(), review, start, cx));
        if let Some((_, folding)) = self.places.get(path).cloned() {
            diff.update(cx, |diff, _| diff.restore_folding(folding));
        }
        cx.subscribe(&diff, Self::handle_diff_event).detach();
        if let Some(replaced) = self.tabs.preview_diff(diff) {
            self.remember_place(&replaced, cx);
        }
    }

    fn show_open_diff(&mut self, path: &Path, cx: &mut Context<Self>) {
        self.show_in_list(path);
        self.show_tabs(cx);
    }

    pub fn open_shown_file(&mut self, cx: &mut Context<Self>) {
        let Some(diff) = self.tabs.active_diff() else {
            return;
        };
        let (path, line) = (diff.read(cx).path.clone(), diff.read(cx).shown_line());
        let result = self.open_file(&path, cx);
        if result.is_ok()
            && let Some(view) = self.tabs.active_file_mut()
        {
            view.scroll_to_line(line);
        }
        self.show_result(result, cx);
    }

    pub(super) fn refresh_diff(&self, cx: &mut Context<Self>) {
        self.update_diff(cx, DiffView::refresh);
    }

    pub(super) fn update_diff(
        &self,
        cx: &mut Context<Self>,
        update: impl FnOnce(&mut DiffView, &mut Context<DiffView>),
    ) {
        if let Some(diff) = self.tabs.active_diff().cloned() {
            diff.update(cx, update);
        }
    }

    pub(super) fn remember_place(&mut self, tab: &Tab, cx: &Context<Self>) {
        let Some(diff) = tab.diff().map(|diff| diff.read(cx)) else {
            return;
        };
        if let Some(place) = diff.place() {
            let folding = diff.folding().clone();
            self.places.insert(diff.path.clone(), (place, folding));
        }
    }

    fn show_in_list(&self, path: &Path) {
        let index = self.source_control.row_of(path);
        if let Some(index) = index {
            self.changes_scroll
                .scroll_to_item(index, ScrollStrategy::Nearest);
        }
    }
}
