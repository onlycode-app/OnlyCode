mod arranging;
mod caret;
mod editing;
mod row;

use std::ops::Range;

use gpui::{
    Context, ListHorizontalSizingBehavior, MouseButton, Pixels, Task, UniformListScrollHandle, div,
    prelude::*, px, uniform_list,
};
use highlight::Span;
use project::File;

use crate::{
    code::{self, Metrics},
    diff_view::{rows::Rows, viewport::Viewport},
    highlighting, settings, tab_characters, theme,
    workspace::Workspace,
};

const SIDE_PADDING: Pixels = px(20.);
const NUMBER_GAP: Pixels = px(32.);

#[derive(Clone, Copy, PartialEq)]
struct Layout {
    width: Option<Pixels>,
    metrics: Metrics,
}

pub struct FileView {
    pub file: File,
    pub lines: Vec<String>,
    pub highlights: Vec<Vec<Span>>,
    highlighted: usize,
    pub autosave: Task<()>,
    pub anchor: usize,
    pub head: usize,
    edits: Vec<(Range<usize>, String)>,
    highlighting: Task<()>,
    longest_line: Option<usize>,
    scroll: UniformListScrollHandle,
    viewport: Viewport,
    layout: Option<Layout>,
    rows: Rows,
    target_line: Option<usize>,
}

impl FileView {
    pub fn new(file: File, cx: &mut Context<Workspace>) -> Self {
        let lines = expand_lines(&file);
        Self {
            highlights: Vec::new(),
            highlighted: 0,
            highlighting: highlight(&file, cx),
            autosave: Task::ready(()),
            anchor: 0,
            head: 0,
            edits: Vec::new(),
            longest_line: code::longest_line(&lines),
            file,
            lines,
            scroll: UniformListScrollHandle::new(),
            viewport: Viewport::default(),
            layout: None,
            rows: Rows::default(),
            target_line: None,
        }
    }

    pub fn render(&self, cx: &mut Context<Workspace>) -> impl IntoElement + use<> {
        let metrics = Metrics::read(cx);
        let list = uniform_list(
            "lines",
            self.rows.len(),
            cx.processor(move |workspace, range: Range<usize>, window, cx| {
                let view = workspace.open_files.active();
                view.map_or_else(Vec::new, |view| {
                    view.render_visible(range, metrics, window, cx)
                })
            }),
        );
        let list = if settings::get(cx).wraps_lines {
            list
        } else {
            list.with_width_from_item(self.longest_line)
                .with_horizontal_sizing_behavior(ListHorizontalSizingBehavior::Unconstrained)
        };
        div()
            .relative()
            .flex_1()
            .min_h_0()
            .mb_4()
            .flex()
            .flex_col()
            .font_family(theme::CODE_FONT)
            .text_size(metrics.font_size)
            .line_height(metrics.line_height)
            .cursor_text()
            .on_mouse_down(MouseButton::Left, cx.listener(Workspace::start_selection))
            .on_mouse_move(cx.listener(Workspace::drag_selection))
            .child(self.viewport.measure())
            .child(list.track_scroll(&self.scroll).flex_1())
    }
}

fn expand_lines(file: &File) -> Vec<String> {
    file.lines().map(tab_characters::expand).collect()
}

fn highlight(file: &File, cx: &mut Context<Workspace>) -> Task<()> {
    let path = file.path.clone();
    let lines = file.lines().map(str::to_owned).collect();
    highlighting::start(
        path.clone(),
        lines,
        cx,
        move |workspace: &mut Workspace, batch| {
            if let Some(view) = workspace.open_files.find_mut(&path) {
                highlighting::replace(&mut view.highlights, &mut view.highlighted, batch);
            }
        },
    )
}
