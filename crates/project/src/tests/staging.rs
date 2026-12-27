use super::{
    commands::{commit, read, repository, statuses},
    *,
};

fn diff(path: &Path) -> FileDiff {
    FileDiff::read(path, Whitespace::Compared).unwrap()
}

fn staged_text(root: &Path, name: &str) -> String {
    git::execute(root, &["cat-file", "blob", &format!(":{name}")], "").unwrap()
}

#[test]
fn stages_and_unstages_single_changes() {
    let (_folder, root) = repository();
    let path = root.join("a.txt");
    let cases = [
        (
            "1\n2\n3\n4\n5\n",
            "0\n1\ntwo\n3\n5\nend",
            [
                "0\n1\n2\n3\n4\n5\n",
                "1\ntwo\n3\n4\n5\n",
                "1\n2\n3\n5\n",
                "1\n2\n3\n4\n5\nend",
            ],
        ),
        (
            "1\r\n2\r\n3\r\n4\r\n5",
            "0\r\n1\r\ntwo\r\n3\r\n5\r\nend\r\n",
            [
                "0\r\n1\r\n2\r\n3\r\n4\r\n5",
                "1\r\ntwo\r\n3\r\n4\r\n5",
                "1\r\n2\r\n3\r\n5",
                "1\r\n2\r\n3\r\n4\r\n5\r\nend\r\n",
            ],
        ),
    ];
    for (committed, edited, expected) in cases {
        commit(&root, &[("a.txt", committed)]);
        fs::write(&path, edited).unwrap();
        let diff = diff(&path);
        for (index, expected) in expected.into_iter().enumerate() {
            stage_change(&diff, index).unwrap();
            assert_eq!(staged_text(&root, "a.txt"), expected);
            assert!(stage_change(&diff, index).is_err());
            unstage_change(&diff, index).unwrap();
            assert_eq!(staged_text(&root, "a.txt"), committed);
            assert!(unstage_change(&diff, index).is_err());
        }
        for index in [2, 0, 3, 1] {
            stage_change(&diff, index).unwrap();
        }
        assert_eq!(staged_text(&root, "a.txt"), edited);
        assert_eq!(fs::read_to_string(&path).unwrap(), edited);
        assert!(read(&root).unstaged.is_empty());
    }
}

#[test]
fn stages_new_and_deleted_files_whole() {
    let (_folder, root) = repository();
    commit(&root, &[("a.txt", "1\n")]);
    fs::remove_file(root.join("a.txt")).unwrap();
    fs::write(root.join("new.txt"), "1\n").unwrap();
    for name in ["a.txt", "new.txt"] {
        let diff = diff(&root.join(name));
        stage_change(&diff, 0).unwrap();
        assert_eq!(read(&root).staged.len(), 1);
        unstage_change(&diff, 0).unwrap();
        assert!(read(&root).staged.is_empty());
    }
}

#[test]
fn discards_files_and_brings_them_back() {
    let (_folder, root) = repository();
    let text = |name: &str| fs::read_to_string(root.join(name)).ok();
    let committed = [("deleted.txt", "1\n"), ("edited.txt", "1\n")];
    commit(&root, &committed);
    fs::write(root.join("edited.txt"), "staged\n").unwrap();
    Command::StageAll.run(&root).unwrap();
    fs::write(root.join("edited.txt"), "2\n").unwrap();
    fs::remove_file(root.join("deleted.txt")).unwrap();
    fs::create_dir(root.join("folder")).unwrap();
    fs::write(root.join("folder/new.txt"), "new\n").unwrap();

    let changes = read(&root).unstaged;
    assert_eq!(changes.len(), 3);
    let discard = Discard::apply(&root, &changes).unwrap();
    assert_eq!(discard.count(), 3);
    assert!(read(&root).unstaged.is_empty());
    assert_eq!(text("edited.txt").as_deref(), Some("staged\n"));
    assert_eq!(text("deleted.txt").as_deref(), Some("1\n"));
    assert_eq!(text("folder/new.txt"), None);

    fs::write(root.join("edited.txt"), "newer than that\n").unwrap();
    assert!(discard.undo().is_err());
    assert_eq!(text("edited.txt").as_deref(), Some("newer than that\n"));
    assert_eq!(text("folder/new.txt"), None);

    let discard = Discard::apply(&root, &read(&root).unstaged).unwrap();
    discard.undo().unwrap();
    assert_eq!(text("edited.txt").as_deref(), Some("newer than that\n"));

    fs::write(root.join("folder/new.txt"), "new\n").unwrap();
    fs::remove_file(root.join("deleted.txt")).unwrap();
    let discard = Discard::apply(&root, &read(&root).unstaged).unwrap();
    discard.undo().unwrap();
    assert_eq!(text("folder/new.txt").as_deref(), Some("new\n"));
    assert_eq!(statuses(&read(&root).unstaged).len(), 3);
}

#[test]
fn keeps_files_when_a_discard_fails() {
    let (_folder, root) = repository();
    commit(&root, &[("a.txt", "1\n")]);
    fs::write(root.join("a.txt"), "2\n").unwrap();
    let mut changes = read(&root).unstaged;
    changes.push(Change {
        path: root.join("missing.txt"),
        status: Status::Modified,
    });
    assert!(Discard::apply(&root, &changes).is_err());
    assert_eq!(fs::read_to_string(root.join("a.txt")).unwrap(), "2\n");
}
