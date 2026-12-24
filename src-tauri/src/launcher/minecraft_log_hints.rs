use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

use tauri::AppHandle;

use crate::launcher::console_bus::{emit_progress_with_variant, tr, ProgressText, ProgressVariant};

static HINTS_TO_PROGRESS: AtomicBool = AtomicBool::new(false);
static HINT_GENERATION: AtomicU32 = AtomicU32::new(0);

struct Emitter {
    last_hint: Option<ProgressText>,
    atlas_hint_sent: bool,
    font_hint_sent: bool,
}

impl Default for Emitter {
    fn default() -> Self {
        Self {
            last_hint: None,
            atlas_hint_sent: false,
            font_hint_sent: false,
        }
    }
}

fn emitter() -> &'static Mutex<Emitter> {
    static E: OnceLock<Mutex<Emitter>> = OnceLock::new();
    E.get_or_init(|| Mutex::new(Emitter::default()))
}

pub fn launch_pipeline_begin() {
    HINT_GENERATION.fetch_add(1, Ordering::SeqCst);
    HINTS_TO_PROGRESS.store(true, Ordering::SeqCst);
    if let Ok(mut g) = emitter().lock() {
        *g = Emitter::default();
    }
}

pub fn hint_generation_snapshot() -> u32 {
    HINT_GENERATION.load(Ordering::SeqCst)
}

pub fn launch_pipeline_disable() {
    HINTS_TO_PROGRESS.store(false, Ordering::SeqCst);
}

pub fn launch_pipeline_detach() {
    launch_pipeline_disable();
}

fn classify(line: &str, st: &mut Emitter) -> Option<ProgressText> {
    let l = line.trim();

    if l.contains("\tat ") || l.starts_with('\t') {
        return None;
    }

    if l.contains("Loading Minecraft") {
        return Some(tr("progress.game.start", serde_json::Value::Null));
    }

    if l.contains("Datafixer") {
        return Some(tr("progress.game.world", serde_json::Value::Null));
    }

    if l.contains("Setting user:") {
        let tail = l.split("Setting user:").nth(1).unwrap_or("").trim();
        let nick = tail.split_whitespace().next().unwrap_or("?");
        return Some(tr("progress.game.player", serde_json::json!({ "nick": nick })));
    }

    if l.contains("Environment[") || (l.contains("Environment:") && l.contains("sessionHost")) {
        return Some(tr("progress.game.network", serde_json::Value::Null));
    }

    if l.contains("Backend library: LWJGL") {
        return Some(tr("progress.game.graphics", serde_json::Value::Null));
    }

    if l.contains("Using optional rendering extensions") {
        return Some(tr("progress.game.render", serde_json::Value::Null));
    }

    if l.contains("Reloading ResourceManager") {
        return Some(tr("progress.game.resources", serde_json::Value::Null));
    }

    if l.contains("Found unifont") && !st.font_hint_sent {
        st.font_hint_sent = true;
        return Some(tr("progress.game.fonts", serde_json::Value::Null));
    }

    if l.contains("OpenAL initialized") {
        return Some(tr("progress.game.sound", serde_json::Value::Null));
    }

    if l.contains("Sound engine started") {
        return Some(tr("progress.game.soundOk", serde_json::Value::Null));
    }

    if l.contains("Created:") && l.contains("textures/atlas") && !st.atlas_hint_sent {
        st.atlas_hint_sent = true;
        return Some(tr("progress.game.textures", serde_json::Value::Null));
    }

    if l.contains("[Download-") && (l.contains("Downloading") || l.contains("download")) {
        return Some(tr("progress.game.download", serde_json::Value::Null));
    }

    if l.contains("GLFW") && (l.contains("window") || l.contains("Window")) {
        return Some(tr("progress.game.window", serde_json::Value::Null));
    }

    None
}

pub fn on_client_log_line(app: &AppHandle, line: &str, generation: u32) {
    if !HINTS_TO_PROGRESS.load(Ordering::SeqCst) {
        return;
    }
    if generation != HINT_GENERATION.load(Ordering::SeqCst) {
        return;
    }

    let Ok(mut st) = emitter().lock() else {
        return;
    };
    let Some(hint) = classify(line, &mut st) else {
        return;
    };

    if st.last_hint.as_ref() == Some(&hint) {
        return;
    }

    st.last_hint = Some(hint.clone());

    emit_progress_with_variant(app, "game", 0, 1, hint, ProgressVariant::Indeterminate);
}
