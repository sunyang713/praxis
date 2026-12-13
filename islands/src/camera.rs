use crate::dom::Rect;

pub const MOVE: f64 = 1100.0;
pub const PAD: f64 = 40.0;
pub const FAR: f64 = 0.4;
pub const NEAR: f64 = 2.0;
const GRID: f64 = 22.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub s: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub from: Camera,
    pub to: Camera,
    pub rise: f64,
    pub duration: f64,
}

struct Bounds {
    left: f64,
    right: f64,
    top: f64,
    bottom: f64,
}

pub fn clamp(low: f64, high: f64, value: f64) -> f64 {
    high.min(low.max(value))
}

fn middle(b: Rect) -> (f64, f64) {
    (b.x + b.w / 2.0, b.y + b.h / 2.0)
}

fn rim(b: Rect, (tx, ty): (f64, f64)) -> (f64, f64) {
    let (cx, cy) = middle(b);
    let (dx, dy) = (tx - cx, ty - cy);
    let across = |half: f64, delta: f64| {
        if delta == 0.0 {
            f64::INFINITY
        } else {
            half / delta.abs()
        }
    };
    let t = across(b.w / 2.0, dx).min(across(b.h / 2.0, dy)).min(1.0);
    (cx + dx * t, cy + dy * t)
}

pub fn segment(a: Rect, b: Rect) -> String {
    let ((x1, y1), (x2, y2)) = match (b.y > a.y + a.h, a.y > b.y + b.h) {
        (true, _) => ((a.x + a.w / 2.0, a.y + a.h), (b.x + b.w / 2.0, b.y)),
        (false, true) => ((a.x + a.w / 2.0, a.y), (b.x + b.w / 2.0, b.y + b.h)),
        (false, false) => (rim(a, middle(b)), rim(b, middle(a))),
    };
    format!("M{x1} {y1} L{x2} {y2}")
}

fn bounds(boxes: &[Rect]) -> Bounds {
    Bounds {
        left: boxes.iter().map(|b| b.x).fold(f64::INFINITY, f64::min),
        right: boxes
            .iter()
            .map(|b| b.x + b.w)
            .fold(f64::NEG_INFINITY, f64::max),
        top: boxes.iter().map(|b| b.y).fold(f64::INFINITY, f64::min),
        bottom: boxes
            .iter()
            .map(|b| b.y + b.h)
            .fold(f64::NEG_INFINITY, f64::max),
    }
}

fn fit(around: &Bounds, room: (f64, f64)) -> f64 {
    ((room.0 - 2.0 * PAD) / (around.right - around.left))
        .min((room.1 - 2.0 * PAD) / (around.bottom - around.top))
}

pub fn frame(boxes: &[Rect], focus: Rect, room: (f64, f64)) -> Camera {
    let around = bounds(boxes);
    let s = clamp(FAR, 1.0, fit(&around, room));
    let reach = ((room.0 / 2.0 - PAD) / s, (room.1 / 2.0 - PAD) / s);
    Camera {
        x: clamp(
            focus.x + focus.w - reach.0,
            focus.x + reach.0,
            f64::midpoint(around.left, around.right),
        ),
        y: clamp(
            focus.y + focus.h - reach.1,
            focus.y + reach.1,
            f64::midpoint(around.top, around.bottom),
        ),
        s,
    }
}

pub fn whole(boxes: &[Rect], plane: (f64, f64), room: (f64, f64)) -> Camera {
    let around = bounds(boxes);
    if boxes.is_empty() {
        Camera {
            x: plane.0 / 2.0,
            y: plane.1 / 2.0,
            s: 1.0,
        }
    } else {
        Camera {
            x: f64::midpoint(around.left, around.right),
            y: f64::midpoint(around.top, around.bottom),
            s: fit(&around, room).min(1.0),
        }
    }
}

pub fn flight(from: Camera, to: Camera, room: (f64, f64)) -> Flight {
    let low = from.s.min(to.s);
    let apart = ((to.x - from.x).abs() * low / room.0).max((to.y - from.y).abs() * low / room.1);
    Flight {
        from,
        to,
        rise: (apart - 0.5).max(0.0) / low,
        duration: 350.0f64.mul_add(apart, MOVE).min(2400.0),
    }
}

pub fn along(flight: &Flight, t: f64) -> Camera {
    let eased = if t < 0.5 {
        4.0 * t * t * t
    } else {
        1.0 - (-2.0f64).mul_add(t, 2.0).powi(3) / 2.0
    };
    Camera {
        x: flight.from.x + (flight.to.x - flight.from.x) * eased,
        y: flight.from.y + (flight.to.y - flight.from.y) * eased,
        s: 1.0
            / ((1.0 - eased) / flight.from.s
                + eased / flight.to.s
                + flight.rise * (std::f64::consts::PI * t).sin()),
    }
}

pub fn grid(s: f64) -> f64 {
    GRID * s * 2.0f64.powf((11.0 / (GRID * s)).log2().ceil().max(0.0))
}

pub fn scale(s: f64) -> f64 {
    2.0f64.powf((s.log2() * 8.0).round() / 8.0)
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
