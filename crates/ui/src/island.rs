use gpui::{Div, Pixels, div, prelude::*, px};

use crate::theme;

pub const MARGIN: Pixels = px(6.);
pub const CORNER_RADIUS: Pixels = px(8.);

pub fn render() -> Div {
    div()
        .relative()
        .rounded(CORNER_RADIUS)
        .flex()
        .flex_col()
        .bg(theme::sidebar())
}
