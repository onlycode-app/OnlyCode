use project::Repository;

use super::*;

pub fn open_repository(cx: &mut TestAppContext) -> (TempDir, VisualTestContext) {
    let folder = tempfile::tempdir().unwrap();
    let write = |file: &str, text: &str| fs::write(folder.path().join(file), text).unwrap();
    write("a.md", "1\n2\n3\n");
    write("b.md", "1\n");
    commit(&folder);
    git(&folder, &["branch", "-M", "main"]);
    for setting in ["user.name", "user.email"] {
        git(&folder, &["config", setting, "a"]);
    }
    git(&folder, &["config", "commit.gpgsign", "false"]);
    write("a.md", "one\n2\nthree\n");
    write("b.md", "2\n");
    write("new.md", "new\n");
    let (_, mut window) = open_window(Some(folder.path().into()), cx);
    window.simulate_resize(size(px(1400.), px(1000.)));
    show_git(&mut window);
    refresh_changes(&mut window);
    (folder, window)
}

pub fn state(folder: &TempDir) -> Repository {
    Repository::read(&folder.path().canonicalize().unwrap()).unwrap()
}

pub fn press_hidden(row: &'static str, button: &'static str, cx: &mut VisualTestContext) {
    let position = cx.debug_bounds(row).unwrap().center();
    hover(position, cx);
    draw(cx);
    press(button, cx);
    draw(cx);
}

pub fn choose_in(menu: &'static str, item: &'static str, cx: &mut VisualTestContext) {
    press(menu, cx);
    draw(cx);
    press(item, cx);
    draw(cx);
}

pub fn message(cx: &mut VisualTestContext) -> String {
    let workspace = cx.update(|window, _| window.root::<Workspace>().unwrap().unwrap());
    workspace.read_with(cx, |workspace, cx| {
        let field = workspace.source_control.message.read(cx);
        field.content().to_owned()
    })
}
