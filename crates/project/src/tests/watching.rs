use std::{sync::mpsc, time::Duration};

use super::{commands::*, *};
use crate::watcher::find_watched;

#[test]
fn watches_the_whole_repository_and_its_git_folder() {
    let (folder, root) = repository();
    fs::create_dir_all(root.join("src")).unwrap();
    commit(
        &root,
        &[(
            "src/a.txt",
            "1
",
        )],
    );
    let source = root.join("src");
    let expected = std::slice::from_ref(&root);
    assert_eq!(find_watched(&[source, root.clone()]), expected);

    let other = tempfile::tempdir().unwrap();
    let worktree = other.path().canonicalize().unwrap().join("worktree");
    let name = worktree.to_str().unwrap();
    git(&folder, &["worktree", "add", name]);
    let mut expected = [root.join(".git"), worktree.clone()];
    expected.sort();
    assert_eq!(find_watched(&[worktree]), expected);
}

#[test]
fn signals_when_a_file_changes() {
    let folder = sample_folder();
    let root = folder.path().canonicalize().unwrap();
    let (sender, signals) = mpsc::channel();
    let _watcher = Watcher::new(std::slice::from_ref(&root), move || {
        sender.send(()).ok();
    })
    .unwrap();
    fs::write(root.join("src/ui/mod.rs"), "new").unwrap();
    assert!(signals.recv_timeout(Duration::from_secs(10)).is_ok());
}
