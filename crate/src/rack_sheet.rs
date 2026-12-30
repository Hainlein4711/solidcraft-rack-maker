//! Printable A4 Rack Build Sheet & BOM (`rack-sheet`) as a SolidCraft Drawing.

use serde_json::{Value, json};

use crate::common::{PlanError, field};

pub const NAME: &str = "Rack Build Sheet";

const TITLE_CAP: f64 = 5.0;
const CAP: f64 = 3.0;
const A4_HEIGHT: f64 = 297.0;
const LETTER_HEIGHT: f64 = 279.4;
const LINES: usize = 40;
const MAX_SHEETS: usize = 25;

type Column = (&'static str, f64, &'static str);

fn columns(inches: bool) -> [Column; 5] {
    if inches {
        [
            ("Item", 24.0, "right"),
            ("Part", 32.0, "left"),
            ("Rack", 118.0, "right"),
            ("U", 134.0, "right"),
            ("Size (W x D x H in)", 190.0, "right"),
        ]
    } else {
        [
            ("Item", 24.0, "right"),
            ("Part", 32.0, "left"),
            ("Rack", 118.0, "right"),
            ("U", 134.0, "right"),
            ("Size (W x D x H mm)", 190.0, "right"),
        ]
    }
}

type Line = [String; 5];

#[derive(Debug, Clone, PartialEq)]
pub struct RackPart {
    pub name: String,
    pub size: [f64; 3],
    pub rack_class: String,
    pub u_est: usize,
}

fn vec3(v: Option<&Value>) -> Option<[f64; 3]> {
    let a = v?.as_array()?;
    let x = a.first()?.as_f64()?;
    let y = a.get(1)?.as_f64()?;
    let z = a.get(2)?.as_f64()?;
    (x.is_finite() && y.is_finite() && z.is_finite()).then_some([x, y, z])
}

fn fmt1(v: f64) -> String {
    let r = (v * 10.0).round() / 10.0;
    if (r - r.round()).abs() < 1e-6 {
        format!("{}", r.round() as i64)
    } else {
        format!("{r:.1}")
    }
}

fn fmt_dim(mm: f64, inches: bool) -> String {
    if inches {
        let v = (mm / 25.4 * 100.0).round() / 100.0;
        if (v - v.round()).abs() < 1e-6 {
            format!("{}", v.round() as i64)
        } else {
            format!("{v:.2}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        }
    } else {
        fmt1(mm)
    }
}

pub fn parts_from_measure(measure: &Value) -> Vec<RackPart> {
    let mut out = Vec::new();
    let Some(bodies) = measure.get("bodies").and_then(Value::as_array) else {
        return out;
    };
    for b in bodies {
        let Some(name) = b.get("name").and_then(Value::as_str) else {
            continue;
        };
        let Some(bb) = b.get("bbox") else {
            continue;
        };
        let (Some(min), Some(max)) = (vec3(bb.get("min")), vec3(bb.get("max"))) else {
            continue;
        };
        let sx = (max[0] - min[0]).max(0.0);
        let sy = (max[1] - min[1]).max(0.0);
        let sz = (max[2] - min[2]).max(0.0);
        if sx < 1.0 && sy < 1.0 && sz < 1.0 {
            continue;
        }
        let max_xy = sx.max(sy);
        let rack_class = if (max_xy - 254.0).abs() < 10.0 {
            "10\"".to_string()
        } else if (max_xy - 482.6).abs() < 25.0 || (max_xy - 241.3).abs() < 8.0 {
            "19\"".to_string()
        } else {
            "Part".to_string()
        };
        // Panels lie flat on XY (Y is U-height) or stand upright (Z is U-height).
        let u_dim = if rack_class == "Part" { sz } else { sy.min(sz.max(sy)) };
        let u_est = ((u_dim / 44.45).round() as usize).max(1);
        out.push(RackPart {
            name: name.to_string(),
            size: [sx, sy, sz],
            rack_class,
            u_est,
        });
    }
    out
}

pub fn unique_name(drawings: &Value, base: &str) -> String {
    let taken: Vec<&str> = drawings
        .get("drawings")
        .and_then(Value::as_array)
        .map(|arr| {
            arr.iter()
                .filter_map(|d| d.get("name").and_then(Value::as_str))
                .collect()
        })
        .unwrap_or_default();
    if !taken.contains(&base) {
        return base.to_string();
    }
    (2..1000)
        .map(|n| format!("{base} {n}"))
        .find(|c| !taken.contains(&c.as_str()))
        .unwrap_or_else(|| base.to_string())
}

pub fn steps(
    parts: &[RackPart],
    design: &str,
    name: &str,
    inches: bool,
) -> Result<Vec<(&'static str, Value)>, PlanError> {
    if parts.is_empty() {
        return Err(field(
            "rack-sheet",
            "no rack parts found in the design: create a panel, tray, ear, or rail first",
        ));
    }
    let mut lines: Vec<Line> = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        let short_name: String = p.name.chars().take(34).collect();
        lines.push([
            (i + 1).to_string(),
            short_name,
            p.rack_class.clone(),
            format!("{}U", p.u_est),
            format!(
                "{} x {} x {}",
                fmt_dim(p.size[0], inches),
                fmt_dim(p.size[1], inches),
                fmt_dim(p.size[2], inches)
            ),
        ]);
    }
    lines.push(Line::default());
    let screws = parts.len() * 4;
    let hw_label = if inches {
        "#10-32 / M6 screws & cage nuts"
    } else {
        "M6 screws & cage nuts"
    };
    lines.push([
        "Total".into(),
        format!("{} parts | Est. {} {hw_label}", parts.len(), screws),
        String::new(),
        String::new(),
        String::new(),
    ]);

    let sheets = lines.len().div_ceil(LINES).max(1);
    if sheets > MAX_SHEETS {
        return Err(field(
            "rack-sheet",
            format!("sheet list needs {sheets} pages, at most {MAX_SHEETS} are possible"),
        ));
    }
    let title = match design.trim() {
        "" => NAME.to_string(),
        d => format!("{NAME}: {}", d.chars().take(45).collect::<String>()),
    };

    let (paper_size, page_height) = if inches {
        (json!({"custom": {"sides_mm": [215.9, 279.4]}}), LETTER_HEIGHT)
    } else {
        (json!({"standard": "a4"}), A4_HEIGHT)
    };
    let cols = columns(inches);

    let mut out = Vec::new();
    for (i, page) in lines.chunks(LINES).enumerate() {
        let sheet = format!("{NAME} {}", i + 1);
        if i == 0 {
            out.push((
                "drawing.create",
                json!({
                    "name": name,
                    "template": "iso-a4-part",
                    "reply": "short",
                    "first_sheet_name": sheet,
                    "first_sheet_paper": {
                        "size": paper_size,
                        "orientation": "portrait"
                    },
                    "omit_first_sheet_title_block": true,
                }),
            ));
        } else {
            out.push(("drawing.sheet.add", json!({"name": sheet})));
        }

        let note = |x: f64, y: f64, cap: f64, align: &str, text: String| {
            (
                "drawing.note.add",
                json!({
                    "anchor": {"sheet": sheet},
                    "at": [x, y],
                    "content": text,
                    "cap_mm": cap,
                    "align": align,
                }),
            )
        };
        out.push(note(17.0, page_height - 20.0, TITLE_CAP, "left", title.clone()));
        out.push(note(
            17.0,
            page_height - 28.0,
            CAP,
            "left",
            format!(
                "Parts: {} | Est. {} hardware: {} sets | Sheet {} of {sheets}.",
                parts.len(),
                if inches { "#10-32 / M6" } else { "M6" },
                screws,
                i + 1,
            ),
        ));
        for (c, (head, x, align)) in cols.iter().enumerate() {
            let cells = page
                .iter()
                .map(|l| if l[c].is_empty() { "\u{a0}" } else { l[c].as_str() });
            let text: Vec<&str> = std::iter::once(*head).chain(cells).collect();
            let middle = page.len() as f64 * CAP * 5.0 / 6.0;
            out.push(note(
                *x,
                page_height - 37.0 - middle,
                CAP,
                align,
                text.join("\n"),
            ));
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_rack_sheet_commands() {
        let measure = json!({
            "bodies": [{
                "name": "10in 1U Blank Panel",
                "bbox": {"min": [0.0, 0.0, 0.0], "max": [254.0, 44.45, 11.0]}
            }]
        });
        let parts = parts_from_measure(&measure);
        assert_eq!(parts.len(), 1);
        assert_eq!(parts[0].rack_class, "10\"");
        assert_eq!(parts[0].u_est, 1);
        let cmds = steps(&parts, "Homelab", NAME, false).unwrap();
        assert_eq!(cmds[0].0, "drawing.create");
        assert_eq!(cmds[0].1["first_sheet_paper"]["size"]["standard"], "a4");
    }

    #[test]
    fn builds_rack_sheet_in_inches_on_letter() {
        let measure = json!({
            "bodies": [{
                "name": "19in 1U Blank Panel",
                "bbox": {"min": [0.0, 0.0, 0.0], "max": [482.6, 44.45, 12.7]}
            }]
        });
        let parts = parts_from_measure(&measure);
        assert_eq!(parts[0].rack_class, "19\"");
        let cmds = steps(&parts, "Homelab", NAME, true).unwrap();
        assert_eq!(
            cmds[0].1["first_sheet_paper"]["size"]["custom"]["sides_mm"],
            json!([215.9, 279.4])
        );
        let notes: Vec<&str> = cmds
            .iter()
            .filter(|(c, _)| *c == "drawing.note.add")
            .filter_map(|(_, v)| v["content"].as_str())
            .collect();
        assert!(notes[1].contains("#10-32 / M6"));
        assert!(notes[6].contains("Size (W x D x H in)"));
        assert!(notes[6].contains("19 x 1.75 x 0.5"));
    }
}
