use std::path::{Path, PathBuf};

use futures::{
    StreamExt,
    channel::mpsc::{UnboundedSender, unbounded},
};
use gpui::{AppContext, Context, Task};
use highlight::{Highlighter, Span};

use crate::tab_characters;

const LINES_PER_BATCH: usize = 500;

pub type Batch = Vec<Vec<Span>>;

pub fn start<T: 'static>(
    path: PathBuf,
    lines: Vec<String>,
    cx: &mut Context<T>,
    show: impl Fn(&mut T, Batch) + 'static,
) -> Task<()> {
    let (sender, mut batches) = unbounded();
    let work = cx.background_spawn(async move { send_batches(&path, &lines, &sender) });
    cx.spawn(async move |view, cx| {
        while let Some(batch) = batches.next().await {
            let update = view.update(cx, |view, cx| {
                show(view, batch);
                cx.notify();
            });
            update.ok();
        }
        work.await;
    })
}

pub fn replace(highlights: &mut Batch, highlighted: &mut usize, batch: Batch) {
    for spans in batch {
        match highlights.get_mut(*highlighted) {
            Some(last) => *last = spans,
            None => highlights.push(spans),
        }
        *highlighted += 1;
    }
}

fn send_batches(path: &Path, lines: &[String], sender: &UnboundedSender<Batch>) {
    let first_line = lines.first().map_or("", String::as_str);
    let Some(mut highlighter) = Highlighter::new(path, first_line) else {
        return;
    };
    for chunk in lines.chunks(LINES_PER_BATCH) {
        let spans = chunk
            .iter()
            .map(|line| tab_characters::shift(line, highlighter.highlight(line)));
        if sender.unbounded_send(spans.collect()).is_err() {
            return;
        }
    }
}
