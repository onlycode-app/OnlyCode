use std::mem;

use gpui::{
    App, Canvas, Context, DispatchPhase, DragMoveEvent, Entity, ExternalPaths, MouseUpEvent,
    Window, canvas,
};

use super::ProjectSheet;

impl ProjectSheet {
    pub(super) fn drag_paths(
        &mut self,
        drag: &DragMoveEvent<ExternalPaths>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.dragged = drag.drag(cx).paths().to_vec();
    }

    fn drop_paths(&mut self, cx: &mut Context<Self>) {
        let paths = mem::take(&mut self.dragged);
        if cx.has_active_drag() && !paths.is_empty() {
            self.add_folders(&paths, cx);
        }
    }
}

pub fn listen(sheet: Entity<ProjectSheet>) -> Canvas<()> {
    canvas(
        |_, _, _| (),
        move |_, (), window: &mut Window, _: &mut App| {
            window.on_mouse_event(move |_: &MouseUpEvent, phase, _, cx| {
                if phase == DispatchPhase::Capture {
                    sheet.update(cx, |sheet, cx| sheet.drop_paths(cx));
                }
            });
        },
    )
}
