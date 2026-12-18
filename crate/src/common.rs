use serde_json::{Value, json};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PlanError {
    Field {
        field: &'static str,
        reason: String,
    },
}

pub fn field(field: &'static str, reason: impl Into<String>) -> PlanError {
    PlanError::Field {
        field,
        reason: reason.into(),
    }
}

pub fn round(v: f64) -> f64 {
    let r = (v * 1e9).round() / 1e9;
    if r == 0.0 { 0.0 } else { r }
}

pub fn number(
    params: &Value,
    key: &'static str,
    default: f64,
    range: (f64, f64),
) -> Result<f64, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => {
            let n = v.as_f64().ok_or_else(|| field(key, "must be a number"))?;
            if n.is_finite() && n >= range.0 && n <= range.1 {
                Ok(n)
            } else {
                Err(field(
                    key,
                    format!("must be between {} and {}", range.0, range.1),
                ))
            }
        }
    }
}

pub fn integer(
    params: &Value,
    key: &'static str,
    default: i64,
    range: (i64, i64),
) -> Result<usize, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default as usize),
        Some(v) => {
            let n = v.as_i64().ok_or_else(|| field(key, "must be a whole number"))?;
            if n >= range.0 && n <= range.1 {
                Ok(n as usize)
            } else {
                Err(field(
                    key,
                    format!("must be between {} and {}", range.0, range.1),
                ))
            }
        }
    }
}

pub fn boolean(params: &Value, key: &'static str, default: bool) -> Result<bool, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v
            .as_bool()
            .ok_or_else(|| field(key, "must be true or false")),
    }
}

pub fn choice(
    params: &Value,
    key: &'static str,
    default: &str,
    allowed: &[&str],
) -> Result<String, PlanError> {
    match params.get(key) {
        None | Some(Value::Null) => Ok(default.to_string()),
        Some(v) => {
            let s = v.as_str().ok_or_else(|| field(key, "must be a string"))?;
            if allowed.contains(&s) {
                Ok(s.to_string())
            } else {
                Err(field(
                    key,
                    format!("must be one of: {}", allowed.join(", ")),
                ))
            }
        }
    }
}

pub fn origin_x(measure: &Value) -> f64 {
    let max_x = measure
        .get("bodies")
        .and_then(Value::as_array)
        .and_then(|arr| {
            arr.iter()
                .filter_map(|b| b.get("bbox")?.get("max")?.get(0)?.as_f64())
                .reduce(f64::max)
        });
    round(max_x.map(|x| x + 10.0).unwrap_or(0.0))
}

#[derive(Debug, Clone, PartialEq)]
pub struct RackDims {
    pub total_w: f64,
    pub inner_w: f64,
    pub hole_pitch_x: f64,
    pub total_h: f64,
}

pub fn rack_dims(rack_size: &str, units: usize) -> Result<RackDims, PlanError> {
    let (total_w, inner_w, hole_pitch_x) = match rack_size {
        "10in" => (254.0, 222.0, 236.525),
        "19in" => (482.6, 450.0, 465.1),
        _ => return Err(field("rack_size", "must be 10in or 19in")),
    };
    let total_h = round(44.45 * units as f64 - 0.8);
    Ok(RackDims {
        total_w,
        inner_w,
        hole_pitch_x,
        total_h,
    })
}

pub fn ear_hole_ys(units: usize) -> Vec<f64> {
    let mut ys = Vec::new();
    for u in 0..units {
        let base = u as f64 * 44.45 - 0.4;
        ys.push(round((base + 6.35).max(5.5)));
        ys.push(round(base + 38.1));
    }
    ys
}

#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub command: &'static str,
    pub params: Value,
    pub part: usize,
    pub creates: bool,
    pub uses_sketch: bool,
}

pub fn box_step(
    part: usize,
    creates: bool,
    body_name: Option<&str>,
    corner: [f64; 3],
    size: [f64; 3],
    op: Option<&str>,
) -> Step {
    let mut params = json!({
        "length": round(size[0]),
        "width": round(size[1]),
        "height": round(size[2]),
        "corner": corner.map(round),
    });
    if let Some(name) = body_name.filter(|_| creates) {
        params["body_name"] = json!(name);
    }
    if let Some(op) = op {
        params["operation"] = json!(op);
    }
    Step {
        command: "solid.box",
        params,
        part,
        creates,
        uses_sketch: false,
    }
}

pub fn cylinder_step(
    part: usize,
    base: [f64; 3],
    diameter: f64,
    height: f64,
    axis: Option<&str>,
    op: &str,
) -> Step {
    let mut params = json!({
        "base": base.map(round),
        "diameter": round(diameter),
        "height": round(height),
        "operation": op,
    });
    if let Some(ax) = axis {
        params["axis"] = json!(ax);
    }
    Step {
        command: "solid.cylinder",
        params,
        part,
        creates: false,
        uses_sketch: false,
    }
}

pub fn cut_rect_sketch(part: usize, origin: [f64; 3], rects: &[([f64; 2], [f64; 2])], depth: f64) -> Vec<Step> {
    if rects.is_empty() {
        return Vec::new();
    }
    let mut out = vec![Step {
        command: "sketch.create",
        params: json!({
            "plane": {
                "origin": origin.map(round),
                "x_dir": [1.0, 0.0, 0.0],
                "y_dir": [0.0, 1.0, 0.0],
            }
        }),
        part,
        creates: false,
        uses_sketch: false,
    }];
    for (p0, p1) in rects {
        out.push(Step {
            command: "sketch.rectangle.two_point",
            params: json!({
                "p0": p0.map(round),
                "p1": p1.map(round),
            }),
            part,
            creates: false,
            uses_sketch: true,
        });
    }
    out.push(Step {
        command: "sketch.finish",
        params: json!({}),
        part,
        creates: false,
        uses_sketch: false,
    });
    out.push(Step {
        command: "solid.extrude",
        params: json!({
            "sketch": null,
            "distance": round(depth),
            "operation": "cut"
        }),
        part,
        creates: false,
        uses_sketch: true,
    });
    out
}
