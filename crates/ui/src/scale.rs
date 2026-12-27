use gpui::{Pixels, Styled, px};

pub const SMALL_TEXT: Pixels = px(11.);
pub const TEXT: Pixels = px(13.);
pub const LINE_HEIGHT: Pixels = px(18.);
pub const ROW_HEIGHT: Pixels = px(22.);
pub const PADDING: Pixels = px(12.);

#[cfg(target_os = "macos")]
pub const CODE: f32 = 12.;
#[cfg(not(target_os = "macos"))]
pub const CODE: f32 = 13.;

pub fn apply<E: Styled>(element: E) -> E {
    element
        .font_family(".SystemUIFont")
        .text_size(TEXT)
        .line_height(LINE_HEIGHT)
}
