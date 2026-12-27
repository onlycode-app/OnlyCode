mod layouts;
mod moving;

use std::time::Duration;

use gpui::{Bounds, point, px, size};

use super::{
    layout::{Column, Side, Slot},
    *,
};

const AREA: Size<Pixels> = size(px(1400.), px(900.));
const FRAME: Duration = Duration::from_millis(16);

struct Desk {
    panes: Panes,
    now: Instant,
}

impl Desk {
    fn new(area: Size<Pixels>) -> Self {
        let mut desk = Self {
            panes: Panes::default(),
            now: Instant::now(),
        };
        desk.panes.frame(area, desk.now);
        desk
    }

    fn change(&mut self, change: impl FnOnce(&mut Layout)) {
        let mut next = self.panes.layout().clone();
        change(&mut next);
        self.panes.adopt(next, self.now);
    }

    fn drag(&mut self, item: Item, x: Pixels, y: Pixels) {
        self.panes.drag(Drag {
            item,
            grabbed_at: point(px(5.), px(5.)),
            at: point(x, y),
        });
    }

    fn frame(&mut self) -> Vec<Placed> {
        self.now += FRAME;
        self.panes.frame(self.panes.area, self.now)
    }

    fn rest(&mut self) -> Vec<Placed> {
        for _ in 0..200 {
            self.frame();
        }
        assert!(!self.panes.is_moving());
        self.frame()
    }
}

fn bounds(placed: &[Placed], item: Item) -> Bounds<Pixels> {
    find(placed, item).unwrap().bounds
}

fn is_near(a: Pixels, b: Pixels) -> bool {
    (a - b).abs() < px(0.1)
}
