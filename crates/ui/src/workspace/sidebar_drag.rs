use gpui::{Bounds, Context, DragMoveEvent, Pixels, Point, Window, point, size};

use super::{Workspace, pane_drag::Drag};
use crate::{
    activity_bar::{WIDTH, lifted::DraggedSidebar},
    island::MARGIN,
    panes::Side,
};

#[derive(Default)]
pub struct Settling {
    pub count: usize,
    pub from: Point<Pixels>,
}

impl Workspace {
    pub fn is_sidebar_dragged(&self) -> bool {
        matches!(self.drag, Some(Drag::Sidebar { .. }))
    }

    pub fn drag_sidebar(
        &mut self,
        event: &DragMoveEvent<DraggedSidebar>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let position = event.event.position;
        let origin = position - event.drag(cx).grabbed_at.get();
        let side = if position.x < window.viewport_size().width / 2. {
            Side::Left
        } else {
            Side::Right
        };
        let landing = (side != self.panes.sidebar_side()).then_some(side);
        self.drag = Some(Drag::Sidebar { origin, landing });
        cx.notify();
    }

    pub(super) fn drop_sidebar(
        &mut self,
        _: &DraggedSidebar,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Drag::Sidebar { origin, landing }) = self.drag.take() else {
            return;
        };
        if landing.is_some() {
            self.panes.swap_sides(cx.background_executor().now());
        }
        self.settle_sidebar(origin, window, cx);
        self.follow_panes(window, cx);
    }

    pub(super) fn settle_sidebar(
        &mut self,
        released_at: Point<Pixels>,
        window: &Window,
        cx: &Context<Self>,
    ) {
        let left = match self.panes.sidebar_side() {
            Side::Left => MARGIN,
            Side::Right => window.viewport_size().width - MARGIN - WIDTH,
        };
        let from = if cx.reduce_motion() {
            Point::default()
        } else {
            released_at - point(left, self.column_top())
        };
        self.settling = Settling {
            count: self.settling.count + 1,
            from,
        };
    }

    pub(super) fn sidebar_landing(&self, side: Side, window: &Window) -> Bounds<Pixels> {
        let area = self.column_area(window);
        let sidebar = self.panes.sidebar_side();
        let column = self.panes.width(sidebar, area.width) * self.panes.presence(sidebar);
        let width = WIDTH + column;
        let left = match side {
            Side::Left => MARGIN,
            Side::Right => area.width - MARGIN - width,
        };
        Bounds::new(point(left, self.column_top()), size(width, area.height))
    }
}
