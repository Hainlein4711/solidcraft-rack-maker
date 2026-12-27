//! The user's saved defaults: what `save-defaults` stores and which dialog fields start with it.

use serde_json::{Map, Value, json};

use crate::common::{PlanError, field};

include!(concat!(env!("OUT_DIR"), "/fields.rs"));

/// The entry that saves the defaults.
pub const ENTRY: &str = "save-defaults";
/// Where they are stored. Versions that never read them back used the key `defaults`.
pub const KEY: &str = "tool-defaults";

/// A saved default, and the entry and field that start with it.
const USES: &[(&str, &str, &str)] = &[
    ("rack_size", "blank-panel", "rack_size"),
    ("rack_size", "keystone-panel", "rack_size"),
    ("rack_size", "shelf-tray", "rack_size"),
    ("rack_size", "fan-panel", "rack_size"),
    ("rack_size", "cable-comb", "rack_size"),
    ("rack_size", "sbc-mount", "rack_size"),
    ("rack_size", "rack-ears", "rack_size"),
    ("rack_size", "rails", "rack_size"),
    ("thickness", "blank-panel", "thickness"),
    ("thickness", "keystone-panel", "thickness"),
    ("thickness", "shelf-tray", "thickness"),
    ("thickness", "fan-panel", "thickness"),
    ("thickness", "cable-comb", "thickness"),
    ("thickness", "sbc-mount", "thickness"),
];

fn range(entry: &str, key: &str) -> Option<(f64, f64)> {
    RANGES
        .iter()
        .find(|(e, k, ..)| *e == entry && *k == key)
        .map(|(_, _, min, max)| (*min, *max))
}

/// Whether the dialog of `entry` takes `value` in its field `key`.
fn accepts(entry: &str, key: &str, value: &Value) -> bool {
    match value {
        Value::Number(n) => range(entry, key)
            .zip(n.as_f64())
            .is_some_and(|((min, max), n)| n >= min && n <= max),
        Value::String(s) => CHOICES
            .iter()
            .any(|(e, k, choice)| *e == entry && *k == key && choice == s),
        _ => false,
    }
}

/// The settings to store. A number of 0 leaves every tool its own default.
pub fn to_store(params: &Value) -> Result<Value, PlanError> {
    let params = params
        .as_object()
        .ok_or_else(|| field("params", "must be an object"))?;
    let mut out = Map::new();
    for (entry, key, _) in TITLES.iter().filter(|(entry, ..)| *entry == ENTRY) {
        let Some(value) = params.get(*key).filter(|v| !v.is_null()) else {
            continue;
        };
        if !accepts(entry, key, value) {
            return Err(field(key, "is outside the range of this setting"));
        }
        out.insert((*key).to_string(), value.clone());
    }
    Ok(Value::Object(out))
}

/// What the dialog of `entry` starts with instead of its own defaults.
pub fn patches(entry: &str, saved: &Value) -> Value {
    let mut out = Map::new();
    if entry == ENTRY {
        for (key, value) in saved.as_object().into_iter().flatten() {
            if accepts(entry, key, value) {
                out.insert(key.clone(), json!({ "default": value }));
            }
        }
        return Value::Object(out);
    }
    for (key, _, target) in USES.iter().filter(|(_, e, _)| *e == entry) {
        let Some(value) = saved.get(*key).filter(|v| v.as_f64() != Some(0.0)) else {
            continue;
        };
        let patch = if accepts(entry, target, value) {
            json!({ "default": value, "hint": "From your saved defaults." })
        } else {
            json!({ "hint": "Your saved default is outside this tool's range." })
        };
        out.insert((*target).to_string(), patch);
    }
    Value::Object(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_use_names_a_saved_setting_and_a_field_of_the_same_kind() {
        for (key, entry, target) in USES {
            let numbers = range(ENTRY, key).is_some() && range(entry, target).is_some();
            let choices = |e: &str, k: &str| -> Vec<&str> {
                CHOICES.iter().filter(|c| c.0 == e && c.1 == k).map(|c| c.2).collect()
            };
            let same_choices =
                !choices(ENTRY, key).is_empty() && choices(ENTRY, key) == choices(entry, target);
            assert!(numbers || same_choices, "{key} -> {entry}.{target}");
        }
    }

    #[test]
    fn every_saved_setting_is_used() {
        for (_, key, _) in TITLES.iter().filter(|(entry, ..)| *entry == ENTRY) {
            assert!(USES.iter().any(|(k, ..)| k == key), "{key}");
        }
    }

    #[test]
    fn nothing_saved_changes_nothing() {
        for (_, entry, _) in USES {
            assert_eq!(patches(entry, &Value::Null), json!({}));
        }
    }

    #[test]
    fn saved_values_reach_the_tools() {
        let saved = to_store(&json!({"rack_size": "19in", "thickness": 7})).unwrap();
        let blank = patches("blank-panel", &saved);
        assert_eq!(blank["rack_size"]["default"], "19in");
        assert_eq!(blank["thickness"]["default"], 7);
        // Board mounts take at most 6 mm: they keep their own default.
        let sbc = patches("sbc-mount", &saved);
        assert!(sbc["thickness"].get("default").is_none() && sbc["thickness"].get("hint").is_some());
        assert!(patches("rails", &saved).get("thickness").is_none());
        assert_eq!(patches(ENTRY, &saved)["rack_size"]["default"], "19in");
    }

    #[test]
    fn bad_settings_are_refused() {
        for bad in [json!({"rack_size": "12in"}), json!({"thickness": 9}), json!({"thickness": "3"}), json!([])] {
            assert!(to_store(&bad).is_err(), "{bad}");
        }
    }
}
