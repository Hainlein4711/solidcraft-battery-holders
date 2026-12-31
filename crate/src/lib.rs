#![cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]

mod cell_holder;
mod charger_bay;
mod coin_cell;
#[allow(dead_code)]
mod common;
mod pack_spacer;
mod slide_lid_box;

#[cfg(target_arch = "wasm32")]
mod component {
    wit_bindgen::generate!({ path: "wit", world: "command-plugin" });

    use craft::plugin::{commands, forms, storage};
    use craft::plugin::types::{FieldFailure, PluginError};
    use exports::craft::plugin::entry::Guest;
    use serde_json::{Value, json};

    use crate::common::{self, PlanError, Step};
    use crate::{cell_holder, charger_bay, coin_cell, pack_spacer, slide_lid_box};

    struct Plugin;

    impl Guest for Plugin {
        fn execute(entry: String, params: String) -> Result<String, PluginError> {
            let params: Value =
                serde_json::from_str(&params).map_err(|e| invalid("params", e.to_string()))?;
            common::object(&params).map_err(from_plan)?;
            let result = match entry.as_str() {
                "cell-holder" => run_cell_holder(&params),
                "slide-lid-box" => run_slide_lid_box(&params),
                "coin-cell-holder" => run_coin_cell(&params),
                "pack-spacer" => run_pack_spacer(&params),
                "charger-bay" => run_charger_bay(&params),
                "edit-last" => run_edit_last(),
                other => Err(invalid("entry", format!("unknown entry: {other}"))),
            };
            if result.is_ok() && entry != "edit-last" {
                let _ = commands::run("view.fit", "{}");
                if !is_preview() {
                    let saved = json!({ "entry": entry, "params": params });
                    let _ = storage::put_blob(
                        "last_run.json",
                        saved.to_string().as_bytes(),
                        false,
                        false,
                    );
                }
            }
            result
        }
    }

    fn is_preview() -> bool {
        commands::run("plugin.preview", "{}")
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.get("preview")?.as_bool())
            .unwrap_or(false)
    }

    fn run_edit_last() -> Result<String, PluginError> {
        let Ok(bytes) = storage::get_blob(None, "last_run.json", 0, 1_048_576) else {
            return Err(invalid(
                "edit-last",
                "no previous battery holder found in this design yet: create a part first",
            ));
        };
        if bytes.is_empty() {
            return Err(invalid(
                "edit-last",
                "no previous battery holder found in this design yet: create a part first",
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

    fn run_steps(steps: &[Step], mut names: Vec<String>) -> Result<Vec<String>, PluginError> {
        let mut sketches: Vec<Value> = Vec::new();
        for step in steps {
            let mut call = step.params.clone();
            common::resolve_sketch_refs(&mut call, &sketches).map_err(from_plan)?;
            if !step.creates
                && let Some(target) = names.get(step.part)
            {
                call["targets"] = json!([target]);
            }
            let reply = commands::run(step.command, &call.to_string())?;
            if step.command == common::SKETCH_CREATE {
                let id = common::sketch_id(&parse(&reply)?)
                    .ok_or_else(|| invalid("reply", "sketch.create gave no sketch id"))?;
                sketches.push(id);
            }
            if step.creates
                && let Some(slot) = names.get_mut(step.part)
            {
                *slot = created(&reply, slot);
            }
        }
        Ok(names)
    }

    fn origin() -> Result<f64, PluginError> {
        let measure = parse(&commands::run("inspect.measure", "{}")?)?;
        Ok(common::origin_x(&measure))
    }

    fn first(names: &[String]) -> &str {
        names.first().map(String::as_str).unwrap_or_default()
    }

    fn run_cell_holder(params: &Value) -> Result<String, PluginError> {
        let r = cell_holder::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&cell_holder::steps(&r, x), vec!["Battery Holder".into()])?;
        Ok(cell_holder::reply(&r, first(&names)).to_string())
    }

    fn run_slide_lid_box(params: &Value) -> Result<String, PluginError> {
        let r = slide_lid_box::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(
            &slide_lid_box::steps(&r, x),
            vec!["Battery Box".into(), "Battery Box Lid".into()],
        )?;
        Ok(slide_lid_box::reply(&r, &names).to_string())
    }

    fn run_coin_cell(params: &Value) -> Result<String, PluginError> {
        let r = coin_cell::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&coin_cell::steps(&r, x), vec!["Coin Cell Holder".into()])?;
        Ok(coin_cell::reply(&r, first(&names)).to_string())
    }

    fn run_pack_spacer(params: &Value) -> Result<String, PluginError> {
        let r = pack_spacer::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&pack_spacer::steps(&r, x), vec!["Pack Spacer".into()])?;
        Ok(pack_spacer::reply(&r, first(&names)).to_string())
    }

    fn run_charger_bay(params: &Value) -> Result<String, PluginError> {
        let r = charger_bay::request(params).map_err(from_plan)?;
        let x = origin()?;
        let names = run_steps(&charger_bay::steps(&r, x), vec!["Charger Bay".into()])?;
        Ok(charger_bay::reply(&r, first(&names)).to_string())
    }

    fn parse(reply: &str) -> Result<Value, PluginError> {
        serde_json::from_str(reply).map_err(|e| invalid("reply", e.to_string()))
    }

    fn created(reply: &str, default: &str) -> String {
        parse(reply)
            .ok()
            .and_then(|v| {
                v.get("created_bodies")
                    .and_then(Value::as_array)
                    .and_then(|a| a.first())
                    .and_then(Value::as_str)
                    .or_else(|| v.get("body").and_then(Value::as_str))
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| default.to_owned())
    }

    fn from_plan(err: PlanError) -> PluginError {
        match err {
            PlanError::Field { field, reason } => invalid(field, reason),
        }
    }

    fn invalid(field: &'static str, reason: impl Into<String>) -> PluginError {
        PluginError::InvalidInput(FieldFailure {
            field: field.into(),
            reason: reason.into(),
        })
    }

    export!(Plugin);
}
