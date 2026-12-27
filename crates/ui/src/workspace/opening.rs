use std::{io, path::PathBuf, time::Duration};

use gpui::{Context, Entity, PathPromptOptions, UniformListScrollHandle, Window, prelude::*};
use project::{Project, SavedProject};

use super::Workspace;
use crate::{
    menu::{NewProject, OpenFolder},
    open_tabs::OpenTabs,
    pane::Pane,
    project_sheet::{Event, ProjectSheet},
    projects,
    review::Review,
    source_control::SourceControl,
    watching,
};

const LEAVE: Duration = Duration::from_millis(250);

impl Workspace {
    pub(super) fn open_folder(&mut self, folder: PathBuf, cx: &mut Context<Self>) {
        self.open_project(Project::open(&folder), None, cx);
    }

    pub fn draft_project(&mut self, _: &NewProject, window: &mut Window, cx: &mut Context<Self>) {
        let sheet = cx.new(|cx| ProjectSheet::new(window, cx));
        cx.subscribe_in(&sheet, window, Self::handle_sheet).detach();
        self.project_sheet = Some(sheet);
        cx.notify();
    }

    pub fn choose_folder(&mut self, _: &OpenFolder, _: &mut Window, cx: &mut Context<Self>) {
        let paths = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some("Open".into()),
        });
        cx.spawn(async move |this, cx| {
            let choice = paths.await.unwrap_or(Ok(None));
            this.update(cx, |this, cx| this.open_choice(choice, cx))
                .ok();
        })
        .detach();
    }

    pub(super) fn open_choice(
        &mut self,
        choice: gpui::Result<Option<Vec<PathBuf>>>,
        cx: &mut Context<Self>,
    ) {
        match choice {
            Ok(paths) => {
                if let Some(folder) = paths.into_iter().flatten().next() {
                    self.open_folder(folder, cx);
                }
            }
            Err(error) => self.show_result(Err(error), cx),
        }
    }

    fn handle_sheet(
        &mut self,
        sheet: &Entity<ProjectSheet>,
        event: &Event,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.project_sheet.as_ref() != Some(sheet) {
            return;
        }
        match event {
            Event::Dismissed => self.close_sheet(window, cx),
            Event::Created(saved) => match create(saved, cx) {
                Ok(project) => {
                    self.close_sheet(window, cx);
                    self.open_project(Ok(project), Some(saved.name.clone()), cx);
                    self.show_pane(Pane::Files, window, cx);
                }
                Err(error) => {
                    sheet.update(cx, |sheet, cx| sheet.show_problem(error.to_string(), cx));
                }
            },
        }
    }

    fn close_sheet(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(sheet) = self.project_sheet.take() {
            sheet.update(cx, ProjectSheet::leave);
            let removal = cx.spawn(async |this, cx| {
                cx.background_executor().timer(LEAVE).await;
                this.update(cx, |this, cx| {
                    this.leaving_sheet = None;
                    cx.notify();
                })
                .ok();
            });
            self.leaving_sheet = Some((sheet, removal));
        }
        self.focus_handle.focus(window, cx);
        cx.notify();
    }

    pub(super) fn open_project(
        &mut self,
        project: io::Result<Project>,
        saved: Option<String>,
        cx: &mut Context<Self>,
    ) {
        let result = self.keep_edits(cx).and(project).map(|project| {
            self.show_project(project, cx);
            self.expanded_projects.extend(saved.clone());
            self.saved_project = saved;
            self.selected_chat = None;
        });
        self.show_result(result, cx);
        self.refresh_changes(cx).detach();
    }

    fn show_project(&mut self, project: Project, cx: &mut Context<Self>) {
        self.watcher = watching::start(project.folders().to_vec(), self.signals.clone(), cx);
        self.project = Some(project);
        self.tabs = OpenTabs::default();
        self.places.clear();
        self.reverts.clear();
        self.source_control = SourceControl::new(cx);
        self.picker = None;
        self.notice = None;
        self.review
            .update(cx, |review, _| *review = Review::default());
        self.scroll = UniformListScrollHandle::new();
        self.reveal = None;
        self.full_name = None;
    }
}

fn create(saved: &SavedProject, cx: &mut Context<Workspace>) -> io::Result<Project> {
    let project = Project::open_saved(saved)?;
    projects::add(saved.clone(), cx)?;
    Ok(project)
}
