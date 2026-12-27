use std::ops::Range;

use gpui::{App, Pixels, Point, ScrollStrategy, Window};

use super::{FileView, NUMBER_GAP, SIDE_PADDING};
use crate::{
    code::{self, Metrics},
    diff_view::{rows::Row, selection::TextPoint},
    tab_characters,
};

impl FileView {
    pub fn selected(&self) -> Range<usize> {
        self.anchor.min(self.head)..self.anchor.max(self.head)
    }

    pub fn place_caret(&mut self, offset: usize) {
        self.anchor = offset;
        self.head = offset;
    }

    pub fn move_caret(&mut self, key: &str, window: &Window, cx: &App) {
        let target = match key {
            "left" => Some(self.offset_before(self.head)),
            "right" => Some(self.offset_after(self.head)),
            "up" => self.offset_in_row(-1, window, cx),
            _ => self.offset_in_row(1, window, cx),
        };
        if let Some(offset) = target {
            self.place_caret(offset);
        }
    }

    pub fn reveal_caret(&self, window: &Window, cx: &App) {
        if let Some((row, _)) = self.locate(self.head, window, cx) {
            self.scroll.scroll_to_item(row, ScrollStrategy::Nearest);
        }
    }

    pub fn offset_at(&self, position: Point<Pixels>, window: &Window, cx: &App) -> Option<usize> {
        let metrics = Metrics::read(cx);
        let list = &self.scroll.0.borrow().base_handle;
        let origin = list.bounds().origin + list.offset();
        let row = ((position.y - origin.y) / metrics.line_height).max(0.) as usize;
        let row = row.min(self.rows.len().checked_sub(1)?);
        let left = SIDE_PADDING + metrics.number_width(self.lines.len()) + NUMBER_GAP;
        self.offset_near(row, position.x - origin.x - left, window, cx)
    }

    pub(super) fn offset_before(&self, offset: usize) -> usize {
        let before = &self.file.text[..offset];
        let before = before
            .strip_suffix("\r\n")
            .or_else(|| before.strip_suffix(|_: char| true));
        before.map_or(0, str::len)
    }

    fn offset_after(&self, offset: usize) -> usize {
        let after = &self.file.text[offset..];
        let rest = after
            .strip_prefix("\r\n")
            .or_else(|| after.strip_prefix(|_: char| true));
        self.file.text.len() - rest.map_or(0, str::len)
    }

    pub(super) fn selected_points(&self) -> Range<TextPoint> {
        let selected = self.selected();
        self.shown_point(selected.start)..self.shown_point(selected.end)
    }

    fn shown_point(&self, offset: usize) -> TextPoint {
        let before = &self.file.text[..offset];
        let start = before.rfind('\n').map_or(0, |ending| ending + 1);
        TextPoint {
            line: before.matches('\n').count(),
            offset: tab_characters::expand(&before[start..]).len(),
        }
    }

    pub(super) fn locate(
        &self,
        offset: usize,
        window: &Window,
        cx: &App,
    ) -> Option<(usize, Pixels)> {
        let point = self.shown_point(offset);
        let mut row = self.rows.row_of(point.line as f32) as usize;
        while let Some(Row::Line { line, piece }) = self.rows.get(row + 1)
            && *line == point.line
            && piece.range.start <= point.offset
        {
            row += 1;
        }
        let Row::Line { line, piece } = self.rows.get(row)? else {
            return None;
        };
        let metrics = Metrics::read(cx);
        let text = &self.lines[*line][piece.range.clone()];
        let layout = code::shape(text, metrics, window);
        let x = layout.x_for_index(point.offset - piece.range.start);
        Some((row, metrics.advance(cx) * piece.indent as f32 + x))
    }

    fn offset_in_row(&self, step: isize, window: &Window, cx: &App) -> Option<usize> {
        let (row, x) = self.locate(self.head, window, cx)?;
        self.offset_near(row.checked_add_signed(step)?, x, window, cx)
    }

    fn offset_near(&self, row: usize, x: Pixels, window: &Window, cx: &App) -> Option<usize> {
        let Row::Line { line, piece } = self.rows.get(row)? else {
            return None;
        };
        let metrics = Metrics::read(cx);
        let text = &self.lines[*line][piece.range.clone()];
        let x = x - metrics.advance(cx) * piece.indent as f32;
        let shown = code::shape(text, metrics, window).closest_index_for_x(x);
        let shown = piece.range.start + shown;
        let before = self.file.text.split_inclusive('\n').take(*line);
        let start: usize = before.map(str::len).sum();
        let source = self.file.lines().nth(*line)?;
        let offset = start + tab_characters::shrink(source, shown);
        let is_next_row = shown == piece.range.end && shown < self.lines[*line].len();
        Some(if is_next_row {
            self.offset_before(offset)
        } else {
            offset
        })
    }
}
