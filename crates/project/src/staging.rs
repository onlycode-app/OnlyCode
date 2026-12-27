use std::{io, ops::Range, path::Path};

use crate::{
    Command, FileDiff, Hunk, Repository, Whitespace,
    command::relative,
    diff::{compare_lines, read_sides},
    git,
};

struct Staged {
    mode: String,
    text: String,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Ending {
    Open,
    Closed,
}

struct Edit<'a> {
    lines: Range<usize>,
    replacement: &'a [String],
    ending: Option<Ending>,
}

pub fn stage_change(diff: &FileDiff, index: usize) -> io::Result<()> {
    let hunk = diff.hunks.get(index).ok_or_else(cannot_find)?;
    let root = locate(&diff.path)?;
    if is_whole_file(diff) {
        return Command::Stage(vec![diff.path.clone()]).run(&root);
    }
    let staged = Staged::read(&root, &diff.path)?;
    let (_, new) = read_sides(&diff.path)?;
    let edit = Edit {
        lines: find_place(diff, hunk, &staged.lines())?,
        replacement: &diff.new[hunk.new.lines.clone()],
        ending: (hunk.new.lines.end == diff.new.len()).then(|| Ending::of(&new)),
    };
    staged.write(&root, &diff.path, &edit)
}

pub fn unstage_change(diff: &FileDiff, index: usize) -> io::Result<()> {
    let hunk = diff.hunks.get(index).ok_or_else(cannot_find)?;
    let root = locate(&diff.path)?;
    if is_whole_file(diff) {
        return Command::Unstage(vec![diff.path.clone()]).run(&root);
    }
    let staged = Staged::read(&root, &diff.path)?;
    let (old, _) = read_sides(&diff.path)?;
    let edit = Edit {
        lines: find_staged(diff, hunk, &staged.lines())?,
        replacement: &diff.old[hunk.old.lines.clone()],
        ending: (hunk.old.lines.end == diff.old.len())
            .then(|| Ending::of(&old.unwrap_or_default())),
    };
    staged.write(&root, &diff.path, &edit)
}

impl Ending {
    fn of(text: &str) -> Self {
        if text.ends_with('\n') {
            Self::Closed
        } else {
            Self::Open
        }
    }
}

impl Staged {
    fn read(root: &Path, path: &Path) -> io::Result<Self> {
        let name = relative(root, path).ok_or_else(cannot_find)?;
        let entry = git::execute(
            root,
            &["--literal-pathspecs", "ls-files", "--stage", "--", &name],
            "",
        )?;
        let mode = entry.split(' ').next().filter(|mode| !mode.is_empty());
        let mode = mode.ok_or_else(|| io::Error::other("This file is not staged."))?;
        Ok(Self {
            mode: mode.to_owned(),
            text: git::execute(root, &["cat-file", "--filters", &format!(":{name}")], "")?,
        })
    }

    fn lines(&self) -> Vec<String> {
        self.text.lines().map(str::to_owned).collect()
    }

    fn write(&self, root: &Path, path: &Path, edit: &Edit) -> io::Result<()> {
        let name = relative(root, path).ok_or_else(cannot_find)?;
        let store = ["hash-object", "-w", "--stdin", "--path", &name];
        let id = git::execute(root, &store, &self.apply(edit))?;
        let entry = format!("{},{},{name}", self.mode, id.trim());
        git::execute(root, &["update-index", "--cacheinfo", &entry], "").map(drop)
    }

    fn apply(&self, edit: &Edit) -> String {
        let ending = if self.text.contains("\r\n") {
            "\r\n"
        } else {
            "\n"
        };
        let lines: Vec<_> = self.text.split_inclusive('\n').collect();
        let mut text = lines[..edit.lines.start].concat();
        if !text.is_empty() && !text.ends_with('\n') && !edit.replacement.is_empty() {
            text.push_str(ending);
        }
        for line in edit.replacement {
            text.push_str(line);
            text.push_str(ending);
        }
        let following = &lines[edit.lines.end..];
        if following.is_empty() && edit.ending == Some(Ending::Open) {
            text.truncate(text.trim_end_matches(['\r', '\n']).len());
        }
        text + &following.concat()
    }
}

fn find_place(diff: &FileDiff, hunk: &Hunk, staged: &[String]) -> io::Result<Range<usize>> {
    let old = &hunk.old.lines;
    let mut lines = old.clone();
    for other in compare_lines(&diff.old, staged, Whitespace::Compared) {
        if other.old.lines.end < old.start {
            lines.start = lines.start + other.new.lines.len() - other.old.lines.len();
            lines.end = lines.end + other.new.lines.len() - other.old.lines.len();
        } else if other.old.lines.start <= old.end {
            let message = "This change is already staged, or overlaps a staged change.";
            return Err(io::Error::other(message));
        }
    }
    Ok(lines)
}

fn find_staged(diff: &FileDiff, hunk: &Hunk, staged: &[String]) -> io::Result<Range<usize>> {
    let changed = &diff.new[hunk.new.lines.clone()];
    let mut others = compare_lines(&diff.old, staged, Whitespace::Compared).into_iter();
    let same = others.find(|other| {
        other.old.lines == hunk.old.lines && &staged[other.new.lines.clone()] == changed
    });
    let same = same.ok_or_else(|| io::Error::other("This change is not staged."))?;
    Ok(same.new.lines)
}

fn is_whole_file(diff: &FileDiff) -> bool {
    diff.is_new || !diff.path.exists()
}

fn locate(path: &Path) -> io::Result<std::path::PathBuf> {
    let mut folders = path.ancestors().skip(1);
    let folder = folders.find(|folder| folder.is_dir());
    folder
        .and_then(Repository::locate)
        .ok_or_else(|| io::Error::other("This file is not in a git repository."))
}

fn cannot_find() -> io::Error {
    io::Error::other("This change cannot be found.")
}
