use std::sync::Arc;

use gpui::Context;
use project::FileDiff;

use super::{DiffView, Event};

impl DiffView {
    pub fn revert_current(&mut self, cx: &mut Context<Self>) {
        if self.show_current(cx) {
            self.revert(self.scrolling.current(), cx);
        }
    }

    pub(super) fn stage(
        &self,
        index: usize,
        event: fn(Arc<FileDiff>, usize) -> Event,
        cx: &mut Context<Self>,
    ) {
        if let Some(content) = self.content() {
            cx.emit(event(content.diff.clone(), index));
        }
    }

    pub(super) fn revert(&mut self, index: usize, cx: &mut Context<Self>) {
        let Some(content) = self.content().filter(|content| content.can_revert()) else {
            return;
        };
        cx.emit(Event::Revert(content.diff.clone(), index));
    }
}
