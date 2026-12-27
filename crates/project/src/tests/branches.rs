use super::{
    commands::{commit, listed, read, repository, run, statuses},
    *,
};

#[test]
fn exchanges_commits_with_a_remote() {
    let (_folder, root) = repository();
    commit(&root, &[("a.txt", "1\n")]);
    let error = Command::Push.run(&root).unwrap_err();
    assert!(error.to_string().contains("no remote"));

    let remote = tempfile::tempdir().unwrap();
    git(&remote, &["init", "--bare", "--initial-branch=main"]);
    let address = remote.path().to_str().unwrap();
    git::execute(&root, &["remote", "add", "origin", address], "").unwrap();
    assert!(read(&root).has_remote && read(&root).upstream.is_none());
    run(&root, &[Command::Push]);
    assert_eq!(read(&root).upstream.as_deref(), Some("origin/main"));

    let (_other_folder, other) = repository();
    git::execute(&other, &["remote", "add", "origin", address], "").unwrap();
    git::execute(&other, &["pull", "--set-upstream", "origin", "main"], "").unwrap();
    commit(&other, &[("b.txt", "1\n")]);
    run(&other, &[Command::Push]);

    commit(&root, &[("c.txt", "1\n")]);
    run(&root, &[Command::Fetch]);
    assert_eq!((read(&root).ahead, read(&root).behind), (1, 1));
    run(&root, &[Command::PullWithRebase]);
    assert_eq!((read(&root).ahead, read(&root).behind), (1, 0));
    run(&root, &[Command::Push]);
    run(&other, &[Command::Pull]);
    assert!(other.join("c.txt").exists());

    run(&other, &[Command::CreateBranch("topic".into())]);
    run(&other, &[Command::Push]);
    run(&root, &[Command::Fetch]);
    let branches = Branch::list(&root).unwrap();
    let mut shown: Vec<_> = branches
        .iter()
        .map(|it| (it.name.as_str(), it.is_remote, it.is_current))
        .collect();
    shown.sort_unstable();
    assert_eq!(
        shown,
        [("main", false, true), ("origin/topic", true, false)]
    );
    run(&root, &[Command::Track("origin/topic".into())]);
    assert_eq!(read(&root).upstream.as_deref(), Some("origin/topic"));
}

#[test]
fn merges_branches_and_leaves_conflicts() {
    let (_folder, root) = repository();
    commit(&root, &[("a.txt", "1\n")]);
    run(&root, &[Command::CreateBranch("topic".into())]);
    commit(&root, &[("a.txt", "topic\n")]);
    run(&root, &[Command::Switch("main".into())]);
    run(&root, &[Command::CreateBranch("easy".into())]);
    commit(&root, &[("b.txt", "1\n")]);
    run(&root, &[Command::Switch("main".into())]);
    run(&root, &[Command::Merge("easy".into())]);
    run(&root, &[Command::DeleteBranch("easy".into())]);
    assert!(root.join("b.txt").exists());
    assert!(Command::DeleteBranch("topic".into()).run(&root).is_err());

    commit(&root, &[("a.txt", "main\n")]);
    let start = read(&root).head.unwrap();
    let conflict = [listed("a.txt", Status::Conflicted)];
    for (command, operation) in [
        (Command::Merge("topic".into()), Operation::Merge),
        (Command::Rebase("topic".into()), Operation::Rebase),
    ] {
        assert!(command.run(&root).is_err());
        assert_eq!(read(&root).operation, Some(operation));
        assert_eq!(statuses(&read(&root).conflicts), conflict);
        run(&root, &[Command::Abort(operation)]);
        assert_eq!(read(&root).operation, None);

        assert!(command.run(&root).is_err());
        fs::write(root.join("a.txt"), format!("{operation:?}\n")).unwrap();
        run(
            &root,
            &[
                Command::Stage(vec![root.join("a.txt")]),
                Command::Continue(operation),
            ],
        );
        assert!(read(&root).operation.is_none() && !read(&root).has_changes());
        git::execute(&root, &["reset", "--hard", &start], "").unwrap();
    }
}
