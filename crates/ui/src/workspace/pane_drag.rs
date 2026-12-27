use gpui::{
    Bounds, Context, Div, DragMoveEvent, Pixels, Point, Size, Window, div, point, prelude::*, size,
};

use super::Workspace;
use crate::{
    dragging::{self, DraggedPane},
    island::MARGIN,
    pane::Pane,
    panes::{Side, landing::Place},
};

#[derive(Clone, Copy, PartialEq)]
pub enum Drag {
    Pane {
        pane: Pane,
        landing: Option<Place>,
    },
    Sidebar {
        origin: Point<Pixels>,
        landing: Option<Side>,
    },
}

impl Workspace {
    pub fn dragged_pane(&self) -> Option<Pane> {
        match self.drag? {
            Drag::Pane { pane, .. } => Some(pane),
            Drag::Sidebar { .. } => None,
        }
    }

    pub fn bar_landing(&self) -> Option<(Pane, usize)> {
        match self.drag? {
            Drag::Pane {
                pane,
                landing: Some(place),
            } if place.is_in_bar => Some((pane, place.index)),
            _ => None,
        }
    }

    pub(super) fn drag_pane(
        &mut self,
        event: &DragMoveEvent<DraggedPane>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let DraggedPane(pane) = *event.drag(cx);
        let position = event.event.position;
        let at = point(position.x, position.y - self.column_top());
        let landing = self.panes.landing(pane, at, self.column_area(window));
        let drag = Some(Drag::Pane { pane, landing });
        if self.drag != drag {
            self.drag = drag;
            cx.notify();
        }
    }

    pub(super) fn drop_pane(
        &mut self,
        _: &DraggedPane,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(Drag::Pane { pane, landing }) = self.drag.take() else {
            return;
        };
        if let Some(place) = landing {
            let now = cx.background_executor().now();
            self.panes.move_to(pane, place, now);
        }
        self.follow_panes(window, cx);
    }

    pub(super) fn forget_ended_drag(&mut self, window: &Window, cx: &Context<Self>) {
        if cx.has_active_drag() {
            return;
        }
        if let Some(Drag::Sidebar { origin, .. }) = self.drag.take() {
            self.settle_sidebar(origin, window, cx);
        }
    }

    pub(super) fn render_landing(&self, window: &Window, cx: &mut Context<Self>) -> Option<Div> {
        let landing = match self.drag? {
            Drag::Pane { pane, landing } => landing
                .filter(|place| !place.is_in_bar)
                .map(|place| (place.side, self.pane_landing(pane, place, window))),
            Drag::Sidebar { landing, .. } => {
                landing.map(|side| (side, self.sidebar_landing(side, window)))
            }
        };
        let cover = div().absolute().inset_0().occlude();
        Some(
            cover
                .on_drop(cx.listener(Self::drop_pane))
                .on_drop(cx.listener(Self::drop_sidebar))
                .children(landing.map(|(side, area)| dragging::render_landing(side, area))),
        )
    }

    fn pane_landing(&self, pane: Pane, place: Place, window: &Window) -> Bounds<Pixels> {
        let area = self.column_area(window);
        let mut area = self.panes.landing_area(pane, place, area);
        area.origin.y += self.column_top();
        area
    }

    pub(super) fn column_top(&self) -> Pixels {
        self.menu_bar_height() + MARGIN
    }

    pub(super) fn column_area(&self, window: &Window) -> Size<Pixels> {
        size(window.viewport_size().width, self.column_height(window))
    }
}
