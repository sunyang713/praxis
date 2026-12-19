#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub x: f64,
    pub y: f64,
    pub s: f64,
}

pub const FAR: f64 = 0.05;

pub const NEAR: f64 = 2.0;

pub fn clamp(low: f64, high: f64, value: f64) -> f64 {
    high.min(low.max(value))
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

pub fn transform(camera: Camera) -> String {
    format!(
        "translate({}px, {}px) scale({})",
        0.0 - camera.x * camera.s,
        0.0 - camera.y * camera.s,
        camera.s
    )
}
