use std::path::{Path, PathBuf};

use notify::{Event, RecommendedWatcher, RecursiveMode, Watcher as _};

use crate::Repository;

pub struct Watcher {
    _watcher: RecommendedWatcher,
}

impl Watcher {
    pub fn new(
        folders: &[PathBuf],
        mut on_change: impl FnMut() + Send + 'static,
    ) -> notify::Result<Self> {
        let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
            if event.map_or(true, |event| !event.kind.is_access()) {
                on_change();
            }
        })?;
        for folder in find_watched(folders) {
            watcher.watch(&folder, RecursiveMode::Recursive).ok();
        }
        Ok(Self { _watcher: watcher })
    }
}

pub(crate) fn find_watched(folders: &[PathBuf]) -> Vec<PathBuf> {
    let mut found = folders.to_vec();
    for root in folders.iter().filter_map(|it| Repository::locate(it)) {
        found.extend(Repository::locate_shared_git_folder(&root));
        found.push(root);
    }
    found.sort();
    found.dedup_by(|path, parent| path.starts_with(parent as &Path));
    found
}
