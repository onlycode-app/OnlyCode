use std::ops::Range;

use gpui::Context;

use super::{FileView, expand_lines, highlight};
use crate::{code, workspace::Workspace};

const INDENT: &str = "    ";

impl FileView {
    pub fn insert(&mut self, text: &str, cx: &mut Context<Workspace>) {
        let selected = self.selected();
        self.replace(selected, text, cx);
    }

    pub fn break_line(&mut self, cx: &mut Context<Workspace>) {
        let uses_returns = self.file.text.contains("\r\n");
        self.insert(if uses_returns { "\r\n" } else { "\n" }, cx);
    }

    pub fn delete(&mut self, cx: &mut Context<Workspace>) {
        if self.anchor == self.head {
            self.anchor = self.offset_before(self.head);
        }
        self.insert("", cx);
    }

    pub fn indent(&mut self, cx: &mut Context<Workspace>) {
        let selected = self.selected();
        if selected.is_empty() {
            return self.insert(INDENT, cx);
        }
        let before = &self.file.text[..selected.start];
        let start = before.rfind('\n').map_or(0, |ending| ending + 1);
        let lines = self.file.text[start..selected.end].split_inclusive('\n');
        let indented: String = lines.flat_map(|line| [INDENT, line]).collect();
        self.replace(start..selected.end, &indented, cx);
        self.anchor = start;
    }

    pub fn undo(&mut self, cx: &mut Context<Workspace>) {
        if let Some((range, text)) = self.edits.pop() {
            self.splice(range, &text, cx);
        }
    }

    fn replace(&mut self, range: Range<usize>, text: &str, cx: &mut Context<Workspace>) {
        if range.is_empty() && text.is_empty() {
            return;
        }
        let replaced = self.file.text[range.clone()].to_owned();
        self.edits
            .push((range.start..range.start + text.len(), replaced));
        self.splice(range, text, cx);
    }

    fn splice(&mut self, range: Range<usize>, text: &str, cx: &mut Context<Workspace>) {
        let first = self.file.text[..range.start].matches('\n').count();
        let removed = self.file.text[range.clone()].matches('\n').count();
        let end = range.start + text.len();
        self.file.text.replace_range(range, text);
        self.place_caret(end);
        self.lines = expand_lines(&self.file);
        self.longest_line = code::longest_line(&self.lines);
        self.keep_colors(first, removed, text.matches('\n').count());
        self.highlighted = 0;
        self.highlighting = highlight(&self.file, cx);
        if let Some(layout) = self.layout {
            self.rows = self.wrap_lines(layout, cx);
        }
        self.autosave = Workspace::schedule_autosave(self.file.path.clone(), cx);
    }

    fn keep_colors(&mut self, first: usize, removed: usize, added: usize) {
        if first + removed >= self.highlights.len() {
            self.highlights.truncate(first);
            return;
        }
        let new_lines = vec![Vec::new(); added];
        self.highlights
            .splice(first + 1..=first + removed, new_lines);
        let line = &self.lines[first];
        self.highlights[first].retain(|(range, _)| line.get(range.clone()).is_some());
    }
}
