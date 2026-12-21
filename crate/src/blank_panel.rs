use serde_json::{Value, json};

use crate::common::{
    PlanError, RackDims, Step, boolean, box_step, choice, cut_rect_sketch, cylinder_step,
    ear_hole_ys, field, integer, number, rack_dims, round,
};

const OVERRUN: f64 = 1.0;
const SPLIT_GAP: f64 = 12.0;

pub const BODY: &str = "Rack blank panel";
pub const LEFT: &str = "Rack panel left";
pub const RIGHT: &str = "Rack panel right";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub rack_size: String,
    pub units: usize,
    pub dims: RackDims,
    pub thickness: f64,
    pub rib_depth: f64,
    pub vent_style: String,
    pub vent_width: f64,
    pub split_halves: bool,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let rack_size = choice(params, "rack_size", "10in", &["10in", "19in"])?;
    let units = integer(params, "units", 1, (1, 3))?;
    let dims = rack_dims(&rack_size, units)?;
    let thickness = number(params, "thickness", 3.0, (1.6, 8.0))?;
    let rib_depth = number(params, "rib_depth", 8.0, (0.0, 25.0))?;
    let vent_style = choice(params, "vent_style", "slots", &["none", "slots"])?;
    let vent_width = number(params, "vent_width", 4.0, (2.0, 12.0))?;
    let split_halves = boolean(params, "split_halves", false)?;

    Ok(Request {
        rack_size,
        units,
        dims,
        thickness,
        rib_depth,
        vent_style,
        vent_width,
        split_halves,
    })
}

#[allow(clippy::too_many_arguments)]
fn build_half(
    part: usize,
    name: &str,
    x0: f64,
    w: f64,
    is_left: bool,
    single: bool,
    r: &Request,
    preview: bool,
) -> Vec<Step> {
    let h = r.dims.total_h;
    let t = r.thickness;
    let mut out = vec![box_step(part, true, Some(name), [x0, 0.0, 0.0], [w, h, t], None)];

    // Top and bottom rear stiffening ribs (Z = t .. t + rib_depth)
    if r.rib_depth >= 1.5 {
        let inset = (r.dims.total_w - r.dims.inner_w) / 2.0 + 2.0;
        let rib_x0 = if single || is_left { x0 + inset } else { x0 };
        let rib_w = if single { w - 2.0 * inset } else { w - inset };
        if rib_w > 10.0 {
            out.push(box_step(
                part,
                false,
                None,
                [rib_x0, 0.0, t],
                [rib_w, 3.0, r.rib_depth],
                Some("join"),
            ));
            out.push(box_step(
                part,
                false,
                None,
                [rib_x0, round(h - 3.0), t],
                [rib_w, 3.0, r.rib_depth],
                Some("join"),
            ));
        }
    }

    // Center joiner flange when split
    if !single {
        let join_w = 12.0;
        let join_t = 3.5;
        let jx = if is_left { round(x0 + w - join_w) } else { x0 };
        out.push(box_step(
            part,
            false,
            None,
            [jx, 4.0, t],
            [join_w, round(h - 8.0), join_t],
            Some("join"),
        ));
        let hx = round(jx + join_w / 2.0);
        for hy in [round(h * 0.25), round(h * 0.75)] {
            out.push(cylinder_step(
                part,
                [hx, hy, -OVERRUN],
                3.4,
                t + join_t + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    // Rack ear holes (diameter 6.5 mm for M6/M5 cage nuts)
    let ear_off = (r.dims.total_w - r.dims.hole_pitch_x) / 2.0;
    let ys = ear_hole_ys(r.units);
    if single || is_left {
        for &hy in &ys {
            out.push(cylinder_step(
                part,
                [round(x0 + ear_off), hy, -OVERRUN],
                6.5,
                t + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }
    if single || !is_left {
        for &hy in &ys {
            out.push(cylinder_step(
                part,
                [round(x0 + w - ear_off), hy, -OVERRUN],
                6.5,
                t + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }
    }

    // Vent slots
    if r.vent_style == "slots" {
        let ear_margin = (r.dims.total_w - r.dims.inner_w) / 2.0 + 8.0;
        let vx0 = if single || is_left {
            x0 + ear_margin
        } else {
            x0 + 16.0
        };
        let vx1 = if single || !is_left {
            x0 + w - ear_margin
        } else {
            x0 + w - 16.0
        };
        let span = vx1 - vx0;
        let pitch = r.vent_width * 2.0;
        let mut count = ((span / pitch).floor() as usize).min(20);
        if preview {
            count = count.min(4);
        }
        if count >= 2 {
            let used = (count - 1) as f64 * pitch + r.vent_width;
            let start_x = vx0 + (span - used) / 2.0;
            let slot_y0 = 7.0;
            let slot_y1 = h - 7.0;
            if slot_y1 - slot_y0 >= 8.0 {
                let mut rects = Vec::with_capacity(count);
                for i in 0..count {
                    let sx = start_x + i as f64 * pitch;
                    rects.push(([sx, slot_y0], [sx + r.vent_width, slot_y1]));
                }
                out.extend(cut_rect_sketch(part, [0.0, 0.0, -OVERRUN], &rects, t + 2.0 * OVERRUN));
            }
        }
    }

    out
}

#[cfg(test)]
pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    steps_with_preview(r, origin_x, false)
}

pub fn steps_with_preview(r: &Request, origin_x: f64, preview: bool) -> Vec<Step> {
    if r.split_halves {
        let half_w = round(r.dims.total_w / 2.0);
        let mut out = build_half(0, LEFT, origin_x, half_w, true, false, r, preview);
        out.extend(build_half(
            1,
            RIGHT,
            round(origin_x + half_w + SPLIT_GAP),
            half_w,
            false,
            false,
            r,
            preview,
        ));
        out
    } else {
        build_half(0, BODY, origin_x, r.dims.total_w, true, true, r, preview)
    }
}

pub fn reply(r: &Request, bodies: &[String]) -> Value {
    json!({
        "bodies": bodies,
        "rack_size": r.rack_size,
        "units": r.units,
        "width_mm": r.dims.total_w,
        "height_mm": r.dims.total_h,
        "split_halves": r.split_halves,
        "notes": [
            "Print face-down on Z = 0 without supports; rear ribs point +Z.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_single_and_split_panels() {
        let r1 = request(&json!({"rack_size": "10in", "units": 1})).unwrap();
        assert_eq!(r1.dims.total_w, 254.0);
        assert!(!steps(&r1, 0.0).is_empty());

        let r2 = request(&json!({"rack_size": "19in", "units": 2, "split_halves": true})).unwrap();
        let s2 = steps(&r2, 0.0);
        assert_eq!(s2.iter().filter(|x| x.creates).count(), 2);
    }
}
