use std::{mem, time::Instant};

use gpui::Pixels;

use super::{Panes, Side};
use crate::{activity_bar::WIDTH, island::MARGIN};

impl Panes {
    pub fn sidebar_side(&self) -> Side {
        if self.left.is_tabbed {
            Side::Left
        } else {
            Side::Right
        }
    }

    pub fn bar_width(&self, side: Side) -> Pixels {
        if self.sidebar_side() == side {
            WIDTH
        } else {
            Pixels::ZERO
        }
    }

    pub fn outer_margin(&self, side: Side) -> Pixels {
        if self.sidebar_side() == side {
            Pixels::ZERO
        } else {
            MARGIN
        }
    }

    pub fn swap_sides(&mut self, now: Instant) {
        mem::swap(&mut self.left, &mut self.right);
        self.aim(now);
        self.finish();
    }
}
