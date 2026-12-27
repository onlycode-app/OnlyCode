mod diffs;
mod repositories;

use super::*;
pub use diffs::*;
pub use repositories::*;

pub fn sample_folder() -> TempDir {
    let folder = tempfile::tempdir().unwrap();
    fs::create_dir(folder.path().join("app")).unwrap();
    fs::write(folder.path().join("app/main.rs"), "").unwrap();
    fs::write(folder.path().join("README.md"), "").unwrap();
    folder
}

pub fn open_window(
    folder: Option<PathBuf>,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, VisualTestContext) {
    open_window_with(folder, None, cx)
}

pub fn open_window_with(
    folder: Option<PathBuf>,
    library: Option<project::Library>,
    cx: &mut TestAppContext,
) -> (Entity<Workspace>, VisualTestContext) {
    cx.update(|cx| crate::start(folder, library, cx));
    cx.run_until_parked();
    let window = cx.windows().last().unwrap().downcast().unwrap();
    let workspace = window.root(cx).unwrap();
    (workspace, VisualTestContext::from_window(window.into(), cx))
}

pub fn press(selector: &'static str, cx: &mut VisualTestContext) {
    let bounds = cx.debug_bounds(selector).unwrap();
    cx.simulate_click(bounds.center(), Modifiers::default());
    cx.run_until_parked();
}

pub fn click(selector: &'static str, cx: &mut VisualTestContext) {
    press(selector, cx);
    next_frame(Duration::from_millis(200), cx);
}

pub fn hover(position: gpui::Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_move(position, None, Modifiers::default());
    cx.run_until_parked();
}

pub fn next_frame(delay: Duration, cx: &mut VisualTestContext) -> usize {
    cx.executor().advance_clock(delay);
    let count = cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    count
}

pub fn settle(cx: &mut VisualTestContext) {
    next_frame(Duration::from_millis(300), cx);
}

pub fn is_near(a: Pixels, b: Pixels) -> bool {
    (a - b).abs() < px(1.)
}

pub fn line_height(cx: &mut VisualTestContext) -> Pixels {
    cx.update(|_, cx| crate::code::Metrics::read(cx).line_height)
}

pub fn rest(cx: &mut VisualTestContext) {
    for _ in 0..4 {
        settle(cx);
    }
}

pub fn bounds(selector: &'static str, cx: &mut VisualTestContext) -> gpui::Bounds<Pixels> {
    cx.debug_bounds(selector).unwrap()
}

pub fn column(side: Side, cx: &mut VisualTestContext) -> Option<gpui::Bounds<Pixels>> {
    let code = bounds("main-area", cx).center().x;
    let panes = ["explorer", "changes", "chat-sidebar"];
    let shown = panes.into_iter().filter_map(|it| cx.debug_bounds(it));
    let on_side = shown.filter(|it| (it.center().x < code) == (side == Side::Left));
    on_side.reduce(|all, it| all.union(&it))
}

pub fn top(selector: &'static str, cx: &mut VisualTestContext) -> Pixels {
    cx.debug_bounds(selector).unwrap().top()
}

pub fn git(folder: &TempDir, arguments: &[&str]) {
    let mut command = Command::new("git");
    command.arg("-C").arg(folder.path()).args(arguments);
    assert!(command.output().unwrap().status.success());
}

pub fn menu_bar_height(cx: &mut VisualTestContext) -> Pixels {
    let bar = cx.debug_bounds("menu-bar");
    bar.map_or(Pixels::ZERO, |bar| bar.size.height)
}

pub fn drag_sidebar_to(x: Pixels, cx: &mut VisualTestContext) {
    let start = cx.debug_bounds("resize-left-column").unwrap().center();
    drag(start, point(x, start.y), cx);
}

pub fn drag_split_to(y: Pixels, cx: &mut VisualTestContext) {
    let start = cx.debug_bounds("resize-panes").unwrap().center();
    drag(start, point(start.x, y), cx);
}

pub fn drag(start: gpui::Point<Pixels>, end: gpui::Point<Pixels>, cx: &mut VisualTestContext) {
    let none = Modifiers::default();
    cx.simulate_mouse_down(start, MouseButton::Left, none);
    for position in [start - point(px(10.), px(10.)), end] {
        cx.simulate_mouse_move(position, MouseButton::Left, none);
    }
    cx.simulate_mouse_up(end, MouseButton::Left, none);
    cx.simulate_mouse_move(point(px(500.), start.y), None, none);
}

pub fn show_git(cx: &mut VisualTestContext) {
    cx.dispatch_action(menu::TogglePane(Pane::Git));
    rest(cx);
}

pub fn show_files(cx: &mut VisualTestContext) {
    cx.dispatch_action(menu::TogglePane(Pane::Files));
    rest(cx);
}

pub fn stack_git_below_chats(cx: &mut VisualTestContext) {
    let chats = bounds("chat-sidebar", cx);
    let below = point(chats.center().x, chats.bottom() - px(20.));
    hold("header-Git", below, cx);
    release(below, cx);
    rest(cx);
}

pub fn hold(header: &'static str, to: gpui::Point<Pixels>, cx: &mut VisualTestContext) {
    hold_at(bounds(header, cx).origin + point(px(30.), px(12.)), to, cx);
}

pub fn hold_at(start: gpui::Point<Pixels>, to: gpui::Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_down(start, MouseButton::Left, Modifiers::default());
    for position in [start + point(px(5.), px(5.)), to] {
        cx.simulate_mouse_move(position, MouseButton::Left, Modifiers::default());
        draw(cx);
    }
}

pub fn release(at: gpui::Point<Pixels>, cx: &mut VisualTestContext) {
    cx.simulate_mouse_up(at, MouseButton::Left, Modifiers::default());
    cx.run_until_parked();
}

pub fn refresh_changes(cx: &mut VisualTestContext) {
    cx.executor().advance_clock(changes::REFRESH_INTERVAL);
    cx.run_until_parked();
}

pub fn sidebar_width(cx: &mut VisualTestContext) -> Pixels {
    column(Side::Left, cx).unwrap().size.width
}

pub fn choose(folder: &TempDir, cx: &mut VisualTestContext) {
    cx.simulate_path_prompt_response(|_| Some(vec![folder.path().into()]));
    cx.run_until_parked();
}

pub fn names(workspace: &Entity<Workspace>, cx: &VisualTestContext) -> Vec<String> {
    workspace.read_with(cx, |workspace, _| {
        let entries = workspace.project.as_ref().map_or(&[][..], Project::entries);
        entries.iter().map(|entry| entry.name.clone()).collect()
    })
}

pub fn error(workspace: &Entity<Workspace>, cx: &VisualTestContext) -> Option<String> {
    workspace.read_with(cx, |workspace, _| workspace.error.clone())
}

pub fn highlights(
    workspace: &Entity<Workspace>,
    cx: &VisualTestContext,
) -> Vec<Vec<(String, Token)>> {
    workspace.read_with(cx, |workspace, _| {
        let view = workspace.tabs.active_file().unwrap();
        let lines = view.lines.iter().zip(&view.highlights);
        lines
            .map(|(line, spans)| {
                let spans = spans.iter().cloned();
                spans
                    .map(|(range, token)| (line[range].to_owned(), token))
                    .collect()
            })
            .collect()
    })
}
