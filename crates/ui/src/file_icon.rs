use std::{cell::RefCell, collections::HashMap, path::Path, sync::Arc};

use gpui::{App, Global, Pixels, RenderImage, div, img, prelude::*, px};
use icons::{Icon, Icons};

pub const SIZE: Pixels = px(20.);

struct FileIcons {
    icons: Icons,
    images: RefCell<HashMap<String, Arc<RenderImage>>>,
}

impl Global for FileIcons {}

pub fn init(cx: &mut App) {
    cx.set_global(FileIcons {
        icons: Icons::load().expect("the file icons are part of the app"),
        images: RefCell::default(),
    });
}

pub fn render_file(path: &Path, cx: &App) -> impl IntoElement + use<> {
    render(cx.global::<FileIcons>().icons.file(path), cx)
}

pub fn render_folder(path: &Path, is_open: bool, cx: &App) -> impl IntoElement + use<> {
    render(cx.global::<FileIcons>().icons.folder(path, is_open), cx)
}

fn render(icon: Icon, cx: &App) -> impl IntoElement + use<> {
    let image = find_image(&icon, cx);
    div()
        .debug_selector(|| format!("icon-{}", icon.name))
        .size(SIZE)
        .flex_none()
        .children(image.map(|image| img(image).size_full()))
}

fn find_image(icon: &Icon, cx: &App) -> Option<Arc<RenderImage>> {
    let mut images = cx.global::<FileIcons>().images.borrow_mut();
    if let Some(image) = images.get(icon.name) {
        return Some(image.clone());
    }
    let image = cx.svg_renderer().render_single_frame(icon.svg, 1.).ok()?;
    images.insert(icon.name.to_owned(), image.clone());
    Some(image)
}
