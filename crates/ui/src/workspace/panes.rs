use gpui::{Context, Pixels, Window, size};

use super::Workspace;
use crate::{
    menu, menu_bar,
    pane::Pane,
    panes::{
        layout::{Layout, Role},
        solve::Placed,
    },
    projects,
};

impl Workspace {
    pub fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_menu = None;
        cx.notify();
    }

    pub fn toggle_pane(&mut self, pane: Pane, window: &mut Window, cx: &mut Context<Self>) {
        self.change_layout(|layout| layout.toggle(pane), window, cx);
    }

    pub(super) fn toggle_column(
        &mut self,
        role: Role,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.change_layout(|layout| layout.toggle_column(role), window, cx);
    }

    pub(super) fn show_pane(&mut self, pane: Pane, window: &mut Window, cx: &mut Context<Self>) {
        if !self.panes.layout().is_shown(pane) {
            self.toggle_pane(pane, window, cx);
        }
    }

    pub(super) fn change_layout(
        &mut self,
        change: impl FnOnce(&mut Layout),
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let mut next = self.panes.layout().clone();
        change(&mut next);
        let is_changed = self.panes.adopt(next, cx.background_executor().now());
        self.follow_panes(is_changed, window, cx);
    }

    pub(super) fn follow_panes(
        &mut self,
        is_changed: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if cx.reduce_motion() {
            self.panes.finish();
        }
        if is_changed {
            if !self.panes.layout().is_shown(Pane::Git) {
                self.stop_typing(window, cx);
            }
            self.reset_full_name(cx);
            self.update_menu(cx);
            self.save_layout(cx);
        }
        cx.notify();
    }

    pub(super) fn place_panes(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<Placed> {
        self.notice_lost_drag(window, cx);
        let window_size = window.viewport_size();
        let area = size(
            window_size.width,
            window_size.height - self.menu_bar_height(),
        );
        let placed = self.panes.frame(area, cx.background_executor().now());
        if self.panes.is_moving() {
            window.request_animation_frame();
        }
        placed
    }

    pub(super) fn restore_layout(&mut self, cx: &mut Context<Self>) {
        if let Some(saved) = projects::layout(cx) {
            let now = cx.background_executor().now();
            self.panes.adopt(Layout::restore(saved), now);
        }
        self.update_menu(cx);
    }

    pub(super) fn update_menu(&self, cx: &mut Context<Self>) {
        menu::update(self.panes.layout(), cx);
    }

    fn save_layout(&mut self, cx: &Context<Self>) {
        if let Err(error) = projects::save_layout(&self.panes.layout().save(), cx) {
            self.error = Some(error.to_string());
        }
    }

    pub(super) fn menu_bar_height(&self) -> Pixels {
        if self.menu_bar.is_some() {
            menu_bar::HEIGHT
        } else {
            Pixels::ZERO
        }
    }
}
