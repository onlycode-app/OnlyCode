use std::{io, path::Path};

use project::{Branch, Command, Stash};

use super::Item;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    Switch,
    Merge,
    Rebase,
    Delete,
    PopStash,
    DropStash,
}

impl Purpose {
    pub fn title(self) -> &'static str {
        match self {
            Self::Switch => "Switch to a branch, or name a new one",
            Self::Merge => "Merge a branch into the current one",
            Self::Rebase => "Rebase the current branch onto",
            Self::Delete => "Delete a merged branch",
            Self::PopStash => "Restore a stash and remove it",
            Self::DropStash => "Delete a stash",
        }
    }

    pub fn load(self, root: &Path) -> io::Result<Vec<Item>> {
        if matches!(self, Self::PopStash | Self::DropStash) {
            let stashes = Stash::list(root)?.into_iter();
            return Ok(stashes.map(|stash| self.stash_item(stash)).collect());
        }
        let branches = Branch::list(root)?.into_iter();
        let others = branches.filter(|branch| !branch.is_current);
        Ok(others
            .filter_map(|branch| self.branch_item(branch))
            .collect())
    }

    pub fn create(self, typed: &str) -> Option<Item> {
        let name = typed.split_whitespace().collect::<Vec<_>>().join("-");
        (self == Self::Switch && !name.is_empty()).then(|| Item {
            label: name.clone(),
            detail: "Create branch",
            command: Command::CreateBranch(name),
        })
    }

    fn branch_item(self, branch: Branch) -> Option<Item> {
        let name = branch.name.clone();
        let command = match self {
            Self::Switch if branch.is_remote => Command::Track(name),
            Self::Switch => Command::Switch(name),
            Self::Merge => Command::Merge(name),
            Self::Rebase => Command::Rebase(name),
            Self::Delete if !branch.is_remote => Command::DeleteBranch(name),
            Self::Delete | Self::PopStash | Self::DropStash => return None,
        };
        Some(Item {
            label: branch.name,
            detail: if branch.is_remote { "Remote" } else { "" },
            command,
        })
    }

    fn stash_item(self, stash: Stash) -> Item {
        Item {
            label: format!("{} {}", stash.name, stash.title),
            detail: "",
            command: if self == Self::DropStash {
                Command::DropStash(stash.name)
            } else {
                Command::PopStash(stash.name)
            },
        }
    }
}
