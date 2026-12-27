use gpui::{Context, Window};

use super::Workspace;
use crate::menu::{CloseTab, NextTab, PreviousTab};

impl Workspace {
    pub fn activate_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        self.tabs.activate(index);
        self.show_tabs(cx);
    }

    pub fn keep_active_tab(&mut self, cx: &mut Context<Self>) {
        self.tabs.keep(self.tabs.active_index());
        cx.notify();
    }

    pub fn close_tab(&mut self, index: usize, cx: &mut Context<Self>) {
        if let Some(closed) = self.tabs.close(index) {
            self.remember_place(&closed, cx);
        }
        self.show_tabs(cx);
    }

    pub(super) fn close_active_tab(
        &mut self,
        _: &CloseTab,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_tab(self.tabs.active_index(), cx);
    }

    pub(super) fn next_tab(&mut self, _: &NextTab, _: &mut Window, cx: &mut Context<Self>) {
        self.tabs.activate_next();
        self.show_tabs(cx);
    }

    pub(super) fn previous_tab(&mut self, _: &PreviousTab, _: &mut Window, cx: &mut Context<Self>) {
        self.tabs.activate_previous();
        self.show_tabs(cx);
    }

    pub(super) fn show_tabs(&mut self, cx: &mut Context<Self>) {
        self.error = None;
        self.refresh_diff(cx);
        cx.notify();
    }
}
