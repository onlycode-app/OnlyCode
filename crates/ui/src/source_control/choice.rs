use std::path::PathBuf;

use gpui::{AnyElement, Context, Pixels, Point, div, prelude::*};
use project::{Change, Command, Repository};

use crate::{picker::Purpose, popup, workspace::Workspace};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CommitKind {
    Commit,
    Amend,
    CommitAndPush,
    CommitAndSync,
}

#[derive(Clone)]
pub enum Choice {
    Run(Vec<Command>),
    Commit(CommitKind),
    Discard(Vec<Change>),
    OpenFile(PathBuf),
    CopyPath(PathBuf),
    Reveal(PathBuf),
    Pick(Purpose),
}

pub type Item = (String, Choice);

pub struct Menu {
    pub root: PathBuf,
    pub position: Point<Pixels>,
    pub sections: Vec<Vec<Item>>,
}

impl CommitKind {
    pub fn commands(
        self,
        repository: &Repository,
        message: String,
    ) -> Result<Vec<Command>, &'static str> {
        let has_staged = !repository.staged.is_empty();
        if !repository.conflicts.is_empty() {
            return Err("Resolve the conflicts, then stage these files.");
        }
        if self == Self::Amend {
            return if message.is_empty() && !has_staged {
                Err("Stage a change or write a new message to amend the last commit.")
            } else {
                Ok(vec![Command::Amend(message)])
            };
        }
        if message.is_empty() {
            return Err("Write a message to commit.");
        }
        let mut commands = Vec::new();
        if !has_staged && repository.operation.is_none() {
            commands.push(Command::StageAll);
        }
        commands.push(Command::Commit(message));
        match self {
            Self::CommitAndPush => commands.push(Command::Push),
            Self::CommitAndSync => commands.extend(sync(repository)),
            Self::Commit | Self::Amend => {}
        }
        Ok(commands)
    }
}

pub fn sync(repository: &Repository) -> Vec<Command> {
    if repository.upstream.is_some() {
        vec![Command::Pull, Command::Push]
    } else {
        vec![Command::Push]
    }
}

impl Menu {
    pub fn render(&self, cx: &mut Context<Workspace>) -> AnyElement {
        let mut list = div()
            .id("source-control-menu")
            .debug_selector(|| "source-control-menu".into())
            .on_mouse_down_out(cx.listener(|this, _, _, cx| this.close_menu(cx)));
        let sections = self.sections.iter().filter(|items| !items.is_empty());
        for (index, items) in sections.enumerate() {
            if index > 0 {
                list = list.child(popup::render_separator());
            }
            for (label, choice) in items {
                let (root, choice) = (self.root.clone(), choice.clone());
                list = list.child(popup::render_item(label.clone()).on_click(cx.listener(
                    move |this, _, window, cx| this.choose(&root, choice.clone(), window, cx),
                )));
            }
        }
        popup::render(self.position, list)
    }
}
