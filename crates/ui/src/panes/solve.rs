use gpui::{Bounds, Pixels, Size, point, px, size};

use super::{
    fit,
    layout::{Column, Layout, Role, Side},
};
use crate::{
    activity_bar::{self, BUTTON_SIZE},
    island::MARGIN,
    pane::Pane,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Item {
    Code,
    Bar,
    Icon(Pane),
    Pane(Pane),
    Resize(Role),
    Divide(Pane),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub item: Item,
    pub bounds: Bounds<Pixels>,
    pub content: Size<Pixels>,
    pub is_pinned_right: bool,
    pub is_pinned_bottom: bool,
    pub is_covered: bool,
}

impl Placed {
    fn new(item: Item, bounds: Bounds<Pixels>) -> Self {
        Self {
            item,
            bounds,
            content: bounds.size,
            is_pinned_right: false,
            is_pinned_bottom: false,
            is_covered: false,
        }
    }

    pub fn is_visible(&self) -> bool {
        !self.is_covered && !self.bounds.is_empty()
    }
}

pub fn solve(layout: &Layout, area: Size<Pixels>) -> Vec<Placed> {
    let mut rest = Bounds::new(point(px(0.), px(0.)), area).inset(MARGIN);
    let mut placed = Vec::new();
    for role in Role::ALL {
        let (side, column) = (layout.side_of(role), layout.column(role));
        if role == Role::Sidebar {
            let bar = cut(&mut rest, side, activity_bar::WIDTH);
            place_bar(column, bar, &mut placed);
        }
        let is_shown = column.is_shown();
        let width = fit::width(layout, role, area.width);
        let strip = cut(&mut rest, side, if is_shown { width } else { px(0.) });
        let pane = Placed {
            content: size(width, strip.size.height),
            is_pinned_right: side == Side::Left,
            ..Placed::new(Item::Code, strip)
        };
        match role {
            Role::Sidebar => place_sidebar(column, pane, &mut placed),
            Role::Stack => place_stack(column, pane, &mut placed),
        }
        let has_gap = is_shown || role == Role::Sidebar;
        let gap = cut(&mut rest, side, if has_gap { MARGIN } else { px(0.) });
        placed.push(Placed {
            is_covered: !is_shown,
            ..Placed::new(Item::Resize(role), gap)
        });
    }
    placed.push(Placed::new(Item::Code, rest));
    placed
}

pub fn find(placed: &[Placed], item: Item) -> Option<&Placed> {
    placed.iter().find(|it| it.item == item)
}

fn place_bar(column: &Column, bar: Bounds<Pixels>, placed: &mut Vec<Placed>) {
    placed.push(Placed::new(Item::Bar, bar));
    let inset = (activity_bar::WIDTH - BUTTON_SIZE) / 2.;
    let mut top = bar.top() + activity_bar::top(bar);
    for slot in &column.slots {
        top += activity_bar::GAP;
        let icon = Bounds::new(
            point(bar.left() + inset, top),
            size(BUTTON_SIZE, BUTTON_SIZE),
        );
        placed.push(Placed::new(Item::Icon(slot.pane), icon));
        top += BUTTON_SIZE;
    }
}

fn place_sidebar(column: &Column, pane: Placed, placed: &mut Vec<Placed>) {
    placed.extend(column.slots.iter().map(|slot| Placed {
        item: Item::Pane(slot.pane),
        is_covered: !slot.is_open,
        ..pane
    }));
}

fn place_stack(column: &Column, pane: Placed, placed: &mut Vec<Placed>) {
    let mut rest = pane.bounds;
    let mut has_above = false;
    for (index, slot) in column.slots.iter().enumerate() {
        let height = height_when_open(column, index, pane.bounds.size.height);
        let has_gap = slot.is_open && has_above;
        let gap = cut_top(&mut rest, if has_gap { MARGIN } else { px(0.) });
        placed.push(Placed::new(Item::Divide(slot.pane), gap));
        let shown = if slot.is_open { height } else { px(0.) };
        placed.push(Placed {
            item: Item::Pane(slot.pane),
            bounds: cut_top(&mut rest, shown),
            content: size(pane.content.width, height),
            is_pinned_bottom: !has_above,
            ..pane
        });
        has_above |= slot.is_open;
    }
}

fn height_when_open(column: &Column, index: usize, height: Pixels) -> Pixels {
    let slots = column.slots.iter().enumerate();
    let open = slots.filter(|(it, slot)| slot.is_open || *it == index);
    let (places, shares): (Vec<_>, Vec<_>) = open.map(|(it, slot)| (it, slot.share)).unzip();
    let heights = fit::heights(height, &shares);
    let place = places.iter().position(|it| *it == index);
    place.map_or(height, |it| heights[it])
}

fn cut(rest: &mut Bounds<Pixels>, side: Side, width: Pixels) -> Bounds<Pixels> {
    let mut strip = *rest;
    strip.size.width = width;
    rest.size.width -= width;
    match side {
        Side::Left => rest.origin.x += width,
        Side::Right => strip.origin.x = rest.right(),
    }
    strip
}

fn cut_top(rest: &mut Bounds<Pixels>, height: Pixels) -> Bounds<Pixels> {
    let mut strip = *rest;
    strip.size.height = height;
    rest.size.height -= height;
    rest.origin.y += height;
    strip
}
