use gpui::Pixels;

use super::column::{Column, MIN_HEIGHT};
use crate::{island::MARGIN, pane::Pane};

impl Column {
    pub fn split(&mut self, below: Pane, position: Pixels, height: Pixels) {
        let placements = self.place(height);
        let Some(index) = placements
            .iter()
            .position(|it| it.pane == below && !it.is_leaving)
        else {
            return;
        };
        let Some(above) = index.checked_sub(1) else {
            return;
        };
        let before = placements[..above].iter();
        let top = before.fold(Pixels::ZERO, |sum, it| sum + it.gap + it.height);
        let top = top + placements[above].gap;
        let room = placements[above].height + placements[index].height;
        let upper = (position - top - MARGIN / 2.)
            .min(room - MIN_HEIGHT)
            .max(MIN_HEIGHT);
        self.divide(placements[above].pane, below, upper / room);
    }

    fn divide(&mut self, above: Pane, below: Pane, ratio: f32) {
        let total = self.share(above).unwrap_or(1.) + self.share(below).unwrap_or(1.);
        for slot in &mut self.slots {
            if slot.holds(above) {
                slot.share = total * ratio;
            } else if slot.holds(below) {
                slot.share = total * (1. - ratio);
            }
        }
    }
}
