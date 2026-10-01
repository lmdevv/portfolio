use anyhow::{Context, ensure};
use serde_json::Value;
use std::{fs, path::Path};

pub(crate) fn load(override_path: Option<&Path>) -> anyhow::Result<Value> {
    let mut content: Value =
        serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/content.json")))?;
    if let Some(path) = override_path {
        let extra: Value = serde_json::from_slice(
            &fs::read(path).with_context(|| format!("read {}", path.display()))?,
        )?;
        let extra = extra
            .as_object()
            .context("content override must be a JSON object")?;
        for (key, value) in extra {
            content[key] = value.clone();
        }
    }
    ensure!(
        content["profile"].is_object() && content["contact"].is_object(),
        "profile and contact must be objects"
    );
    for key in ["projects", "experiences", "articles"] {
        ensure!(content[key].is_array(), "{key} must be an array");
    }
    content["fonts"] = serde_json::from_str(include_str!("../assets/fonts.json"))?;
    Ok(content)
}
