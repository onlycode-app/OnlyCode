use std::time::Instant;

use gpui::px;
use project::{Layout, SavedColumn, SavedPane};

use super::{Panes, Side, column::Column, slot::Slot};
use crate::pane::Pane;

impl Panes {
    pub fn save(&self) -> Layout {
        Layout {
            left: self.left.save(),
            right: self.right.save(),
            has_sidebar_on_right: self.sidebar_side() == Side::Right,
        }
    }

    pub fn restore(&mut self, layout: &Layout) {
        let has_sidebar_on_right = self.sidebar_side() == Side::Right;
        if has_sidebar_on_right != layout.has_sidebar_on_right {
            self.swap_sides(Instant::now());
        }
        let mut missing = Pane::ALL.to_vec();
        let mut left = self.left.emptied().restore(&layout.left, &mut missing);
        let mut right = self.right.emptied().restore(&layout.right, &mut missing);
        for pane in missing {
            let column = if self.left.panes().any(|it| it == pane) {
                &mut left
            } else {
                &mut right
            };
            column.slots.push(Slot::new(pane));
        }
        self.left = left;
        self.right = right;
        let sidebar = self.sidebar_side();
        self.column_mut(sidebar).keep_one_open();
        self.aim(Instant::now());
        self.finish();
    }
}

impl Column {
    fn emptied(&self) -> Self {
        if self.is_tabbed {
            Self::tabbed(&[])
        } else {
            Self::stacked(&[])
        }
    }

    fn save(&self) -> SavedColumn {
        let slots = self.slots.iter().filter(|slot| !slot.is_leaving);
        let panes = slots.map(|slot| SavedPane {
            name: slot.pane.name().into(),
            is_open: slot.is_open,
            share: slot.share,
        });
        SavedColumn {
            width: self.width.into(),
            is_hidden: self.is_hidden,
            panes: panes.collect(),
        }
    }

    fn restore(self, saved: &SavedColumn, missing: &mut Vec<Pane>) -> Self {
        let mut slots = Vec::new();
        for saved in &saved.panes {
            let known = missing.iter().position(|pane| pane.name() == saved.name);
            if let Some(index) = known {
                slots.push(Slot {
                    is_open: saved.is_open,
                    share: saved.share.clamp(0.01, 100.),
                    ..Slot::new(missing.remove(index))
                });
            }
        }
        Self {
            width: px(saved.width),
            is_hidden: saved.is_hidden,
            slots,
            ..self
        }
    }
}
