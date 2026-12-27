use super::presence::Presence;
use crate::pane::Pane;

pub struct Slot {
    pub pane: Pane,
    pub is_open: bool,
    pub is_leaving: bool,
    pub share: f32,
    pub presence: Presence,
}

impl Slot {
    pub fn new(pane: Pane) -> Self {
        Self {
            pane,
            is_open: true,
            is_leaving: false,
            share: 1.,
            presence: Presence::new(true),
        }
    }

    pub fn arriving(pane: Pane, share: f32) -> Self {
        Self {
            share,
            presence: Presence::new(false),
            ..Self::new(pane)
        }
    }

    pub fn holds(&self, pane: Pane) -> bool {
        self.pane == pane && !self.is_leaving
    }

    pub fn weight(&self) -> f32 {
        self.share * self.presence.value()
    }
}
