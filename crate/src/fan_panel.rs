use serde_json::{Value, json};

use crate::common::{
    PlanError, RackDims, Step, boolean, box_step, choice, cut_rect_sketch, cylinder_step,
    ear_hole_ys, field, integer, number, rack_dims, round,
};

const OVERRUN: f64 = 1.0;
const SPLIT_GAP: f64 = 12.0;

pub const BODY: &str = "Rack fan panel";
pub const LEFT: &str = "Rack fan panel left";
pub const RIGHT: &str = "Rack fan panel right";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub rack_size: String,
    pub units: usize,
    pub dims: RackDims,
    pub fan_size: usize,
    pub fan_count: usize,
    pub thickness: f64,
    pub rib_depth: f64,
    pub finger_guard: bool,
    pub split_halves: bool,
}

fn fan_specs(fan_size: usize) -> (f64, f64, f64) {
    // (cutout_diameter, hole_pitch, hole_diameter)
    match fan_size {
        40 => (37.0, 32.0, 3.4),
        60 => (57.0, 50.0, 4.3),
        80 => (77.0, 71.5, 4.3),
        _ => (116.0, 105.0, 4.5),
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let rack_size = choice(params, "rack_size", "10in", &["10in", "19in"])?;
    let units = integer(params, "units", 1, (1, 3))?;
    let dims = rack_dims(&rack_size, units)?;
    let fan_str = choice(params, "fan_size", "40", &["40", "60", "80", "120"])?;
    let fan_size: usize = match fan_str.as_str() {
        "60" => 60,
        "80" => 80,
        "120" => 120,
        _ => 40,
    };

    if (fan_size == 60 || fan_size == 80) && units < 2 {
        return Err(field("fan_size", "60 mm and 80 mm fans require at least 2U rack height"));
    }
    if fan_size == 120 && units < 3 {
        return Err(field("fan_size", "120 mm fans require 3U rack height"));
    }

    let usable_w = dims.inner_w - 8.0;
    let max_fit = ((usable_w + 4.0) / (fan_size as f64 + 4.0)).floor().max(1.0) as usize;
    let fan_count_in = integer(params, "fan_count", 0, (0, 10))?;
    let fan_count = if fan_count_in == 0 {
        max_fit
    } else if fan_count_in > max_fit {
        return Err(field(
            "fan_count",
            format!("at most {max_fit} × {fan_size} mm fans fit in {} width", rack_size),
        ));
    } else {
        fan_count_in
    };

    let thickness = number(params, "thickness", 3.0, (1.8, 8.0))?;
    let rib_depth = number(params, "rib_depth", 8.0, (0.0, 25.0))?;
    let finger_guard = boolean(params, "finger_guard", true)?;
    let split_halves = boolean(params, "split_halves", false)?;

    Ok(Request {
        rack_size,
        units,
        dims,
        fan_size,
        fan_count,
        thickness,
        rib_depth,
        finger_guard,
        split_halves,
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum HalfSide {
    Single,
    Left,
    Right,
}

fn build_half(
    part: usize,
    name: &str,
    x0: f64,
    w: f64,
    side: HalfSide,
    fan_xs: &[f64],
    r: &Request,
) -> Vec<Step> {
    let single = side == HalfSide::Single;
    let is_left = side == HalfSide::Left;
    let h = r.dims.total_h;
    let t = r.thickness;
    let mut out = vec![box_step(part, true, Some(name), [x0, 0.0, 0.0], [w, h, t], None)];

    // Rear stiffening ribs
    if r.rib_depth >= 1.5 {
        let inset = (r.dims.total_w - r.dims.inner_w) / 2.0 + 2.0;
        let rib_x0 = if single || is_left { x0 + inset } else { x0 };
        let rib_w = if single { w - 2.0 * inset } else { w - inset };
        if rib_w > 10.0 {
            out.push(box_step(part, false, None, [rib_x0, 0.0, t], [rib_w, 3.0, r.rib_depth], Some("join")));
            out.push(box_step(part, false, None, [rib_x0, round(h - 3.0), t], [rib_w, 3.0, r.rib_depth], Some("join")));
        }
    }

    // Center joiner flange if split
    if !single {
        let fx = if is_left { round(x0 + w - 3.0) } else { x0 };
        let fh = round(h - 8.0);
        out.push(box_step(part, false, None, [fx, 4.0, t], [3.0, fh, 10.0], Some("join")));
        for fy in [round(h * 0.28), round(h * 0.72)] {
            out.push(cylinder_step(part, [round(fx - OVERRUN), fy, round(t + 5.0)], 3.4, round(3.0 + 2.0 * OVERRUN), Some("x"), "cut"));
        }
    }

    // EIA-310 rack mounting slots
    let slot_w = 10.0;
    let slot_h = 6.5;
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
                [round(ex - slot_w / 2.0), round(ey - slot_h / 2.0)],
                [round(ex + slot_w / 2.0), round(ey + slot_h / 2.0)],
            ));
        }
    }
    out.extend(cut_rect_sketch(part, [0.0, 0.0, -OVERRUN], &rects, round(t + 2.0 * OVERRUN)));

    // Fan cutouts, bolt holes, and optional cross finger guards
    let (cut_d, pitch, bolt_d) = fan_specs(r.fan_size);
    let cy = round(h / 2.0);
    for &fx_abs in fan_xs {
        let local_x = if single || is_left {
            round(x0 + fx_abs)
        } else {
            round(x0 + fx_abs - r.dims.total_w / 2.0)
        };
        if (single && fx_abs > 0.0)
            || (!single && is_left && fx_abs + cut_d / 2.0 <= r.dims.total_w / 2.0 + 1.0)
            || (!single && !is_left && fx_abs - cut_d / 2.0 >= r.dims.total_w / 2.0 - 1.0)
        {
            out.push(cylinder_step(part, [local_x, cy, -OVERRUN], cut_d, round(t + 2.0 * OVERRUN), None, "cut"));
            let hp = round(pitch / 2.0);
            for [dx, dy] in [[-hp, -hp], [hp, -hp], [hp, hp], [-hp, hp]] {
                out.push(cylinder_step(
                    part,
                    [round(local_x + dx), round(cy + dy), -OVERRUN],
                    bolt_d,
                    round(t + 2.0 * OVERRUN),
                    None,
                    "cut",
                ));
            }
            if r.finger_guard {
                let bar = 2.4;
                out.push(box_step(
                    part,
                    false,
                    None,
                    [round(local_x - cut_d / 2.0 - 0.5), round(cy - bar / 2.0), 0.0],
                    [round(cut_d + 1.0), bar, t],
                    Some("join"),
                ));
                out.push(box_step(
                    part,
                    false,
                    None,
                    [round(local_x - bar / 2.0), round(cy - cut_d / 2.0 - 0.5), 0.0],
                    [bar, round(cut_d + 1.0), t],
                    Some("join"),
                ));
            }
        }
    }

    out
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let pitch_x = r.fan_size as f64 + 6.0;
    let total_span = (r.fan_count - 1) as f64 * pitch_x;
    let x_start = (r.dims.total_w - total_span) / 2.0;
    let fan_xs: Vec<f64> = (0..r.fan_count)
        .map(|i| round(x_start + i as f64 * pitch_x))
        .collect();

    if r.split_halves {
        let half_w = round(r.dims.total_w / 2.0);
        let mut out = build_half(0, LEFT, origin_x, half_w, HalfSide::Left, &fan_xs, r);
        let right_x0 = round(origin_x + half_w + SPLIT_GAP);
        out.extend(build_half(1, RIGHT, right_x0, half_w, HalfSide::Right, &fan_xs, r));
        out
    } else {
        build_half(0, BODY, origin_x, r.dims.total_w, HalfSide::Single, &fan_xs, r)
    }
}

pub fn reply(r: &Request, bodies: &[String]) -> Value {
    json!({
        "bodies": bodies,
        "rack_size": r.rack_size,
        "units": r.units,
        "fan_size": r.fan_size,
        "fan_count": r.fan_count,
        "notes": [
            "Front faceplate prints flat on Z = 0 without supports.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_fan_panel() {
        let r = request(&json!({"rack_size": "10in", "units": 1, "fan_size": "40"})).unwrap();
        assert!(r.fan_count >= 4);
        assert!(steps(&r, 0.0)[0].creates);
        assert!(request(&json!({"units": 1, "fan_size": "80"})).is_err());
    }
}
