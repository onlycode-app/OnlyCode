use std::path::{Path, PathBuf};

use crate::{SavedProject, directory};

#[derive(Default)]
pub struct Draft {
    name: String,
    is_named: bool,
    folders: Vec<PathBuf>,
}

impl Draft {
    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn folders(&self) -> &[PathBuf] {
        &self.folders
    }

    pub fn is_ready(&self) -> bool {
        self.finish().is_ok()
    }

    pub fn rename(&mut self, name: &str) {
        name.clone_into(&mut self.name);
        self.is_named = !name.trim().is_empty();
    }

    pub fn add(&mut self, path: &Path) -> Result<(), String> {
        let folder = directory::locate(path).map_err(|error| error.to_string())?;
        self.check(&folder)?;
        self.folders.push(folder);
        self.suggest_name();
        Ok(())
    }

    pub fn remove(&mut self, folder: &Path) {
        self.folders.retain(|it| it != folder);
        self.suggest_name();
    }

    pub fn finish(&self) -> Result<SavedProject, String> {
        let name = self.name.trim();
        if self.folders.is_empty() {
            return Err("Add at least one folder.".into());
        }
        if name.is_empty() {
            return Err("Name the project.".into());
        }
        Ok(SavedProject {
            name: name.to_owned(),
            folders: self.folders.clone(),
            chats: Vec::new(),
        })
    }

    fn check(&self, folder: &Path) -> Result<(), String> {
        let name = directory::name(folder);
        if !folder.is_dir() {
            return Err(format!("{name} is not a folder."));
        }
        for added in &self.folders {
            let added_name = directory::name(added);
            if folder == added {
                return Err(format!("{name} is already in this project."));
            }
            if folder.starts_with(added) {
                return Err(format!("{name} is already inside {added_name}."));
            }
            if added.starts_with(folder) {
                return Err(format!("{name} contains {added_name}. Remove it first."));
            }
        }
        Ok(())
    }

    fn suggest_name(&mut self) {
        if !self.is_named {
            let first = self.folders.first();
            self.name = first.map_or_else(String::new, |folder| directory::name(folder));
        }
    }
}
