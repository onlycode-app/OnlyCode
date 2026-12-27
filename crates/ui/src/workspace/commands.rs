use std::{io, path::Path, sync::Arc};

use gpui::{AppContext, Context};
use project::{Change, Command, Discard, File, FileDiff, last_message};

use super::{Workspace, notices::NoticeKind, reverts::Undo};
use crate::{diff_view::DiffView, file_view::FileView, open_tabs::Tab, settings};

struct Report {
    committed: Option<String>,
    undone: Option<String>,
    result: io::Result<()>,
}

impl Workspace {
    pub(super) fn run_commands(
        &mut self,
        root: &Path,
        commands: Vec<Command>,
        cx: &mut Context<Self>,
    ) {
        if !self.start_work(cx) {
            return;
        }
        self.source_control.progress = commands.iter().rev().find_map(describe);
        let root = root.to_path_buf();
        let work = cx.background_spawn(async move { run_all(&root, commands) });
        cx.spawn(async move |this, cx| {
            let report = work.await;
            this.update(cx, |this, cx| this.finish_commands(report, cx))
                .ok();
        })
        .detach();
    }

    pub(super) fn discard(&mut self, root: &Path, changes: Vec<Change>, cx: &mut Context<Self>) {
        if !self.start_work(cx) {
            return;
        }
        let root = root.to_path_buf();
        let work = cx.background_spawn(async move { Discard::apply(&root, &changes) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| {
                let result = result.map(|discard| {
                    let text = match discard.count() {
                        1 => "1 file discarded".into(),
                        count => format!("{count} files discarded"),
                    };
                    this.reverts.push(Undo::Files(discard));
                    this.show_notice(text, NoticeKind::Reverted, cx);
                });
                this.finish_work(result, cx);
            })
            .ok();
        })
        .detach();
    }

    pub(super) fn change_index(
        &mut self,
        diff: Arc<FileDiff>,
        index: usize,
        change: fn(&FileDiff, usize) -> io::Result<()>,
        cx: &mut Context<Self>,
    ) {
        if !self.start_work(cx) {
            return;
        }
        let work = cx.background_spawn(async move { change(&diff, index) });
        cx.spawn(async move |this, cx| {
            let result = work.await;
            this.update(cx, |this, cx| this.finish_work(result, cx))
                .ok();
        })
        .detach();
    }

    pub(super) fn reload_everything(&mut self, cx: &mut Context<Self>) -> io::Result<()> {
        self.reload_files(cx);
        self.reveal = None;
        self.full_name = None;
        self.update_diff(cx, DiffView::reload);
        self.refresh_changes(cx).detach();
        let project = self.project.as_mut();
        project.map_or(Ok(()), project::Project::refresh)
    }

    fn start_work(&mut self, cx: &mut Context<Self>) -> bool {
        if self.source_control.is_running {
            return false;
        }
        if settings::get(cx).autosaves
            && let Err(error) = self.keep_edits(cx)
        {
            self.show_result(Err(error), cx);
            return false;
        }
        self.source_control.is_running = true;
        cx.notify();
        true
    }

    fn finish_work(&mut self, result: io::Result<()>, cx: &mut Context<Self>) {
        self.source_control.is_running = false;
        self.source_control.progress = None;
        let reloaded = self.reload_everything(cx);
        self.show_result(result.and(reloaded), cx);
    }

    fn finish_commands(&mut self, report: Report, cx: &mut Context<Self>) {
        self.source_control.message.update(cx, |field, cx| {
            if report.committed.as_deref() == Some(field.content().trim()) {
                field.set_content("", cx);
            } else if let Some(message) = report.undone.filter(|_| field.content().is_empty()) {
                field.set_content(&message, cx);
            }
        });
        self.finish_work(report.result, cx);
    }

    fn reload_files(&mut self, cx: &mut Context<Self>) {
        let files = self.tabs.all().iter().filter_map(Tab::file);
        let saved = files.map(|view| &view.file).filter(|file| file.is_saved());
        let changed = saved.filter_map(|open| {
            let file = File::read(&open.path).ok()?;
            (file.text != open.text).then_some(file)
        });
        for file in changed.collect::<Vec<_>>() {
            let path = file.path.clone();
            let view = FileView::new(file, cx);
            if let Some(open) = self.tabs.find_file_mut(&path) {
                open.reload(view, cx);
            }
        }
    }
}

fn run_all(root: &Path, commands: Vec<Command>) -> Report {
    let mut report = Report {
        committed: None,
        undone: None,
        result: Ok(()),
    };
    for command in commands {
        let last = matches!(command, Command::UndoCommit).then(|| last_message(root));
        if let Err(error) = command.run(root) {
            report.result = Err(error);
            break;
        }
        report.undone = last.and_then(Result::ok).or(report.undone);
        if let Command::Commit(message) | Command::Amend(message) = command {
            report.committed = Some(message);
        }
    }
    report
}

fn describe(command: &Command) -> Option<&'static str> {
    match command {
        Command::Commit(_) | Command::Amend(_) => Some("Committing…"),
        Command::Fetch => Some("Fetching…"),
        Command::Pull | Command::PullWithRebase => Some("Pulling…"),
        Command::Push => Some("Pushing…"),
        Command::Merge(_) => Some("Merging…"),
        Command::Rebase(_) => Some("Rebasing…"),
        _ => None,
    }
}
