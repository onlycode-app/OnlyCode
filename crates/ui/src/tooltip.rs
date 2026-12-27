use gpui::{Action, AnyView, App, Context, Render, Window, div, prelude::*};

use crate::{shortcut, theme};

struct Tooltip {
    label: &'static str,
    action: Option<Box<dyn Action>>,
}

pub fn for_label(label: &'static str) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    move |_, cx| {
        cx.new(|_| Tooltip {
            label,
            action: None,
        })
        .into()
    }
}

pub fn for_action(
    label: &'static str,
    action: &dyn Action,
) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let action = action.boxed_clone();
    move |_, cx| {
        let action = Some(action.boxed_clone());
        cx.new(|_| Tooltip { label, action }).into()
    }
}

impl Render for Tooltip {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let action = self.action.as_deref();
        let shortcut = action.and_then(|action| shortcut::describe(action, window));
        div()
            .debug_selector(|| format!("tooltip-{}", self.label))
            .flex()
            .gap_2()
            .px_2()
            .py_1()
            .rounded_md()
            .border_1()
            .border_color(theme::border())
            .bg(theme::background())
            .text_color(theme::text())
            .text_sm()
            .child(self.label)
            .children(shortcut.map(|shortcut| {
                div()
                    .text_color(theme::line_number_on_change())
                    .child(shortcut)
            }))
    }
}
