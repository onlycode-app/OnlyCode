use gpui::px;
use project::{SavedColumn, SavedLayout, SavedPane};

use super::layout::{Column, Layout, Role, Side, Slot};
use crate::pane::Pane;

impl Layout {
    pub fn save(&self) -> SavedLayout {
        let sidebar = self.column(Role::Sidebar).save();
        let stack = self.column(Role::Stack).save();
        let has_sidebar_on_right = self.side_of(Role::Sidebar) == Side::Right;
        let (left, right) = if has_sidebar_on_right {
            (stack, sidebar)
        } else {
            (sidebar, stack)
        };
        SavedLayout {
            left,
            right,
            has_sidebar_on_right,
        }
    }

    pub fn restore(saved: &SavedLayout) -> Self {
        let left = Column::restore(&saved.left);
        let right = Column::restore(&saved.right);
        if saved.has_sidebar_on_right {
            Self::new(Side::Right, [right, left])
        } else {
            Self::new(Side::Left, [left, right])
        }
    }
}

impl Column {
    fn save(&self) -> SavedColumn {
        let panes = self.slots.iter().map(|slot| SavedPane {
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

    fn restore(saved: &SavedColumn) -> Self {
        let slots = saved.panes.iter().filter_map(|saved| {
            let pane = Pane::ALL.into_iter().find(|it| it.name() == saved.name)?;
            Some(Slot {
                pane,
                is_open: saved.is_open,
                share: saved.share,
            })
        });
        Self::new(px(saved.width), saved.is_hidden, slots.collect())
    }
}
