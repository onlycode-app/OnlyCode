use std::{cmp::Ordering, ops::Range};

use gpui::{App, Div, Pixels, Window, div, prelude::*, px};

use super::{FileView, NUMBER_GAP, SIDE_PADDING};
use crate::{
    code::{self, Metrics},
    diff_view::{
        rows::{Row, wrapping::Piece},
        selection::{TextPoint, covers_line_end},
    },
    theme,
};

const CARET_WIDTH: Pixels = px(2.);

impl FileView {
    pub(super) fn render_visible(
        &self,
        range: Range<usize>,
        metrics: Metrics,
        window: &Window,
        cx: &App,
    ) -> Vec<Div> {
        let number_width = metrics.number_width(self.lines.len());
        let advance = metrics.advance(cx);
        let caret = self.locate(self.head, window, cx);
        let selected = self.selected_points();
        range
            .filter_map(|row| match self.rows.get(row)? {
                Row::Line { line, piece } => Some(
                    self.render_row(*line, piece, number_width, advance, &selected)
                        .h(metrics.line_height)
                        .children(
                            caret
                                .filter(|(caret_row, _)| *caret_row == row)
                                .map(|(_, x)| render_caret(number_width + x)),
                        ),
                ),
                Row::Filler | Row::Fold(_) => None,
            })
            .collect()
    }

    fn render_row(
        &self,
        line: usize,
        piece: &Piece,
        number_width: Pixels,
        advance: Pixels,
        selected: &Range<TextPoint>,
    ) -> Div {
        let start = piece.range.start;
        let spans = self.highlights.get(line).map_or(&[][..], Vec::as_slice);
        let spans = code::clip(spans, &piece.range);
        let text = &self.lines[line][piece.range.clone()];
        let is_selected_empty = self.lines[line].is_empty() && covers_line_end(selected, line);
        let selected = selected_in(selected, line, &piece.range);
        let selected = selected.map(|range| (range, theme::selection()));
        let number = (start == 0).then(|| (line + 1).to_string());
        div()
            .debug_selector(|| match start {
                0 => format!("line-{line}"),
                _ => format!("line-{line}-from-{start}"),
            })
            .relative()
            .flex()
            .px(SIDE_PADDING)
            .whitespace_nowrap()
            .child(
                div()
                    .w(number_width)
                    .mr(NUMBER_GAP)
                    .flex_none()
                    .text_right()
                    .text_color(theme::line_number())
                    .children(number),
            )
            .child(
                div()
                    .flex_none()
                    .pl(advance * piece.indent as f32)
                    .child(match selected {
                        Some(selected) => code::render_change(text, &spans, &[selected]),
                        None => code::render(text, &spans),
                    }),
            )
            .children(is_selected_empty.then(|| code::render_selected_empty_line(line, advance)))
    }
}

fn selected_in(
    selected: &Range<TextPoint>,
    line: usize,
    piece: &Range<usize>,
) -> Option<Range<usize>> {
    let offset = |point: TextPoint| match point.line.cmp(&line) {
        Ordering::Less => piece.start,
        Ordering::Equal => point.offset.clamp(piece.start, piece.end),
        Ordering::Greater => piece.end,
    };
    let (start, end) = (offset(selected.start), offset(selected.end));
    (start < end).then(|| start - piece.start..end - piece.start)
}

fn render_caret(x: Pixels) -> Div {
    div()
        .debug_selector(|| "caret".into())
        .absolute()
        .left(SIDE_PADDING + NUMBER_GAP + x)
        .w(CARET_WIDTH)
        .h_full()
        .bg(theme::accent())
}
