use gpui::Pixels;

use super::{column::Column, slot::Slot};
use crate::{island::MARGIN, pane::Pane};

impl Column {
    pub fn lift(&mut self, pane: Pane) {
        for slot in self.slots.iter_mut().filter(|slot| slot.pane == pane) {
            slot.is_leaving = true;
        }
        if self.is_tabbed {
            return self.keep_one_open();
        }
        let mut staying = self.slots.iter().filter(|slot| !slot.is_leaving);
        if !staying.any(|slot| slot.is_open) {
            self.is_hidden = true;
            for slot in &mut self.slots {
                slot.is_open = true;
            }
        }
    }

    pub fn reorder(&mut self, pane: Pane, index: usize) {
        let Some(from) = self.slots.iter().position(|slot| slot.holds(pane)) else {
            return;
        };
        let slot = self.slots.remove(from);
        self.slots.insert(index.min(self.slots.len()), slot);
    }

    pub fn insert(&mut self, pane: Pane, index: usize, share: f32) {
        let staying = self.slots.iter().enumerate();
        let mut staying = staying.filter(|(_, slot)| !slot.is_leaving);
        let index = staying.nth(index).map_or(self.slots.len(), |(it, _)| it);
        self.slots.insert(index, Slot::arriving(pane, share));
        self.open(pane);
    }

    pub fn index_at(&self, pane: Pane, y: Pixels, height: Pixels) -> usize {
        if self.is_tabbed {
            let place = self.panes().position(|it| it == pane);
            return place.unwrap_or(self.panes().count());
        }
        let mut top = Pixels::ZERO;
        let mut below = None;
        for placement in self.place(height) {
            let middle = top + placement.gap + placement.height / 2.;
            top += placement.gap + placement.height;
            let is_other = placement.pane != pane && !placement.is_leaving;
            if is_other && y < middle && below.is_none() {
                below = Some(placement.pane);
            }
        }
        let others = self.panes().filter(|it| *it != pane);
        let others: Vec<_> = others.collect();
        let index = others.iter().position(|it| Some(*it) == below);
        index.unwrap_or(others.len())
    }

    pub fn area_for(
        &self,
        pane: Pane,
        index: usize,
        share: f32,
        height: Pixels,
    ) -> (Pixels, Pixels) {
        if self.is_tabbed {
            return (Pixels::ZERO, height);
        }
        let others = self.slots.iter();
        let others = others.filter(|slot| !slot.is_leaving && slot.pane != pane);
        let shares: Vec<_> = others
            .map(|slot| (slot.share, slot.presence.target() > 0. && !self.is_hidden))
            .collect();
        let sum = |shares: &[(f32, bool)]| -> (f32, f32) {
            let shown = shares.iter().filter(|(_, is_shown)| *is_shown);
            shown.fold((0., 0.), |(sum, count), (share, _)| {
                (sum + share, count + 1.)
            })
        };
        let (total, count) = sum(&shares);
        let (before, above) = sum(&shares[..index]);
        let unit = (height - MARGIN * count) / (total + share);
        (unit * before + MARGIN * above, unit * share)
    }
}
