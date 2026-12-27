use std::ops::Range;

use gpui::{Bounds, Context, EntityInputHandler, Pixels, Point, UTF16Selection, Window, point, px};

use super::TextField;

impl EntityInputHandler for TextField {
    fn text_for_range(
        &mut self,
        range: Range<usize>,
        adjusted: &mut Option<Range<usize>>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<String> {
        let range = self.text.range_in_utf8(range);
        adjusted.replace(self.text.range_in_utf16(range.clone()));
        Some(self.content()[range].to_owned())
    }

    fn selected_text_range(
        &mut self,
        _: bool,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<UTF16Selection> {
        Some(UTF16Selection {
            range: self.text.range_in_utf16(self.text.selection()),
            reversed: self.text.is_reversed(),
        })
    }

    fn marked_text_range(&self, _: &mut Window, _: &mut Context<Self>) -> Option<Range<usize>> {
        self.text
            .marked()
            .map(|range| self.text.range_in_utf16(range))
    }

    fn unmark_text(&mut self, _: &mut Window, cx: &mut Context<Self>) {
        self.text.unmark();
        cx.notify();
    }

    fn replace_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range.map(|range| self.text.range_in_utf8(range));
        self.text.replace(range, text);
        self.change(cx);
    }

    fn replace_and_mark_text_in_range(
        &mut self,
        range: Option<Range<usize>>,
        text: &str,
        selected: Option<Range<usize>>,
        _: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let range = range.map(|range| self.text.range_in_utf8(range));
        let inserted = self.text.replace_and_mark(range, text);
        if let Some(selected) = selected {
            let start = self.text.range_in_utf16(inserted).start;
            let selected = start + selected.start..start + selected.end;
            self.text.select(self.text.range_in_utf8(selected));
        }
        self.change(cx);
    }

    fn bounds_for_range(
        &mut self,
        range: Range<usize>,
        bounds: Bounds<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let layout = self.layout.as_ref()?;
        let range = self.text.range_in_utf8(range);
        let shift = bounds.origin - layout.bounds.origin;
        let end = layout.position(range.end) + point(px(0.), layout.line_height);
        Some(Bounds::from_corners(
            layout.position(range.start) + shift,
            end + shift,
        ))
    }

    fn character_index_for_point(
        &mut self,
        point: Point<Pixels>,
        _: &mut Window,
        _: &mut Context<Self>,
    ) -> Option<usize> {
        let offset = self.offset_at(point);
        Some(self.text.range_in_utf16(0..offset).end)
    }
}
