use gpui::{Pixels, px};

use super::fit;
use crate::pane::Pane;

pub const DEFAULT_WIDTH: Pixels = px(240.);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Side {
    Left,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Sidebar,
    Stack,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Slot {
    pub pane: Pane,
    pub is_open: bool,
    pub share: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub width: Pixels,
    pub is_hidden: bool,
    pub slots: Vec<Slot>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Layout {
    pub(super) sidebar: Side,
    pub(super) columns: [Column; 2],
}

impl Side {
    pub fn other(self) -> Self {
        match self {
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    pub fn distance(self, x: Pixels, window: Pixels) -> Pixels {
        match self {
            Self::Left => x,
            Self::Right => window - x,
        }
    }
}

impl Role {
    pub const ALL: [Self; 2] = [Self::Sidebar, Self::Stack];
}

impl Slot {
    pub fn new(pane: Pane) -> Self {
        Self {
            pane,
            is_open: true,
            share: 1.,
        }
    }
}

impl Column {
    pub fn new(width: Pixels, is_hidden: bool, slots: Vec<Slot>) -> Self {
        Self {
            width,
            is_hidden,
            slots,
        }
    }

    pub fn is_shown(&self) -> bool {
        !self.is_hidden && self.slots.iter().any(|it| it.is_open)
    }

    pub fn position(&self, pane: Pane) -> Option<usize> {
        self.slots.iter().position(|it| it.pane == pane)
    }

    pub fn open_panes(&self) -> impl Iterator<Item = Pane> {
        self.slots.iter().filter(|it| it.is_open).map(|it| it.pane)
    }
}

impl Default for Layout {
    fn default() -> Self {
        let empty = || Column::new(DEFAULT_WIDTH, false, Vec::new());
        Self::new(Side::Left, [empty(), empty()])
    }
}

impl Layout {
    pub fn new(sidebar: Side, columns: [Column; 2]) -> Self {
        let mut layout = Self { sidebar, columns };
        layout.repair();
        layout
    }

    pub fn column(&self, role: Role) -> &Column {
        &self.columns[role as usize]
    }

    pub(super) fn column_mut(&mut self, role: Role) -> &mut Column {
        &mut self.columns[role as usize]
    }

    pub fn side_of(&self, role: Role) -> Side {
        match role {
            Role::Sidebar => self.sidebar,
            Role::Stack => self.sidebar.other(),
        }
    }

    pub fn role_of(&self, pane: Pane) -> Role {
        match self.column(Role::Sidebar).position(pane) {
            Some(_) => Role::Sidebar,
            None => Role::Stack,
        }
    }

    pub fn is_shown(&self, pane: Pane) -> bool {
        let column = self.column(self.role_of(pane));
        !column.is_hidden && column.open_panes().any(|it| it == pane)
    }

    pub fn move_sidebar(&mut self, to: Side) {
        self.sidebar = to;
    }

    pub fn toggle_column(&mut self, role: Role) {
        let column = self.column_mut(role);
        column.is_hidden = !column.is_hidden;
    }

    pub fn toggle(&mut self, pane: Pane) {
        if !self.is_shown(pane) {
            return self.open(pane);
        }
        let column = self.column_mut(self.role_of(pane));
        if column.open_panes().count() == 1 {
            column.is_hidden = true;
        } else {
            self.close(pane);
        }
    }

    pub fn move_pane(&mut self, pane: Pane, to: Role, index: usize) {
        let from = self.role_of(pane);
        let Some(position) = self.column(from).position(pane) else {
            return;
        };
        let slot = self.column_mut(from).slots.remove(position);
        let slots = &mut self.column_mut(to).slots;
        slots.insert(index.min(slots.len()), slot);
        if from != to {
            self.open(pane);
            self.keep_one_open(from);
        }
    }

    pub fn resize(&mut self, role: Role, width: Pixels, window: Pixels) {
        self.column_mut(role).width = fit::clamped(self, role, width, window);
    }

    pub(super) fn close(&mut self, pane: Pane) {
        let slots = &mut self.column_mut(self.role_of(pane)).slots;
        let slot = slots.iter_mut().find(|it| it.pane == pane);
        slot.into_iter().for_each(|it| it.is_open = false);
    }

    fn open(&mut self, pane: Pane) {
        let role = self.role_of(pane);
        let column = self.column_mut(role);
        let is_alone = role == Role::Sidebar || column.is_hidden;
        for slot in &mut column.slots {
            slot.is_open = slot.pane == pane || (slot.is_open && !is_alone);
        }
        column.is_hidden = false;
    }
}
