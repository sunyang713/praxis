#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub s: f64,
}

pub const FAR: f64 = 0.05;

pub const NEAR: f64 = 2.0;

const PAD: f64 = 40.0;

const READABLE: f64 = 0.4;

pub fn clamp(low: f64, high: f64, value: f64) -> f64 {
    high.min(low.max(value))
}

pub fn whole(extent: (f64, f64), room: (f64, f64)) -> Camera {
    let fit = ((room.0 - 2.0 * PAD) / extent.0.max(1.0))
        .min((room.1 - 2.0 * PAD) / extent.1.max(1.0));
    let s = clamp(READABLE, 1.0, fit);
    let along = |extent: f64, room: f64| {
        if extent * s > room - 2.0 * PAD {
            (room / 2.0 - PAD) / s
        } else {
            extent / 2.0
        }
    };
    Camera {
        x: along(extent.0, room.0),
        y: along(extent.1, room.1),
        s,
    }
}

pub fn panned(start: Camera, dx: f64, dy: f64) -> Camera {
    Camera {
        x: start.x - dx / start.s,
        y: start.y - dy / start.s,
        s: start.s,
    }
}

pub fn zoomed(now: Camera, (px, py): (f64, f64), s: f64) -> Camera {
    Camera {
        x: now.x + px / now.s - px / s,
        y: now.y + py / now.s - py / s,
        s,
    }
}
