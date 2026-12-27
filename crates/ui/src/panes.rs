pub mod column;
pub mod landing;
mod moving;
mod presence;
mod saving;
mod sides;
mod slot;
mod splitting;

use std::time::Instant;

use gpui::{Pixels, px};

use crate::{activity_bar::WIDTH, island::MARGIN, pane::Pane};
use column::{Column, Placement};
use presence::Presence;

const MIN_WIDTH: Pixels = px(160.);
const MIN_CODE_WIDTH: Pixels = px(200.);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

impl Side {
    pub const ALL: [Self; 2] = [Self::Left, Self::Right];

    pub fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }
}

pub struct Panes {
    left: Column,
    right: Column,
}

impl Default for Panes {
    fn default() -> Self {
        let mut panes = Self {
            left: Column::tabbed(&[Pane::Files, Pane::Git]),
            right: Column::stacked(&[Pane::Chats]),
        };
        panes.aim(Instant::now());
        panes.finish();
        panes
    }
}

impl Panes {
    pub fn is_shown(&self, pane: Pane) -> bool {
        self.column(self.side_of(pane)).is_open(pane)
    }

    pub fn side_of(&self, pane: Pane) -> Side {
        if self.left.panes().any(|it| it == pane) {
            Side::Left
        } else {
            Side::Right
        }
    }

    pub fn on(&self, side: Side) -> impl Iterator<Item = Pane> {
        self.column(side).panes()
    }

    pub fn toggle(&mut self, pane: Pane, now: Instant) {
        let is_shown = self.is_shown(pane);
        let side = self.side_of(pane);
        let column = self.column_mut(side);
        if is_shown {
            column.close(pane);
        } else {
            column.open(pane);
        }
        self.aim(now);
    }

    pub fn toggle_side(&mut self, side: Side, now: Instant) {
        let column = self.column_mut(side);
        column.is_hidden = !column.is_hidden;
        self.aim(now);
    }

    pub fn advance(&mut self, now: Instant) -> bool {
        let left = self.left.advance(now);
        self.right.advance(now) || left
    }

    pub fn finish(&mut self) {
        self.left.finish();
        self.right.finish();
    }

    pub fn presence(&self, side: Side) -> f32 {
        self.column(side).presence.value()
    }

    pub fn place(&self, side: Side, height: Pixels) -> Vec<Placement> {
        self.column(side).place(height)
    }

    pub fn width(&self, side: Side, window: Pixels) -> Pixels {
        self.width_when(side, window, Presence::value)
    }

    pub fn final_code_width(&self, window: Pixels) -> Pixels {
        Side::ALL
            .into_iter()
            .fold(window - WIDTH - MARGIN * 3., |room, side| {
                let width = self.width_when(side, window, Presence::target);
                room - (width + self.outer_margin(side)) * self.column(side).presence.target()
            })
    }

    pub fn set_width(&mut self, side: Side, width: Pixels, window: Pixels) {
        self.column_mut(side).width = width;
        self.column_mut(side).width = self.width(side, window);
    }

    pub fn drag_edge(&mut self, side: Side, x: Pixels, window: Pixels) {
        let distance = match side {
            Side::Left => x,
            Side::Right => window - x,
        };
        let width = distance - self.bar_width(side) - MARGIN * 1.5;
        self.set_width(side, width, window);
    }

    pub fn split(&mut self, below: Pane, position: Pixels, height: Pixels) {
        let side = self.side_of(below);
        self.column_mut(side).split(below, position, height);
    }

    fn width_when(&self, side: Side, window: Pixels, amount: fn(&Presence) -> f32) -> Pixels {
        let other = match side {
            Side::Left => MIN_WIDTH * amount(&self.right.presence),
            Side::Right => {
                self.width_when(Side::Left, window, amount) * amount(&self.left.presence)
            }
        };
        self.column(side)
            .width
            .min(window - other - WIDTH - MIN_CODE_WIDTH - MARGIN * 4.)
            .max(MIN_WIDTH)
    }

    fn aim(&mut self, now: Instant) {
        self.left.aim(now);
        self.right.aim(now);
    }

    fn column(&self, side: Side) -> &Column {
        match side {
            Side::Left => &self.left,
            Side::Right => &self.right,
        }
    }

    fn column_mut(&mut self, side: Side) -> &mut Column {
        match side {
            Side::Left => &mut self.left,
            Side::Right => &mut self.right,
        }
    }
}
