use tauri::AppHandle;

use crate::launcher::console_bus;

pub struct JavaStrip<'a> {
    pub phase: &'a str,
    pub name: &'a str,
    pub major: u32,
}

impl JavaStrip<'_> {
    fn params(&self, extra: serde_json::Value) -> serde_json::Value {
        let mut p = serde_json::json!({ "name": self.name, "major": self.major });
        if let (Some(p), Some(e)) = (p.as_object_mut(), extra.as_object()) {
            p.extend(e.clone());
        }
        p
    }

    pub(super) fn download(&self, app: &AppHandle, done: u64, total: Option<u64>) {
        let mb = |b: u64| format!("{:.1}", b as f64 / 1_048_576.0);
        match total.filter(|&t| t > 0) {
            Some(t) => console_bus::emit_progress_with_variant(
                app,
                self.phase,
                (done / 1024).min(u32::MAX as u64) as u32,
                (t / 1024).min(u32::MAX as u64) as u32,
                console_bus::tr(
                    "progress.downloadingJava",
                    self.params(serde_json::json!({ "done": mb(done), "total": mb(t) })),
                ),
                console_bus::ProgressVariant::Determinate,
            ),
            None => console_bus::emit_progress_with_variant(
                app,
                self.phase,
                0,
                1,
                console_bus::tr(
                    "progress.downloadingJavaSoFar",
                    self.params(serde_json::json!({ "done": mb(done) })),
                ),
                console_bus::ProgressVariant::Indeterminate,
            ),
        }
    }

    pub(super) fn unpack(&self, app: &AppHandle) {
        console_bus::emit_progress_with_variant(
            app,
            self.phase,
            0,
            1,
            console_bus::tr("progress.unpackingJava", self.params(serde_json::json!({}))),
            console_bus::ProgressVariant::Indeterminate,
        );
    }
}
