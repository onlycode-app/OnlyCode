mod changed_file;
mod changes;
mod command;
mod committed;
mod diff;
mod directory;
mod discard;
mod draft;
mod file;
mod git;
mod layout;
mod library;
mod reference;
mod repository;
mod revert;
mod settings_file;
mod staging;
mod watcher;

use std::{
    collections::HashSet,
    io,
    path::{Path, PathBuf},
};

pub use changed_file::ChangedFile;
pub use changes::Changes;
pub use command::{Command, last_message};
pub use diff::{ChangeKind, FileDiff, HiddenDifference, Hunk, HunkSide, Version, Whitespace};
pub use directory::Entry;
pub use discard::Discard;
pub use draft::Draft;
pub use file::File;
pub use layout::{SavedColumn, SavedLayout, SavedPane};
pub use library::{Chat, Library, SavedProject};
pub use reference::{Branch, Stash};
pub use repository::{Change, Operation, Repository, Status};
pub use revert::Revert;
pub use staging::{stage_change, unstage_change};
pub use watcher::Watcher;

pub struct Project {
    name: String,
    folders: Vec<PathBuf>,
    entries: Vec<Entry>,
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

    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn descendant_count(&self, index: usize) -> usize {
        let depth = self.entries[index].depth;
        let following = self.entries[index + 1..].iter();
        following.take_while(|entry| entry.depth > depth).count()
    }

    pub fn refresh(&mut self) -> io::Result<()> {
        let last = std::mem::replace(&mut self.entries, directory::read_all(&self.folders)?);
        let expanded = last.into_iter().filter(|entry| entry.is_expanded);
        let expanded: HashSet<_> = expanded.map(|entry| entry.path).collect();
        let mut index = 0;
        while let Some(entry) = self.entries.get(index) {
            if entry.is_expanded != expanded.contains(&entry.path) {
                self.toggle_directory(index)?;
            }
            index += 1;
        }
        Ok(())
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
