use serde_json::{Value, json};

use crate::common::{
    PlanError, RackDims, Step, box_step, choice, cut_rect_sketch, cylinder_step, ear_hole_ys,
    field, integer, number, rack_dims, round,
};

const OVERRUN: f64 = 1.0;

pub const BODY: &str = "Rack SBC mount";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub rack_size: String,
    pub units: usize,
    pub dims: RackDims,
    pub board: String,
    pub bays: usize,
    pub tray_depth: f64,
    pub thickness: f64,
    pub standoff_height: f64,
}

fn board_pitch(board: &str) -> (f64, f64, f64, f64) {
    // (x_pitch, y_pitch, window_w, window_h)
    match board {
        "rpi-zero" => (58.0, 23.0, 62.0, 18.0),
        "custom" => (60.0, 50.0, 68.0, 24.0),
        _ => (58.0, 49.0, 62.0, 24.0),
    }
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let rack_size = choice(params, "rack_size", "10in", &["10in", "19in"])?;
    let units = integer(params, "units", 1, (1, 2))?;
    let dims = rack_dims(&rack_size, units)?;
    let board = choice(params, "board", "rpi-full", &["rpi-full", "rpi-zero", "custom"])?;
    let bays = integer(params, "bays", 2, (1, 4))?;
    let tray_depth = number(params, "tray_depth", 85.0, (55.0, 150.0))?;
    let thickness = number(params, "thickness", 3.0, (2.4, 6.0))?;
    let standoff_height = number(params, "standoff_height", 5.0, (3.0, 16.0))?;

    let (px, _, _, _) = board_pitch(&board);
    let bay_w = px + 14.0;
    if bays as f64 * bay_w > dims.inner_w - 6.0 {
        return Err(field("bays", "too many SBC bays for this rack width"));
    }

    Ok(Request {
        rack_size,
        units,
        dims,
        board,
        bays,
        tray_depth,
        thickness,
        standoff_height,
    })
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    let w = r.dims.total_w;
    let h = r.dims.total_h;
    let t = r.thickness;
    let mut out = vec![box_step(0, true, Some(BODY), [origin_x, 0.0, 0.0], [w, h, t], None)];

    // Horizontal rear carrier tray floor at bottom of panel (y = 0 .. t, z = t .. t + tray_depth)
    let tray_x0 = round(origin_x + (w - r.dims.inner_w) / 2.0 + 2.0);
    let tray_w = round(r.dims.inner_w - 4.0);
    out.push(box_step(
        0,
        false,
        None,
        [tray_x0, 0.0, t],
        [tray_w, t, r.tray_depth],
        Some("join"),
    ));

    // Side gussets for tray rigidity
    for gx in [tray_x0, round(tray_x0 + tray_w - t)] {
        out.push(box_step(
            0,
            false,
            None,
            [gx, t, t],
            [t, round((h * 0.6).min(24.0)), r.tray_depth],
            Some("join"),
        ));
    }

    // EIA-310 rack mounting slots + front port access cutouts per bay
    let ear_off = (w - r.dims.hole_pitch_x) / 2.0;
    let mut rects = Vec::new();
    for ex in [round(origin_x + ear_off), round(origin_x + w - ear_off)] {
        for ey in ear_hole_ys(r.units) {
            rects.push((
                [round(ex - 5.0), round(ey - 3.25)],
                [round(ex + 5.0), round(ey + 3.25)],
            ));
        }
    }

    let (px, py, win_w, win_h) = board_pitch(&r.board);
    let bay_pitch = tray_w / r.bays as f64;
    let win_y0 = round(t + r.standoff_height);
    let win_y1 = round((win_y0 + win_h).min(h - 5.0));

    for i in 0..r.bays {
        let bx = round(tray_x0 + (i as f64 + 0.5) * bay_pitch);
        if win_y1 > win_y0 + 4.0 {
            rects.push((
                [round(bx - win_w / 2.0), win_y0],
                [round(bx + win_w / 2.0), win_y1],
            ));
        }

        // 4 PCB standoffs rising along +Y from tray floor (y = t .. t + standoff_height)
        let cz = round(t + r.tray_depth / 2.0);
        let hx = round(px / 2.0);
        let hz = round(py / 2.0);
        for [dx, dz] in [[-hx, -hz], [hx, -hz], [hx, hz], [-hx, hz]] {
            out.push(cylinder_step(
                0,
                [round(bx + dx), t, round(cz + dz)],
                5.8,
                r.standoff_height,
                Some("y"),
                "join",
            ));
            out.push(cylinder_step(
                0,
                [round(bx + dx), round(t + 0.8), round(cz + dz)],
                2.5,
                r.standoff_height,
                Some("y"),
                "cut",
            ));
        }
    }

    out.extend(cut_rect_sketch(0, [0.0, 0.0, -OVERRUN], &rects, round(t + 2.0 * OVERRUN)));

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    json!({
        "body": body,
        "rack_size": r.rack_size,
        "units": r.units,
        "board": r.board,
        "bays": r.bays,
        "notes": [
            "Front panel prints flat on Z = 0 without supports.",
        ],
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_sbc_mount() {
        let r = request(&json!({"rack_size": "10in", "units": 1, "board": "rpi-full", "bays": 2})).unwrap();
        assert!(steps(&r, 0.0)[0].creates);
    }
}
