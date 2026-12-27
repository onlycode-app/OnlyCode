use project::{Library, SavedProject};

use super::*;

#[gpui::test]
fn keeps_the_chats_of_each_project(cx: &mut TestAppContext) {
    let settings = tempfile::tempdir().unwrap();
    let library = || Library::new(settings.path());
    let folders = [sample_folder(), sample_folder()];
    for (name, folder) in ["Atlas", "Website"].into_iter().zip(&folders) {
        let project = SavedProject {
            name: name.into(),
            folders: vec![folder.path().into()],
            chats: Vec::new(),
        };
        library().add(project).unwrap();
    }
    let (_, mut window) = open_window_with(None, Some(library()), cx);
    let cx = &mut window;
    press("action-New chat", cx);
    assert!(is_shown("project-sheet", cx));
    keys("escape", cx);
    settle(cx);

    press("project-0", cx);
    press("action-New chat", cx);
    press("action-New chat", cx);
    settle(cx);
    assert!(is_shown("selected-chat-0-0", cx) && is_shown("chat-0-1", cx));
    press("project-1", cx);
    settle(cx);
    assert!(is_shown("open-project-1", cx) && is_shown("chat-0-0", cx));
    settle(cx);
    press("action-New chat", cx);
    press("chat-0-1", cx);
    settle(cx);
    assert!(is_shown("open-project-0", cx) && is_shown("selected-chat-0-1", cx));
    press("open-project-0", cx);
    settle(cx);
    assert!(is_shown("open-project-0", cx) && !is_shown("selected-chat-0-1", cx));

    let (workspace, mut window) = open_window_with(None, Some(library()), cx);
    let cx = &mut window;
    assert!(is_shown("project-1", cx) && !is_shown("chat-1-0", cx));
    press("project-1", cx);
    settle(cx);
    assert!(is_shown("chat-1-0", cx) && !is_shown("chat-1-1", cx));
    drop(folders);
    press("project-0", cx);
    settle(cx);
    assert!(error(&workspace, cx).is_some() && is_shown("open-project-1", cx));
}

#[gpui::test]
fn folds_projects_smoothly_and_can_be_interrupted(cx: &mut TestAppContext) {
    let settings = tempfile::tempdir().unwrap();
    let library = Library::new(settings.path());
    let folder = sample_folder();
    for name in ["Atlas", "Website"] {
        let folders = vec![folder.path().into()];
        let chats = Vec::new();
        let name = name.into();
        library
            .add(SavedProject {
                name,
                folders,
                chats,
            })
            .unwrap();
    }
    let (_, mut window) = open_window_with(None, Some(library), cx);
    let cx = &mut window;
    let closed = top("project-1", cx);
    press("project-0", cx);
    assert_eq!(top("project-1", cx), closed);
    settle(cx);
    let one_chat = top("project-1", cx);
    press("action-New chat", cx);
    press("action-New chat", cx);
    next_frame(Duration::from_millis(40), cx);
    let growing = top("project-1", cx);
    let older = top("chat-0-1", cx);
    settle(cx);
    let open = top("project-1", cx);
    assert!(one_chat < growing && growing < open);
    assert!(older < top("chat-0-1", cx));

    press("open-project-0", cx);
    next_frame(Duration::from_millis(40), cx);
    let closing = top("project-1", cx);
    assert!(closed < closing && closing < open);
    press("open-project-0", cx);
    assert!((top("project-1", cx) - closing).abs() < px(0.5));
    settle(cx);
    assert!((top("project-1", cx) - open).abs() < px(0.5));

    cx.update(|_, cx| cx.set_reduce_motion(true));
    press("open-project-0", cx);
    assert_eq!(top("project-1", cx), closed);
}
