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
    Above,
    Below,
}

#[derive(Default)]
pub struct Text {
    content: String,
    anchor: usize,
    cursor: usize,
    marked: Option<Range<usize>>,
    is_multiline: bool,
}

impl Text {
    pub fn multiline() -> Self {
        Self {
            is_multiline: true,
            ..Self::default()
        }
    }

    pub fn is_multiline(&self) -> bool {
        self.is_multiline
    }

    pub fn reset(&mut self, content: &str) {
        content.clone_into(&mut self.content);
        self.move_to(content.len(), false);
        self.marked = None;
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
        let text: String = text.chars().filter(|it| self.accepts(*it)).collect();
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

    fn accepts(&self, character: char) -> bool {
        !character.is_control() || (self.is_multiline && character == '\n')
    }

    fn find_above(&self) -> usize {
        let start = line_start(&self.content[..self.cursor]);
        let Some(end) = start.checked_sub(1) else {
            return 0;
        };
        let above = line_start(&self.content[..end]);
        above + self.find_column(&self.content[above..end])
    }

    fn find_below(&self) -> usize {
        let after = &self.content[self.cursor..];
        let Some(end) = after.find('\n') else {
            return self.content.len();
        };
        let below = self.cursor + end + 1;
        let line = self.content[below..].split('\n').next().unwrap_or_default();
        below + self.find_column(line)
    }

    fn find_column(&self, line: &str) -> usize {
        let start = line_start(&self.content[..self.cursor]);
        let column = self.content[start..self.cursor].graphemes(true).count();
        line.graphemes(true).take(column).map(str::len).sum()
    }

    fn find(&self, place: Place) -> usize {
        let (before, after) = self.content.split_at(self.cursor);
        match place {
            Place::Start => line_start(before),
            Place::End => self.cursor + after.find('\n').unwrap_or(after.len()),
            Place::Above => self.find_above(),
            Place::Below => self.find_below(),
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

fn line_start(before: &str) -> usize {
    before.rfind('\n').map_or(0, |index| index + 1)
}
