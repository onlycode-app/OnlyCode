use std::{
    fs, io,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use crate::{Change, Status, command, git};

const KEPT_FOLDER: &str = "onlycode/discarded";

type Stamp = Option<(SystemTime, u64)>;

struct DiscardedFile {
    path: PathBuf,
    kept: Option<PathBuf>,
    after: Stamp,
}

pub struct Discard {
    files: Vec<DiscardedFile>,
}

impl Discard {
    pub fn apply(root: &Path, changes: &[Change]) -> io::Result<Self> {
        let folder = kept_folder(root)?;
        let mut discard = Self { files: Vec::new() };
        let result = discard
            .keep(root, &folder, changes)
            .and_then(|()| restore(root, changes));
        if let Err(error) = result {
            discard.put_back()?;
            return Err(error);
        }
        for file in &mut discard.files {
            file.after = stamp(&file.path);
        }
        Ok(discard)
    }

    pub fn count(&self) -> usize {
        self.files.len()
    }

    pub fn undo(&self) -> io::Result<()> {
        let changed = self.files.iter().find(|it| stamp(&it.path) != it.after);
        if let Some(file) = changed {
            let message = format!(
                "Cannot restore {}: it changed in the meantime",
                file.path.display()
            );
            return Err(io::Error::other(message));
        }
        self.put_back()
    }

    fn keep(&mut self, root: &Path, folder: &Path, changes: &[Change]) -> io::Result<()> {
        for change in changes {
            let path = &change.path;
            if change.status != Status::Untracked && path.is_dir() && !path.is_symlink() {
                let message = format!("Cannot discard {}: it is a submodule", path.display());
                return Err(io::Error::other(message));
            }
            let kept = match fs::symlink_metadata(path) {
                Ok(_) => Some(move_into(root, folder, path)?),
                Err(_) => None,
            };
            self.files.push(DiscardedFile {
                path: path.clone(),
                kept,
                after: None,
            });
        }
        Ok(())
    }

    fn put_back(&self) -> io::Result<()> {
        for file in &self.files {
            if fs::symlink_metadata(&file.path).is_ok() {
                fs::remove_file(&file.path)?;
            }
            if let Some(kept) = &file.kept {
                move_to(kept, &file.path)?;
            }
        }
        Ok(())
    }
}

fn restore(root: &Path, changes: &[Change]) -> io::Result<()> {
    let tracked = changes.iter().filter(|it| it.status != Status::Untracked);
    let tracked: Vec<_> = tracked.map(|change| change.path.clone()).collect();
    command::run_on(root, &["restore", "--worktree"], &tracked)
}

fn kept_folder(root: &Path) -> io::Result<PathBuf> {
    let folder = git::execute(root, &["rev-parse", "--absolute-git-dir"], "")?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH);
    let name = now.map_err(io::Error::other)?.as_nanos().to_string();
    Ok(Path::new(folder.trim_end_matches(['\r', '\n']))
        .join(KEPT_FOLDER)
        .join(name))
}

fn move_into(root: &Path, folder: &Path, path: &Path) -> io::Result<PathBuf> {
    let kept = folder.join(path.strip_prefix(root).map_err(io::Error::other)?);
    move_to(path, &kept)?;
    Ok(kept)
}

fn move_to(from: &Path, to: &Path) -> io::Result<()> {
    if let Some(folder) = to.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::rename(from, to)
}

fn stamp(path: &Path) -> Stamp {
    let metadata = fs::symlink_metadata(path).ok()?;
    Some((metadata.modified().ok()?, metadata.len()))
}
