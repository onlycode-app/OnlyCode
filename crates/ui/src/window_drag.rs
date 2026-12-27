use gpui::{Div, MouseButton, MouseDownEvent, Pixels, Window, div, prelude::*, px};

use crate::panes::Side;

const WINDOW_BUTTONS_HEIGHT: Pixels = px(30.);

pub fn clearance(side: Side) -> Pixels {
    if cfg!(target_os = "macos") && side == Side::Left {
        WINDOW_BUTTONS_HEIGHT
    } else {
        Pixels::ZERO
    }
}

pub fn render() -> Div {
    div().when(cfg!(target_os = "macos"), |area| {
        area.on_mouse_down(MouseButton::Left, |event, window, _| press(event, window))
    })
}

fn press(event: &MouseDownEvent, window: &Window) {
    if event.click_count == 2 {
        window.titlebar_double_click();
    } else {
        window.start_window_move();
    }
}
