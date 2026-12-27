use project::Command as GitCommand;

use super::*;

const LONG_NAME: &str = "feature/a-very-long-branch-name-that-never-fits-in-the-panel";

#[gpui::test]
fn switches_branches_and_restores_stashes(cx: &mut TestAppContext) {
    let (folder, mut window) = open_repository(cx);
    let cx = &mut window;
    let title = cx.debug_bounds("title-Git").unwrap();
    git(&folder, &["branch", "-M", LONG_NAME]);
    refresh_changes(cx);
    assert_eq!(cx.debug_bounds("title-Git").unwrap(), title);
    let branch = cx.debug_bounds("branch").unwrap();
    let more = cx.debug_bounds("source-control-more").unwrap();
    let panel = cx.debug_bounds("changes").unwrap();
    assert_eq!(branch.size.height, more.size.height);
    assert_eq!(branch.top(), more.top());
    assert_eq!(branch.left() - title.right(), px(8.));
    assert!(more.left() == branch.right() && more.right() <= panel.right());
    git(&folder, &["branch", "-M", "main"]);
    refresh_changes(cx);
    choose_in("source-control-more", "choice-Stash All Changes", cx);
    assert!(is_shown("no-changes", cx));
    press("branch", cx);
    draw(cx);
    cx.simulate_input("new topic");
    draw(cx);
    assert!(is_shown("pick-new-topic", cx));
    keys("enter", cx);
    assert!(is_shown("branch-new-topic", cx) && !is_shown("picker", cx));

    git(&folder, &["branch", "other"]);
    press("branch", cx);
    draw(cx);
    assert!(is_shown("pick-main", cx) && is_shown("pick-other", cx));
    keys("escape", cx);
    assert!(!is_shown("picker", cx));
    press("branch", cx);
    draw(cx);
    cx.simulate_input("other");
    keys("down down up enter", cx);
    assert!(is_shown("branch-other", cx));

    choose_in("source-control-more", "choice-Pop Stash…", cx);
    keys("enter", cx);
    assert!(is_shown("group-Changes-3", cx));
}

#[gpui::test]
fn publishes_and_synchronizes(cx: &mut TestAppContext) {
    let (folder, mut window) = open_repository(cx);
    let cx = &mut window;
    let remote = tempfile::tempdir().unwrap();
    git(&remote, &["init", "--bare"]);
    git(
        &folder,
        &["remote", "add", "origin", remote.path().to_str().unwrap()],
    );
    press("commit-message", cx);
    cx.simulate_input("First");
    press("commit", cx);
    draw(cx);
    assert!(is_shown("commit-Publish Branch", cx));
    press("commit", cx);
    draw(cx);
    assert_eq!(state(&folder).upstream.as_deref(), Some("origin/main"));
    assert!(is_shown("commit-Commit", cx));

    fs::write(folder.path().join("b.md"), "3\n").unwrap();
    let root = folder.path().canonicalize().unwrap();
    GitCommand::StageAll.run(&root).unwrap();
    GitCommand::Commit("Second".into()).run(&root).unwrap();
    refresh_changes(cx);
    assert!(is_shown("commit-Sync Changes 1↑", cx));
    press("commit", cx);
    draw(cx);
    assert_eq!(state(&folder).ahead, 0);

    fs::write(folder.path().join("b.md"), "4\n").unwrap();
    refresh_changes(cx);
    press("commit-message", cx);
    cx.simulate_input("Third");
    choose_in("commit-more", "choice-Commit and Push", cx);
    assert!(!state(&folder).has_changes() && state(&folder).ahead == 0);
}

#[gpui::test]
fn resolves_conflicts(cx: &mut TestAppContext) {
    let (folder, mut window) = open_repository(cx);
    let cx = &mut window;
    let root = folder.path().canonicalize().unwrap();
    let save = |text: &str| {
        fs::write(root.join("b.md"), text).unwrap();
        GitCommand::StageAll.run(&root).unwrap();
        GitCommand::Commit(text.into()).run(&root).unwrap();
    };
    git(&folder, &["switch", "-c", "topic"]);
    save("topic\n");
    git(&folder, &["switch", "-c", "ours", "main"]);
    save("ours\n");
    refresh_changes(cx);
    choose_in("source-control-more", "choice-Merge Branch…", cx);
    cx.simulate_input("topic");
    keys("enter", cx);
    assert!(is_shown("group-Conflicts-1", cx) && is_shown("error", cx));
    assert!(is_shown("commit-Continue Merge", cx));
    fs::write(root.join("b.md"), "both\n").unwrap();
    press_hidden("group-Conflicts-1", "Stage-Conflicts", cx);
    press("commit", cx);
    draw(cx);
    assert!(is_shown("no-changes", cx) && !is_shown("error", cx));
    assert_eq!(state(&folder).operation, None);
}

#[gpui::test]
fn chooses_between_repositories(cx: &mut TestAppContext) {
    let first = tempfile::tempdir().unwrap();
    let (workspace, mut window) = open_window(Some(first.path().into()), cx);
    let cx = &mut window;
    cx.simulate_resize(size(px(1400.), px(1000.)));
    refresh_changes(cx);
    press("initialize", cx);
    draw(cx);
    assert!(is_shown("no-changes", cx) && is_shown("commit-message", cx));

    let second = tempfile::tempdir().unwrap();
    git(&second, &["init"]);
    for folder in [&first, &second] {
        fs::write(folder.path().join("a.md"), "a\n").unwrap();
    }
    let folders = [&first, &second].map(|it| it.path().canonicalize().unwrap());
    let saved = project::SavedProject {
        name: "both".into(),
        folders: folders.to_vec(),
        chats: Vec::new(),
    };
    workspace.update(cx, |workspace, cx| {
        workspace.open_project(Project::open_saved(&saved), None, cx);
    });
    cx.run_until_parked();
    draw(cx);
    assert!(is_shown("change-0", cx) && is_shown("change-1", cx));
    workspace.update(cx, |workspace, cx| {
        workspace.select_repository(&folders[1], cx);
        let selected = workspace.source_control.selected().unwrap();
        assert_eq!(selected.root, folders[1]);
    });
    press_hidden("change-1", "Stage-1", cx);
    assert_eq!(state(&first).staged.len(), 0);
    assert_eq!(state(&second).staged.len(), 1);
    assert!(is_shown("commit-Commit", cx));
}
