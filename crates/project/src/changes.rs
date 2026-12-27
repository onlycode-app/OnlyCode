use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use crate::{ChangedFile, Whitespace, git};

const STATUS_ARGUMENTS: [&str; 7] = [
    "status",
    "--porcelain=v1",
    "-z",
    "--no-renames",
    "--untracked-files=all",
    "--",
    ".",
];

pub struct Changes(Vec<FolderChanges>);

struct FolderChanges {
    root: PathBuf,
    head: Option<String>,
    files: BTreeSet<PathBuf>,
}

impl Changes {
    pub fn read(folders: &[PathBuf]) -> Self {
        Self(folders.iter().map(|it| FolderChanges::read(it)).collect())
    }

    pub fn folders(&self) -> impl Iterator<Item = &PathBuf> {
        self.0.iter().map(|changes| &changes.root)
    }

    pub fn read_files(&self, whitespace: Whitespace, last: &[ChangedFile]) -> Vec<ChangedFile> {
        let folders = self.0.iter();
        folders
            .flat_map(|changes| changes.read_files(whitespace, last))
            .collect()
    }
}

impl FolderChanges {
    fn read(root: &Path) -> Self {
        Self {
            root: root.to_path_buf(),
            head: read_head(root),
            files: list_files(root).unwrap_or_default(),
        }
    }

    fn read_files(&self, whitespace: Whitespace, last: &[ChangedFile]) -> Vec<ChangedFile> {
        let files = self.files.iter();
        files
            .map(|path| ChangedFile::read(path, self.head.as_deref(), whitespace, last))
            .collect()
    }
}

fn list_files(root: &Path) -> Option<BTreeSet<PathBuf>> {
    let repository = git::run(root, &["rev-parse", "--show-toplevel"])?;
    let repository = String::from_utf8_lossy(&repository);
    let repository = Path::new(repository.trim_end_matches(['\r', '\n']));
    let output = git::run(root, &STATUS_ARGUMENTS)?;
    let output = String::from_utf8_lossy(&output);
    let files = output.split('\0').filter_map(parse);
    Some(files.map(|path| repository.join(path)).collect())
}

fn read_head(root: &Path) -> Option<String> {
    let head = git::run(root, &["rev-parse", "HEAD"])?;
    Some(String::from_utf8_lossy(&head).trim().to_owned())
}

fn parse(line: &str) -> Option<&str> {
    let (_code, path) = line.split_at_checked(3)?;
    Some(path)
}
