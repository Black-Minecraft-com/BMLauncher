use std::path::Path;
use std::time::Duration;

use crate::launcher::content::InstanceTarget;
use crate::launcher::curseforge;
use crate::launcher::mod_requires::{self, ModSource, Renewal, Wish};

use super::diagnosis::{CrashKind, Diagnosis};
use super::steps::Action;

pub(super) const PATIENCE: Duration = Duration::from_secs(5);

pub(super) fn wish_for(kind: CrashKind) -> Wish {
    match kind {
        CrashKind::CorruptFile => Wish::Same,
        CrashKind::WrongVersion | CrashKind::WrongLoader => Wish::Fitting,
        _ => Wish::Newer,
    }
}

async fn version_for<S: ModSource>(net: &S, game_dir: &Path, target: &InstanceTarget, file: &str, wish: Wish) -> Option<String> {
    match mod_requires::curseforge_key(game_dir, file) {
        Some((key, version)) => curseforge::fresh_version(target, &key, &version, wish).await,
        None => Renewal { net, game_dir, target, file, wish }.offer().await,
    }
}

pub(super) async fn check<S: ModSource>(net: &S, game_dir: &Path, target: &InstanceTarget, diag: &mut Diagnosis) {
    let wish = wish_for(diag.kind);
    let Some(at) = diag.steps.iter().position(|s| s.action == Action::ReplaceMod) else { return };
    let file = diag.steps[at].file.clone().unwrap_or_default();
    let found = tokio::time::timeout(PATIENCE, version_for(net, game_dir, target, &file, wish)).await.ok().flatten();
    match found {
        Some(version) => diag.steps[at].version = Some(version),
        None => {
            diag.steps.remove(at);
        }
    }
}
