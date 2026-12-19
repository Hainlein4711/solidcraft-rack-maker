use serde_json::{Value, json};

use crate::common::{
    PlanError, RackDims, Step, boolean, box_step, choice, cut_rect_sketch, cylinder_step, field,
    integer, number, rack_dims, round,
};

const OVERRUN: f64 = 1.0;
/// One EIA-310 rack unit.
const RACK_UNIT: f64 = 44.45;
/// EIA-310 hole centres measured from the bottom of each unit (15.875 / 15.875 / 12.7 mm apart).
const UNIT_HOLES: [f64; 3] = [6.35, 22.225, 38.1];
/// Material left above and below a nut slot inside the flange.
const MIN_SKIN: f64 = 1.2;
/// Material left around a frame screw hole.
const MIN_FRAME_WALL: f64 = 2.0;

pub const BODY: &str = "Rack rail";

#[derive(Debug, Clone, PartialEq)]
pub struct Request {
    pub rack_size: String,
    pub units: usize,
    pub dims: RackDims,
    pub screw: String,
    pub hole_style: String,
    pub profile: String,
    pub flange_width: f64,
    pub thickness: f64,
    pub leg_depth: f64,
    pub end_tabs: bool,
    pub tab_length: f64,
    pub frame_hole_diameter: f64,
    pub nut_clearance: f64,
}

/// (clearance hole diameter, nut width across flats, nut height) in mm.
fn screw_specs(screw: &str) -> (f64, f64, f64) {
    match screw {
        "M5" => (5.5, 8.0, 4.0),
        "10-32" => (5.1, 9.525, 3.175),
        _ => (6.6, 10.0, 5.0),
    }
}

/// Distance from the rack opening's edge to the hole centres.
fn hole_inset(dims: &RackDims) -> f64 {
    (dims.hole_pitch_x - dims.inner_w) / 2.0
}

/// Hole centres from the bottom of the first unit, three per unit.
pub fn eia_hole_ys(units: usize) -> Vec<f64> {
    (0..units)
        .flat_map(|u| UNIT_HOLES.map(|y| round(u as f64 * RACK_UNIT + y)))
        .collect()
}

pub fn request(params: &Value) -> Result<Request, PlanError> {
    if !params.is_object() {
        return Err(field("params", "must be an object"));
    }
    let rack_size = choice(params, "rack_size", "10in", &["10in", "19in"])?;
    let units = integer(params, "units", 4, (1, 12))?;
    let dims = rack_dims(&rack_size, units)?;
    let screw = choice(params, "screw", "M6", &["M6", "M5", "10-32"])?;
    let hole_style = choice(params, "hole_style", "nut_trap", &["nut_trap", "clearance"])?;
    let profile = choice(params, "profile", "flat", &["flat", "angle"])?;
    let flange_width = number(params, "flange_width", 24.0, (16.0, 40.0))?;
    let thickness = number(params, "thickness", 8.0, (3.0, 12.0))?;
    let leg_depth = number(params, "leg_depth", 20.0, (10.0, 60.0))?;
    let end_tabs = boolean(params, "end_tabs", true)?;
    let tab_length = number(params, "tab_length", 15.0, (10.0, 40.0))?;
    let frame_hole_diameter = number(params, "frame_hole_diameter", 4.5, (3.0, 8.5))?;
    let nut_clearance = number(params, "nut_clearance", 0.3, (0.0, 0.8))?;

    let (_, nut_af, nut_h) = screw_specs(&screw);
    if hole_style == "nut_trap" {
        let min_t = round(nut_h + nut_clearance + 2.0 * MIN_SKIN);
        if thickness < min_t {
            return Err(field(
                "thickness",
                format!("must be at least {min_t} mm for {screw} nut traps"),
            ));
        }
    }

    let angle = profile == "angle";
    if angle {
        // A screw through the flange (and its nut behind it) must pass beside the rear leg.
        let min_w = round(hole_inset(&dims) + nut_af / 2.0 + thickness);
        if flange_width < min_w {
            return Err(field(
                "flange_width",
                format!("must be at least {min_w} mm so the {screw} holes clear the L-angle leg"),
            ));
        }
    }

    if end_tabs {
        let need = frame_hole_diameter + 2.0 * MIN_FRAME_WALL;
        let free_w = if angle { flange_width - thickness } else { flange_width };
        if need > tab_length {
            return Err(field(
                "frame_hole_diameter",
                format!("must leave {MIN_FRAME_WALL} mm of material in the {tab_length} mm end tabs"),
            ));
        }
        if need > free_w || (angle && need > leg_depth) {
            return Err(field(
                "frame_hole_diameter",
                "too large for the flange width or the L-angle leg depth",
            ));
        }
    }

    Ok(Request {
        rack_size,
        units,
        dims,
        screw,
        hole_style,
        profile,
        flange_width,
        thickness,
        leg_depth,
        end_tabs,
        tab_length,
        frame_hole_diameter,
        nut_clearance,
    })
}

fn tab(r: &Request) -> f64 {
    if r.end_tabs { r.tab_length } else { 0.0 }
}

/// Overall rail length: the units plus a frame tab at each end.
pub fn length(r: &Request) -> f64 {
    round(r.units as f64 * RACK_UNIT + 2.0 * tab(r))
}

pub fn steps(r: &Request, origin_x: f64) -> Vec<Step> {
    // Lies flat on Z = 0 with its front face down: X across the flange (outer edge at origin_x,
    // the rack opening's edge at origin_x + flange_width), Y up the rail, Z towards the rack's rear.
    let w = r.flange_width;
    let t = r.thickness;
    let len = length(r);
    let tab = tab(r);
    let x0 = origin_x;
    let angle = r.profile == "angle";
    let mut out = vec![box_step(0, true, Some(BODY), [x0, 0.0, 0.0], [w, len, t], None)];

    // L-angle: rear leg along the outer edge, the full length of the rail.
    if angle {
        out.push(box_step(0, false, None, [x0, 0.0, t], [t, len, r.leg_depth], Some("join")));
    }

    // EIA-310 rack holes, on the standard pitch from the rack opening's edge.
    let (clear_d, nut_af, nut_h) = screw_specs(&r.screw);
    let hole_x = round(x0 + w - hole_inset(&r.dims));
    let ys: Vec<f64> = eia_hole_ys(r.units).into_iter().map(|y| round(tab + y)).collect();
    for &y in &ys {
        out.push(cylinder_step(0, [hole_x, y, -OVERRUN], clear_d, round(t + 2.0 * OVERRUN), None, "cut"));
    }

    // Captive nut slots: centred in the flange's thickness, open on the inner edge so a nut slides
    // in flats first; the slot runs past the hole by the nut's corner so the nut centres on it.
    if r.hole_style == "nut_trap" {
        let c = r.nut_clearance;
        let slot_w = nut_af + c;
        let slot_h = round(nut_h + c);
        let x_start = round(hole_x - nut_af / 3.0_f64.sqrt() - c / 2.0);
        let x_end = round(x0 + w + OVERRUN);
        let rects: Vec<([f64; 2], [f64; 2])> = ys
            .iter()
            .map(|&y| ([x_start, round(y - slot_w / 2.0)], [x_end, round(y + slot_w / 2.0)]))
            .collect();
        out.extend(cut_rect_sketch(0, [0.0, 0.0, round((t - slot_h) / 2.0)], &rects, slot_h));
    }

    // Frame screw holes in the end tabs: through the flange beside the leg, and through the leg.
    if r.end_tabs {
        let d = r.frame_hole_diameter;
        let free_x0 = if angle { x0 + t } else { x0 };
        let fx = round(free_x0 + (x0 + w - free_x0) / 2.0);
        for fy in [round(tab / 2.0), round(len - tab / 2.0)] {
            out.push(cylinder_step(0, [fx, fy, -OVERRUN], d, round(t + 2.0 * OVERRUN), None, "cut"));
            if angle {
                out.push(cylinder_step(
                    0,
                    [round(x0 - OVERRUN), fy, round(t + r.leg_depth / 2.0)],
                    d,
                    round(t + 2.0 * OVERRUN),
                    Some("x"),
                    "cut",
                ));
            }
        }
    }

    out
}

pub fn reply(r: &Request, body: &str) -> Value {
    let mut notes = vec![
        "Prints flat on Z = 0 with the front face down, without supports.".to_string(),
        "The hole pattern is symmetric: print the same rail for the other side and turn it upside down."
            .to_string(),
    ];
    if r.hole_style == "nut_trap" {
        notes.push(format!(
            "Slide the {} nuts into the slots on the inner edge before mounting.",
            r.screw
        ));
    }
    json!({
        "body": body,
        "rack_size": r.rack_size,
        "units": r.units,
        "screw": r.screw,
        "hole_style": r.hole_style,
        "profile": r.profile,
        "length_mm": length(r),
        "hole_count": r.units * UNIT_HOLES.len(),
        "notes": notes,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::common::PlanError;

    fn field_of(e: PlanError) -> &'static str {
        match e {
            PlanError::Field { field, .. } => field,
        }
    }

    fn cuts(steps: &[Step], command: &str) -> usize {
        steps
            .iter()
            .filter(|s| s.command == command && s.params["operation"] == "cut")
            .count()
    }

    #[test]
    fn eia_310_pattern_has_three_holes_per_unit() {
        let ys = eia_hole_ys(2);
        assert_eq!(ys, vec![6.35, 22.225, 38.1, 50.8, 66.675, 82.55]);
        let gaps: Vec<f64> = ys.windows(2).map(|w| round(w[1] - w[0])).collect();
        assert_eq!(gaps, vec![15.875, 15.875, 12.7, 15.875, 15.875]);
    }

    #[test]
    fn defaults_build_one_flat_m6_nut_trap_rail() {
        let r = request(&json!({})).unwrap();
        assert_eq!(r.rack_size, "10in");
        assert_eq!(r.units, 4);
        assert_eq!(r.screw, "M6");
        assert_eq!(r.hole_style, "nut_trap");
        assert_eq!(r.profile, "flat");
        assert!(r.end_tabs);
        // 4 U of 44.45 mm plus two 15 mm frame tabs.
        assert_eq!(length(&r), 207.8);
        let s = steps(&r, 0.0);
        assert_eq!(s.iter().filter(|x| x.creates).count(), 1);
        assert_eq!(s[0].params["body_name"], BODY);
        // 12 rack holes + 2 frame holes, all cylinders through Z.
        assert_eq!(cuts(&s, "solid.cylinder"), 14);
        // One sketch holds all 12 nut slots, cut in a single extrude.
        let rects = s.iter().filter(|x| x.command == "sketch.rectangle.two_point").count();
        assert_eq!(rects, 12);
        assert_eq!(cuts(&s, "solid.extrude"), 1);
    }

    #[test]
    fn rack_holes_sit_on_the_eia_pitch_from_the_inner_edge() {
        for (size, inset) in [("10in", (236.525 - 222.0) / 2.0), ("19in", (465.1 - 450.0) / 2.0)] {
            let r = request(&json!({"rack_size": size, "units": 1, "end_tabs": false})).unwrap();
            let s = steps(&r, 100.0);
            let holes: Vec<&Step> = s
                .iter()
                .filter(|x| x.command == "solid.cylinder")
                .collect();
            assert_eq!(holes.len(), 3);
            for h in &holes {
                assert_eq!(h.params["base"][0], round(100.0 + r.flange_width - inset));
                assert_eq!(h.params["diameter"], 6.6);
            }
            let ys: Vec<f64> = holes.iter().filter_map(|h| h.params["base"][1].as_f64()).collect();
            assert_eq!(ys, vec![6.35, 22.225, 38.1]);
        }
    }

    #[test]
    fn nut_slot_fits_the_nut_and_stays_inside_the_flange() {
        let r = request(&json!({"screw": "M5", "units": 1, "thickness": 8.0})).unwrap();
        let s = steps(&r, 0.0);
        let plane = s
            .iter()
            .find(|x| x.command == "sketch.create")
            .map(|x| x.params["plane"]["origin"][2].as_f64())
            .unwrap()
            .unwrap();
        let depth = s
            .iter()
            .find(|x| x.command == "solid.extrude")
            .and_then(|x| x.params["distance"].as_f64())
            .unwrap();
        // M5 nut 4 mm high + 0.3 mm clearance, centred in the 8 mm flange.
        assert_eq!(depth, 4.3);
        assert_eq!(plane, 1.85);
        let rect = s
            .iter()
            .find(|x| x.command == "sketch.rectangle.two_point")
            .unwrap();
        let w = round(rect.params["p1"][1].as_f64().unwrap() - rect.params["p0"][1].as_f64().unwrap());
        assert_eq!(w, 8.3);
        // Open on the inner edge (x = flange_width), reaching past the hole by the nut's corner.
        assert!(rect.params["p1"][0].as_f64().unwrap() > r.flange_width);
    }

    #[test]
    fn clearance_holes_have_no_nut_slots() {
        let r = request(&json!({"hole_style": "clearance", "thickness": 4.0, "units": 2})).unwrap();
        let s = steps(&r, 0.0);
        assert_eq!(cuts(&s, "solid.extrude"), 0);
        assert_eq!(cuts(&s, "solid.cylinder"), 8);
    }

    #[test]
    fn angle_profile_adds_a_rear_leg_with_frame_holes() {
        let r = request(&json!({"profile": "angle", "units": 2})).unwrap();
        let s = steps(&r, 0.0);
        let leg = s
            .iter()
            .find(|x| x.command == "solid.box" && x.params["operation"] == "join")
            .unwrap();
        assert_eq!(leg.params["length"], r.thickness);
        assert_eq!(leg.params["height"], r.leg_depth);
        assert_eq!(leg.params["width"], length(&r));
        let side_holes = s
            .iter()
            .filter(|x| x.command == "solid.cylinder" && x.params["axis"] == "x")
            .count();
        assert_eq!(side_holes, 2);
        assert_eq!(cuts(&s, "solid.cylinder"), 6 + 4);
    }

    #[test]
    fn invalid_combinations_name_the_field() {
        let cases = [
            (json!({"screw": "M6", "thickness": 5.0}), "thickness"),
            (json!({"screw": "M8"}), "screw"),
            (json!({"units": 0}), "units"),
            (json!({"units": 13}), "units"),
            (json!({"rack_size": "23in"}), "rack_size"),
            (json!({"profile": "angle", "leg_depth": 10.0, "frame_hole_diameter": 8.0}), "frame_hole_diameter"),
            (json!({"tab_length": 10.0, "frame_hole_diameter": 8.0}), "frame_hole_diameter"),
            (json!({"profile": "angle", "flange_width": 16.0, "thickness": 10.0}), "flange_width"),
            (json!("rails"), "params"),
        ];
        for (params, expected) in cases {
            match request(&params) {
                Err(e) => assert_eq!(field_of(e), expected, "{params}"),
                Ok(_) => panic!("{params} was accepted"),
            }
        }
        // Clearance holes need no nut room, so a thin rail is fine.
        assert!(request(&json!({"hole_style": "clearance", "thickness": 3.0})).is_ok());
        // Without end tabs the frame hole size does not matter.
        assert!(request(&json!({"end_tabs": false, "tab_length": 10.0, "frame_hole_diameter": 8.5})).is_ok());
    }

    #[test]
    fn reply_reports_length_and_hole_count() {
        let r = request(&json!({"units": 3, "end_tabs": false})).unwrap();
        let v = reply(&r, "Body1");
        assert_eq!(v["body"], "Body1");
        assert_eq!(v["length_mm"], 133.35);
        assert_eq!(v["hole_count"], 9);
        assert_eq!(v["screw"], "M6");
    }

    #[test]
    fn hostile_params_never_panic() {
        let keys = [
            "rack_size", "units", "screw", "hole_style", "profile", "flange_width", "thickness",
            "leg_depth", "end_tabs", "tab_length", "frame_hole_diameter", "nut_clearance",
        ];
        let values = [
            json!(null),
            json!(-1),
            json!(0),
            json!(1e308),
            json!(-1e308),
            json!(f64::MAX),
            json!(i64::MIN),
            json!(u64::MAX),
            json!("NaN"),
            json!("inf"),
            json!(""),
            json!(true),
            json!([1, 2]),
            json!({"a": 1}),
            json!("10in"),
            json!("angle"),
        ];
        for key in keys {
            for v in &values {
                let mut p = json!({"profile": "angle", "units": 12});
                p[key] = v.clone();
                if let Ok(r) = request(&p) {
                    let s = steps(&r, f64::MAX / 4.0);
                    assert!(!s.is_empty());
                    let _ = reply(&r, "x");
                }
            }
        }
        for p in [json!(null), json!(42), json!("x"), json!([])] {
            assert!(request(&p).is_err());
        }
    }
}
