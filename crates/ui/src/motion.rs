use std::f32::consts::TAU;

use gpui::{App, SpringConfig};

pub const GENTLE: SpringConfig = settle_within(0.3);
pub const QUICK: SpringConfig = settle_within(0.2);

const fn settle_within(response: f32) -> SpringConfig {
    let frequency = TAU / response;
    SpringConfig::new(frequency * frequency, 2. * frequency, 1.)
}

pub fn init(cx: &mut App) {
    cx.set_reduce_motion(is_reduced());
}

#[cfg(target_os = "macos")]
fn is_reduced() -> bool {
    objc2_app_kit::NSWorkspace::sharedWorkspace().accessibilityDisplayShouldReduceMotion()
}

#[cfg(not(target_os = "macos"))]
fn is_reduced() -> bool {
    false
}
