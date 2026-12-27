mod fit;
pub mod layout;
mod motion;
pub mod propose;
mod repair;
mod saving;
pub mod solve;

use std::time::Instant;

use gpui::{Pixels, Size};

use crate::pane::Pane;
use layout::{Layout, Role};
use motion::Motion;
use propose::{Drag, Landing, landing, propose};
use solve::{Item, Placed, find, solve};

#[derive(Default)]
pub struct Panes {
    layout: Layout,
    area: Size<Pixels>,
    drag: Option<Drag>,
    motion: Motion,
}

impl Panes {
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    pub fn resting(&self, item: Item) -> Option<&Placed> {
        find(self.motion.targets(), item)
    }

    pub fn dragged(&self) -> Option<Item> {
        self.drag.map(|it| it.item)
    }

    pub fn is_dragged(&self, pane: Pane) -> bool {
        matches!(self.dragged(), Some(Item::Pane(it) | Item::Icon(it)) if it == pane)
    }

    pub fn landing(&self) -> Option<Landing> {
        landing(&self.layout, self.drag?, self.area)
    }

    pub fn frame(&mut self, area: Size<Pixels>, now: Instant) -> Vec<Placed> {
        self.area = area;
        self.motion.step(now);
        self.motion.track(self.targets());
        self.motion.drawn()
    }

    pub fn is_moving(&self) -> bool {
        self.motion.is_moving()
    }

    pub fn finish(&mut self) {
        self.motion.finish();
    }

    pub fn adopt(&mut self, next: Layout, now: Instant) -> bool {
        let is_changed = next != self.layout;
        if self.motion.targets().is_empty() {
            self.layout = next;
            return is_changed;
        }
        self.motion.step(now);
        for pane in Pane::ALL {
            if let Some(start) = self.start_of(pane, &next) {
                self.motion.start_from(start);
            }
        }
        self.layout = next;
        self.motion.aim(self.targets());
        is_changed
    }

    pub fn drag(&mut self, drag: Drag) {
        self.drag = Some(drag);
    }

    pub fn drop_dragged(&mut self, now: Instant) -> bool {
        let next = self
            .drag
            .and_then(|it| propose(&self.layout, it, self.area));
        self.end_drag(next, now)
    }

    pub fn cancel_drag(&mut self, now: Instant) {
        self.end_drag(None, now);
    }

    pub fn lose_drag(&mut self, now: Instant) -> bool {
        if self.drag.is_some_and(|it| it.is_live()) {
            return self.drop_dragged(now);
        }
        self.end_drag(None, now)
    }

    fn end_drag(&mut self, next: Option<Layout>, now: Instant) -> bool {
        let Some(drag) = self.drag.take() else {
            return false;
        };
        let has_moved = next.is_some();
        let is_changed = self.adopt(next.unwrap_or_else(|| self.layout.clone()), now);
        if drag.item == Item::Bar {
            self.throw_bar(drag, has_moved);
        }
        is_changed
    }

    fn throw_bar(&mut self, drag: Drag, has_moved: bool) {
        let Some(bar) = self.resting(Item::Bar) else {
            return;
        };
        let by = drag.at - drag.grabbed_at - bar.bounds.origin;
        let sidebar = self.layout.column(Role::Sidebar);
        for slot in &sidebar.slots {
            self.motion.throw(Item::Icon(slot.pane), by);
            if has_moved && slot.is_open {
                self.motion.throw(Item::Pane(slot.pane), by);
            }
        }
        self.motion.throw(Item::Bar, by);
    }

    fn start_of(&self, pane: Pane, next: &Layout) -> Option<Placed> {
        let role = next.role_of(pane);
        let has_arrived = role != self.layout.role_of(pane);
        let is_shown = |layout: &Layout| layout.column(role).is_shown();
        let is_revealed = !is_shown(&self.layout) && is_shown(next);
        if !has_arrived && (!is_revealed || self.motion.moves(Item::Pane(pane))) {
            return None;
        }
        let mut start = next.clone();
        if is_revealed {
            start.toggle_column(role);
        } else if role == Role::Stack {
            start.close(pane);
        }
        find(&solve(&start, self.area), Item::Pane(pane)).copied()
    }

    fn targets(&self) -> Vec<Placed> {
        let live = self.drag.filter(Drag::is_live);
        let live = live.and_then(|it| propose(&self.layout, it, self.area));
        solve(live.as_ref().unwrap_or(&self.layout), self.area)
    }
}

#[cfg(test)]
mod tests;
