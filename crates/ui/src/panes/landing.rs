use std::time::Instant;

use gpui::{Bounds, Pixels, Point, Size, point, px, size};

use super::{Panes, Side};
use crate::{activity_bar::order, island::MARGIN, pane::Pane};

const EDGE: Pixels = px(120.);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Place {
    pub side: Side,
    pub index: usize,
    pub is_in_bar: bool,
}

impl Panes {
    pub fn landing(&self, pane: Pane, at: Point<Pixels>, area: Size<Pixels>) -> Option<Place> {
        let distance_to = |side| match side {
            Side::Left => at.x,
            Side::Right => area.width - at.x,
        };
        let is_over = |side: &Side| {
            let is_shown = self.column(*side).presence.target() > 0.;
            let reach = self.bar_width(*side) + self.width(*side, area.width) + MARGIN * 1.5;
            distance_to(*side) < if is_shown { reach } else { EDGE }
        };
        let side = Side::ALL.into_iter().find(is_over)?;
        let bar = self.bar_width(side);
        let is_in_bar = bar > Pixels::ZERO && distance_to(side) < MARGIN + bar;
        let index = if is_in_bar {
            order::index_at(self, pane, at.y)
        } else {
            self.column(side).index_at(pane, at.y, area.height)
        };
        let place = Place {
            side,
            index,
            is_in_bar,
        };
        (!self.is_at(pane, place)).then_some(place)
    }

    pub fn landing_area(&self, pane: Pane, place: Place, area: Size<Pixels>) -> Bounds<Pixels> {
        let width = self.width(place.side, area.width);
        let left = match place.side {
            Side::Left => MARGIN + self.bar_width(Side::Left),
            Side::Right => area.width - MARGIN - self.bar_width(Side::Right) - width,
        };
        let share = self.share_on(pane, place.side);
        let column = self.column(place.side);
        let (top, height) = column.area_for(pane, place.index, share, area.height);
        Bounds::new(point(left, top), size(width, height))
    }

    pub fn move_to(&mut self, pane: Pane, place: Place, now: Instant) {
        let share = self.share_on(pane, place.side);
        let side = self.side_of(pane);
        if side == place.side && place.is_in_bar {
            return self.column_mut(side).reorder(pane, place.index);
        }
        self.column_mut(side).lift(pane);
        self.column_mut(place.side).insert(pane, place.index, share);
        self.aim(now);
    }

    fn is_at(&self, pane: Pane, place: Place) -> bool {
        self.on(place.side).position(|it| it == pane) == Some(place.index)
    }

    fn share_on(&self, pane: Pane, side: Side) -> f32 {
        let share = self.column(side).share(pane);
        share.unwrap_or(1.)
    }
}
