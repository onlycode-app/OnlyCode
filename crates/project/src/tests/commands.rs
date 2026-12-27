use super::*;

pub fn repository() -> (TempDir, PathBuf) {
    let folder = tempfile::tempdir().unwrap();
    git(&folder, &["init", "--initial-branch=main"]);
    for setting in [
        ["user.name", "a"],
        ["user.email", "a"],
        ["commit.gpgsign", "false"],
        ["core.autocrlf", "false"],
        ["pull.rebase", "false"],
    ] {
        git(&folder, &["config", setting[0], setting[1]]);
    }
    let root = Repository::locate(folder.path()).unwrap();
    (folder, root)
}

pub fn commit(root: &Path, files: &[(&str, &str)]) {
    for (file, text) in files {
        fs::write(root.join(file), text).unwrap();
    }
    run(root, &[Command::StageAll, Command::Commit("saved".into())]);
}

pub fn run(root: &Path, commands: &[Command]) {
    for command in commands {
        command.run(root).unwrap();
    }
}

pub fn read(root: &Path) -> Repository {
    Repository::read(root).unwrap()
}

pub fn statuses(changes: &[Change]) -> Vec<(String, Status)> {
    let changes = changes.iter();
    changes
        .map(|it| (directory::name(&it.path), it.status))
        .collect()
}

pub fn listed(name: &str, status: Status) -> (String, Status) {
    (name.to_owned(), status)
}

#[test]
fn stages_and_commits_files() {
    let (_folder, root) = repository();
    fs::write(root.join("a b.txt"), "1\n").unwrap();
    fs::write(root.join("*.txt"), "1\n").unwrap();
    let state = read(&root);
    assert_eq!(
        (state.branch.as_deref(), &state.head),
        (Some("main"), &None)
    );
    let untracked = [
        listed("*.txt", Status::Untracked),
        listed("a b.txt", Status::Untracked),
    ];
    assert_eq!(statuses(&state.unstaged), untracked);

    let star = vec![root.join("*.txt")];
    run(&root, &[Command::Stage(star.clone())]);
    assert_eq!(
        statuses(&read(&root).staged),
        [listed("*.txt", Status::Added)]
    );
    assert_eq!(read(&root).unstaged.len(), 1);
    run(&root, &[Command::Unstage(star)]);
    assert_eq!(statuses(&read(&root).unstaged), untracked);

    commit(&root, &[]);
    assert!(!read(&root).has_changes());
    fs::remove_file(root.join("a b.txt")).unwrap();
    fs::write(root.join("*.txt"), "2\n").unwrap();
    run(&root, &[Command::Stage(vec![root.join("a b.txt")])]);
    let state = read(&root);
    assert_eq!(
        statuses(&state.staged),
        [listed("a b.txt", Status::Deleted)]
    );
    assert_eq!(
        statuses(&state.unstaged),
        [listed("*.txt", Status::Modified)]
    );

    run(&root, &[Command::Commit("title\n\nbody".into())]);
    assert_eq!(last_message(&root).unwrap(), "title\n\nbody");
    run(&root, &[Command::Amend("better".into())]);
    run(&root, &[Command::StageAll, Command::Amend(String::new())]);
    assert_eq!(last_message(&root).unwrap(), "better");
    assert!(!read(&root).has_changes());
    run(&root, &[Command::UndoCommit]);
    assert_eq!(last_message(&root).unwrap(), "saved");
    assert_eq!(read(&root).staged.len(), 2);
    run(&root, &[Command::UndoCommit]);
    assert_eq!(read(&root).head, None);

    let error = Command::Switch("missing".into()).run(&root).unwrap_err();
    assert!(error.to_string().starts_with("invalid reference"));
}

#[test]
fn sets_changes_aside() {
    let folder = tempfile::tempdir().unwrap();
    run(folder.path(), &[Command::Initialize]);
    assert!(Repository::locate(folder.path()).is_some());

    let (_folder, root) = repository();
    commit(&root, &[("a.txt", "1\n"), (".gitignore", "x")]);
    fs::write(root.join("a.txt"), "2\n").unwrap();
    fs::write(root.join("[new] b.txt"), "1\n").unwrap();
    run(&root, &[Command::Stash]);
    assert!(!read(&root).has_changes());
    let stashes = Stash::list(&root).unwrap();
    assert_eq!(stashes.len(), 1);
    assert!(stashes[0].title.contains("main"));
    run(&root, &[Command::PopStash(stashes[0].name.clone())]);
    assert_eq!(read(&root).unstaged.len(), 2);

    run(&root, &[Command::Ignore(root.join("[new] b.txt"))]);
    let changed = [
        listed(".gitignore", Status::Modified),
        listed("a.txt", Status::Modified),
    ];
    assert_eq!(statuses(&read(&root).unstaged), changed);
    run(&root, &[Command::Stash]);
    run(&root, &[Command::DropStash("stash@{0}".into())]);
    assert!(Stash::list(&root).unwrap().is_empty());
}
