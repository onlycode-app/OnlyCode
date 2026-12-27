mod drawing;
mod purpose;

use gpui::{Context, Entity, EventEmitter, Focusable, ScrollHandle, Window, prelude::*};
use project::Command;

use crate::text_field::{Event as FieldEvent, TextField};
pub use purpose::Purpose;

gpui::actions!(picker, [Dismiss, SelectNext, SelectPrevious]);

pub enum Event {
    Dismissed,
    Chosen(Command),
}

#[derive(Clone)]
pub struct Item {
    pub label: String,
    pub detail: &'static str,
    pub command: Command,
}

pub struct Picker {
    purpose: Purpose,
    field: Entity<TextField>,
    items: Option<Vec<Item>>,
    selected: usize,
    scroll: ScrollHandle,
}

impl EventEmitter<Event> for Picker {}

impl Picker {
    pub fn new(purpose: Purpose, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let field = cx.new(|cx| TextField::new(purpose.title(), cx));
        cx.subscribe(&field, Self::handle_field).detach();
        field.focus_handle(cx).focus(window, cx);
        Self {
            purpose,
            field,
            items: None,
            selected: 0,
            scroll: ScrollHandle::new(),
        }
    }

    pub fn show(&mut self, items: Vec<Item>, cx: &mut Context<Self>) {
        self.items = Some(items);
        cx.notify();
    }

    fn matches(&self, cx: &Context<Self>) -> Vec<Item> {
        let typed = self.field.read(cx).content().trim();
        let filter = typed.to_lowercase();
        let items = self.items.iter().flatten();
        let found = items.filter(|item| item.label.to_lowercase().contains(&filter));
        let is_known = self.items.iter().flatten().any(|item| item.label == typed);
        let creation = self.purpose.create(typed).filter(|_| !is_known);
        found.cloned().chain(creation).collect()
    }

    fn handle_field(&mut self, _: Entity<TextField>, event: &FieldEvent, cx: &mut Context<Self>) {
        match event {
            FieldEvent::Changed => self.select(0, cx),
            FieldEvent::Submitted => self.choose(self.selected, cx),
        }
    }

    fn choose(&self, index: usize, cx: &mut Context<Self>) {
        if let Some(item) = self.matches(cx).into_iter().nth(index) {
            cx.emit(Event::Chosen(item.command));
        }
    }

    fn select(&mut self, index: usize, cx: &mut Context<Self>) {
        self.selected = index;
        self.scroll.scroll_to_item(index);
        cx.notify();
    }

    fn select_next(&mut self, _: &SelectNext, _: &mut Window, cx: &mut Context<Self>) {
        let last = self.matches(cx).len().saturating_sub(1);
        self.select((self.selected + 1).min(last), cx);
    }

    fn select_previous(&mut self, _: &SelectPrevious, _: &mut Window, cx: &mut Context<Self>) {
        self.select(self.selected.saturating_sub(1), cx);
    }
}
