mod status;

use std::path::{Path, PathBuf};

use crate::git;

const STATUS: [&str; 6] = [
    "status",
    "--porcelain=v2",
    "--branch",
    "-z",
    "--no-renames",
    "--untracked-files=all",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Added,
    Modified,
    Deleted,
    Untracked,
    Conflicted,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    pub path: PathBuf,
    pub status: Status,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Operation {
    Merge,
    Rebase,
    CherryPick,
    Revert,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Repository {
    pub root: PathBuf,
    pub head: Option<String>,
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: usize,
    pub behind: usize,
    pub has_remote: bool,
    pub operation: Option<Operation>,
    pub conflicts: Vec<Change>,
    pub staged: Vec<Change>,
    pub unstaged: Vec<Change>,
}

impl Operation {
    fn find(git_folder: &Path) -> Option<Self> {
        let marks = [
            ("rebase-merge", Self::Rebase),
            ("rebase-apply", Self::Rebase),
            ("MERGE_HEAD", Self::Merge),
            ("CHERRY_PICK_HEAD", Self::CherryPick),
            ("REVERT_HEAD", Self::Revert),
        ];
        let mut marks = marks.into_iter();
        marks.find_map(|(name, operation)| git_folder.join(name).exists().then_some(operation))
    }

    pub(crate) fn command(self) -> &'static str {
        match self {
            Self::Merge => "merge",
            Self::Rebase => "rebase",
            Self::CherryPick => "cherry-pick",
            Self::Revert => "revert",
        }
    }
}

impl Repository {
    pub fn locate(folder: &Path) -> Option<PathBuf> {
        let root = git::run(folder, &["rev-parse", "--show-toplevel"])?;
        let root = PathBuf::from(read_line(&root));
        Some(root.canonicalize().unwrap_or(root))
    }

    pub fn read(root: &Path) -> Option<Self> {
        let output = git::run(root, &STATUS)?;
        let git_folder = git::run(root, &["rev-parse", "--absolute-git-dir"])?;
        let remotes = git::run(root, &["remote"]).unwrap_or_default();
        let mut repository = Self {
            root: root.to_path_buf(),
            has_remote: !remotes.is_empty(),
            operation: Operation::find(Path::new(&read_line(&git_folder))),
            ..Self::default()
        };
        repository.fill(&String::from_utf8_lossy(&output));
        Some(repository)
    }

    pub(crate) fn locate_shared_git_folder(root: &Path) -> Option<PathBuf> {
        let arguments = ["rev-parse", "--path-format=absolute", "--git-common-dir"];
        let folder = git::run(root, &arguments)?;
        PathBuf::from(read_line(&folder)).canonicalize().ok()
    }

    pub fn name(&self) -> String {
        crate::directory::name(&self.root)
    }

    pub fn has_changes(&self) -> bool {
        self.changes().next().is_some()
    }

    pub fn changes(&self) -> impl Iterator<Item = &Change> {
        let conflicts = self.conflicts.iter();
        conflicts.chain(&self.staged).chain(&self.unstaged)
    }
}

fn read_line(output: &[u8]) -> String {
    let output = String::from_utf8_lossy(output);
    output.trim_end_matches(['\r', '\n']).to_owned()
}
