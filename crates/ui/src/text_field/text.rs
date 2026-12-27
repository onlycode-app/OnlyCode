use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Start,
    End,
    Previous,
    Next,
    PreviousWord,
    NextWord,
}

#[derive(Default)]
pub struct Text {
    content: String,
    anchor: usize,
    cursor: usize,
    marked: Option<Range<usize>>,
}

impl Text {
    pub fn new(content: &str) -> Self {
        Self {
            content: content.to_owned(),
            anchor: content.len(),
            cursor: content.len(),
            marked: None,
        }
    }

    pub fn content(&self) -> &str {
        &self.content
    }

    pub fn cursor(&self) -> usize {
        self.cursor
    }

    pub fn marked(&self) -> Option<Range<usize>> {
        self.marked.clone()
    }

    pub fn unmark(&mut self) {
        self.marked = None;
    }

    pub fn selection(&self) -> Range<usize> {
        self.anchor.min(self.cursor)..self.anchor.max(self.cursor)
    }

    pub fn is_reversed(&self) -> bool {
        self.cursor < self.anchor
    }

    pub fn selected(&self) -> &str {
        &self.content[self.selection()]
    }

    pub fn select(&mut self, range: Range<usize>) {
        (self.anchor, self.cursor) = (range.start, range.end);
    }

    pub fn move_to(&mut self, offset: usize, selects: bool) {
        self.cursor = offset;
        if !selects {
            self.anchor = offset;
        }
    }

    pub fn go(&mut self, place: Place, selects: bool) {
        let selection = self.selection();
        let offset = match place {
            Place::Previous if !selects && !selection.is_empty() => selection.start,
            Place::Next if !selects && !selection.is_empty() => selection.end,
            _ => self.find(place),
        };
        self.move_to(offset, selects);
    }

    pub fn erase(&mut self, place: Place) {
        if self.selection().is_empty() {
            self.move_to(self.find(place), true);
        }
        self.replace(None, "");
    }

    pub fn replace(&mut self, range: Option<Range<usize>>, text: &str) -> Range<usize> {
        let marked = self.marked.take();
        let range = range.or(marked).unwrap_or_else(|| self.selection());
        let text: String = text.chars().filter(|it| !it.is_control()).collect();
        self.content.replace_range(range.clone(), &text);
        let inserted = range.start..range.start + text.len();
        self.move_to(inserted.end, false);
        inserted
    }

    pub fn replace_and_mark(&mut self, range: Option<Range<usize>>, text: &str) -> Range<usize> {
        let inserted = self.replace(range, text);
        self.marked = (!inserted.is_empty()).then(|| inserted.clone());
        inserted
    }

    pub fn range_in_utf16(&self, range: Range<usize>) -> Range<usize> {
        let count = |end: usize| self.content[..end].encode_utf16().count();
        count(range.start)..count(range.end)
    }

    pub fn range_in_utf8(&self, range: Range<usize>) -> Range<usize> {
        let find = |target: usize| {
            let mut count = 0;
            let mut characters = self.content.char_indices();
            let found = characters.find(|(_, character)| {
                let is_found = count >= target;
                count += character.len_utf16();
                is_found
            });
            found.map_or(self.content.len(), |(offset, _)| offset)
        };
        find(range.start)..find(range.end)
    }

    fn find(&self, place: Place) -> usize {
        let (before, after) = self.content.split_at(self.cursor);
        match place {
            Place::Start => 0,
            Place::End => self.content.len(),
            Place::Previous => {
                let last = before.graphemes(true).next_back();
                self.cursor - last.map_or(0, str::len)
            }
            Place::Next => self.cursor + after.graphemes(true).next().map_or(0, str::len),
            Place::PreviousWord => {
                let last = before.unicode_word_indices().next_back();
                last.map_or(0, |(offset, _)| offset)
            }
            Place::NextWord => {
                let first = after.unicode_word_indices().next();
                first.map_or(self.content.len(), |(offset, word)| {
                    self.cursor + offset + word.len()
                })
            }
        }
    }
}
