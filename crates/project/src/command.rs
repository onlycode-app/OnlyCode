use std::{
    fs, io,
    path::{Path, PathBuf},
};

use crate::{Operation, git};

const FROM_INPUT: [&str; 2] = ["--pathspec-from-file=-", "--pathspec-file-nul"];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    Initialize,
    Stage(Vec<PathBuf>),
    StageAll,
    Unstage(Vec<PathBuf>),
    Commit(String),
    Amend(String),
    UndoCommit,
    Fetch,
    Pull,
    PullWithRebase,
    Push,
    Switch(String),
    Track(String),
    CreateBranch(String),
    DeleteBranch(String),
    Merge(String),
    Rebase(String),
    Stash,
    PopStash(String),
    DropStash(String),
    Ignore(PathBuf),
    Continue(Operation),
    Abort(Operation),
}

impl Command {
    pub fn run(&self, root: &Path) -> io::Result<()> {
        let git = |arguments: &[&str]| git::execute(root, arguments, "").map(drop);
        match self {
            Self::Initialize => git(&["init"]),
            Self::Stage(paths) => run_on(root, &["add", "--all"], paths),
            Self::StageAll => git(&["add", "--all"]),
            Self::Unstage(paths) => run_on(root, &["reset", "--quiet"], paths),
            Self::Commit(message) => git::execute(root, &["commit", "--file=-"], message).map(drop),
            Self::Amend(message) if message.is_empty() => git(&["commit", "--amend", "--no-edit"]),
            Self::Amend(message) => {
                git::execute(root, &["commit", "--amend", "--file=-"], message).map(drop)
            }
            Self::UndoCommit => undo_commit(root),
            Self::Fetch => git(&["fetch", "--all", "--prune"]),
            Self::Pull => git(&["pull"]),
            Self::PullWithRebase => git(&["pull", "--rebase"]),
            Self::Push => push(root),
            Self::Switch(branch) => git(&["switch", branch]),
            Self::Track(branch) => git(&["switch", "--track", branch]),
            Self::CreateBranch(branch) => git(&["switch", "--create", branch]),
            Self::DeleteBranch(branch) => git(&["branch", "--delete", branch]),
            Self::Merge(branch) => git(&["merge", "--no-edit", branch]),
            Self::Rebase(branch) => git(&["rebase", branch]),
            Self::Stash => git(&["stash", "push", "--include-untracked"]),
            Self::PopStash(name) => git(&["stash", "pop", name]),
            Self::DropStash(name) => git(&["stash", "drop", name]),
            Self::Ignore(path) => ignore(root, path),
            Self::Continue(operation) => git(&[operation.command(), "--continue"]),
            Self::Abort(operation) => git(&[operation.command(), "--abort"]),
        }
    }
}

pub fn last_message(root: &Path) -> io::Result<String> {
    let message = git::execute(root, &["log", "-1", "--format=%B"], "")?;
    Ok(message.trim().to_owned())
}

pub fn run_on(root: &Path, arguments: &[&str], paths: &[PathBuf]) -> io::Result<()> {
    let arguments = [&["--literal-pathspecs"], arguments, &FROM_INPUT].concat();
    let paths = paths.iter().filter_map(|path| relative(root, path));
    let paths: Vec<_> = paths.collect();
    if paths.is_empty() {
        return Ok(());
    }
    git::execute(root, &arguments, &paths.join("\0")).map(drop)
}

pub fn relative(root: &Path, path: &Path) -> Option<String> {
    let path = path.strip_prefix(root).ok()?.to_string_lossy();
    Some(if cfg!(windows) {
        path.replace('\\', "/")
    } else {
        path.into_owned()
    })
}

fn undo_commit(root: &Path) -> io::Result<()> {
    let has_parent = git::run(root, &["rev-parse", "--verify", "--quiet", "HEAD~"]).is_some();
    let arguments: &[&str] = if has_parent {
        &["reset", "--soft", "HEAD~"]
    } else {
        &["update-ref", "-d", "HEAD"]
    };
    git::execute(root, arguments, "").map(drop)
}

fn push(root: &Path) -> io::Result<()> {
    let upstream = ["rev-parse", "--verify", "--quiet", "@{upstream}"];
    if git::run(root, &upstream).is_some() {
        return git::execute(root, &["push"], "").map(drop);
    }
    let remotes = git::execute(root, &["remote"], "")?;
    let remote = remotes.lines().find(|name| *name == "origin");
    let remote = remote
        .or_else(|| remotes.lines().next())
        .ok_or_else(|| io::Error::other("This repository has no remote to push to."))?;
    git::execute(root, &["push", "--set-upstream", remote, "HEAD"], "").map(drop)
}

fn ignore(root: &Path, path: &Path) -> io::Result<()> {
    let Some(path) = relative(root, path) else {
        return Ok(());
    };
    let file = root.join(".gitignore");
    let mut rules = match fs::read_to_string(&file) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => String::new(),
        rules => rules?,
    };
    if !rules.is_empty() && !rules.ends_with('\n') {
        rules.push('\n');
    }
    rules.push('/');
    for character in path.chars() {
        if "\\*?[ ".contains(character) {
            rules.push('\\');
        }
        rules.push(character);
    }
    rules.push('\n');
    fs::write(file, rules)
}
