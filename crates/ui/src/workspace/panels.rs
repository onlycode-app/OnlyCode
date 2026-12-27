use gpui::{Context, DragMoveEvent, Pixels, Window};

use super::Workspace;
use crate::{
    chat_sidebar,
    sidebar::{self, ResizePanels},
};

pub struct Panels {
    pub shows_sidebar: bool,
    pub shows_chat: bool,
    pub explorer_share: f32,
}

impl Default for Panels {
    fn default() -> Self {
        Self {
            shows_sidebar: true,
            shows_chat: true,
            explorer_share: 0.5,
        }
    }
}

impl Workspace {
    pub fn is_under_window_buttons(&self) -> bool {
        cfg!(target_os = "macos") && !self.panels.shows_chat
    }

    pub fn show_sidebar(&mut self, cx: &mut Context<Self>) {
        self.panels.shows_sidebar = true;
        self.reset_full_name(cx);
        cx.notify();
    }

    pub(super) fn toggle_chat(&mut self, cx: &mut Context<Self>) {
        self.panels.shows_chat = !self.panels.shows_chat;
        cx.notify();
    }

    pub(super) fn toggle_sidebar(&mut self, cx: &mut Context<Self>) {
        self.panels.shows_sidebar = !self.panels.shows_sidebar;
        self.reset_full_name(cx);
        cx.notify();
    }

    pub fn resize_panels(
        &mut self,
        drag: &DragMoveEvent<ResizePanels>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let position = drag.event.position.y - drag.bounds.top();
        self.panels.explorer_share = sidebar::split_at(position, drag.bounds.size.height);
        cx.notify();
    }

    pub(super) fn limit_sidebar(&self, width: Pixels, window: &Window) -> Pixels {
        let chat = if self.panels.shows_chat {
            chat_sidebar::WIDTH
        } else {
            Pixels::ZERO
        };
        sidebar::fit_width(width, window.viewport_size().width, chat)
    }
}
