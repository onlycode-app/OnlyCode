use std::{
    collections::HashSet,
    path::{Path, PathBuf},
};

use project::{Change, Repository};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    Conflicts,
    Staged,
    Changes,
}

#[derive(Clone)]
pub enum Row {
    Repository {
        root: PathBuf,
        name: String,
        branch: Option<String>,
    },
    Group {
        root: PathBuf,
        group: Group,
        changes: Vec<Change>,
        is_open: bool,
    },
    File {
        root: PathBuf,
        group: Group,
        change: Change,
        index: usize,
    },
}

impl Group {
    const ALL: [Self; 3] = [Self::Conflicts, Self::Staged, Self::Changes];

    pub fn title(self) -> &'static str {
        match self {
            Self::Conflicts => "Merge Changes",
            Self::Staged => "Staged Changes",
            Self::Changes => "Changes",
        }
    }

    fn changes(self, repository: &Repository) -> &[Change] {
        match self {
            Self::Conflicts => &repository.conflicts,
            Self::Staged => &repository.staged,
            Self::Changes => &repository.unstaged,
        }
    }
}

impl Row {
    pub fn is_file(&self, path: &Path) -> bool {
        matches!(self, Self::File { change, .. } if change.path == path)
    }
}

pub fn arrange(repositories: &[Repository], collapsed: &HashSet<(PathBuf, Group)>) -> Vec<Row> {
    let mut rows = Vec::new();
    let mut index = 0;
    for repository in repositories {
        let root = &repository.root;
        if repositories.len() > 1 {
            rows.push(Row::Repository {
                root: root.clone(),
                name: repository.name(),
                branch: repository.branch.clone(),
            });
        }
        for group in Group::ALL {
            let changes = group.changes(repository);
            if changes.is_empty() {
                continue;
            }
            let is_open = !collapsed.contains(&(root.clone(), group));
            rows.push(Row::Group {
                root: root.clone(),
                group,
                changes: changes.to_vec(),
                is_open,
            });
            for change in changes.iter().filter(|_| is_open) {
                rows.push(Row::File {
                    root: root.clone(),
                    group,
                    change: change.clone(),
                    index,
                });
                index += 1;
            }
        }
    }
    rows
}
