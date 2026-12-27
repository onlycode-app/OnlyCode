use gpui::{Bounds, Div, MouseButton, MouseDownEvent, Pixels, Window, div, prelude::*, px};

const BUTTONS_RIGHT: Pixels = px(90.);
const BUTTONS_BOTTOM: Pixels = px(36.);
const FULL_OVERLAP: Pixels = px(40.);

pub fn clearance(bounds: Bounds<Pixels>) -> Pixels {
    if !cfg!(target_os = "macos") {
        return Pixels::ZERO;
    }
    let overlap = bounds.right().min(BUTTONS_RIGHT) - bounds.left();
    let height = (BUTTONS_BOTTOM - bounds.top()).clamp(Pixels::ZERO, BUTTONS_BOTTOM);
    height * (overlap / FULL_OVERLAP).clamp(0., 1.)
}

pub fn inset(bounds: Bounds<Pixels>) -> Pixels {
    if cfg!(target_os = "macos") {
        (BUTTONS_RIGHT - bounds.left()).max(Pixels::ZERO)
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
