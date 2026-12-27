mod drawing;
mod dropping;
mod folder_list;

use std::path::{Path, PathBuf};

use gpui::{
    Context, Entity, EventEmitter, FocusHandle, Focusable, PathPromptOptions, ScrollHandle, Window,
    prelude::*,
};
use project::{Draft, SavedProject};

use crate::text_field::{Event as FieldEvent, TextField};

gpui::actions!(project_sheet, [Dismiss, FocusNext, FocusPrevious]);

pub enum Event {
    Dismissed,
    Created(SavedProject),
}

pub struct ProjectSheet {
    draft: Draft,
    name: Entity<TextField>,
    problem: Option<String>,
    dragged: Vec<PathBuf>,
    is_leaving: bool,
    scroll: ScrollHandle,
    focus_handle: FocusHandle,
    add_button: FocusHandle,
}

impl EventEmitter<Event> for ProjectSheet {}

impl ProjectSheet {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let name = cx.new(|cx| TextField::new("Atlas", cx));
        cx.subscribe(&name, Self::handle_field).detach();
        name.focus_handle(cx).focus(window, cx);
        Self {
            draft: Draft::default(),
            name,
            problem: None,
            dragged: Vec::new(),
            is_leaving: false,
            scroll: ScrollHandle::new(),
            focus_handle: cx.focus_handle(),
            add_button: cx.focus_handle().tab_index(0).tab_stop(true),
        }
    }

    pub fn show_problem(&mut self, problem: String, cx: &mut Context<Self>) {
        self.problem = Some(problem);
        cx.notify();
    }

    pub fn leave(&mut self, cx: &mut Context<Self>) {
        self.is_leaving = true;
        cx.notify();
    }

    fn handle_field(
        &mut self,
        field: Entity<TextField>,
        event: &FieldEvent,
        cx: &mut Context<Self>,
    ) {
        match event {
            FieldEvent::Changed => {
                self.draft.rename(field.read(cx).content());
                self.problem = None;
                cx.notify();
            }
            FieldEvent::Submitted => self.submit(cx),
        }
    }

    fn submit(&mut self, cx: &mut Context<Self>) {
        match self.draft.finish() {
            Ok(project) => cx.emit(Event::Created(project)),
            Err(problem) => self.show_problem(problem, cx),
        }
    }

    fn choose_folders(&mut self, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: true,
            prompt: Some("Add".into()),
        });
        cx.spawn(async move |this, cx| {
            let choice = paths.await.unwrap_or(Ok(None));
            this.update(cx, |this, cx| match choice {
                Ok(paths) => this.add_folders(&paths.unwrap_or_default(), cx),
                Err(error) => this.show_problem(error.to_string(), cx),
            })
            .ok();
        })
        .detach();
    }

    fn add_folders(&mut self, paths: &[PathBuf], cx: &mut Context<Self>) {
        let results = paths.iter().map(|path| self.draft.add(path));
        self.problem = results.filter_map(Result::err).last();
        self.scroll.scroll_to_bottom();
        self.show_draft(cx);
    }

    fn remove_folder(&mut self, folder: &Path, window: &mut Window, cx: &mut Context<Self>) {
        self.draft.remove(folder);
        self.problem = None;
        self.add_button.focus(window, cx);
        self.show_draft(cx);
    }

    fn show_draft(&self, cx: &mut Context<Self>) {
        let name = self.draft.name();
        self.name
            .update(cx, |field, cx| field.set_content(name, cx));
        cx.notify();
    }
}
