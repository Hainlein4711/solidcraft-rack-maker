#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod blank_panel;
mod cable_comb;
mod common;
mod fan_panel;
mod defaults;
mod host;
mod keystone_panel;
mod panel;
mod rack_ears;
mod rack_sheet;
mod rails;
mod sbc_mount;
mod shelf_tray;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "panel-dialog-plugin" });

    use craft::plugin::types::{Datum, FieldFailure, PluginError, Value as Cell};
    use craft::plugin::{forms, storage, ui, user_storage};
    use exports::craft::plugin::dialog_provider;
    use exports::craft::plugin::entry::Guest;
    use exports::craft::plugin::ui_provider;
    use serde_json::{Value, json};

    use crate::blank_panel;
    use crate::cable_comb;
    use crate::common::{self, PlanError, Step};
    use crate::defaults;
    use crate::fan_panel;
    use crate::host::commands;
    use crate::keystone_panel;
    use crate::panel;
    use crate::rack_ears;
    use crate::rack_sheet;
    use crate::rails;
    use crate::sbc_mount;
    use crate::shelf_tray;

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            commands::start();
            run_entry(&entry, &params).map_err(|e| commands::name_field(&entry, e))
        }
    }

    impl dialog_provider::Guest for Plugin {
        fn update_fields(entry: String, _values: String) -> Result<String, PluginError> {
            let saved = match user_storage::get(defaults::KEY)? {
                Some(text) => parse(&text)?,
                None => Value::Null,
            };
            Ok(defaults::patches(&entry, &saved).to_string())
        }
    }

    fn run_entry(entry: &str, params: &str) -> Result<String, PluginError> {
        let params: Value =
            serde_json::from_str(params).map_err(|e| invalid("params", e.to_string()))?;
        let result = match entry {
            "blank-panel" => run_blank(&params),
            "keystone-panel" => run_keystone(&params),
            "shelf-tray" => run_tray(&params),
            "rack-ears" => run_ears(&params),
            "fan-panel" => run_fan(&params),
            "cable-comb" => run_comb(&params),
            "sbc-mount" => run_sbc(&params),
            "rails" => run_rails(&params),
            "rack-sheet" => run_rack_sheet(&params),
            "rack-panel" => run_rack_panel(),
            "rack-changed" => {
                ui::set_data(panel::PANEL, &to_data(panel::stale_data()))?;
                Ok("{}".into())
            }
            "edit-last" => run_edit_last(),
            "save-defaults" => run_save_defaults(&params),
            other => Err(invalid("entry", format!("unknown entry: {other}"))),
        };
        if let Ok(ref reply_str) = result
            && !matches!(entry, "save-defaults" | "edit-last" | "rack-panel" | "rack-changed")
        {
            let _ = commands::run("view.fit", "{}");
            if entry != "rack-sheet" {
                let saved = json!({ "entry": entry, "params": params });
                let _ = storage::put_blob("last_run.json", saved.to_string().as_bytes(), false, false);
            }
            if let Ok(mut v) = serde_json::from_str::<Value>(reply_str)
                && let Some(obj) = v.as_object_mut()
            {
                obj.entry("print_orientation").or_insert_with(|| {
                    json!("Print panels face-down on the build plate for a clean front surface and support-free slots.")
                });
                obj.entry("next_step").or_insert_with(|| {
                    json!("Add Reference Parts to check board clearance or export with Project Bundle Exporter.")
                });
                return Ok(v.to_string());
            }
        }
        result
    }

    fn run_save_defaults(params: &Value) -> Result<String, PluginError> {
        let saved = defaults::to_store(params).map_err(from_plan)?;
        user_storage::set(defaults::KEY, &saved.to_string())?;
        Ok(json!({"saved": true, "defaults": saved}).to_string())
    }

    fn run_rack_sheet(params: &Value) -> Result<String, PluginError> {
        let units = common::choice(params, "units", "mm", &["mm", "in"]).map_err(from_plan)?;
        let inches = units == "in";
        let measure = parse(&commands::run("inspect.measure", r#"{"summary":true}"#)?)?;
        let parts = rack_sheet::parts_from_measure(&measure);
        let design = parse(&commands::run(
            "document.inspect",
            r#"{"timeline":"summary","bodies":false,"sketches":false}"#,
        )?)?;
        let drawings = parse(&commands::run("drawing.list", "{}")?)?;
        let name = rack_sheet::unique_name(&drawings, rack_sheet::NAME);
        let title = design.get("name").and_then(Value::as_str).unwrap_or_default();
        for (cmd, call) in rack_sheet::steps(&parts, title, &name, inches).map_err(from_plan)? {
            commands::run(cmd, &call.to_string())?;
        }
        commands::run("drawing.close", "{}")?;
        Ok(json!({
            "drawing": name,
            "units": units,
            "parts": parts.len(),
            "screws_and_nuts": parts.len() * 4,
        })
        .to_string())
    }

    fn run_edit_last() -> Result<String, PluginError> {
        let Ok(bytes) = storage::get_blob(None, "last_run.json", 0, 1_048_576) else {
            return Err(invalid(
                "edit-last",
                "no previous part found in this design yet: create a part first",
            ));
        };
        if bytes.is_empty() {
            return Err(invalid(
                "edit-last",
                "no previous part found in this design yet: create a part first",
            ));
        }
        let text = String::from_utf8(bytes)
            .map_err(|e| invalid("edit-last", format!("invalid stored UTF-8: {e}")))?;
        let saved: Value = serde_json::from_str(&text)
            .map_err(|e| invalid("edit-last", format!("invalid stored JSON: {e}")))?;
        let entry = saved
            .get("entry")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| invalid("edit-last", "stored run has no entry name"))?;
        let params = saved.get("params").cloned().unwrap_or_else(|| json!({}));
        match forms::open(entry, &params.to_string()) {
            Ok(()) => Ok(json!({"opened": true, "entry": entry, "params": params}).to_string()),
            Err(_) => Ok(json!({
                "opened": false,
                "entry": entry,
                "params": params,
                "note": "Run Edit Last Part interactively in SolidCraft to reopen the pre-filled dialog."
            })
            .to_string()),
        }
    }

    fn is_preview() -> bool {
        commands::run("plugin.preview", "{}")
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.get("preview")?.as_bool())
            .unwrap_or(false)
    }

    fn run_steps(steps: &[Step], fallbacks: &[&str]) -> Result<Vec<String>, PluginError> {
        let mut names: Vec<String> = fallbacks.iter().map(|s| (*s).to_string()).collect();
        let mut sketch = Value::Null;
        for step in steps {
            let mut call = step.params.clone();
            let target = names.get(step.part).cloned().unwrap_or_default();
            if !step.creates && !step.uses_sketch && step.command.starts_with("solid.") {
                call["targets"] = json!([target]);
            }
            if step.uses_sketch {
                if call.get("sketch").is_some_and(Value::is_null) || step.command.starts_with("sketch.") {
                    call["sketch"] = sketch.clone();
                }
                if step.command == "solid.extrude" {
                    call["targets"] = json!([target]);
                }
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.creates
                && let Some(slot) = names.get_mut(step.part)
            {
                *slot = created(&reply, slot);
            }
            if step.command == "sketch.create" {
                sketch = parse(&reply)?.get("sketch").cloned().unwrap_or(Value::Null);
            }
        }
        Ok(names)
    }

    fn run_blank(params: &Value) -> Result<String, PluginError> {
        let r = blank_panel::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let preview = is_preview();
        let bodies = if r.split_halves {
            run_steps(&blank_panel::steps_with_preview(&r, origin, preview), &[blank_panel::LEFT, blank_panel::RIGHT])?
        } else {
            run_steps(&blank_panel::steps_with_preview(&r, origin, preview), &[blank_panel::BODY])?
        };
        Ok(blank_panel::reply(&r, &bodies).to_string())
    }

    fn run_keystone(params: &Value) -> Result<String, PluginError> {
        let r = keystone_panel::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let bodies = run_steps(&keystone_panel::steps(&r, origin), &[keystone_panel::BODY])?;
        Ok(keystone_panel::reply(&r, &bodies[0]).to_string())
    }

    fn run_tray(params: &Value) -> Result<String, PluginError> {
        let r = shelf_tray::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let preview = is_preview();
        let bodies = run_steps(&shelf_tray::steps_with_preview(&r, origin, preview), &[shelf_tray::BODY])?;
        Ok(shelf_tray::reply(&r, &bodies[0]).to_string())
    }

    fn run_ears(params: &Value) -> Result<String, PluginError> {
        let r = rack_ears::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let bodies = run_steps(&rack_ears::steps(&r, origin), &[rack_ears::LEFT_EAR, rack_ears::RIGHT_EAR])?;
        Ok(rack_ears::reply(&r, &bodies[0], &bodies[1]).to_string())
    }

    fn run_fan(params: &Value) -> Result<String, PluginError> {
        let r = fan_panel::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let bodies = if r.split_halves {
            run_steps(&fan_panel::steps(&r, origin), &[fan_panel::LEFT, fan_panel::RIGHT])?
        } else {
            run_steps(&fan_panel::steps(&r, origin), &[fan_panel::BODY])?
        };
        Ok(fan_panel::reply(&r, &bodies).to_string())
    }

    fn run_comb(params: &Value) -> Result<String, PluginError> {
        let r = cable_comb::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let bodies = if r.split_halves {
            run_steps(&cable_comb::steps(&r, origin), &[cable_comb::LEFT, cable_comb::RIGHT])?
        } else {
            run_steps(&cable_comb::steps(&r, origin), &[cable_comb::BODY])?
        };
        Ok(cable_comb::reply(&r, &bodies).to_string())
    }

    fn run_sbc(params: &Value) -> Result<String, PluginError> {
        let r = sbc_mount::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let bodies = run_steps(&sbc_mount::steps(&r, origin), &[sbc_mount::BODY])?;
        Ok(sbc_mount::reply(&r, &bodies[0]).to_string())
    }

    fn run_rails(params: &Value) -> Result<String, PluginError> {
        let r = rails::request(params).map_err(from_plan)?;
        let origin = common::origin_x(&parse(&commands::run("inspect.measure", "{}")?)?);
        let bodies = run_steps(&rails::steps(&r, origin), &[rails::BODY])?;
        Ok(rails::reply(&r, &bodies[0]).to_string())
    }

    fn created(reply: &str, fallback: &str) -> String {
        serde_json::from_str::<Value>(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")?
                    .get(0)?
                    .as_str()
                    .map(str::to_string)
            })
            .unwrap_or_else(|| fallback.to_string())
    }

    fn parse(text: &str) -> Result<Value, PluginError> {
        serde_json::from_str(text).map_err(|e| invalid("reply", e.to_string()))
    }

    fn from_plan(e: PlanError) -> PluginError {
        match e {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    fn run_rack_panel() -> Result<String, PluginError> {
        let measure = parse(&commands::run("inspect.measure", r#"{"summary":true}"#)?)?;
        let parts = rack_sheet::parts_from_measure(&measure);
        ui::clear_data(panel::PANEL)?;
        ui::set_data(panel::PANEL, &to_data(panel::build_data(&parts)))?;
        ui::show_panel(panel::PANEL, true)?;
        Ok(json!({
            "parts": parts.len(),
            "screws_and_nuts": parts.len() * 4,
        })
        .to_string())
    }

    fn to_data(cells: Vec<(String, panel::Cell)>) -> Vec<Datum> {
        cells
            .into_iter()
            .map(|(path, cell)| Datum {
                path,
                value: match cell {
                    panel::Cell::Text(t) => Cell::Text(t),
                    panel::Cell::Number(n) => Cell::Number(n),
                },
            })
            .collect()
    }

    impl ui_provider::Guest for Plugin {
        fn describe() -> ui::Declarations {
            declarations()
        }
        fn on_event(_event: ui::UiEvent) -> Result<(), PluginError> {
            Ok(())
        }
        fn on_enter(_workspace: String) -> Result<(), PluginError> {
            Ok(())
        }
        fn on_exit(_workspace: String) -> Result<(), PluginError> {
            Ok(())
        }
    }

    fn declarations() -> ui::Declarations {
        use ui::{
            ButtonSpec, Column, Declarations, DockZone, Field, FieldKind, FormSpec, Layout, Node,
            PanelSpec, SelectionMode, TableSpec, Widget,
        };
        let col = |key: &str, label: &str, unit: Option<&str>| Column {
            key: key.into(),
            label: label.into(),
            unit: unit.map(str::to_string),
        };
        let field = |key: &str, label: &str| Field {
            key: key.into(),
            label: label.into(),
            kind: FieldKind::Text,
            choices: Vec::new(),
            on_change: None,
        };
        Declarations {
            ui_version: 1,
            panels: vec![PanelSpec {
                id: panel::PANEL.into(),
                title: "Rack BOM".into(),
                zones: vec![DockZone::Bottom, DockZone::Right],
                layout: Layout {
                    root: 0,
                    nodes: vec![
                        Node {
                            widget: Widget::Group(vec![1, 2, 3]),
                        },
                        Node {
                            widget: Widget::Toolbar(vec![
                                ButtonSpec {
                                    label: "Refresh".into(),
                                    icon: None,
                                    entry: "rack-panel".into(),
                                },
                                ButtonSpec {
                                    label: "Build Sheet".into(),
                                    icon: None,
                                    entry: "rack-sheet".into(),
                                },
                                ButtonSpec {
                                    label: "Edit Last".into(),
                                    icon: None,
                                    entry: "edit-last".into(),
                                },
                            ]),
                        },
                        Node {
                            widget: Widget::Table(TableSpec {
                                bind: "/parts".into(),
                                row_id: "id".into(),
                                columns: vec![
                                    col("part", "Part", None),
                                    col("rack", "Rack", None),
                                    col("u", "U", None),
                                    col("width", "Width", Some("length")),
                                    col("depth", "Depth", Some("length")),
                                    col("height", "Height", Some("length")),
                                ],
                                select: SelectionMode::None,
                                on_select: None,
                                on_edit: None,
                            }),
                        },
                        Node {
                            widget: Widget::Form(FormSpec {
                                bind: "/summary".into(),
                                fields: vec![
                                    field("state", "Status"),
                                    field("totals", "Hardware"),
                                ],
                            }),
                        },
                    ],
                },
            }],
            workspaces: Vec::new(),
        }
    }

    export!(Plugin);
}
