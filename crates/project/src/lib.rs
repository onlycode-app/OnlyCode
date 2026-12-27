mod changed_file;
mod changes;
mod committed;
mod diff;
mod directory;
mod draft;
mod file;
mod git;
mod library;
mod revert;

use std::{
    io,
    path::{Path, PathBuf},
};

pub use changed_file::ChangedFile;
pub use changes::{Changes, Status};
pub use diff::{ChangeKind, FileDiff, HiddenDifference, Hunk, HunkSide, Version, Whitespace};
pub use directory::Entry;
pub use draft::Draft;
pub use file::File;
pub use library::{Chat, Library, SavedProject};
pub use revert::Revert;

pub struct Project {
    name: String,
    folders: Vec<PathBuf>,
    entries: Vec<Entry>,
    changes: Changes,
}

impl Project {
    pub fn open(path: &Path) -> io::Result<Self> {
        let folder = directory::locate(path)?;
        Self::open_folders(directory::name(&folder), vec![folder])
    }

    pub fn open_saved(saved: &SavedProject) -> io::Result<Self> {
        let folders = saved.folders.iter().map(|path| directory::locate(path));
        Self::open_folders(saved.name.clone(), folders.collect::<io::Result<_>>()?)
    }

    fn open_folders(name: String, folders: Vec<PathBuf>) -> io::Result<Self> {
        Ok(Self {
            entries: directory::read_all(&folders)?,
            name,
            folders,
            changes: Changes::default(),
        })
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn folders(&self) -> &[PathBuf] {
        &self.folders
    }

    pub fn relative<'a>(&self, path: &'a Path) -> Option<&'a Path> {
        let folder = self
            .folders
            .iter()
            .find(|folder| path.starts_with(folder))?;
        let shown_from = match folder.parent() {
            Some(parent) if self.folders.len() > 1 => parent,
            _ => folder,
        };
        path.strip_prefix(shown_from).ok()
    }

    pub fn status(&self, path: &Path) -> Option<Status> {
        self.changes.status(path)
    }

    pub fn update_changes(&mut self, changes: Changes) -> bool {
        let is_new = changes.folders().eq(&self.folders) && changes != self.changes;
        if is_new {
            self.changes = changes;
        }
        is_new
    }

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn descendant_count(&self, index: usize) -> usize {
        let depth = self.entries[index].depth;
        let following = self.entries[index + 1..].iter();
        following.take_while(|entry| entry.depth > depth).count()
    }

    pub fn toggle_directory(&mut self, index: usize) -> io::Result<()> {
        match self.entries.get(index) {
            Some(entry) if entry.is_expanded => self.collapse(index),
            Some(entry) if entry.is_directory => self.expand(index)?,
            _ => {}
        }
        Ok(())
    }

    fn expand(&mut self, index: usize) -> io::Result<()> {
        let entry = &mut self.entries[index];
        let children = directory::read(&entry.path, entry.depth + 1)?;
        entry.is_expanded = true;
        self.entries.splice(index + 1..index + 1, children);
        Ok(())
    }

    fn collapse(&mut self, index: usize) {
        let first_child = index + 1;
        let child_count = self.descendant_count(index);
        self.entries.drain(first_child..first_child + child_count);
        self.entries[index].is_expanded = false;
    }
}

#[cfg(test)]
mod tests;
