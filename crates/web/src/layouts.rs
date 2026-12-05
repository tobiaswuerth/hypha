use std::collections::BTreeSet;

use serde_json::{Map, Value};

pub const VERSION: u64 = 1;
pub const MOST_DEPTH: usize = 16;
pub const MOST_AREAS: usize = 64;
pub const MOST_BESIDE: usize = 16;
pub const MOST_NAME_CHARS: usize = 16;
const AXES: [&str; 2] = ["row", "column"];

#[derive(Debug, Clone, PartialEq)]
pub struct Chosen {
    pub layout: Option<Value>,
    pub source: &'static str,
    pub message: String,
}

pub fn checked(layout: &Value) -> Result<String, String> {
    let page = layout.as_object().ok_or("the layout is no object")?;
    if page.get("version").and_then(Value::as_u64) != Some(VERSION) {
        return Err(format!("its version is not {VERSION}"));
    }
    let root = page.get("root").ok_or("it has no root")?;
    area(root, 1, &mut 0)?;
    Ok(layout.to_string())
}

pub fn chosen(project: Option<&str>, default: Option<&str>) -> Chosen {
    let mut messages = Vec::new();
    let mine = project.map(parsed);
    if let Some(Ok(layout)) = mine {
        return Chosen {
            layout: Some(layout),
            source: "project",
            message: String::new(),
        };
    }
    if let Some(Err(problem)) = mine {
        messages.push(format!(
            "the layout of this project, .hypha/layout.json, is broken ({problem}): the default layout applies until you save or reset it"
        ));
    }
    let theirs = default.map(parsed);
    let (layout, source) = match theirs {
        Some(Ok(layout)) => (Some(layout), "default"),
        Some(Err(problem)) => {
            messages.push(format!(
                "the default layout, layout.json in the home folder of hypha, is broken ({problem}): the built-in layout applies until you save a layout as default"
            ));
            (None, "none")
        }
        None => (None, "none"),
    };
    Chosen {
        layout,
        source,
        message: messages.join("\n"),
    }
}

fn parsed(text: &str) -> Result<Value, String> {
    let layout: Value = serde_json::from_str(text).map_err(|failure| format!("not JSON: {failure}"))?;
    checked(&layout).map(|_| layout)
}

fn area(value: &Value, depth: usize, counted: &mut usize) -> Result<(), String> {
    *counted += 1;
    if *counted > MOST_AREAS {
        return Err(format!("it has more than {MOST_AREAS} areas"));
    }
    if depth > MOST_DEPTH {
        return Err(format!("areas lie more than {MOST_DEPTH} deep"));
    }
    let one = value.as_object().ok_or("an area is no object")?;
    let id = one.get("id").ok_or("an area has no id")?;
    if !id.as_str().is_some_and(plain) {
        return Err(format!("the id {id} is no plain name"));
    }
    match one.get("children") {
        Some(children) => split(one, children, depth, counted),
        None => group(one),
    }
}

fn plain(name: &str) -> bool {
    !name.is_empty()
        && name.chars().count() <= MOST_NAME_CHARS
        && name
            .chars()
            .all(|each| each.is_ascii_lowercase() || each.is_ascii_digit() || each == '-')
}

fn group(one: &Map<String, Value>) -> Result<(), String> {
    let panels = one
        .get("panels")
        .and_then(Value::as_array)
        .filter(|panels| !panels.is_empty())
        .ok_or("a group holds no panel")?;
    let mut named = BTreeSet::new();
    for panel in panels {
        let name = panel.as_str().ok_or("a panel is no name")?;
        if !plain(name) {
            return Err("a panel is no plain name".to_owned());
        }
        if !named.insert(name) {
            return Err(format!("a group names the panel {name} twice"));
        }
    }
    let active = one.get("active").and_then(Value::as_str).unwrap_or_default();
    if !named.contains(active) {
        return Err(format!("the active panel {active} is not in its group"));
    }
    if !one.get("folded").is_some_and(Value::is_boolean) {
        return Err("a group does not say whether it is folded".to_owned());
    }
    Ok(())
}

fn split(one: &Map<String, Value>, children: &Value, depth: usize, counted: &mut usize) -> Result<(), String> {
    let axis = one.get("split").and_then(Value::as_str).unwrap_or_default();
    if !AXES.contains(&axis) {
        return Err(format!("a split goes {axis:?}, not row or column"));
    }
    let areas = children.as_array().map_or(&[][..], Vec::as_slice);
    if areas.len() < 2 {
        return Err("a split holds fewer than two areas".to_owned());
    }
    if areas.len() > MOST_BESIDE {
        return Err(format!("a split holds more than {MOST_BESIDE} areas"));
    }
    let sizes = one
        .get("sizes")
        .and_then(Value::as_array)
        .map_or(&[][..], Vec::as_slice);
    if sizes.len() != areas.len() {
        return Err(format!("a split has {} sizes for {} areas", sizes.len(), areas.len()));
    }
    if !sizes
        .iter()
        .all(|size| size.as_f64().is_some_and(|number| number > 0.0))
    {
        return Err("a size is no positive number".to_owned());
    }
    areas.iter().try_for_each(|inner| area(inner, depth + 1, counted))
}
