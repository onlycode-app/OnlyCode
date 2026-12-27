use gpui::{Bounds, Pixels, Point, Size, px};

use super::{
    fit::{self, MIN_HEIGHT},
    layout::{Layout, Role, Side},
    solve::{Item, Placed, find, solve},
};
use crate::{activity_bar, island::MARGIN, pane::Pane};

const EDGE: Pixels = px(120.);

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drag {
    pub item: Item,
    pub grabbed_at: Point<Pixels>,
    pub at: Point<Pixels>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Landing {
    Line(Bounds<Pixels>),
    Area(Side, Bounds<Pixels>),
}

impl Drag {
    pub fn is_live(&self) -> bool {
        matches!(self.item, Item::Resize(_) | Item::Divide(_))
    }
}

pub fn propose(layout: &Layout, drag: Drag, area: Size<Pixels>) -> Option<Layout> {
    let mut next = layout.clone();
    match drag.item {
        Item::Pane(pane) | Item::Icon(pane) => {
            let (role, index) = place_at(layout, pane, drag.at, area)?;
            next.move_pane(pane, role, index);
        }
        Item::Bar if drag.at.x < area.width / 2. => next.move_sidebar(Side::Left),
        Item::Bar => next.move_sidebar(Side::Right),
        Item::Resize(role) => resize(&mut next, role, drag.at.x, area)?,
        Item::Divide(below) => divide(&mut next, below, drag.at.y, area)?,
        Item::Code => return None,
    }
    (next != *layout).then_some(next)
}

pub fn landing(layout: &Layout, drag: Drag, area: Size<Pixels>) -> Option<Landing> {
    let next = propose(layout, drag, area)?;
    let placed = solve(&next, area);
    let bounds = |item| find(&placed, item).map(|it| it.bounds);
    match drag.item {
        Item::Bar => {
            let bar = bounds(Item::Bar)?;
            let mut open = next.column(Role::Sidebar).open_panes();
            let pane = open.next().and_then(|it| bounds(Item::Pane(it)));
            let sidebar = pane.map_or(bar, |it| bar.union(&it));
            Some(Landing::Area(next.side_of(Role::Sidebar), sidebar))
        }
        Item::Pane(pane) | Item::Icon(pane)
            if is_in_bar(layout, &solve(layout, area), drag.at.x, area) =>
        {
            let index = |it: &Layout| it.column(Role::Sidebar).position(pane);
            let is_lower = index(layout).is_some_and(|it| index(&next) > Some(it));
            let line = activity_bar::line(bounds(Item::Icon(pane))?, is_lower);
            Some(Landing::Line(line))
        }
        Item::Pane(pane) | Item::Icon(pane) => {
            let side = next.side_of(next.role_of(pane));
            Some(Landing::Area(side, bounds(Item::Pane(pane))?))
        }
        _ => None,
    }
}

fn place_at(
    layout: &Layout,
    pane: Pane,
    at: Point<Pixels>,
    area: Size<Pixels>,
) -> Option<(Role, usize)> {
    let placed = solve(layout, area);
    let is_over = |role: &Role| is_over(layout, &placed, *role, at.x, area);
    let role = Role::ALL.into_iter().find(is_over)?;
    let column = layout.column(role);
    let is_in_bar = is_in_bar(layout, &placed, at.x, area);
    let current = column.position(pane);
    if role == Role::Sidebar && !is_in_bar {
        return Some((role, current.unwrap_or(column.slots.len())));
    }
    let others = column.slots.iter().filter(|it| it.pane != pane);
    let middles = others.map(|slot| {
        let item = if is_in_bar {
            Item::Icon(slot.pane)
        } else {
            Item::Pane(slot.pane)
        };
        let is_shown = is_in_bar || slot.is_open;
        let shown = find(&placed, item).filter(|_| is_shown);
        shown.map(|it| it.bounds.center().y)
    });
    Some((role, index_at(&middles.collect::<Vec<_>>(), current, at.y)))
}

fn index_at(middles: &[Option<Pixels>], current: Option<usize>, y: Pixels) -> usize {
    let is_above = |middle: &Option<Pixels>| middle.is_some_and(|it| it <= y);
    let index = middles.iter().rposition(is_above).map_or(0, |it| it + 1);
    let passes_nothing = |current: &usize| {
        let passed = &middles[index.min(*current)..index.max(*current)];
        passed.iter().all(Option::is_none)
    };
    current.filter(passes_nothing).unwrap_or(index)
}

fn is_over(layout: &Layout, placed: &[Placed], role: Role, x: Pixels, area: Size<Pixels>) -> bool {
    let side = layout.side_of(role);
    let distance = |x| side.distance(x, area.width);
    if !layout.column(role).is_shown() {
        return distance(x) < EDGE;
    }
    let handle = find(placed, Item::Resize(role)).map(|it| it.bounds);
    let reach = handle.map(|it| distance(it.left()).max(distance(it.right())));
    reach.is_some_and(|reach| distance(x) < reach)
}

fn is_in_bar(layout: &Layout, placed: &[Placed], x: Pixels, area: Size<Pixels>) -> bool {
    let distance = |x| layout.side_of(Role::Sidebar).distance(x, area.width);
    let bar = find(placed, Item::Bar).map(|it| it.bounds);
    let reach = bar.map(|it| distance(it.left()).max(distance(it.right())));
    reach.is_some_and(|reach| distance(x) < reach)
}

fn resize(layout: &mut Layout, role: Role, x: Pixels, area: Size<Pixels>) -> Option<()> {
    if !layout.column(role).is_shown() {
        return None;
    }
    let distance = |x| layout.side_of(role).distance(x, area.width);
    let handle = find(&solve(layout, area), Item::Resize(role))?.bounds;
    let by = distance(x) - distance(handle.center().x);
    let width = fit::width(layout, role, area.width) + by;
    layout.resize(role, width, area.width);
    Some(())
}

fn divide(layout: &mut Layout, below: Pane, y: Pixels, area: Size<Pixels>) -> Option<()> {
    let placed = solve(layout, area);
    let column = layout.column_mut(Role::Stack);
    let mut open: Vec<_> = column.slots.iter_mut().filter(|it| it.is_open).collect();
    let bounds = |pane| find(&placed, Item::Pane(pane)).map(|it| it.bounds);
    let areas: Option<Vec<_>> = open.iter().map(|it| bounds(it.pane)).collect();
    let areas = areas?;
    let lower = open.iter().position(|it| it.pane == below)?;
    let upper = lower.checked_sub(1)?;
    let mut heights: Vec<_> = areas.iter().map(|it| it.size.height).collect();
    let room = heights[upper] + heights[lower];
    if room < MIN_HEIGHT * 2. {
        return None;
    }
    let height = y - areas[upper].top() - MARGIN / 2.;
    heights[upper] = height.clamp(MIN_HEIGHT, room - MIN_HEIGHT);
    heights[lower] = room - heights[upper];
    let share: f32 = open.iter().map(|it| it.share).sum();
    let total: Pixels = heights.iter().copied().sum();
    for (slot, height) in open.iter_mut().zip(heights) {
        slot.share = share * (height / total);
    }
    Some(())
}
