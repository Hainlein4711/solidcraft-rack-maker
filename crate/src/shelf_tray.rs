use serde_json::{Value, json};

use crate::common::{
    PlanError, RackDims, Step, boolean, box_step, choice, cut_rect_sketch, cylinder_step,
    ear_hole_ys, field, integer, number, rack_dims, round,
};

const OVERRUN: f64 = 1.0;
pub const BODY: &str = "Rack shelf tray";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub rack_size: String,
    pub units: usize,
    pub dims: RackDims,
    pub depth: f64,
    pub thickness: f64,
    pub wall_height: f64,
    pub vent_floor: bool,
    pub window_width: f64,
    pub window_height: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let rack_size = choice(params, "rack_size", "10in", &["10in", "19in"])?;
    let units = integer(params, "units", 1, (1, 3))?;
    let dims = rack_dims(&rack_size, units)?;
    let depth = number(params, "depth", 130.0, (50.0, 300.0))?;
    let thickness = number(params, "thickness", 3.0, (2.0, 8.0))?;
    let wall_height = number(params, "wall_height", 22.0, (8.0, dims.total_h))?;
    let vent_floor = boolean(params, "vent_floor", true)?;
    let window_width = number(params, "window_width", 0.0, (0.0, dims.inner_w - 12.0))?;
    let window_height = number(params, "window_height", 0.0, (0.0, dims.total_h - 8.0))?;

    Ok(Request {
        rack_size,
        units,
        dims,
        depth,
        thickness,
        wall_height,
        vent_floor,
        window_width,
        window_height,
    })
}

#[cfg(test)]
pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    steps_with_preview(r, origin_x, false)
}

pub fn steps_with_preview(r: &Request, origin_x: f64, preview: bool) -> Vec<Step> {
    let w = r.dims.total_w;
    let h = r.dims.total_h;
    let t = r.thickness;
    let tray_w = round(r.dims.inner_w - 4.0);
    let tray_x0 = round(origin_x + (w - tray_w) / 2.0);
    let mut out = Vec::new();

    // Front faceplate standing along +Z? No: lay the tray flat on Z = 0 with the floor on Z = 0..t,
    // front panel rising at Y = 0..t from Z = 0..h, and side walls rising along +Z to wall_height!
    // That prints 100% flat on Z = 0 without a single support!
    out.push(box_step(
        0,
        true,
        Some(BODY),
        [tray_x0, 0.0, 0.0],
        [tray_w, r.depth, t],
        None,
    ));

    // Front panel at Y = 0 .. t, Z = 0 .. h
    out.push(box_step(
        0,
        false,
        None,
        [origin_x, 0.0, 0.0],
        [w, t, h],
        Some("join"),
    ));

    // Left and right side walls along Y = t .. depth, Z = t .. wall_height
    if r.wall_height > t {
        let wh = round(r.wall_height - t);
        out.push(box_step(
            0,
            false,
            None,
            [tray_x0, t, t],
            [t, round(r.depth - t), wh],
            Some("join"),
        ));
        out.push(box_step(
            0,
            false,
            None,
            [round(tray_x0 + tray_w - t), t, t],
            [t, round(r.depth - t), wh],
            Some("join"),
        ));
    }

    // Rack ear holes through front panel (along Y)
    let ear_off = (w - r.dims.hole_pitch_x) / 2.0;
    for hz in ear_hole_ys(r.units) {
        out.push(cylinder_step(
            0,
            [round(origin_x + ear_off), -OVERRUN, hz],
            6.5,
            t + 2.0 * OVERRUN,
            Some("Y"),
            "cut",
        ));
        out.push(cylinder_step(
            0,
            [round(origin_x + w - ear_off), -OVERRUN, hz],
            6.5,
            t + 2.0 * OVERRUN,
            Some("Y"),
            "cut",
        ));
    }

    // Optional front device window
    if r.window_width >= 10.0 && r.window_height >= 8.0 {
        let wx0 = round(origin_x + (w - r.window_width) / 2.0);
        let wz0 = round(t + (h - t - r.window_height) / 2.0);
        out.push(box_step(
            0,
            false,
            None,
            [wx0, -OVERRUN, wz0],
            [r.window_width, t + 2.0 * OVERRUN, r.window_height],
            Some("cut"),
        ));
    }

    // Floor ventilation / zip-tie slots
    if r.vent_floor {
        let span = tray_w - 24.0;
        let slot_w = 6.0;
        let pitch = 14.0;
        let mut count = ((span / pitch).floor() as usize).min(14);
        if preview {
            count = count.min(3);
        }
        if count >= 2 && r.depth >= 40.0 {
            let used = (count - 1) as f64 * pitch + slot_w;
            let sx0 = tray_x0 + (tray_w - used) / 2.0;
            let mut rects = Vec::with_capacity(count);
            for i in 0..count {
                let x = sx0 + i as f64 * pitch;
                rects.push(([x, 16.0], [x + slot_w, r.depth - 12.0]));
            }
            out.extend(cut_rect_sketch(0, [0.0, 0.0, -OVERRUN], &rects, t + 2.0 * OVERRUN));
        }
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "rack_size": r.rack_size,
        "units": r.units,
        "depth_mm": r.depth,
        "notes": [
            "Print flat with the shelf floor on Z = 0 without supports.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_shelf_tray() {
        let r = request(&json!({"rack_size": "10in", "units": 1})).unwrap();
        assert!(!steps(&r, 0.0).is_empty());
        assert!(request(&json!({"window_width": 300.0})).is_err());
    }
}
