use gpui::{
    AnimationExt, ClickEvent, Context, Div, FontWeight, Pixels, SpringAnimation, Stateful, Window,
    div, prelude::*, px,
};

use super::{Dismiss, Event, FocusNext, FocusPrevious, ProjectSheet, dropping};
use crate::{
    keymap::PROJECT_SHEET_CONTEXT,
    motion::{GENTLE, QUICK},
    scale::SMALL_TEXT,
    theme,
};

const RISE: f32 = 8.;
const PROBLEM_HEIGHT: Pixels = px(24.);

impl ProjectSheet {
    fn render_sheet(&self, cx: &mut Context<Self>) -> Stateful<Div> {
        div()
            .id("project-sheet")
            .debug_selector(|| "project-sheet".into())
            .relative()
            .flex()
            .flex_col()
            .w(px(440.))
            .max_w_full()
            .max_h_full()
            .p_5()
            .rounded(px(14.))
            .border_1()
            .border_color(theme::border())
            .bg(theme::raised())
            .shadow_lg()
            .child(
                div()
                    .flex_none()
                    .pb_3()
                    .text_size(px(15.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child("New Project"),
            )
            .child(render_label("Name"))
            .child(div().flex_none().pb_4().child(self.name.clone()))
            .child(render_label("Folders"))
            .child(self.render_folders(cx))
            .child(
                div()
                    .flex_none()
                    .min_h(PROBLEM_HEIGHT)
                    .children(self.problem.clone().map(render_problem)),
            )
            .child(self.render_buttons(cx))
            .when(self.is_leaving, |sheet| {
                sheet.child(div().absolute().inset_0().occlude())
            })
    }

    fn render_buttons(&self, cx: &mut Context<Self>) -> Div {
        let is_ready = self.draft.is_ready();
        let cancel = render_button("cancel-project", "Cancel")
            .bg(theme::hover())
            .hover(|style| style.bg(theme::border()))
            .on_click(cx.listener(|_, _: &ClickEvent, _, cx| cx.emit(Event::Dismissed)));
        let create = render_button("create-project", "Create Project")
            .bg(theme::accent())
            .text_color(theme::background())
            .font_weight(FontWeight::SEMIBOLD)
            .on_click(cx.listener(|sheet, _: &ClickEvent, _, cx| sheet.submit(cx)))
            .with_spring(
                "ready",
                SpringAnimation::new(QUICK).to(if is_ready { 1. } else { 0.4 }),
                Styled::opacity,
            );
        div()
            .flex_none()
            .flex()
            .justify_end()
            .gap_2()
            .pt_1()
            .child(cancel)
            .child(create)
    }
}

impl Render for ProjectSheet {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_leaving = self.is_leaving;
        let spring = if is_leaving { QUICK } else { GENTLE };
        let presence = SpringAnimation::new(spring)
            .to(if is_leaving { 0. } else { 1. })
            .from(0.);
        let sheet = self.render_sheet(cx);
        div()
            .debug_selector(|| "project-scrim".into())
            .key_context(PROJECT_SHEET_CONTEXT)
            .track_focus(&self.focus_handle)
            .on_action(cx.listener(|_, _: &Dismiss, _, cx| cx.emit(Event::Dismissed)))
            .on_action(cx.listener(|_, _: &FocusNext, window, cx| window.focus_next(cx)))
            .on_action(cx.listener(|_, _: &FocusPrevious, window, cx| window.focus_prev(cx)))
            .on_drag_move(cx.listener(Self::drag_paths))
            .absolute()
            .inset_0()
            .when(!is_leaving, |overlay| {
                overlay.occlude().child(dropping::listen(cx.entity()))
            })
            .flex()
            .items_center()
            .justify_center()
            .p_4()
            .bg(theme::scrim())
            .with_spring("presence", presence, move |overlay, presence| {
                let sheet = sheet.top(px(RISE * (1. - presence)));
                overlay.opacity(presence.clamp(0., 1.)).child(sheet)
            })
    }
}

pub fn render_button(id: &'static str, label: &'static str) -> Stateful<Div> {
    div()
        .id(id)
        .debug_selector(|| id.into())
        .tab_index(0)
        .px(px(14.))
        .py(px(5.))
        .rounded(px(7.))
        .border_1()
        .border_color(gpui::transparent_black())
        .focus_visible(|style| style.border_color(theme::text()))
        .cursor_pointer()
        .active(|style| style.border_color(theme::line_number()))
        .child(label)
}

fn render_label(label: &'static str) -> Div {
    div()
        .flex_none()
        .pb_1()
        .text_color(theme::line_number_on_change())
        .child(label)
}

fn render_problem(problem: String) -> Div {
    div()
        .debug_selector(|| "project-problem".into())
        .pt_1()
        .text_size(SMALL_TEXT)
        .text_color(theme::error())
        .child(problem)
}
