use gpui::{Pixels, px};

use super::layout::{Layout, Role};
use crate::{activity_bar, island::MARGIN};

pub const MIN_WIDTH: Pixels = px(160.);
pub const MIN_HEIGHT: Pixels = px(100.);
const MIN_CODE_WIDTH: Pixels = px(200.);

pub fn width(layout: &Layout, role: Role, window: Pixels) -> Pixels {
    clamped(layout, role, layout.column(role).width, window)
}

pub fn clamped(layout: &Layout, role: Role, width: Pixels, window: Pixels) -> Pixels {
    let is_shown = |role| layout.column(role).is_shown();
    let other = match role {
        Role::Sidebar if is_shown(Role::Stack) => MIN_WIDTH,
        Role::Stack if is_shown(Role::Sidebar) => self::width(layout, Role::Sidebar, window),
        _ => Pixels::ZERO,
    };
    let taken = activity_bar::WIDTH + MIN_CODE_WIDTH + MARGIN * 4. + other;
    width.min(window - taken).max(MIN_WIDTH)
}

pub fn heights(room: Pixels, shares: &[f32]) -> Vec<Pixels> {
    let gaps = MARGIN * shares.len().saturating_sub(1) as f32;
    let room = (room - gaps).max(Pixels::ZERO);
    let least = MIN_HEIGHT.min(room / shares.len().max(1) as f32);
    let mut heights = vec![least; shares.len()];
    let mut sharing: Vec<_> = (0..shares.len()).collect();
    loop {
        let held = least * (shares.len() - sharing.len()) as f32;
        let total: f32 = sharing.iter().map(|it| shares[*it]).sum();
        let height = |index: usize| (room - held) * (shares[index] / total);
        let count = sharing.len();
        let fitting = sharing.iter().copied().filter(|it| height(*it) >= least);
        let fitting: Vec<_> = fitting.collect();
        if fitting.len() == count || fitting.is_empty() {
            fitting.into_iter().for_each(|it| heights[it] = height(it));
            return heights;
        }
        sharing = fitting;
    }
}
