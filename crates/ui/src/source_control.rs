pub mod choice;
mod commit_box;
mod header;
pub mod menus;
mod primary;
pub mod rows;

use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    rc::Rc,
};

use gpui::{App, Context, Div, Entity, Focusable, Window, div, prelude::*};
use project::Repository;

use crate::{change_list, text_field::TextField, workspace::Workspace};
use choice::Menu;
use rows::{Group, Row};

pub struct SourceControl {
    pub repositories: Vec<Repository>,
    pub is_loaded: bool,
    pub message: Entity<TextField>,
    pub is_running: bool,
    pub progress: Option<&'static str>,
    pub menu: Option<Menu>,
    pub rows: Rc<[Row]>,
    selected: Option<PathBuf>,
    collapsed: HashSet<(PathBuf, Group)>,
}

impl SourceControl {
    pub fn new(cx: &mut App) -> Self {
        Self {
            repositories: Vec::new(),
            is_loaded: false,
            message: cx.new(|cx| TextField::multiline("Message", cx)),
            is_running: false,
            progress: None,
            menu: None,
            rows: Rc::new([]),
            selected: None,
            collapsed: HashSet::new(),
        }
    }

    pub fn shows_other(&self, repositories: &[Repository]) -> bool {
        !self.is_loaded || self.repositories != repositories
    }

    pub fn show(&mut self, repositories: Vec<Repository>, cx: &mut App) {
        self.repositories = repositories;
        self.is_loaded = true;
        self.arrange(cx);
    }

    pub fn find(&self, root: &Path) -> Option<&Repository> {
        self.repositories.iter().find(|it| it.root == root)
    }

    pub fn selected(&self) -> Option<&Repository> {
        let selected = self.selected.as_deref().and_then(|root| self.find(root));
        selected.or_else(|| self.repositories.first())
    }

    pub fn select(&mut self, root: &Path, cx: &mut App) {
        self.selected = Some(root.to_path_buf());
        self.arrange(cx);
    }

    pub fn toggle_group(&mut self, root: &Path, group: Group, cx: &mut App) {
        let key = (root.to_path_buf(), group);
        if !self.collapsed.remove(&key) {
            self.collapsed.insert(key);
        }
        self.arrange(cx);
    }

    pub fn row_of(&self, path: &Path) -> Option<usize> {
        self.rows.iter().position(|row| row.is_file(path))
    }

    pub fn is_typing(&self, window: &Window, cx: &App) -> bool {
        self.message.focus_handle(cx).is_focused(window)
    }

    fn arrange(&mut self, cx: &mut App) {
        self.rows = rows::arrange(&self.repositories, &self.collapsed).into();
        let selected = self.selected();
        let branch = selected.and_then(|repository| repository.branch.clone());
        let placeholder = branch.map_or("Message".into(), |it| format!("Message for {it}"));
        self.message
            .update(cx, |field, cx| field.set_placeholder(placeholder, cx));
    }
}

pub fn render(workspace: &Workspace, cx: &mut Context<Workspace>) -> Div {
    let control = &workspace.source_control;
    let repository = control.selected();
    let commit_box = repository.map(|repository| commit_box::render(control, repository, cx));
    let menu = control.menu.as_ref().map(|menu| menu.render(cx));
    div()
        .flex_1()
        .min_h_0()
        .flex()
        .flex_col()
        .child(header::render(repository, cx))
        .children(commit_box)
        .child(change_list::render(workspace, cx))
        .children(menu)
}
