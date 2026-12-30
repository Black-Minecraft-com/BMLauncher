use serde::{Deserialize, Serialize};
use serde_json::Value;
use tauri::AppHandle;

use crate::launcher::jobs;
use crate::launcher::launcher_log;

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub enum ProgressVariant {
    #[default]
    Determinate,
    Indeterminate,
    Success,
    #[allow(dead_code)]
    Error,
}

pub fn count_bytes(n: u64) {
    if let Some(job) = jobs::current() {
        job.count(n);
    }
}

pub fn download_begin(app: &AppHandle, phase: &str, text: ProgressText, total: u64) {
    if let Some(job) = jobs::current() {
        job.sized(total);
    }
    emit_progress_with_variant(app, phase, 0, 1, text, ProgressVariant::Determinate);
}

pub fn downloading() -> bool {
    jobs::unfinished()
}

pub fn download_end() {
    if let Some(job) = jobs::current() {
        job.sized(0);
    }
}

#[derive(Clone, PartialEq)]
pub struct ProgressText {
    pub text: String,
    pub key: Option<&'static str>,
    pub params: Value,
}

impl From<String> for ProgressText {
    fn from(text: String) -> Self {
        Self { text, key: None, params: Value::Null }
    }
}

impl From<&str> for ProgressText {
    fn from(text: &str) -> Self {
        Self::from(text.to_string())
    }
}

pub fn tr(key: &'static str, params: Value) -> ProgressText {
    ProgressText { text: key.to_string(), key: Some(key), params }
}

pub fn push(_app: &AppHandle, message: impl Into<String>) {
    launcher_log::append_line(&message.into());
}

pub fn emit_progress(app: &AppHandle, phase: &str, done: u32, total: u32, message: impl Into<ProgressText>) {
    emit_progress_with_variant(
        app,
        phase,
        done,
        total,
        message,
        ProgressVariant::Determinate,
    );
}

pub fn emit_progress_with_variant(
    _app: &AppHandle,
    phase: &str,
    done: u32,
    total: u32,
    message: impl Into<ProgressText>,
    variant: ProgressVariant,
) {
    if let Some(job) = jobs::current() {
        let total = total.max(1);
        job.progress(phase, done.min(total) as u64, total as u64, message.into(), variant);
    }
}
