use std::path::Path;

use gpui::{App, Entity, ScrollHandle};

use crate::{diff_view::DiffView, file_view::FileView};

pub enum Tab {
    File(Box<FileView>),
    Diff {
        view: Entity<DiffView>,
        is_preview: bool,
    },
}

impl Tab {
    pub fn path<'a>(&'a self, cx: &'a App) -> &'a Path {
        match self {
            Self::File(view) => &view.file.path,
            Self::Diff { view, .. } => &view.read(cx).path,
        }
    }

    pub fn file(&self) -> Option<&FileView> {
        match self {
            Self::File(view) => Some(view),
            Self::Diff { .. } => None,
        }
    }

    pub fn file_mut(&mut self) -> Option<&mut FileView> {
        match self {
            Self::File(view) => Some(view),
            Self::Diff { .. } => None,
        }
    }

    pub fn diff(&self) -> Option<&Entity<DiffView>> {
        match self {
            Self::File(_) => None,
            Self::Diff { view, .. } => Some(view),
        }
    }

    pub fn is_preview(&self) -> bool {
        matches!(
            self,
            Self::Diff {
                is_preview: true,
                ..
            }
        )
    }
}

#[derive(Default)]
pub struct OpenTabs {
    tabs: Vec<Tab>,
    active: usize,
    pub scroll: ScrollHandle,
}

impl OpenTabs {
    pub fn all(&self) -> &[Tab] {
        &self.tabs
    }

    pub fn active(&self) -> Option<&Tab> {
        self.tabs.get(self.active)
    }

    pub fn active_file(&self) -> Option<&FileView> {
        self.active()?.file()
    }

    pub fn active_file_mut(&mut self) -> Option<&mut FileView> {
        self.tabs.get_mut(self.active)?.file_mut()
    }

    pub fn active_diff(&self) -> Option<&Entity<DiffView>> {
        self.active()?.diff()
    }

    pub fn active_index(&self) -> usize {
        self.active
    }

    pub fn find_file_mut(&mut self, path: &Path) -> Option<&mut FileView> {
        let mut files = self.tabs.iter_mut().filter_map(Tab::file_mut);
        files.find(|view| view.file.path == path)
    }

    pub fn unsaved_mut(&mut self) -> impl Iterator<Item = &mut FileView> {
        let files = self.tabs.iter_mut().filter_map(Tab::file_mut);
        files.filter(|view| !view.file.is_saved())
    }

    pub fn open_file(&mut self, view: FileView, cx: &App) {
        let index = self.position_of_file(|open| open.file.path == view.file.path);
        if let Some(index) = index {
            if let Some(open) = self.tabs[index].file_mut() {
                open.reload(view, cx);
            }
            self.activate(index);
        } else {
            self.insert(Tab::File(Box::new(view)));
        }
    }

    pub fn preview_diff(&mut self, view: Entity<DiffView>) -> Option<Tab> {
        let tab = Tab::Diff {
            view,
            is_preview: true,
        };
        let Some(index) = self.tabs.iter().position(Tab::is_preview) else {
            self.insert(tab);
            return None;
        };
        let replaced = std::mem::replace(&mut self.tabs[index], tab);
        self.activate(index);
        Some(replaced)
    }

    pub fn keep(&mut self, index: usize) {
        if let Some(Tab::Diff { is_preview, .. }) = self.tabs.get_mut(index) {
            *is_preview = false;
        }
    }

    pub fn activate_unsaved(&mut self, path: &Path) -> bool {
        let index = self.position_of_file(|view| view.file.path == path && !view.file.is_saved());
        self.activate_found(index)
    }

    pub fn activate_diff(&mut self, path: &Path, cx: &App) -> bool {
        let mut tabs = self.tabs.iter();
        let index = tabs.position(|tab| tab.diff().is_some_and(|diff| diff.read(cx).path == path));
        self.activate_found(index)
    }

    pub fn activate(&mut self, index: usize) {
        self.active = index;
        self.scroll.scroll_to_item(index);
    }

    pub fn close(&mut self, index: usize) -> Option<Tab> {
        if index >= self.tabs.len() {
            return None;
        }
        let closed = self.tabs.remove(index);
        let is_past_end = self.active == self.tabs.len();
        if index < self.active || is_past_end {
            self.activate(self.active.saturating_sub(1));
        }
        Some(closed)
    }

    pub fn activate_next(&mut self) {
        self.activate_after(1);
    }

    pub fn activate_previous(&mut self) {
        self.activate_after(self.tabs.len().saturating_sub(1));
    }

    fn activate_after(&mut self, steps: usize) {
        if !self.tabs.is_empty() {
            self.activate((self.active + steps) % self.tabs.len());
        }
    }

    fn activate_found(&mut self, index: Option<usize>) -> bool {
        if let Some(index) = index {
            self.activate(index);
        }
        index.is_some()
    }

    fn position_of_file(&self, matches: impl Fn(&FileView) -> bool) -> Option<usize> {
        let mut tabs = self.tabs.iter();
        tabs.position(|tab| tab.file().is_some_and(&matches))
    }

    fn insert(&mut self, tab: Tab) {
        let index = self.tabs.len().min(self.active + 1);
        self.tabs.insert(index, tab);
        self.activate(index);
    }
}
