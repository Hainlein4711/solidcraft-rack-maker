use serde_json::{Value, json};

use crate::common::{
    PlanError, RackDims, Step, box_step, choice, cut_rect_sketch, cylinder_step, ear_hole_ys,
    field, integer, number, rack_dims, round,
};

const OVERRUN: f64 = 1.0;
const KEYSTONE_W: f64 = 14.7;
const KEYSTONE_H: f64 = 19.3;

pub const BODY: &str = "Keystone patch panel";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub rack_size: String,
    pub units: usize,
    pub dims: RackDims,
    pub ports: usize,
    pub thickness: f64,
    pub rib_depth: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let rack_size = choice(params, "rack_size", "10in", &["10in", "19in"])?;
    let units = integer(params, "units", 1, (1, 2))?;
    let dims = rack_dims(&rack_size, units)?;
    let default_ports = if rack_size == "10in" {
        if units == 1 { 6 } else { 12 }
    } else if units == 1 {
        12
    } else {
        24
    };
    let ports = integer(params, "ports", default_ports, (1, 32))?;
    let thickness = number(params, "thickness", 3.0, (1.8, 8.0))?;
    let rib_depth = number(params, "rib_depth", 10.0, (0.0, 25.0))?;

    let cols = if units == 2 && ports > (dims.inner_w / 20.0).floor() as usize {
        ports.div_ceil(2)
    } else {
        ports
    };
    let min_pitch = KEYSTONE_W + 3.5;
    if cols as f64 * min_pitch > dims.inner_w - 8.0 {
        return Err(field(
            "ports",
            format!("too many ports ({ports}) for {} {}U panel", rack_size, units),
        ));
    }

    Ok(Request {
        rack_size,
        units,
        dims,
        ports,
        thickness,
        rib_depth,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let w = r.dims.total_w;
    let h = r.dims.total_h;
    let t = r.thickness;
    let mut out = vec![box_step(0, true, Some(BODY), [origin_x, 0.0, 0.0], [w, h, t], None)];

    if r.rib_depth >= 1.5 {
        let inset = (w - r.dims.inner_w) / 2.0 + 2.0;
        let rib_w = round(w - 2.0 * inset);
        out.push(box_step(
            0,
            false,
            None,
            [round(origin_x + inset), 0.0, t],
            [rib_w, 3.0, r.rib_depth],
            Some("join"),
        ));
        out.push(box_step(
            0,
            false,
            None,
            [round(origin_x + inset), round(h - 3.0), t],
            [rib_w, 3.0, r.rib_depth],
            Some("join"),
        ));
    }

    let ear_off = (w - r.dims.hole_pitch_x) / 2.0;
    for hy in ear_hole_ys(r.units) {
        out.push(cylinder_step(
            0,
            [round(origin_x + ear_off), hy, -OVERRUN],
            6.5,
            t + 2.0 * OVERRUN,
            None,
            "cut",
        ));
        out.push(cylinder_step(
            0,
            [round(origin_x + w - ear_off), hy, -OVERRUN],
            6.5,
            t + 2.0 * OVERRUN,
            None,
            "cut",
        ));
    }

    // Keystone cutouts
    let max_single_row = ((r.dims.inner_w - 8.0) / (KEYSTONE_W + 3.5)).floor() as usize;
    let rows = if r.units == 2 && r.ports > max_single_row { 2 } else { 1 };
    let cols_top = r.ports.div_ceil(rows);
    let mut rects = Vec::with_capacity(r.ports);
    for idx in 0..r.ports {
        let row = idx / cols_top;
        let col = idx % cols_top;
        let row_count = if row == 0 { cols_top } else { r.ports - cols_top };
        let pitch = ((r.dims.inner_w - 16.0) / row_count as f64).min(28.0);
        let row_span = (row_count - 1) as f64 * pitch + KEYSTONE_W;
        let start_x = origin_x + (w - row_span) / 2.0;
        let kx = start_x + col as f64 * pitch;
        let ky = if rows == 1 {
            (h - KEYSTONE_H) / 2.0
        } else if row == 0 {
            h * 0.72 - KEYSTONE_H / 2.0
        } else {
            h * 0.28 - KEYSTONE_H / 2.0
        };
        rects.push(([kx, ky], [kx + KEYSTONE_W, ky + KEYSTONE_H]));
    }
    out.extend(cut_rect_sketch(0, [0.0, 0.0, -OVERRUN], &rects, t + 2.0 * OVERRUN));

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "rack_size": r.rack_size,
        "units": r.units,
        "ports": r.ports,
        "keystone_aperture_mm": [KEYSTONE_W, KEYSTONE_H],
        "notes": [
            "Print face-down on Z = 0 without supports.",
            "Keystone cutouts use 14.7 × 19.3 mm apertures; snap-in clips lock behind the 3 mm faceplate.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_keystone_panels() {
        let r = request(&json!({"rack_size": "10in", "units": 1, "ports": 6})).unwrap();
        assert!(!steps(&r, 0.0).is_empty());
        assert!(request(&json!({"rack_size": "10in", "units": 1, "ports": 20})).is_err());
    }
}
