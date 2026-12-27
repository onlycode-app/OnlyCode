use std::time::Instant;

use gpui::{Pixels, px};

use super::{presence::Presence, slot::Slot};
use crate::{island::MARGIN, pane::Pane};

pub const DEFAULT_WIDTH: Pixels = px(240.);
pub(super) const MIN_HEIGHT: Pixels = px(100.);

pub struct Column {
    pub width: Pixels,
    pub is_hidden: bool,
    pub(super) is_tabbed: bool,
    pub presence: Presence,
    pub(super) slots: Vec<Slot>,
}

pub struct Placement {
    pub pane: Pane,
    pub is_leaving: bool,
    pub gap: Pixels,
    pub height: Pixels,
    pub min_height: Pixels,
    pub moving_height: Option<Pixels>,
    pub is_first: bool,
    pub corner: f32,
}

impl Column {
    pub fn tabbed(panes: &[Pane]) -> Self {
        let mut column = Self {
            is_tabbed: true,
            ..Self::stacked(panes)
        };
        column.keep_one_open();
        column
    }

    pub fn stacked(panes: &[Pane]) -> Self {
        Self {
            width: DEFAULT_WIDTH,
            is_hidden: false,
            is_tabbed: false,
            presence: Presence::new(true),
            slots: panes.iter().copied().map(Slot::new).collect(),
        }
    }

    pub fn panes(&self) -> impl Iterator<Item = Pane> {
        self.slots
            .iter()
            .filter(|it| !it.is_leaving)
            .map(|it| it.pane)
    }

    pub fn is_open(&self, pane: Pane) -> bool {
        let mut slots = self.slots.iter();
        !self.is_hidden && slots.any(|slot| slot.holds(pane) && slot.is_open)
    }

    pub fn open(&mut self, pane: Pane) {
        for slot in &mut self.slots {
            slot.is_open =
                slot.pane == pane || (slot.is_open && !self.is_hidden && !self.is_tabbed);
        }
        self.is_hidden = false;
    }

    pub(super) fn keep_one_open(&mut self) {
        let staying = self
            .slots
            .iter()
            .position(|it| it.is_open && !it.is_leaving);
        let first = self.slots.iter().position(|it| !it.is_leaving);
        let kept = staying.or(first);
        for (index, slot) in self.slots.iter_mut().enumerate() {
            slot.is_open = Some(index) == kept;
        }
    }

    pub fn close(&mut self, pane: Pane) {
        let mut others = self
            .slots
            .iter()
            .filter(|it| !it.is_leaving && it.pane != pane);
        let is_last = !others.any(|it| it.is_open);
        if is_last {
            self.is_hidden = true;
        } else if let Some(slot) = self.slots.iter_mut().find(|slot| slot.holds(pane)) {
            slot.is_open = false;
        }
    }

    pub fn aim(&mut self, now: Instant) {
        let was_absent = self.presence.value() == 0.;
        let is_shown = self.panes().any(|it| self.is_open(it));
        self.presence.aim(is_shown, now);
        if !is_shown {
            return;
        }
        for slot in &mut self.slots {
            let is_shown = slot.is_open && !slot.is_leaving;
            slot.presence.aim(is_shown, now);
            if was_absent || self.is_tabbed {
                slot.presence.finish();
            }
        }
    }

    pub fn advance(&mut self, now: Instant) -> bool {
        self.forget_left();
        let presences = self.slots.iter_mut().map(|slot| &mut slot.presence);
        let presences = presences.chain([&mut self.presence]);
        presences.map(|it| it.advance(now)).filter(|it| *it).count() > 0
    }

    pub fn finish(&mut self) {
        self.presence.finish();
        for slot in &mut self.slots {
            slot.presence.finish();
        }
        self.forget_left();
    }

    pub fn share(&self, pane: Pane) -> Option<f32> {
        let mut slots = self.slots.iter();
        slots.find(|slot| slot.holds(pane)).map(|slot| slot.share)
    }

    pub fn place(&self, height: Pixels) -> Vec<Placement> {
        let gaps: Vec<_> = (0..self.slots.len()).map(|it| self.gap_above(it)).collect();
        let room = height
            - gaps
                .iter()
                .copied()
                .fold(Pixels::ZERO, |sum, gap| sum + gap);
        let total: f32 = self.slots.iter().map(Slot::weight).sum();
        let mut corner = 1.;
        let mut placements = Vec::new();
        for (index, slot) in self.slots.iter().enumerate() {
            let presence = slot.presence.value();
            if presence == 0. {
                continue;
            }
            let shown = room * (slot.weight() / total);
            placements.push(Placement {
                pane: slot.pane,
                is_leaving: slot.is_leaving,
                gap: gaps[index],
                height: shown,
                min_height: MIN_HEIGHT * presence,
                moving_height: (presence < 1.).then(|| self.full_height(slot, height).max(shown)),
                is_first: index == 0,
                corner,
            });
            corner *= 1. - presence;
        }
        placements
    }

    fn forget_left(&mut self) {
        let is_absent = self.presence.value() == 0.;
        let is_gone = |it: &Slot| is_absent || it.presence.value() == 0.;
        self.slots.retain(|it| !it.is_leaving || !is_gone(it));
    }

    fn gap_above(&self, index: usize) -> Pixels {
        let above = self.slots[..index].iter().map(|it| it.presence.value());
        MARGIN * self.slots[index].presence.value() * above.fold(0., f32::max)
    }

    fn full_height(&self, slot: &Slot, height: Pixels) -> Pixels {
        let others = self.slots.iter().filter(|it| it.pane != slot.pane);
        let others: Vec<_> = others
            .filter(|it| it.presence.target() > 0. && !it.is_leaving)
            .collect();
        let shares: f32 = others.iter().map(|it| it.share).sum();
        (height - MARGIN * others.len() as f32) * (slot.share / (shares + slot.share))
    }
}
