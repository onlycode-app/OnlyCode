use std::{collections::HashMap, time::Instant};

use gpui::{Bounds, Pixels, Point, SpringState, point, px};

use super::solve::{Item, Placed};
use crate::motion::GENTLE;

const TOLERANCE: f32 = 0.05;

#[derive(Default)]
pub struct Motion {
    targets: Vec<Placed>,
    moving: HashMap<Item, Moving>,
    stepped_at: Option<Instant>,
}

#[derive(Clone, Copy, Default)]
struct Moving {
    sides: [SpringState; 4],
    is_pinned_right: Option<bool>,
    is_pinned_bottom: Option<bool>,
}

impl Moving {
    fn push(&mut self, old: Bounds<Pixels>, target: &Placed) {
        let new = target.bounds;
        let distances = sides(old).into_iter().zip(sides(new));
        for (spring, (old, new)) in self.sides.iter_mut().zip(distances) {
            spring.position += (old - new).as_f32();
        }
        let is_zero = |length: Pixels| length <= Pixels::ZERO;
        if is_zero(old.size.width) || is_zero(new.size.width) {
            self.is_pinned_right.get_or_insert(target.is_pinned_right);
        }
        if is_zero(old.size.height) || is_zero(new.size.height) {
            self.is_pinned_bottom.get_or_insert(target.is_pinned_bottom);
        }
    }

    fn step(&mut self, seconds: f32) {
        for spring in &mut self.sides {
            *spring = GENTLE.step(*spring, 0., seconds);
        }
    }

    fn is_settled(&self) -> bool {
        let mut sides = self.sides.iter();
        sides.all(|it| GENTLE.is_settled(*it, 0., TOLERANCE))
    }
}

impl Motion {
    pub fn targets(&self) -> &[Placed] {
        &self.targets
    }

    pub fn is_moving(&self) -> bool {
        !self.moving.is_empty()
    }

    pub fn moves(&self, item: Item) -> bool {
        self.moving.contains_key(&item)
    }

    pub fn track(&mut self, targets: Vec<Placed>) {
        self.targets = targets;
    }

    pub fn aim(&mut self, targets: Vec<Placed>) {
        for target in &targets {
            let Some(old) = self.targets.iter().find(|it| it.item == target.item) else {
                continue;
            };
            let is_unseen = old.bounds.is_empty() && target.bounds.is_empty();
            if is_unseen && !self.moves(target.item) {
                continue;
            }
            let moving = self.moving.entry(target.item).or_default();
            moving.push(old.bounds, target);
        }
        self.targets = targets;
    }

    pub fn start_from(&mut self, start: Placed) {
        self.moving.remove(&start.item);
        self.targets.retain(|it| it.item != start.item);
        self.targets.push(start);
    }

    pub fn throw(&mut self, item: Item, by: Point<Pixels>) {
        let sides = [by.x, by.x, by.y, by.y].map(|distance| SpringState {
            position: distance.as_f32(),
            velocity: 0.,
        });
        let moving = Moving {
            sides,
            ..Moving::default()
        };
        self.moving.insert(item, moving);
    }

    pub fn finish(&mut self) {
        self.moving.clear();
    }

    pub fn step(&mut self, now: Instant) {
        let before = self.stepped_at.replace(now).unwrap_or(now);
        let seconds = now.saturating_duration_since(before).as_secs_f32();
        self.moving.retain(|_, moving| {
            moving.step(seconds);
            !moving.is_settled()
        });
    }

    pub fn drawn(&self) -> Vec<Placed> {
        self.targets.iter().map(|it| self.draw(it)).collect()
    }

    fn draw(&self, target: &Placed) -> Placed {
        let Some(moving) = self.moving.get(&target.item) else {
            return *target;
        };
        let distances = moving.sides.map(|it| px(it.position));
        let [left, right, top, bottom] = sides(target.bounds);
        let bounds = Bounds::from_corners(
            point(left + distances[0], top + distances[2]),
            point(right + distances[1], bottom + distances[3]),
        );
        let content = match target.item {
            Item::Pane(_) => target.content.max(&bounds.size),
            _ => target.content,
        };
        Placed {
            bounds,
            content,
            is_pinned_right: moving.is_pinned_right.unwrap_or(false),
            is_pinned_bottom: moving.is_pinned_bottom.unwrap_or(false),
            ..*target
        }
    }
}

fn sides(bounds: Bounds<Pixels>) -> [Pixels; 4] {
    [bounds.left(), bounds.right(), bounds.top(), bounds.bottom()]
}
