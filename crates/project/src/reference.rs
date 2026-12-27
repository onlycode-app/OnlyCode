use std::{io, path::Path};

use crate::git;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Branch {
    pub name: String,
    pub is_remote: bool,
    pub is_current: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stash {
    pub name: String,
    pub title: String,
}

impl Branch {
    pub fn list(root: &Path) -> io::Result<Vec<Self>> {
        let output = git::execute(
            root,
            &[
                "for-each-ref",
                "--sort=-committerdate",
                "--format=%(HEAD)%(refname)",
                "refs/heads",
                "refs/remotes",
            ],
            "",
        )?;
        let all: Vec<_> = output.lines().filter_map(Self::parse).collect();
        let (remote, mut branches): (Vec<_>, Vec<_>) = all.into_iter().partition(|it| it.is_remote);
        let missing = remote.into_iter().filter(|it| {
            let name = it.name.split_once('/').map_or("", |(_, name)| name);
            name != "HEAD" && branches.iter().all(|local| local.name != name)
        });
        let missing: Vec<_> = missing.collect();
        branches.extend(missing);
        Ok(branches)
    }

    fn parse(line: &str) -> Option<Self> {
        let is_current = line.starts_with('*');
        let name = line.get(1..)?;
        let local = name.strip_prefix("refs/heads/");
        let shown = local.or_else(|| name.strip_prefix("refs/remotes/"))?;
        Some(Self {
            name: shown.to_owned(),
            is_remote: local.is_none(),
            is_current,
        })
    }
}

impl Stash {
    pub fn list(root: &Path) -> io::Result<Vec<Self>> {
        let output = git::execute(root, &["stash", "list", "--format=%gd%x00%gs"], "")?;
        let stashes = output.lines().filter_map(|line| line.split_once('\0'));
        Ok(stashes
            .map(|(name, title)| Self {
                name: name.to_owned(),
                title: title.to_owned(),
            })
            .collect())
    }
}
