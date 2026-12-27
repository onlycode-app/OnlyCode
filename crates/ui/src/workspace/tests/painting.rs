use std::f32::consts::FRAC_PI_2;

use gpui::{AnyWindowHandle, WindowHandle};

use super::*;
use crate::{
    painting::{PaintedApp, Painting, Sprite},
    pane::Pane,
};

fn show_git(window: WindowHandle<Workspace>, app: &mut PaintedApp) -> Painting {
    let workspace = app.cx.update(|cx| window.entity(cx).unwrap());
    app.update(window.into(), |window, cx| {
        workspace.update(cx, |it, cx| it.toggle_pane(Pane::Git, window, cx));
    });
    app.paint(window.into())
}

fn open(entry: usize, window: WindowHandle<Workspace>, app: &mut PaintedApp) -> Painting {
    let handle: AnyWindowHandle = window.into();
    let workspace = app.cx.update(|cx| window.entity(cx).unwrap());
    app.update(handle, |_, cx| {
        workspace.update(cx, |workspace, cx| workspace.open_entry(entry, cx));
    });
    app.paint(handle)
}

fn is_turned(sprite: &Sprite, turn: f32) -> bool {
    let (sin, cos) = (FRAC_PI_2 * turn).sin_cos();
    let expected = [[cos, -sin], [sin, cos]].as_flattened().to_vec();
    let actual = sprite.rotation.as_flattened();
    actual
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 0.01)
}

fn turned(painting: &Painting, turn: f32) -> usize {
    let icons = painting.sprites_of(theme::icon());
    icons.iter().filter(|icon| is_turned(icon, turn)).count()
}

#[test]
fn turns_chevrons_and_numbers_lines() {
    let folder = sample_folder();
    fs::write(folder.path().join("app/main.rs"), "a\n".repeat(10)).unwrap();
    commit(&folder);
    fs::write(folder.path().join("README.md"), "edited").unwrap();
    let mut app = PaintedApp::new();
    app.cx
        .update(|cx| crate::start(Some(folder.path().into()), None, cx));
    app.cx.run_until_parked();
    let window = app.cx.update(|cx| cx.windows()[0].downcast().unwrap());

    let painting = app.paint(window.into());
    let icons = painting.sprites_of(theme::icon()).len();
    assert!(icons > 0);
    assert_eq!([turned(&painting, 0.), turned(&painting, 1.)], [icons, 0]);
    let others = painting.sprites_of(theme::line_number()).len();
    let painting = open(0, window, &mut app);
    assert_eq!([turned(&painting, 1.), turned(&painting, -1.)], [0, 0]);

    let painting = open(1, window, &mut app);
    let digits = painting.sprites_of(theme::line_number());
    assert_eq!(digits.len() - others, "1234567891011".len());

    let workspace = app.cx.update(|cx| window.entity(cx).unwrap());
    app.update(window.into(), |_, cx| {
        workspace.update(cx, |workspace, cx| {
            let path = workspace.project.as_ref().unwrap().folders()[0].join("README.md");
            workspace.open_diff(&path, Start::First, cx);
        });
    });
    let painting = app.paint(window.into());
    assert_eq!([turned(&painting, 1.), turned(&painting, -1.)], [1, 1]);
    let painting = show_git(window, &mut app);
    assert_eq!([turned(&painting, 1.), turned(&painting, -1.)], [2, 1]);
}

#[test]
fn lights_up_the_hovered_button_of_a_row() {
    let folder = sample_folder();
    commit(&folder);
    fs::write(folder.path().join("README.md"), "edited").unwrap();
    let mut app = PaintedApp::new();
    app.cx
        .update(|cx| crate::start(Some(folder.path().into()), None, cx));
    app.cx.run_until_parked();
    let workspace = app.cx.update(|cx| cx.windows()[0].downcast().unwrap());
    let window: AnyWindowHandle = workspace.into();
    let is_lit = |painting: &Painting| {
        let lit = theme::hover_on_row().into();
        painting.quads.iter().any(|(_, color)| *color == lit)
    };
    let painting = show_git(workspace, &mut app);
    let badge = theme::status(project::Status::Modified).into();
    let mut quads = painting.quads.iter().rev();
    let (badge, _) = quads.find(|(_, color)| *color == badge).unwrap();
    for (distance, expected) in [(19., true), (120., false)] {
        let position = point(badge.left() - px(distance), badge.center().y);
        for _ in 0..2 {
            app.update(window, |window, cx| {
                let event = gpui::MouseMoveEvent {
                    position,
                    ..Default::default()
                };
                window.dispatch_event(gpui::PlatformInput::MouseMove(event), cx);
            });
            app.paint(window);
        }
        assert_eq!(is_lit(&app.paint(window)), expected);
    }
}

#[test]
fn shows_icons_from_their_first_frame() {
    let folder = sample_folder();
    let mut app = PaintedApp::new();
    app.cx
        .update(|cx| crate::start(Some(folder.path().into()), None, cx));
    app.cx.run_until_parked();
    let window = app.cx.update(|cx| cx.windows()[0].downcast().unwrap());
    assert_eq!(app.paint(window.into()).image_count, 2);

    app.cx.update(|cx| {
        let workspace: Entity<Workspace> = window.entity(cx).unwrap();
        workspace.update(cx, |workspace, cx| workspace.open_entry(0, cx));
    });
    assert_eq!(app.paint_now(window.into()).image_count, 2);
}
