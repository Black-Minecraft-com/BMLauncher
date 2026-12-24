use serde_json::Value;

use super::formats::Format;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) struct Range {
    pub(super) min: Format,
    pub(super) max: Format,
}

impl Range {
    pub(crate) fn fits(self, game: Format) -> bool {
        self.min <= game && game <= self.max
    }
}

fn number(v: &Value) -> Option<u32> {
    v.as_u64().and_then(|n| u32::try_from(n).ok())
}

fn bound(v: &Value, minor: u32) -> Option<Format> {
    if let Some(n) = number(v) {
        return Some((n, minor));
    }
    let list = v.as_array()?;
    Some((number(list.first()?)?, list.get(1).and_then(number).unwrap_or(minor)))
}

fn supported(v: &Value) -> Option<Range> {
    let pair = |a: &Value, b: &Value| Some(Range { min: (number(a)?, 0), max: (number(b)?, u32::MAX) });
    match v {
        Value::Array(list) => pair(list.first()?, list.get(1)?),
        Value::Object(o) => pair(o.get("min_inclusive")?, o.get("max_inclusive")?),
        _ => pair(v, v),
    }
}

pub(super) fn range(text: &str) -> Option<Range> {
    let v: Value = serde_json::from_str(text.trim_start_matches('\u{feff}')).ok()?;
    let pack = &v["pack"];
    if let (Some(min), Some(max)) = (bound(&pack["min_format"], 0), bound(&pack["max_format"], u32::MAX)) {
        return Some(Range { min, max });
    }
    supported(&pack["supported_formats"]).or_else(|| supported(&pack["pack_format"]))
}
