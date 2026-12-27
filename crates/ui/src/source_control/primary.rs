use project::{Command, Repository};

use super::{
    choice::{Choice, CommitKind, sync},
    menus::operation_name,
};

pub struct Primary {
    pub label: String,
    pub choice: Option<Choice>,
}

impl Primary {
    pub fn find(repository: &Repository, has_message: bool) -> Self {
        if let Some(operation) = repository.operation.filter(|_| !has_message) {
            let label = format!("Continue {}", operation_name(operation));
            return Self::new(label, Choice::Run(vec![Command::Continue(operation)]));
        }
        if repository.has_changes() || repository.operation.is_some() {
            let label = if repository.staged.is_empty() {
                "Commit All"
            } else {
                "Commit"
            };
            return Self::new(label.into(), Choice::Commit(CommitKind::Commit));
        }
        Self::find_remote(repository).unwrap_or(Self {
            label: "Commit".into(),
            choice: None,
        })
    }

    fn new(label: String, choice: Choice) -> Self {
        Self {
            label,
            choice: Some(choice),
        }
    }

    fn find_remote(repository: &Repository) -> Option<Self> {
        let (ahead, behind) = (repository.ahead, repository.behind);
        if repository.upstream.is_some() {
            let counts = [(behind, "↓"), (ahead, "↑")];
            let counts = counts.iter().filter(|(count, _)| *count > 0);
            let counts: String = counts
                .map(|(count, arrow)| format!(" {count}{arrow}"))
                .collect();
            let label = format!("Sync Changes{counts}");
            return (!counts.is_empty()).then(|| Self::new(label, Choice::Run(sync(repository))));
        }
        let can_publish =
            repository.has_remote && repository.branch.is_some() && repository.head.is_some();
        can_publish.then(|| Self::new("Publish Branch".into(), Choice::Run(vec![Command::Push])))
    }
}
