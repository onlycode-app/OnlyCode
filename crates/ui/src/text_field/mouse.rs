use gpui::{Context, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Point, Window};

use super::{SelectAll, TextField};

impl TextField {
    pub(super) fn press(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        window.focus(&self.focus_handle, cx);
        if event.click_count > 1 {
            return self.select_all(&SelectAll, window, cx);
        }
        self.is_selecting = true;
        self.text
            .move_to(self.offset_at(event.position), event.modifiers.shift);
        cx.notify();
    }

    pub(super) fn drag(&mut self, event: &MouseMoveEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.is_selecting &= event.pressed_button == Some(MouseButton::Left);
        if self.is_selecting {
            self.text.move_to(self.offset_at(event.position), true);
            cx.notify();
        }
    }

    pub(super) fn offset_at(&self, position: Point<Pixels>) -> usize {
        let layout = self.layout.as_ref();
        layout.map_or(0, |layout| {
            layout.offset_at(position).min(self.content().len())
        })
    }
}
