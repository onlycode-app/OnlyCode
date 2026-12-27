use std::path::{Path, PathBuf};

use gpui::{ClipboardItem, Context, Entity, Focusable, Pixels, Point, Window, prelude::*};

use super::Workspace;
use crate::{
    picker::{Event, Picker, Purpose},
    source_control::{
        choice::{Choice, CommitKind, Item, Menu},
        rows::Group,
    },
};

impl Workspace {
    pub fn choose(
        &mut self,
        root: &Path,
        choice: Choice,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_menu(cx);
        match choice {
            Choice::Run(commands) => self.run_commands(root, commands, cx),
            Choice::Commit(kind) => self.commit(root, kind, cx),
            Choice::Discard(changes) => self.discard(root, changes, cx),
            Choice::OpenFile(path) => {
                let result = self.open_file(&path, cx);
                self.show_result(result, cx);
            }
            Choice::CopyPath(path) => {
                let path = path.display().to_string();
                cx.write_to_clipboard(ClipboardItem::new_string(path));
            }
            Choice::Reveal(path) => cx.reveal_path(&path),
            Choice::Pick(purpose) => self.pick(root, purpose, window, cx),
        }
    }

    pub fn open_menu(
        &mut self,
        root: PathBuf,
        position: Point<Pixels>,
        sections: Vec<Vec<Item>>,
        cx: &mut Context<Self>,
    ) {
        self.source_control.menu = Some(Menu {
            root,
            position,
            sections,
        });
        cx.notify();
    }

    pub fn close_menu(&mut self, cx: &mut Context<Self>) {
        self.source_control.menu = None;
        cx.notify();
    }

    pub fn toggle_group(&mut self, root: &Path, group: Group, cx: &mut Context<Self>) {
        self.source_control.toggle_group(root, group, cx);
        cx.notify();
    }

    pub fn select_repository(&mut self, root: &Path, cx: &mut Context<Self>) {
        self.source_control.select(root, cx);
        cx.notify();
    }

    pub(super) fn commit_selected(&mut self, cx: &mut Context<Self>) {
        let selected = self.source_control.selected();
        if let Some(root) = selected.map(|repository| repository.root.clone()) {
            self.commit(&root, CommitKind::Commit, cx);
        }
    }

    pub(super) fn stop_typing(&self, window: &mut Window, cx: &mut Context<Self>) {
        if self.source_control.is_typing(window, cx) {
            self.focus_handle.focus(window, cx);
        }
    }

    fn commit(&mut self, root: &Path, kind: CommitKind, cx: &mut Context<Self>) {
        let Some(repository) = self.source_control.find(root) else {
            return;
        };
        let message = self.source_control.message.read(cx).content().trim();
        match kind.commands(repository, message.to_owned()) {
            Ok(commands) => self.run_commands(root, commands, cx),
            Err(problem) => self.show_result(Err(problem), cx),
        }
    }

    fn pick(&mut self, root: &Path, purpose: Purpose, window: &mut Window, cx: &mut Context<Self>) {
        let root = root.to_path_buf();
        let picker = cx.new(|cx| Picker::new(purpose, window, cx));
        cx.subscribe_in(&picker, window, Self::handle_picker)
            .detach();
        self.picker = Some((root.clone(), picker.clone()));
        let work = cx.background_spawn(async move { purpose.load(&root) });
        cx.spawn(async move |this, cx| {
            let items = work.await;
            this.update(cx, |this, cx| match items {
                Ok(items) => picker.update(cx, |picker, cx| picker.show(items, cx)),
                Err(error) => {
                    picker.update(cx, |picker, cx| picker.show(Vec::new(), cx));
                    this.show_result(Err(error), cx);
                }
            })
            .ok();
        })
        .detach();
        cx.notify();
    }

    fn handle_picker(
        &mut self,
        _: &Entity<Picker>,
        event: &Event,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some((root, _)) = self.picker.take() else {
            return;
        };
        self.focus_handle(cx).focus(window, cx);
        cx.notify();
        if let Event::Chosen(command) = event {
            self.run_commands(&root, vec![command.clone()], cx);
        }
    }
}
