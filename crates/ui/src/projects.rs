use std::io;

use gpui::{App, Global};
use project::{Library, SavedProject};

#[derive(Default)]
struct Projects {
    library: Option<Library>,
    saved: Vec<SavedProject>,
}

impl Global for Projects {}

pub fn init(library: Option<Library>, cx: &mut App) -> io::Result<()> {
    let saved = library.as_ref().map_or(Ok(Vec::new()), Library::read);
    let (saved, result) = match saved {
        Ok(saved) => (saved, Ok(())),
        Err(error) => (Vec::new(), Err(error)),
    };
    cx.set_global(Projects { library, saved });
    result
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
