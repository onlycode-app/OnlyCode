use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use crate::{ChangedFile, Repository, Whitespace};

pub struct Changes {
    folders: Vec<PathBuf>,
    pub repositories: Vec<Repository>,
}

impl Changes {
    pub fn read(folders: &[PathBuf]) -> Self {
        let mut roots = Vec::new();
        for root in folders.iter().filter_map(|it| Repository::locate(it)) {
            if !roots.contains(&root) {
                roots.push(root);
            }
        }
        let repositories = roots.iter().filter_map(|root| Repository::read(root));
        Self {
            folders: folders.to_vec(),
            repositories: repositories.collect(),
        }
    }

    pub fn folders(&self) -> impl Iterator<Item = &PathBuf> {
        self.folders.iter()
    }

    pub fn read_files(&self, whitespace: Whitespace, last: &[ChangedFile]) -> Vec<ChangedFile> {
        let mut seen = BTreeSet::new();
        let mut files = Vec::new();
        for (path, head) in self.folders.iter().flat_map(|folder| self.list(folder)) {
            if seen.insert(path) {
                files.push(ChangedFile::read(path, head, whitespace, last));
            }
        }
        files
    }

    fn list(&self, folder: &Path) -> BTreeSet<(&Path, Option<&str>)> {
        let repositories = self.repositories.iter();
        let files = repositories.flat_map(|repository| {
            let changes = repository.changes();
            changes.map(|change| (change.path.as_path(), repository.head.as_deref()))
        });
        files.filter(|(path, _)| path.starts_with(folder)).collect()
    }
}
