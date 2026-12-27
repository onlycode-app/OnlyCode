use std::f32::consts::FRAC_PI_2;

use gpui::{AnyElement, App, IntoElement, Svg, Transformation, radians};
use project::Entry;

use crate::{file_icon, icon};

const CHEVRON: &[u8] = include_bytes!("../../../assets/icons/interface/svgs/chevron-right.svg");

pub fn render(entry: &Entry, is_expanded: bool, cx: &App) -> AnyElement {
    if entry.is_directory {
        file_icon::render_folder(&entry.path, is_expanded, cx).into_any_element()
    } else {
        file_icon::render_file(&entry.path, cx).into_any_element()
    }
}

pub fn render_chevron(turn: f32) -> Svg {
    let rotation = Transformation::rotate(radians(FRAC_PI_2 * turn));
    icon::render("chevron", CHEVRON).with_transformation(rotation)
}
