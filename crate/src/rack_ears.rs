use serde_json::{Value, json};

use crate::common::{
    PlanError, RackDims, Step, box_step, choice, cylinder_step, ear_hole_ys, field, integer,
    number, rack_dims, round,
};

const OVERRUN: f64 = 1.0;
const PAIR_GAP: f64 = 12.0;
pub const LEFT_EAR: &str = "Rack ear left";
pub const RIGHT_EAR: &str = "Rack ear right";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub rack_size: String,
    pub units: usize,
    pub dims: RackDims,
    pub device_width: f64,
    pub ear_depth: f64,
    pub thickness: f64,
    pub device_hole_diameter: f64,
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let rack_size = choice(params, "rack_size", "10in", &["10in", "19in"])?;
    let units = integer(params, "units", 1, (1, 3))?;
    let dims = rack_dims(&rack_size, units)?;
    let default_dev = if rack_size == "10in" { 180.0 } else { 400.0 };
    let device_width = number(params, "device_width", default_dev, (60.0, dims.inner_w - 10.0))?;
    let ear_depth = number(params, "ear_depth", 35.0, (15.0, 120.0))?;
    let thickness = number(params, "thickness", 3.5, (2.0, 8.0))?;
    let device_hole_diameter = number(params, "device_hole_diameter", 4.3, (2.5, 8.0))?;

    Ok(Request {
        rack_size,
        units,
        dims,
        device_width,
        ear_depth,
        thickness,
        device_hole_diameter,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let mut out = Vec::new();
    let wing_w = round((r.dims.total_w - r.device_width) / 2.0);
    let h = r.dims.total_h;
    let t = r.thickness;
    let ear_off = (r.dims.total_w - r.dims.hole_pitch_x) / 2.0;
    let ys = ear_hole_ys(r.units);

    for (part, (name, x0)) in [
        (LEFT_EAR, origin_x),
        (RIGHT_EAR, round(origin_x + wing_w + PAIR_GAP)),
    ]
    .into_iter()
    .enumerate()
    {
        let is_left = part == 0;
        // Front flange on Z = 0 .. t
        out.push(box_step(part, true, Some(name), [x0, 0.0, 0.0], [wing_w, h, t], None));

        // Side return flange along device side (+Z)
        let side_x = if is_left { round(x0 + wing_w - t) } else { x0 };
        out.push(box_step(
            part,
            false,
            None,
            [side_x, 0.0, t],
            [t, h, r.ear_depth],
            Some("join"),
        ));

        // Rack mounting holes on outer edge
        let rx = if is_left {
            round(x0 + ear_off)
        } else {
            round(x0 + wing_w - ear_off)
        };
        for &hy in &ys {
            out.push(cylinder_step(
                part,
                [rx, hy, -OVERRUN],
                6.5,
                t + 2.0 * OVERRUN,
                None,
                "cut",
            ));
        }

        // Device mounting holes along side return (axis X)
        let dz = round(t + r.ear_depth * 0.55);
        for dy in [round(h * 0.28), round(h * 0.72)] {
            out.push(cylinder_step(
                part,
                [round(side_x - OVERRUN), dy, dz],
                r.device_hole_diameter,
                t + 2.0 * OVERRUN,
                Some("X"),
                "cut",
            ));
        }
    }

    out
}

pub fn reply(r: &Request, left: &str, right: &str) -> Value {
    json!({
        "bodies": [left, right],
        "rack_size": r.rack_size,
        "units": r.units,
        "wing_width_mm": round((r.dims.total_w - r.device_width) / 2.0),
        "notes": [
            "Left and right rack ears are placed side-by-side on Z = 0; print without supports.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_rack_ears() {
        let r = request(&json!({"rack_size": "10in", "device_width": 170.0})).unwrap();
        assert_eq!(steps(&r, 0.0).iter().filter(|x| x.creates).count(), 2);
        assert!(request(&json!({"rack_size": "10in", "device_width": 250.0})).is_err());
    }
}
