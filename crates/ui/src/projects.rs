use std::io;

use gpui::{App, Global};
use project::{Library, SavedLayout, SavedProject};

#[derive(Default)]
struct Projects {
    library: Option<Library>,
    saved: Vec<SavedProject>,
    layout: Option<SavedLayout>,
}

impl Global for Projects {}

pub fn init(library: Option<Library>, cx: &mut App) -> io::Result<()> {
    let saved = library.as_ref().map_or(Ok(Vec::new()), Library::read);
    let layout = library.as_ref().map_or(Ok(None), Library::read_layout);
    let (saved, saved_result) = split(saved);
    let (layout, layout_result) = split(layout);
    cx.set_global(Projects {
        library,
        saved,
        layout,
    });
    saved_result.and(layout_result)
}

fn split<T: Default>(result: io::Result<T>) -> (T, io::Result<()>) {
    match result {
        Ok(value) => (value, Ok(())),
        Err(error) => (T::default(), Err(error)),
    }
}

pub fn layout(cx: &App) -> Option<&SavedLayout> {
    cx.global::<Projects>().layout.as_ref()
}

pub fn save_layout(layout: &SavedLayout, cx: &App) -> io::Result<()> {
    let library = cx.global::<Projects>().library.as_ref();
    library.map_or(Ok(()), |library| library.save_layout(layout))
}

pub fn saved(cx: &App) -> &[SavedProject] {
    &cx.global::<Projects>().saved
}

pub fn add(project: SavedProject, cx: &mut App) -> io::Result<()> {
    change(cx, |library| library.add(project))
}

pub fn add_chat(project: &str, cx: &mut App) -> io::Result<()> {
    change(cx, |library| library.add_chat(project))
}

fn change(
    cx: &mut App,
    change: impl FnOnce(&Library) -> io::Result<Vec<SavedProject>>,
) -> io::Result<()> {
    let projects = cx.global_mut::<Projects>();
    let library = projects.library.as_ref();
    let library = library.ok_or_else(|| io::Error::other("Cannot find the settings folder."))?;
    projects.saved = change(library)?;
    Ok(())
}
