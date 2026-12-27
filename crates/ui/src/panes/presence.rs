use std::time::Instant;

use gpui::SpringState;

use crate::motion::{GENTLE, QUICK};

const TOLERANCE: f32 = 0.001;

pub struct Presence {
    spring: SpringState,
    target: f32,
    updated_at: Option<Instant>,
}

impl Presence {
    pub fn new(is_shown: bool) -> Self {
        let target = f32::from(u8::from(is_shown));
        Self {
            spring: SpringState {
                position: target,
                velocity: 0.,
            },
            target,
            updated_at: None,
        }
    }

    pub fn value(&self) -> f32 {
        self.spring.position.clamp(0., 1.)
    }

    pub fn target(&self) -> f32 {
        self.target
    }

    pub fn aim(&mut self, is_shown: bool, now: Instant) {
        self.advance(now);
        self.target = f32::from(u8::from(is_shown));
        self.updated_at = Some(now);
    }

    pub fn advance(&mut self, now: Instant) -> bool {
        let Some(updated_at) = self.updated_at else {
            return false;
        };
        let elapsed = now.saturating_duration_since(updated_at).as_secs_f32();
        let config = if self.target > 0. { GENTLE } else { QUICK };
        self.spring = config.step(self.spring, self.target, elapsed);
        self.updated_at = Some(now);
        if config.is_settled(self.spring, self.target, TOLERANCE) {
            self.finish();
        }
        self.updated_at.is_some()
    }

    pub fn finish(&mut self) {
        *self = Self::new(self.target > 0.);
    }
}
