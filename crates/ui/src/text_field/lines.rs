use std::ops::Range;

use gpui::{Bounds, Pixels, Point, ShapedLine, Size, point, px};

pub const CURSOR_WIDTH: Pixels = px(1.);

pub struct TextLine {
    pub start: usize,
    pub shape: ShapedLine,
}

pub struct Layout {
    pub lines: Vec<TextLine>,
    pub bounds: Bounds<Pixels>,
    pub scroll: Point<Pixels>,
    pub line_height: Pixels,
}

impl Layout {
    pub fn position(&self, offset: usize) -> Point<Pixels> {
        let row = self.row_of(offset);
        let line = &self.lines[row];
        let x = line.shape.x_for_index(offset - line.start);
        self.bounds.origin - self.scroll + point(x, self.line_height * row as f32)
    }

    pub fn offset_at(&self, position: Point<Pixels>) -> usize {
        let position = position - self.bounds.origin + self.scroll;
        let row = (position.y / self.line_height).max(0.) as usize;
        let line = &self.lines[row.min(self.lines.len() - 1)];
        line.start + line.shape.closest_index_for_x(position.x)
    }

    pub fn follow(&mut self, cursor: usize) {
        let last = std::mem::take(&mut self.scroll);
        let cursor = self.position(cursor) - self.bounds.origin;
        self.scroll = point(
            keep_visible(last.x, cursor.x, CURSOR_WIDTH, self.bounds.size.width),
            keep_visible(last.y, cursor.y, self.line_height, self.bounds.size.height),
        );
        let furthest = self.content_size() - self.bounds.size;
        self.scroll.x = self.scroll.x.min(furthest.width.max(px(0.)));
        self.scroll.y = self.scroll.y.min(furthest.height.max(px(0.)));
    }

    pub fn select(&self, selection: &Range<usize>) -> Vec<Bounds<Pixels>> {
        let rows = self.row_of(selection.start)..=self.row_of(selection.end);
        let parts = rows.map(|row| {
            let line = &self.lines[row];
            let end = line.start + line.shape.len();
            let start = self.position(selection.start.max(line.start));
            let mut end_corner = self.position(selection.end.min(end));
            if selection.end > end {
                end_corner.x += self.line_height / 4.;
            }
            Bounds::from_corners(start, end_corner + point(px(0.), self.line_height))
        });
        parts.collect()
    }

    fn row_of(&self, offset: usize) -> usize {
        let after = self.lines.partition_point(|line| line.start <= offset);
        after.saturating_sub(1)
    }

    fn content_size(&self) -> Size<Pixels> {
        let widths = self.lines.iter().map(|line| line.shape.width());
        Size {
            width: widths.fold(px(0.), Pixels::max) + CURSOR_WIDTH,
            height: self.line_height * self.lines.len() as f32,
        }
    }
}

fn keep_visible(last: Pixels, start: Pixels, length: Pixels, room: Pixels) -> Pixels {
    last.min(start).max(start + length - room).max(px(0.))
}
