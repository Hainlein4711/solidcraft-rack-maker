use serde_json::{Value, json};

use crate::common::{
    PlanError, RackDims, Step, boolean, box_step, choice, cut_rect_sketch, cylinder_step,
    ear_hole_ys, field, integer, number, rack_dims, round,
};

const OVERRUN: f64 = 1.0;
const SPLIT_GAP: f64 = 12.0;

pub const BODY: &str = "Rack cable comb";
pub const LEFT: &str = "Rack cable comb left";
pub const RIGHT: &str = "Rack cable comb right";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub rack_size: String,
    pub units: usize,
    pub dims: RackDims,
    pub slots: usize,
    pub slot_width: f64,
    pub finger_depth: f64,
    pub thickness: f64,
    pub split_halves: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let rack_size = choice(params, "rack_size", "10in", &["10in", "19in"])?;
    let units = integer(params, "units", 1, (1, 2))?;
    let dims = rack_dims(&rack_size, units)?;
    let slots = integer(params, "slots", 8, (4, 24))?;
    let slot_width = number(params, "slot_width", 10.0, (6.0, 20.0))?;
    let finger_depth = number(params, "finger_depth", 35.0, (15.0, 60.0))?;
    let thickness = number(params, "thickness", 3.0, (2.0, 8.0))?;
    let split_halves = boolean(params, "split_halves", false)?;

    let min_finger = 4.0;
    let required_w = slots as f64 * slot_width + (slots + 1) as f64 * min_finger;
    if required_w > dims.inner_w - 8.0 {
        return Err(field("slots", "too many or too wide cable slots for this rack width"));
    }

    Ok(Request {
        rack_size,
        units,
        dims,
        slots,
        slot_width,
        finger_depth,
        thickness,
        split_halves,
    })
}

fn build_half(
    part: usize,
    name: &str,
    x0: f64,
    w: f64,
    is_left: bool,
    single: bool,
    r: &Request,
) -> Vec<Step> {
    let h = r.dims.total_h;
    let t = r.thickness;
    let mut out = vec![box_step(part, true, Some(name), [x0, 0.0, 0.0], [w, h, t], None)];

    if !single {
        let fx = if is_left { round(x0 + w - 3.0) } else { x0 };
        let fh = round(h - 8.0);
        out.push(box_step(part, false, None, [fx, 4.0, t], [3.0, fh, 10.0], Some("join")));
        for fy in [round(h * 0.28), round(h * 0.72)] {
            out.push(cylinder_step(part, [round(fx - OVERRUN), fy, round(t + 5.0)], 3.4, round(3.0 + 2.0 * OVERRUN), Some("x"), "cut"));
        }
    }

    // EIA-310 rack mounting slots
    let ear_slot_w = 10.0;
    let ear_slot_h = 6.5;
    let ear_off = (r.dims.total_w - r.dims.hole_pitch_x) / 2.0;
    let mut rects = Vec::new();
    let mut ear_xs = Vec::new();
    if single || is_left {
        ear_xs.push(round(x0 + ear_off));
    }
    if single || !is_left {
        ear_xs.push(round(x0 + w - ear_off));
    }
    for ex in ear_xs {
        for ey in ear_hole_ys(r.units) {
            rects.push((
                [round(ex - ear_slot_w / 2.0), round(ey - ear_slot_h / 2.0)],
                [round(ex + ear_slot_w / 2.0), round(ey + ear_slot_h / 2.0)],
            ));
        }
    }

    // Cable pass-through slots + comb fingers extending +Z
    let usable_w = r.dims.inner_w - 12.0;
    let pitch = usable_w / r.slots as f64;
    let finger_w = (pitch - r.slot_width).max(4.0);
    let span_start = (r.dims.total_w - usable_w) / 2.0;
    let cut_y0 = 7.0;
    let cut_y1 = round(h - 7.0);

    for i in 0..r.slots {
        let sx_abs = span_start + i as f64 * pitch + finger_w / 2.0;
        let in_half = single
            || (is_left && sx_abs + r.slot_width <= r.dims.total_w / 2.0 - 2.0)
            || (!is_left && sx_abs >= r.dims.total_w / 2.0 + 2.0);
        if in_half {
            let sx = if single || is_left {
                round(x0 + sx_abs)
            } else {
                round(x0 + sx_abs - r.dims.total_w / 2.0)
            };
            rects.push(([sx, cut_y0], [round(sx + r.slot_width), cut_y1]));
        }
    }

    out.extend(cut_rect_sketch(part, [0.0, 0.0, -OVERRUN], &rects, round(t + 2.0 * OVERRUN)));

    // Add comb fingers along +Z between slots on bottom edge (y = 3..7)
    for i in 0..=r.slots {
        let fx_abs = span_start + i as f64 * pitch - finger_w / 2.0;
        let in_half = single
            || (is_left && fx_abs + finger_w <= r.dims.total_w / 2.0 - 1.0)
            || (!is_left && fx_abs >= r.dims.total_w / 2.0 + 1.0);
        if in_half {
            let fx = if single || is_left {
                round(x0 + fx_abs)
            } else {
                round(x0 + fx_abs - r.dims.total_w / 2.0)
            };
            out.push(box_step(
                part,
                false,
                None,
                [fx, 3.0, t],
                [round(finger_w), 4.0, r.finger_depth],
                Some("join"),
            ));
            // Retention lip at tip
            out.push(box_step(
                part,
                false,
                None,
                [fx, 3.0, round(t + r.finger_depth - 4.0)],
                [round(finger_w), 10.0, 4.0],
                Some("join"),
            ));
        }
    }

    out
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    if r.split_halves {
        let half_w = round(r.dims.total_w / 2.0);
        let mut out = build_half(0, LEFT, origin_x, half_w, true, false, r);
        let right_x0 = round(origin_x + half_w + SPLIT_GAP);
        out.extend(build_half(1, RIGHT, right_x0, half_w, false, false, r));
        out
    } else {
        build_half(0, BODY, origin_x, r.dims.total_w, true, true, r)
    }
}

pub fn reply(r: &Request, bodies: &[String]) -> Value {
    json!({
        "bodies": bodies,
        "rack_size": r.rack_size,
        "units": r.units,
        "slots": r.slots,
        "notes": [
            "Front panel prints flat on Z = 0 without supports.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_cable_comb() {
        let r = request(&json!({"rack_size": "10in", "units": 1, "slots": 8})).unwrap();
        assert!(steps(&r, 0.0)[0].creates);
    }
}
