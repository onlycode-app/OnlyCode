use gpui::{ExternalPaths, FileDropEvent, KeyDownEvent, KeyUpEvent, Keystroke};
use project::Library;

use super::*;

fn choose_all(folders: &[&TempDir], cx: &mut VisualTestContext) {
    let paths = folders.iter().map(|folder| folder.path().into()).collect();
    cx.simulate_path_prompt_response(|options| {
        assert!(options.multiple && options.directories && !options.files);
        Some(paths)
    });
    settle(cx);
}

fn drop_paths(paths: &[&std::path::Path], cx: &mut VisualTestContext) {
    let position = cx.debug_bounds("project-folders").unwrap().center();
    let paths = paths.iter().map(|path| path.to_path_buf()).collect();
    let paths = ExternalPaths(paths);
    cx.simulate_event(FileDropEvent::Entered { position, paths });
    cx.simulate_event(FileDropEvent::Submit { position });
    settle(cx);
}

fn activate(key: &'static str, cx: &mut VisualTestContext) {
    let keystroke = Keystroke::parse(key).unwrap();
    cx.simulate_event(KeyDownEvent {
        keystroke: keystroke.clone(),
        is_held: false,
        prefer_character_input: false,
    });
    cx.simulate_event(KeyUpEvent { keystroke });
    settle(cx);
}

fn project_name(workspace: &Entity<Workspace>, cx: &VisualTestContext) -> String {
    workspace.read_with(cx, |workspace, _| {
        workspace.project.as_ref().unwrap().name().to_owned()
    })
}

#[gpui::test]
fn creates_a_project_and_opens_it_again(cx: &mut TestAppContext) {
    let settings = tempfile::tempdir().unwrap();
    let library = || Some(Library::new(settings.path()));
    let (first, second, other) = (sample_folder(), sample_folder(), sample_folder());
    let (workspace, mut window) = open_window_with(Some(other.path().into()), library(), cx);
    let cx = &mut window;

    keys(keymap::NEW_PROJECT, cx);
    settle(cx);
    keys("enter", cx);
    assert!(is_shown("project-problem", cx));
    press("add-folder", cx);
    choose_all(&[&first, &second], cx);
    assert!(is_shown("project-folder-1", cx) && !is_shown("project-problem", cx));
    drop_paths(&[&first.path().join("README.md"), second.path()], cx);
    assert!(is_shown("project-problem", cx) && !is_shown("project-folder-2", cx));
    let add_button = top("add-folder", cx);
    press("remove-folder-0", cx);
    next_frame(Duration::from_millis(40), cx);
    let moving = top("add-folder", cx);
    settle(cx);
    assert!(top("add-folder", cx) < moving && moving < add_button);
    assert!(!is_shown("project-folder-1", cx));
    drop_paths(&[first.path()], cx);
    assert!(is_shown("project-folder-1", cx));

    press("text-field", cx);
    let main = keymap::OPEN_FOLDER.trim_end_matches('o');
    cx.simulate_keystrokes(&format!("{main}a"));
    cx.simulate_input("My Atlas");
    keys("enter", cx);
    settle(cx);
    assert!(!is_shown("project-sheet", cx));
    assert_eq!(project_name(&workspace, cx), "My Atlas");
    let name = |folder: &TempDir| folder.path().file_name().unwrap().display().to_string();
    let (first_name, second_name) = (name(&first), name(&second));
    let rows = ["app", "README.md"];
    let expected = [
        &*second_name,
        rows[0],
        rows[1],
        &*first_name,
        rows[0],
        rows[1],
    ];
    assert_eq!(names(&workspace, cx), expected);

    keys(keymap::NEW_PROJECT, cx);
    settle(cx);
    press("add-folder", cx);
    choose_all(&[&other], cx);
    press("text-field", cx);
    cx.simulate_keystrokes(&format!("{main}a"));
    cx.simulate_input("My Atlas");
    press("create-project", cx);
    settle(cx);
    assert!(is_shown("project-problem", cx) && is_shown("project-sheet", cx));
    press("cancel-project", cx);
    settle(cx);
    assert!(!is_shown("project-sheet", cx));

    let (workspace, mut window) = open_window_with(Some(other.path().into()), library(), cx);
    let cx = &mut window;
    press("project-0", cx);
    assert!(is_shown("open-project-0", cx));
    assert_eq!(names(&workspace, cx), expected);

    fs::write(settings.path().join("projects.json"), "broken").unwrap();
    let (workspace, window) = open_window_with(None, library(), cx);
    assert!(
        error(&workspace, &window)
            .unwrap()
            .contains("projects.json")
    );
}

#[gpui::test]
fn keeps_the_window_behind_the_sheet_still(cx: &mut TestAppContext) {
    let (_folder, mut window) = open_changes(&[("a.md", "a\n", "b\n")], 1400., cx);
    let cx = &mut window;
    keys(keymap::NEW_PROJECT, cx);
    settle(cx);
    cx.simulate_input("a b");
    keys(keymap::CLOSE_TAB, cx);
    assert!(is_shown("diff-view", cx) && is_shown("reviewed-0-1", cx));
    press("show-Files", cx);
    press("project-scrim", cx);
    assert!(is_shown("diff-view", cx) && is_shown("project-sheet", cx));

    press("text-field", cx);
    keys("tab tab", cx);
    activate("enter", cx);
    assert!(!is_shown("project-sheet", cx));
    keys(keymap::NEW_PROJECT, cx);
    settle(cx);
    keys("shift-tab shift-tab shift-tab", cx);
    activate("space", cx);
    assert!(cx.did_prompt_for_paths());
    cx.simulate_path_prompt_response(|_| None);
    let folders: Vec<_> = (0..9).map(|_| sample_folder()).collect();
    cx.simulate_resize(size(px(660.), px(400.)));
    draw(cx);
    drop_paths(&folders.iter().map(TempDir::path).collect::<Vec<_>>(), cx);
    assert!(is_shown("project-folder-8", cx));
    assert!(cx.debug_bounds("create-project").unwrap().bottom() < px(400.));
    let resting = top("project-sheet", cx);
    keys("escape", cx);
    next_frame(Duration::from_millis(40), cx);
    assert!(top("project-sheet", cx) > resting && is_shown("diff-view", cx));
    press("create-project", cx);
    keys("space", cx);
    settle(cx);
    assert!(!is_shown("project-sheet", cx));
    assert!(is_shown("reviewed-1-1", cx));
}

#[gpui::test]
fn runs_actions_from_the_menu_bar(cx: &mut TestAppContext) {
    let folder = sample_folder();
    let (workspace, mut window) = open_window(Some(folder.path().into()), cx);
    let cx = &mut window;
    workspace.update(cx, |workspace, cx| {
        workspace.menu_bar = Some(cx.new(|_| MenuBar::default()));
        cx.notify();
    });
    draw(cx);
    let hover_item = |item, cx: &mut VisualTestContext| {
        let position = cx.debug_bounds(item).unwrap().center();
        hover(position, cx);
        draw(cx);
    };
    press("menu-bar-File", cx);
    draw(cx);
    assert!(is_shown("menu-item-New Project…", cx));
    hover_item("menu-bar-View", cx);
    assert!(!is_shown("menu-item-New Project…", cx));
    hover_item("menu-item-File Icons", cx);
    press("menu-item-plain", cx);
    assert_eq!(checked_icon_packs(cx), ["plain"]);
    assert!(!is_shown("menu-item-File Icons", cx));

    press("menu-bar-View", cx);
    draw(cx);
    hover_item("menu-item-File Icons", cx);
    assert!(is_shown("icon-checked", cx));
    hover_item("menu-item-Files", cx);
    assert!(!is_shown("menu-item-plain", cx));
    keys("escape", cx);
    assert!(!is_shown("menu-item-Files", cx));

    press("menu-bar-File", cx);
    draw(cx);
    press("entry-1", cx);
    assert!(!is_shown("menu-item-New Project…", cx) && !is_shown("file-view", cx));
    press("menu-bar-File", cx);
    draw(cx);
    press("menu-item-New Project…", cx);
    assert!(is_shown("project-sheet", cx));
}
