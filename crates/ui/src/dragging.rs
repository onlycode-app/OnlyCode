use gpui::{
    AnimationExt, Bounds, Context, Div, Pixels, Render, SpringAnimation, Window, div, prelude::*,
    px,
};

use crate::{motion::QUICK, pane::Pane, panes::Side, scale, sidebar, theme};

const CORNER_RADIUS: Pixels = px(8.);

pub struct DraggedPane(pub Pane);

pub struct LiftedPane {
    pub title: String,
    pub width: Pixels,
}

impl Render for LiftedPane {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        scale::apply(sidebar::render_line())
            .debug_selector(|| "lifted-pane".into())
            .w(self.width)
            .rounded(CORNER_RADIUS)
            .border_1()
            .border_color(theme::border())
            .bg(theme::raised())
            .shadow_lg()
            .text_color(theme::text())
            .child(
                sidebar::render_title(self.title.clone())
                    .min_w_0()
                    .truncate(),
            )
    }
}

pub fn render_landing(side: Side, area: Bounds<Pixels>) -> Div {
    let side = match side {
        Side::Left => "landing-left",
        Side::Right => "landing-right",
    };
    let highlight = div()
        .debug_selector(|| "landing".into())
        .size_full()
        .rounded(CORNER_RADIUS)
        .border_1()
        .border_color(theme::accent())
        .bg(theme::accent().opacity(0.14));
    let room = div().w_full().child(highlight).with_spring(
        "height",
        SpringAnimation::new(QUICK).to(area.size.height),
        |room, height| room.h(height.max(Pixels::ZERO)),
    );
    let moving = div()
        .absolute()
        .left(area.left())
        .w(area.size.width)
        .child(room)
        .with_spring(
            "top",
            SpringAnimation::new(QUICK).to(area.top()),
            |moving, top| moving.top(top),
        );
    div()
        .absolute()
        .inset_0()
        .child(div().id(side).absolute().inset_0().child(moving))
}
