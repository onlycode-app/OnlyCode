use std::{io, path::PathBuf, time::Duration};

use gpui::{Context, Div, KeyDownEvent, MouseDownEvent, MouseMoveEvent, Task, Window, prelude::*};

use super::Workspace;
use crate::{
    file_view::FileView,
    keymap::EDITOR_CONTEXT,
    menu::{Paste, Save, ToggleAutosave, Undo},
    settings,
};

pub const AUTOSAVE_DELAY: Duration = Duration::from_secs(1);

impl Workspace {
    pub(super) fn handle_saving_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.on_action(cx.listener(|this, _: &Save, _, cx| {
            let result = this.open_files.active_mut().map(|view| view.file.save());
            this.show_result(result.unwrap_or(Ok(())), cx);
        }))
        .on_action(cx.listener(|this, _: &ToggleAutosave, _, cx| {
            this.change_settings(cx, |it| it.autosaves = !it.autosaves);
        }))
    }

    pub(super) fn handle_editing_actions(&self, root: Div, cx: &mut Context<Self>) -> Div {
        root.key_context(EDITOR_CONTEXT)
            .on_action(cx.listener(|this, _: &Paste, window, cx| {
                let text = cx.read_from_clipboard().and_then(|item| item.text());
                this.edit(window, cx, |view, cx| {
                    view.insert(&text.unwrap_or_default(), cx);
                });
            }))
            .on_action(cx.listener(|this, _: &Undo, window, cx| {
                this.edit(window, cx, FileView::undo);
            }))
            .on_key_down(cx.listener(Self::press_key))
    }

    pub fn schedule_autosave(path: PathBuf, cx: &mut Context<Self>) -> Task<()> {
        if !settings::get(cx).autosaves {
            return Task::ready(());
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(AUTOSAVE_DELAY).await;
            this.update(cx, |this, cx| {
                let view = this.open_files.find_mut(&path);
                let result: io::Result<()> = view.map_or(Ok(()), |view| view.file.save());
                this.show_result(result, cx);
            })
            .ok();
        })
    }

    pub(super) fn keep_edits(&mut self, cx: &mut Context<Self>) -> io::Result<()> {
        let autosaves = settings::get(cx).autosaves;
        for view in self.open_files.unsaved_mut() {
            if !autosaves {
                let path = view.file.path.display();
                let message = format!("Save {path} before opening another project.");
                return Err(io::Error::other(message));
            }
            view.file.save()?;
        }
        Ok(())
    }

    pub fn start_selection(
        &mut self,
        event: &MouseDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if let Some(view) = self.open_files.active_mut()
            && let Some(offset) = view.offset_at(event.position, window, cx)
        {
            view.place_caret(offset);
            cx.notify();
        }
    }

    pub fn drag_selection(
        &mut self,
        event: &MouseMoveEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if event.dragging()
            && !cx.has_active_drag()
            && let Some(view) = self.open_files.active_mut()
            && let Some(offset) = view.offset_at(event.position, window, cx)
        {
            view.head = offset;
            cx.notify();
        }
    }

    fn press_key(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        if keystroke.modifiers.platform || keystroke.modifiers.control {
            return;
        }
        match keystroke.key.as_str() {
            key @ ("left" | "right" | "up" | "down") => {
                if let Some(view) = self.open_files.active_mut() {
                    view.move_caret(key, window, cx);
                }
                self.edit(window, cx, |_, _| {});
            }
            "backspace" => self.edit(window, cx, FileView::delete),
            "enter" => self.edit(window, cx, FileView::break_line),
            "tab" => self.edit(window, cx, FileView::indent),
            _ => {
                if let Some(text) = &keystroke.key_char {
                    self.edit(window, cx, |view, cx| view.insert(text, cx));
                }
            }
        }
    }

    fn edit(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
        change: impl FnOnce(&mut FileView, &mut Context<Self>),
    ) {
        if let Some(view) = self.open_files.active_mut() {
            change(view, cx);
            view.reveal_caret(window, cx);
            cx.notify();
        }
    }
}
