use crate::rack_sheet::RackPart;

pub const PANEL: &str = "rack-bom";

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Text(String),
    Number(f64),
}

pub fn build_data(parts: &[RackPart]) -> Vec<(String, Cell)> {
    let mut out = Vec::new();
    for (i, p) in parts.iter().enumerate() {
        let prefix = format!("/parts/{i}");
        out.push((format!("{prefix}/id"), Cell::Text(format!("r:{i}:{}", p.name))));
        out.push((format!("{prefix}/part"), Cell::Text(p.name.clone())));
        out.push((format!("{prefix}/rack"), Cell::Text(p.rack_class.clone())));
        out.push((format!("{prefix}/u"), Cell::Text(format!("{}U", p.u_est))));
        out.push((format!("{prefix}/width"), Cell::Number(p.size[0])));
        out.push((format!("{prefix}/depth"), Cell::Number(p.size[1])));
        out.push((format!("{prefix}/height"), Cell::Number(p.size[2])));
    }
    out.push((
        "/summary/state".into(),
        Cell::Text(if parts.is_empty() {
            "No rack parts yet".into()
        } else {
            "Up to date".into()
        }),
    ));
    out.push((
        "/summary/totals".into(),
        Cell::Text(format!(
            "{} part(s) | Est. {} M6 / #10-32 screws & cage nuts",
            parts.len(),
            parts.len() * 4
        )),
    ));
    out
}

pub fn stale_data() -> Vec<(String, Cell)> {
    vec![(
        "/summary/state".into(),
        Cell::Text("Design changed - click Refresh".into()),
    )]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_rack_bom_panel_data() {
        let parts = vec![RackPart {
            name: "10in 1U Blank Panel".into(),
            size: [254.0, 44.45, 11.0],
            rack_class: "10\"".into(),
            u_est: 1,
        }];
        let data = build_data(&parts);
        assert!(data.contains(&("/parts/0/part".into(), Cell::Text("10in 1U Blank Panel".into()))));
        assert!(data.contains(&("/parts/0/width".into(), Cell::Number(254.0))));
        assert!(data.contains(&("/summary/state".into(), Cell::Text("Up to date".into()))));
        assert_eq!(stale_data().len(), 1);
    }
}
