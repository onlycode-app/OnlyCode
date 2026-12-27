use project::{Change, Command, Operation, Repository, Status};

use super::{
    choice::{Choice, CommitKind, Item, sync},
    rows::Group,
};
use crate::picker::Purpose;

fn item(label: &str, choice: Choice) -> Item {
    (label.to_owned(), choice)
}

fn run(label: &str, command: Command) -> Item {
    item(label, Choice::Run(vec![command]))
}

pub fn operation_name(operation: Operation) -> &'static str {
    match operation {
        Operation::Merge => "Merge",
        Operation::Rebase => "Rebase",
        Operation::CherryPick => "Cherry-Pick",
        Operation::Revert => "Revert",
    }
}

pub fn for_commit() -> Vec<Vec<Item>> {
    vec![vec![
        item("Commit", Choice::Commit(CommitKind::Commit)),
        item("Commit and Push", Choice::Commit(CommitKind::CommitAndPush)),
        item("Commit and Sync", Choice::Commit(CommitKind::CommitAndSync)),
        item("Amend Last Commit", Choice::Commit(CommitKind::Amend)),
    ]]
}

pub fn for_repository(repository: &Repository) -> Vec<Vec<Item>> {
    let operation = repository.operation.map(|operation| {
        let name = operation_name(operation);
        vec![
            run(&format!("Continue {name}"), Command::Continue(operation)),
            run(&format!("Abort {name}"), Command::Abort(operation)),
        ]
    });
    let remote = vec![
        run("Pull", Command::Pull),
        run("Pull with Rebase", Command::PullWithRebase),
        run("Push", Command::Push),
        item("Sync", Choice::Run(sync(repository))),
        run("Fetch", Command::Fetch),
    ];
    let branches = vec![
        item("Switch or Create Branch…", Choice::Pick(Purpose::Switch)),
        item("Merge Branch…", Choice::Pick(Purpose::Merge)),
        item("Rebase onto Branch…", Choice::Pick(Purpose::Rebase)),
        item("Delete Branch…", Choice::Pick(Purpose::Delete)),
    ];
    let history = vec![run("Undo Last Commit", Command::UndoCommit)];
    vec![
        operation.unwrap_or_default(),
        if repository.has_remote {
            remote
        } else {
            Vec::new()
        },
        branches,
        for_all_files(repository),
        if repository.head.is_some() {
            history
        } else {
            Vec::new()
        },
        for_stashes(repository),
    ]
}

fn for_all_files(repository: &Repository) -> Vec<Item> {
    let mut items = Vec::new();
    if !repository.unstaged.is_empty() {
        items.push(run("Stage All Changes", stage(&repository.unstaged)));
    }
    if !repository.staged.is_empty() {
        items.push(run("Unstage All Changes", unstage(&repository.staged)));
    }
    if !repository.unstaged.is_empty() {
        let discard = Choice::Discard(repository.unstaged.clone());
        items.push(item("Discard All Changes", discard));
    }
    items
}

fn for_stashes(repository: &Repository) -> Vec<Item> {
    let mut items = Vec::new();
    if repository.has_changes() && repository.head.is_some() {
        items.push(run("Stash All Changes", Command::Stash));
    }
    items.push(item("Pop Stash…", Choice::Pick(Purpose::PopStash)));
    items.push(item("Drop Stash…", Choice::Pick(Purpose::DropStash)));
    items
}

pub fn for_file(group: Group, change: &Change) -> Vec<Vec<Item>> {
    let mut opening = Vec::new();
    if change.status != Status::Deleted {
        opening.push(item("Open File", Choice::OpenFile(change.path.clone())));
    }
    let actions = for_changes(group, std::slice::from_ref(change));
    let mut git: Vec<_> = actions
        .into_iter()
        .map(|(label, choice)| item(label, choice))
        .collect();
    if change.status == Status::Untracked {
        git.push(run(
            "Add to .gitignore",
            Command::Ignore(change.path.clone()),
        ));
    }
    let system = vec![
        item("Copy Path", Choice::CopyPath(change.path.clone())),
        item("Show in File Manager", Choice::Reveal(change.path.clone())),
    ];
    vec![opening, git, system]
}

pub fn for_changes(group: Group, changes: &[Change]) -> Vec<(&'static str, Choice)> {
    match group {
        Group::Conflicts => vec![("Stage", Choice::Run(vec![stage(changes)]))],
        Group::Staged => vec![("Unstage", Choice::Run(vec![unstage(changes)]))],
        Group::Changes => vec![
            ("Discard", Choice::Discard(changes.to_vec())),
            ("Stage", Choice::Run(vec![stage(changes)])),
        ],
    }
}

fn stage(changes: &[Change]) -> Command {
    Command::Stage(changes.iter().map(|it| it.path.clone()).collect())
}

fn unstage(changes: &[Change]) -> Command {
    Command::Unstage(changes.iter().map(|it| it.path.clone()).collect())
}
