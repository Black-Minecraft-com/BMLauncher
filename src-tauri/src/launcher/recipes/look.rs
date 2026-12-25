use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};

use serde::Serialize;
use serde_json::{json, Map, Value};

use crate::launcher::banners::art::Files;

const MODELS: &str = "assets/minecraft/models/";
const ITEMS: &str = "assets/minecraft/items/";
const MOST_PARENTS: usize = 16;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Part {
    Flat { layers: Vec<String>, tints: Vec<Value> },
    Solid { shape: String, skins: BTreeMap<String, String>, tints: Vec<Value>, gui: Value, shift: Value },
    Special { about: Value, gui: Value },
}

pub fn plain(name: &str) -> &str {
    name.strip_prefix("minecraft:").unwrap_or(name)
}

#[derive(Debug, Clone, Serialize)]
pub struct Held {
    pub parts: Vec<Part>,
    pub right: Value,
    pub left: Value,
}

impl Held {
    fn new(parts: Vec<Part>, display: &Map<String, Value>) -> Self {
        let right = display.get("thirdperson_righthand").cloned().unwrap_or(Value::Null);
        let left = display.get("thirdperson_lefthand").cloned().unwrap_or_else(|| right.clone());
        Self { parts, right, left }
    }
}

struct Leaf {
    node: Value,
    shift: Value,
}

#[derive(Default)]
struct Chain {
    skins: BTreeMap<String, String>,
    shape: Option<(String, Value)>,
    display: Map<String, Value>,
    end: String,
}

impl Chain {
    fn skin(&self, key: &str) -> Option<String> {
        let mut key = key.trim_start_matches('#').to_owned();
        for _ in 0..MOST_PARENTS {
            let next = self.skins.get(&key)?;
            match next.strip_prefix('#') {
                Some(link) => key = link.to_owned(),
                None => return Some(plain(next).to_owned()),
            }
        }
        None
    }

    fn layers(&self) -> Vec<String> {
        (0..).map_while(|n| self.skin(&format!("layer{n}"))).collect()
    }

    fn worn(&self, shape: &Value) -> BTreeMap<String, String> {
        let faces = shape.as_array().into_iter().flatten().filter_map(|e| e.get("faces")?.as_object()).flat_map(Map::values);
        faces
            .filter_map(|f| f.get("texture")?.as_str())
            .filter_map(|t| Some((t.trim_start_matches('#').to_owned(), self.skin(t)?)))
            .collect()
    }
}

pub struct Looks<'a> {
    files: &'a Files,
    pub shapes: RefCell<BTreeMap<String, Value>>,
    pub pictures: RefCell<BTreeSet<String>>,
}

impl<'a> Looks<'a> {
    pub fn new(files: &'a Files) -> Self {
        Self { files, shapes: RefCell::default(), pictures: RefCell::default() }
    }

    fn json(&self, path: &str) -> Option<Value> {
        serde_json::from_slice(&self.files.bytes(path)?).ok()
    }

    fn chain(&self, model: &str) -> Chain {
        let mut chain = Chain::default();
        let mut next = plain(model).to_owned();
        for _ in 0..MOST_PARENTS {
            chain.end = next.clone();
            let Some(own) = self.json(&format!("{MODELS}{next}.json")) else { break };
            for (key, value) in own.get("textures").and_then(Value::as_object).into_iter().flatten() {
                if let Some(name) = value.as_str().or_else(|| value.get("sprite")?.as_str()) {
                    chain.skins.entry(key.clone()).or_insert_with(|| name.to_owned());
                }
            }
            for (pose, value) in own.get("display").and_then(Value::as_object).into_iter().flatten() {
                chain.display.entry(pose.clone()).or_insert_with(|| value.clone());
            }
            if chain.shape.is_none() {
                chain.shape = own.get("elements").map(|e| (next.clone(), e.clone()));
            }
            match own.get("parent").and_then(Value::as_str) {
                Some(parent) => next = plain(parent).to_owned(),
                None => break,
            }
        }
        chain
    }

    fn model(&self, model: &str, tints: Vec<Value>, shift: Value) -> Option<Part> {
        let chain = self.chain(model);
        let gui = chain.display.get("gui").cloned().unwrap_or(Value::Null);
        if let Some((shape, elements)) = &chain.shape {
            let skins = chain.worn(elements);
            self.pictures.borrow_mut().extend(skins.values().cloned());
            self.shapes.borrow_mut().entry(shape.clone()).or_insert_with(|| elements.clone());
            return Some(Part::Solid { shape: shape.clone(), skins, tints, gui, shift });
        }
        if chain.end == "builtin/entity" {
            return Some(Part::Special { about: json!({}), gui });
        }
        let layers = chain.layers();
        if layers.is_empty() {
            return None;
        }
        self.pictures.borrow_mut().extend(layers.iter().cloned());
        Some(Part::Flat { layers, tints })
    }

    fn leaves(&self, node: &Value, shift: &Value, want: &str) -> Vec<Leaf> {
        let shift = node.get("transformation").unwrap_or(shift);
        let deeper = |key: &str| node.get(key).map(|n| self.leaves(n, shift, want)).unwrap_or_default();
        let first = |list: &str| node.get(list).and_then(|l| l.get(0)?.get("model")).map(|n| self.leaves(n, shift, want)).unwrap_or_default();
        match plain(node.get("type").and_then(Value::as_str).unwrap_or_default()) {
            "model" | "special" => vec![Leaf { node: node.clone(), shift: shift.clone() }],
            "composite" => node.get("models").and_then(Value::as_array).into_iter().flatten().flat_map(|n| self.leaves(n, shift, want)).collect(),
            "condition" => deeper("on_false"),
            "select" => {
                let cases = node.get("cases").and_then(Value::as_array).cloned().unwrap_or_default();
                let named = |want: &str| {
                    cases.iter().find(|c| match c.get("when") {
                        Some(Value::Array(list)) => list.iter().any(|w| w.as_str().map(plain) == Some(want)),
                        Some(one) => one.as_str().map(plain) == Some(want),
                        None => false,
                    })
                };
                match named(want).or_else(|| named("overworld")).and_then(|c| c.get("model")) {
                    Some(model) => self.leaves(model, shift, want),
                    None if node.get("fallback").is_some() => deeper("fallback"),
                    None => first("cases"),
                }
            }
            "range_dispatch" => {
                let from_start = node.pointer("/entries/0/threshold").and_then(Value::as_f64) == Some(0.0);
                let rest = if from_start { Vec::new() } else { deeper("fallback") };
                if rest.is_empty() { first("entries") } else { rest }
            }
            _ => Vec::new(),
        }
    }

    fn part(&self, Leaf { node, shift }: &Leaf) -> Option<Part> {
        if let Some(model) = node.get("model").and_then(Value::as_str) {
            let tints = node.get("tints").and_then(Value::as_array).cloned().unwrap_or_default();
            return self.model(model, tints, shift.clone());
        }
        let gui = node.get("base").and_then(Value::as_str).and_then(|b| self.chain(b).display.remove("gui")).unwrap_or(Value::Null);
        Some(Part::Special { about: node.get("model").cloned().unwrap_or_default(), gui })
    }

    fn described(&self, id: &str, want: &str) -> Option<Vec<Leaf>> {
        let about = self.json(&format!("{ITEMS}{id}.json"))?;
        Some(about.get("model").map(|m| self.leaves(m, &Value::Null, want)).unwrap_or_default())
    }

    pub fn of(&self, id: &str) -> Vec<Part> {
        match self.described(id, "gui") {
            Some(leaves) => leaves.iter().filter_map(|l| self.part(l)).collect(),
            None => self.model(&format!("item/{id}"), Vec::new(), Value::Null).into_iter().collect(),
        }
    }

    pub fn held(&self, id: &str) -> Held {
        if let Some(leaves) = self.described(id, "thirdperson_righthand") {
            let base = leaves.first().and_then(|l| l.node.get("base").or_else(|| l.node.get("model"))?.as_str().map(str::to_owned));
            let display = base.map(|b| self.chain(&b).display).unwrap_or_default();
            return Held::new(leaves.iter().filter_map(|l| self.part(l)).collect(), &display);
        }
        let own = format!("item/{id}_in_hand");
        let model = if self.files.has(&format!("{MODELS}{own}.json")) { own } else { format!("item/{id}") };
        Held::new(self.model(&model, Vec::new(), Value::Null).into_iter().collect(), &self.chain(&model).display)
    }
}
