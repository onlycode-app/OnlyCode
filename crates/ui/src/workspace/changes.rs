use std::{path::PathBuf, time::Duration};

use futures::{
    FutureExt, StreamExt,
    channel::mpsc::Receiver,
    future::{Either, select},
};
use gpui::{BackgroundExecutor, Context, Task, prelude::*};
use project::Changes;

use super::Workspace;
use crate::settings;

pub const REFRESH_INTERVAL: Duration = Duration::from_secs(2);
pub const SETTLE_DELAY: Duration = Duration::from_millis(50);

impl Workspace {
    pub fn watch_changes(mut signals: Receiver<()>, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let executor = cx.background_executor().clone();
            loop {
                wait_for_change(&mut signals, &executor).await;
                let start = executor.now();
                let Ok(refresh) = this.update(cx, |this, cx| this.refresh_changes(cx)) else {
                    break;
                };
                refresh.await;
                executor.timer(executor.now() - start).await;
            }
        })
        .detach();
    }

    pub fn refresh_changes(&self, cx: &mut Context<Self>) -> Task<()> {
        let Some(project) = &self.project else {
            return Task::ready(());
        };
        self.refresh_diff(cx);
        let folders = project.folders().to_vec();
        let changes = cx.background_spawn(async move { Changes::read(&folders) });
        cx.spawn(async move |this, cx| {
            let changes = changes.await;
            let review = this.update(cx, |this, cx| this.show_changes(changes, cx));
            if let Ok(review) = review {
                review.await;
            }
        })
    }

    fn show_changes(&mut self, changes: Changes, cx: &mut Context<Self>) -> Task<()> {
        if !self.shows(changes.folders()) {
            return Task::ready(());
        }
        if self.source_control.shows_other(&changes.repositories) {
            self.source_control.show(changes.repositories.clone());
            cx.notify();
        }
        self.refresh_review(changes, cx)
    }

    fn refresh_review(&self, changes: Changes, cx: &mut Context<Self>) -> Task<()> {
        let folders: Vec<PathBuf> = changes.folders().cloned().collect();
        let last = self.review.read(cx).files.clone();
        let whitespace = settings::get(cx).whitespace;
        let files = cx.background_spawn(async move { changes.read_files(whitespace, &last) });
        cx.spawn(async move |this, cx| {
            let files = files.await;
            this.update(cx, |this, cx| {
                if this.shows(folders.iter()) {
                    this.review
                        .update(cx, |review, cx| review.set_files(files, cx));
                }
            })
            .ok();
        })
    }

    fn shows<'a>(&self, folders: impl Iterator<Item = &'a PathBuf>) -> bool {
        let project = self.project.as_ref();
        project.is_some_and(|project| folders.eq(project.folders()))
    }
}

async fn wait_for_change(signals: &mut Receiver<()>, executor: &BackgroundExecutor) {
    let interval = executor.timer(REFRESH_INTERVAL);
    if let Either::Left(_) = select(signals.next(), interval).await {
        executor.timer(SETTLE_DELAY).await;
        while let Some(Some(())) = signals.next().now_or_never() {}
    }
}
