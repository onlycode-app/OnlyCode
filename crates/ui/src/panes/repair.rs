use super::layout::{Column, DEFAULT_WIDTH, Layout, Role, Slot};
use crate::pane::Pane;

impl Layout {
    pub(super) fn repair(&mut self) {
        self.columns.iter_mut().for_each(repair_numbers);
        self.keep_each_pane_once();
        Role::ALL
            .into_iter()
            .for_each(|role| self.keep_one_open(role));
    }

    pub(super) fn keep_one_open(&mut self, role: Role) {
        let column = self.column_mut(role);
        let open = column.slots.iter().position(|it| it.is_open);
        match role {
            Role::Sidebar => {
                for (index, slot) in column.slots.iter_mut().enumerate() {
                    slot.is_open = index == open.unwrap_or(0);
                }
            }
            Role::Stack if open.is_none() && !column.slots.is_empty() => {
                column.is_hidden = true;
                column.slots.iter_mut().for_each(|it| it.is_open = true);
            }
            Role::Stack => {}
        }
    }

    fn keep_each_pane_once(&mut self) {
        let mut missing = Pane::ALL.to_vec();
        for column in &mut self.columns {
            column.slots.retain(|slot| {
                let known = missing.iter().position(|it| *it == slot.pane);
                known.map(|index| missing.remove(index)).is_some()
            });
        }
        for pane in missing {
            self.column_mut(pane.home()).slots.push(Slot::new(pane));
        }
    }
}

fn repair_numbers(column: &mut Column) {
    if !column.width.as_f32().is_finite() {
        column.width = DEFAULT_WIDTH;
    }
    for slot in &mut column.slots {
        slot.share = if slot.share.is_finite() {
            slot.share.clamp(0.01, 100.)
        } else {
            1.
        };
    }
}
