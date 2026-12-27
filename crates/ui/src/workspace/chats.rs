use gpui::{Context, Window};
use project::Project;

use super::Workspace;
use crate::{menu::NewProject, projects};

#[derive(Clone, PartialEq, Eq)]
pub struct OpenChat {
    pub project: String,
    pub chat: usize,
}

impl Workspace {
    pub fn is_project_open(&self, name: &str) -> bool {
        self.saved_project.as_deref() == Some(name)
    }

    pub fn is_project_expanded(&self, name: &str) -> bool {
        self.expanded_projects.contains(name)
    }

    pub fn press_project(&mut self, name: &str, cx: &mut Context<Self>) {
        if !self.is_project_open(name) {
            self.open_saved_project(name, cx);
        } else if !self.expanded_projects.remove(name) {
            self.expanded_projects.insert(name.to_owned());
        }
        cx.notify();
    }

    pub fn select_chat(&mut self, chat: OpenChat, cx: &mut Context<Self>) {
        if !self.is_project_open(&chat.project) {
            self.open_saved_project(&chat.project, cx);
        }
        if self.is_project_open(&chat.project) {
            self.selected_chat = Some(chat);
        }
        cx.notify();
    }

    pub fn start_chat(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(project) = self.saved_project.clone() else {
            return self.draft_project(&NewProject, window, cx);
        };
        let result = projects::add_chat(&project, cx);
        if result.is_ok() {
            self.expanded_projects.insert(project.clone());
            self.selected_chat = Some(OpenChat { project, chat: 0 });
        }
        self.show_result(result, cx);
    }

    fn open_saved_project(&mut self, name: &str, cx: &mut Context<Self>) {
        let mut saved = projects::saved(cx).iter();
        if let Some(saved) = saved.find(|saved| saved.name == name) {
            self.open_project(Project::open_saved(saved), Some(name.to_owned()), cx);
        }
    }
}
