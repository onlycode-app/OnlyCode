use std::path::PathBuf;

use futures::{channel::mpsc::Sender, future::pending};
use gpui::{App, Global, Task};
use project::Watcher;

struct Watching;

impl Global for Watching {}

pub fn init(cx: &mut App) {
    cx.set_global(Watching);
}

pub fn start(folders: Vec<PathBuf>, mut signals: Sender<()>, cx: &App) -> Task<()> {
    if !cx.has_global::<Watching>() {
        return Task::ready(());
    }
    cx.background_executor().spawn(async move {
        let _watcher = Watcher::new(&folders, move || {
            signals.try_send(()).ok();
        });
        pending().await
    })
}
