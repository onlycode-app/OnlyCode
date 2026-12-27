use gpui::{Context, Div, DragMoveEvent, Window, div, point, prelude::*, px};

use super::Workspace;
use crate::{
    dragging::{self, Dragged},
    panes::{propose::Drag, solve::Item},
};

impl Workspace {
    pub(super) fn watch_escape(&mut self, cx: &mut Context<Self>) {
        let workspace = cx.weak_entity();
        self.escape = Some(cx.intercept_keystrokes(move |event, window, cx| {
            let is_escape = event.keystroke.key == "escape";
            let cancel = |this: &mut Self, cx: &mut Context<Self>| this.cancel_drag(window, cx);
            if is_escape && workspace.update(cx, cancel).unwrap_or(false) {
                cx.stop_propagation();
            }
        }));
    }

    pub(super) fn drag_item(
        &mut self,
        event: &DragMoveEvent<Dragged>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let origin = point(px(0.), self.menu_bar_height());
        let dragged = event.drag(cx);
        self.panes.drag(Drag {
            item: dragged.item,
            grabbed_at: dragged.grabbed_at.get(),
            at: event.event.position - origin,
        });
        cx.notify();
    }

    fn drop_item(&mut self, _: &Dragged, window: &mut Window, cx: &mut Context<Self>) {
        let is_changed = self.panes.drop_dragged(cx.background_executor().now());
        self.follow_panes(is_changed, window, cx);
    }

    pub(super) fn cancel_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.panes.dragged().is_none() {
            return false;
        }
        cx.stop_active_drag(window);
        self.panes.cancel_drag(cx.background_executor().now());
        self.follow_panes(false, window, cx);
        true
    }

    pub(super) fn notice_lost_drag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.panes.dragged().is_some() && !cx.has_active_drag() {
            let is_changed = self.panes.lose_drag(cx.background_executor().now());
            self.follow_panes(is_changed, window, cx);
        }
    }

    pub(super) fn render_drag(&self, cx: &mut Context<Self>) -> Option<Div> {
        let item = self.panes.dragged()?;
        let landing = self.panes.landing().map(dragging::render_landing);
        let area = div().absolute().inset_0().top(self.menu_bar_height());
        let cover = div()
            .absolute()
            .inset_0()
            .occlude()
            .on_drop(cx.listener(Self::drop_item))
            .child(area.children(landing));
        Some(match item {
            Item::Resize(_) => cover.cursor_col_resize(),
            Item::Divide(_) => cover.cursor_row_resize(),
            _ => cover,
        })
    }
}
