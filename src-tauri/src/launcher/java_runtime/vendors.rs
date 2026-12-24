use serde::Serialize;

use crate::launcher::home::HomePersist;

pub const JAVA_VENDORS: &[(&str, &str, &[u32])] = &[
    ("temurin", "Eclipse Temurin", &[8, 11, 17, 21, 25]),
    ("zulu", "Azul Zulu", &[8, 11, 17, 21, 25]),
    ("liberica", "BellSoft Liberica", &[8, 11, 17, 21, 25]),
    ("sapmachine", "SAP SapMachine", &[17, 21, 25]),
];

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JavaVendorRow {
    pub id: String,
    pub name: String,
    pub majors: Vec<u32>,
}

pub fn java_vendors() -> Vec<JavaVendorRow> {
    JAVA_VENDORS
        .iter()
        .map(|(id, name, majors)| JavaVendorRow {
            id: (*id).into(),
            name: (*name).into(),
            majors: majors.to_vec(),
        })
        .collect()
}

pub fn vendor_name(id: &str) -> &'static str {
    JAVA_VENDORS
        .iter()
        .find(|(v, _, _)| *v == id)
        .map(|(_, name, _)| *name)
        .unwrap_or("Eclipse Temurin")
}

pub(super) fn pick_vendor_major(home: &HomePersist, floor: u32) -> (&'static str, u32) {
    let chosen = home
        .java_vendor
        .as_deref()
        .and_then(|v| JAVA_VENDORS.iter().find(|(id, _, _)| *id == v));
    if let Some((id, _, majors)) = chosen {
        if let Some(m) = majors.iter().copied().find(|&m| m >= floor) {
            return (id, m);
        }
    }
    let lts = JAVA_VENDORS
        .iter()
        .find(|(id, _, _)| *id == "temurin")
        .map(|(_, _, m)| *m)
        .unwrap_or(&[]);
    ("temurin", lts.iter().copied().find(|&m| m >= floor).unwrap_or(floor))
}
