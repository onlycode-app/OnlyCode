use gpui::{Context, DragMoveEvent, Pixels, Window};

use super::Workspace;
use crate::{
    dock::{ResizeColumn, ResizePanes},
    island::MARGIN,
    menu, menu_bar,
    pane::Pane,
    panes::Side,
    projects,
};

impl Workspace {
    pub fn close_settings(&mut self, cx: &mut Context<Self>) {
        self.settings_menu = None;
        cx.notify();
    }

    pub fn toggle_pane(&mut self, pane: Pane, window: &mut Window, cx: &mut Context<Self>) {
        self.panes.toggle(pane, cx.background_executor().now());
        self.follow_panes(window, cx);
    }

    pub(super) fn toggle_side(&mut self, side: Side, window: &mut Window, cx: &mut Context<Self>) {
        self.panes.toggle_side(side, cx.background_executor().now());
        self.follow_panes(window, cx);
    }

    pub(super) fn show_pane(&mut self, pane: Pane, window: &mut Window, cx: &mut Context<Self>) {
        if !self.panes.is_shown(pane) {
            self.toggle_pane(pane, window, cx);
        }
    }

    pub(super) fn move_panes(&mut self, window: &Window, cx: &Context<Self>) {
        if self.panes.advance(cx.background_executor().now()) {
            window.request_animation_frame();
        }
    }

    pub(super) fn restore_layout(&mut self, cx: &mut Context<Self>) {
        if let Some(layout) = projects::layout(cx) {
            self.panes.restore(layout);
        }
        self.saved_layout = self.panes.save();
        self.update_menu(cx);
    }

    pub(super) fn save_layout(&mut self, cx: &mut Context<Self>) {
        let layout = self.panes.save();
        if cx.has_active_drag() || self.saved_layout == layout {
            return;
        }
        if let Err(error) = projects::save_layout(&layout, cx) {
            self.error = Some(error.to_string());
        }
        self.saved_layout = layout;
    }

    pub(super) fn update_menu(&self, cx: &mut Context<Self>) {
        menu::update(&self.panes, cx);
    }

    pub fn column_height(&self, window: &Window) -> Pixels {
        window.viewport_size().height - self.menu_bar_height() - MARGIN * 2.
    }

    pub(super) fn menu_bar_height(&self) -> Pixels {
        if self.menu_bar.is_some() {
            menu_bar::HEIGHT
        } else {
            Pixels::ZERO
        }
    }

    pub(super) fn resize_column(
        &mut self,
        drag: &DragMoveEvent<ResizeColumn>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let ResizeColumn(side) = *drag.drag(cx);
        let width = window.viewport_size().width;
        self.panes.drag_edge(side, drag.event.position.x, width);
        cx.notify();
    }

    pub fn split_panes(
        &mut self,
        drag: &DragMoveEvent<ResizePanes>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let below = drag.drag(cx).below;
        let position = drag.event.position.y - drag.bounds.top();
        self.panes.split(below, position, drag.bounds.size.height);
        cx.notify();
    }

    pub(super) fn follow_panes(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if cx.reduce_motion() {
            self.panes.finish();
        }
        if !self.panes.is_shown(Pane::Git) {
            self.stop_typing(window, cx);
        }
        self.reset_full_name(cx);
        self.update_menu(cx);
        cx.notify();
    }
}
