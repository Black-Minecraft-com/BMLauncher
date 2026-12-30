use std::io::{Cursor, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use serde::Deserialize;
use serde_json::{Value, json};

use crate::launcher::content::InstanceTarget;
use crate::launcher::java_resolve::JavaSource;
use crate::launcher::mod_requires::fake_net::{FakeNet, release};
use crate::launcher::mod_requires::{self, Renewal};
use crate::launcher::world_backup::WorldBackup;

use super::actions::on_files;
use super::checkup::{Checkup, Place, Verdict};
use super::diagnosis::{CrashKind, Diagnosis};
use super::exam::{Scene, examine};
use super::offers::{self, wish_for};
use super::output::{GameOutput, collect_lines};
use super::second_chance::{Chances, nick_launch};
use super::signs::{feuds, natives, signs};
use super::steps::{Action, Memory, Step};

#[derive(Deserialize, Default, Clone)]
#[serde(default)]
pub(super) struct FakeJar {
    pub(super) file: String,
    id: String,
    name: Option<String>,
    version: Option<String>,
    needs: serde_json::Map<String, Value>,
    breaks: serde_json::Map<String, Value>,
    mixins: Vec<String>,
    classes: Vec<String>,
    inside: Vec<FakeJar>,
    #[serde(rename = "as")]
    made_for: Option<String>,
    raw: Option<String>,
}

#[derive(Deserialize, Default)]
#[serde(default, deny_unknown_fields)]
pub(super) struct Case {
    pub(super) name: String,
    pub(super) source: String,
    pub(super) loader: Option<String>,
    pub(super) game: String,
    pub(super) exit: Option<i32>,
    pub(super) played: u64,
    pub(super) tweaked: bool,
    pub(super) own_java: bool,
    pub(super) locked: bool,
    pub(super) checkup: bool,
    pub(super) old: Vec<String>,
    pub(super) mods: Vec<FakeJar>,
    pub(super) files: serde_json::Map<String, Value>,
    pub(super) log: Vec<String>,
    pub(super) latest: Vec<String>,
    pub(super) report: Vec<String>,
    pub(super) jvm: Vec<String>,
    pub(super) shop: Vec<Value>,
    pub(super) installed: serde_json::Map<String, Value>,
    pub(super) expect: Option<Value>,
    pub(super) after: Option<Value>,
}

fn archive(files: Vec<(String, Vec<u8>)>) -> Vec<u8> {
    let mut buf = Cursor::new(Vec::new());
    let mut w = zip::ZipWriter::new(&mut buf);
    for (name, body) in files {
        w.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
        w.write_all(&body).unwrap();
    }
    w.finish().unwrap();
    buf.into_inner()
}

impl FakeJar {
    fn toml(&self) -> String {
        let version = self.version.as_deref().unwrap_or("1.0.0");
        let name = self.name.as_deref().unwrap_or(&self.id);
        let mut out = format!("[[mods]]\nmodId = \"{}\"\nversion = \"{version}\"\ndisplayName = \"{name}\"\n", self.id);
        for (list, kind) in [(&self.needs, "required"), (&self.breaks, "incompatible")] {
            for (dep, range) in list {
                let range = range.as_str().unwrap_or("");
                let mandatory = kind == "required";
                out.push_str(&format!(
                    "[[dependencies.{}]]\nmodId = \"{dep}\"\nmandatory = {mandatory}\ntype = \"{kind}\"\nversionRange = \"{range}\"\nside = \"BOTH\"\n",
                    self.id
                ));
            }
        }
        for config in &self.mixins {
            out.push_str(&format!("[[mixins]]\nconfig = \"{config}\"\n"));
        }
        out
    }

    pub(super) fn bytes(&self, loader: &str) -> Vec<u8> {
        match self.raw.as_deref() {
            Some("empty") => return Vec::new(),
            Some(text) => return text.as_bytes().to_vec(),
            None => {}
        }
        let made_for = self.made_for.as_deref().unwrap_or(loader);
        let mut files: Vec<(String, Vec<u8>)> = Vec::new();
        let inner: Vec<Value> = self.inside.iter().map(|j| json!({ "file": format!("META-INF/jars/{}", j.file) })).collect();
        match made_for {
            "forge" => files.push(("META-INF/mods.toml".into(), self.toml().into_bytes())),
            "neoforge" => files.push(("META-INF/neoforge.mods.toml".into(), self.toml().into_bytes())),
            "plain" => {}
            _ => files.push((
                "fabric.mod.json".into(),
                json!({
                    "schemaVersion": 1, "id": self.id, "name": self.name.as_deref().unwrap_or(&self.id),
                    "version": self.version.as_deref().unwrap_or("1.0.0"),
                    "depends": self.needs, "breaks": self.breaks, "mixins": self.mixins, "jars": inner,
                })
                .to_string()
                .into_bytes(),
            )),
        }
        for config in &self.mixins {
            files.push((config.clone(), b"{}".to_vec()));
        }
        for class in &self.classes {
            files.push((format!("{class}.class"), vec![0xCA, 0xFE, 0xBA, 0xBE]));
        }
        let nest = if made_for == "forge" || made_for == "neoforge" { "META-INF/jarjar" } else { "META-INF/jars" };
        for j in &self.inside {
            files.push((format!("{nest}/{}", j.file), j.bytes(made_for)));
        }
        archive(files)
    }
}

fn body_of(body: &Value) -> Vec<u8> {
    let text = |v: &Value| v.as_str().map_or_else(|| v.to_string(), str::to_string).into_bytes();
    match body["zip"].as_object() {
        Some(files) => archive(files.iter().map(|(name, v)| (name.clone(), text(v))).collect()),
        None => body.as_str().unwrap_or("").as_bytes().to_vec(),
    }
}

pub(super) struct Bench(pub(super) PathBuf);

impl Drop for Bench {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn write(path: &Path, body: &[u8]) {
    std::fs::create_dir_all(path.parent().unwrap()).unwrap();
    std::fs::write(path, body).unwrap();
}

impl Bench {
    pub(super) fn build(case: &Case) -> Self {
        let safe: String = case.name.chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
        let dir = std::env::temp_dir().join("bm-launcher-tests").join(format!("lab-{safe}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("mods")).unwrap();
        let loader = case.loader.as_deref().unwrap_or("fabric");
        for m in &case.mods {
            write(&dir.join("mods").join(&m.file), &m.bytes(loader));
        }
        for (path, body) in &case.files {
            write(&dir.join(path), &body_of(body));
        }
        for path in &case.old {
            let file = std::fs::File::options().write(true).open(dir.join(path)).unwrap();
            file.set_modified(SystemTime::now() - Duration::from_secs(86_400)).unwrap();
        }
        for (list, path) in [(&case.latest, "logs/latest.log"), (&case.report, "crash-reports/crash-client.txt"), (&case.jvm, "hs_err_pid77.log")] {
            if !list.is_empty() {
                write(&dir.join(path), list.join("\n").as_bytes());
            }
        }
        if !case.installed.is_empty() {
            let projects: serde_json::Map<String, Value> = case
                .installed
                .iter()
                .map(|(file, project)| (project.as_str().unwrap().to_string(), json!({ "versionId": "old", "fileName": file, "folder": "mods" })))
                .collect();
            write(&dir.join(".blau/content.json"), json!({ "projects": projects }).to_string().as_bytes());
        }
        Self(dir)
    }

    pub(super) fn mods(&self) -> Vec<String> {
        let mut out: Vec<String> =
            std::fs::read_dir(self.0.join("mods")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        out.sort();
        out
    }
}

pub(super) fn cases() -> Vec<(String, Case)> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/launcher/crash_doctor/lab/cases");
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir).unwrap().flatten().map(|e| e.path()).collect();
    files.sort();
    let mut out = Vec::new();
    for f in files {
        let group = f.file_stem().unwrap().to_string_lossy().into_owned();
        let list: Vec<Case> = serde_json::from_slice(&std::fs::read(&f).unwrap()).unwrap_or_else(|e| panic!("{group}: {e}"));
        out.extend(list.into_iter().map(|c| (group.clone(), c)));
    }
    out
}

fn shop(case: &Case, loader: &str) -> FakeNet {
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    case.shop.iter().fold(FakeNet::default(), |net, item| {
        let jar: FakeJar = serde_json::from_value(item["jar"].clone()).unwrap();
        let sold = release(&text(&item["project"]), &text(&item["id"]), &text(&item["number"]), &[]).named(&jar.file);
        let net = net.fits(sold, jar.bytes(loader));
        match item["slug"].as_str() {
            Some(slug) => net.slug(slug, &text(&item["project"])),
            None => net,
        }
    })
}

fn all_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.path().is_dir() { all_files(&e.path(), out) } else { out.push(e.path()) }
    }
}

struct Run<'a> {
    case: &'a Case,
    bench: Bench,
    net: FakeNet,
    target: InstanceTarget,
}

impl Run<'_> {
    fn diagnose(&self) -> Option<Diagnosis> {
        let case = self.case;
        let output = GameOutput::default();
        for l in &case.log {
            output.push(l);
        }
        let started = SystemTime::now() - Duration::from_secs(case.played.max(1));
        let (lines, has_report) = collect_lines(&self.bench.0, &output, started, false);
        examine(&Scene {
            row_id: "lab",
            game_dir: &self.bench.0,
            loader: case.loader.as_deref(),
            game: Some(&case.game),
            lines: &lines,
            has_report,
            code: case.exit.unwrap_or(1),
            quick: case.played < 90,
            tweaked: case.tweaked,
            locked: case.locked,
            boxed: false,
            memory: Memory { now: Some(4096), ceiling: Some(12288) },
            java_source: if case.own_java { JavaSource::Chosen } else { JavaSource::Launcher },
            java_path: Path::new("java"),
        })
    }

    fn place(&self) -> Place<'_> {
        Place {
            row_id: "lab",
            game_dir: &self.bench.0,
            loader: self.case.loader.as_deref(),
            game: Some(&self.case.game),
            locked: self.case.locked,
            tweaked: self.case.tweaked,
            memory: Memory { now: Some(4096), ceiling: Some(12288) },
        }
    }

    fn untouched_mismatch(&self, diag: &Diagnosis) -> Option<String> {
        let Checkup { verdict, diagnosis } = self.place().look(Some(diag.clone()));
        let sure_steps = |d: &Diagnosis| d.steps.iter().map(|s| s.action).filter(|a| *a != Action::ReplaceMod).collect::<Vec<_>>();
        let again = diagnosis.as_ref().map(|d| (d.kind, sure_steps(d)));
        let same = again == Some((diag.kind, sure_steps(diag))) && matches!(verdict, Verdict::Same | Verdict::OnlyInGame);
        (!same).then(|| format!("осмотр без изменений: {verdict:?} {again:?}"))
    }

    fn mended_mismatch(&self, diag: &Diagnosis, step: Action) -> Option<String> {
        if !matches!(step, Action::InstallMissing | Action::ReplaceMod | Action::DisableMod | Action::RemoveDuplicate | Action::ResetConfig) {
            return None;
        }
        let verdict = self.place().look(Some(diag.clone())).verdict;
        (verdict == Verdict::Same).then(|| format!("после {step:?} осмотр видит то же самое"))
    }

    fn repeats_by_itself(&self, diag: &Diagnosis) -> bool {
        let mut chances = Chances::default();
        chances.remember("lab", Some(nick_launch()));
        chances.take(diag, Duration::from_secs(self.case.played)).is_some()
    }

    async fn take(&self, diag: &Diagnosis, step: &Step) -> Result<(), String> {
        if let Some(done) = on_files(&self.bench.0, &self.case.game, step) {
            return done;
        }
        match step.action {
            Action::InstallMissing => {
                let ok = mod_requires::fix_in(&self.net, &self.bench.0, &self.target, &diag.needs).await;
                if ok { Ok(()) } else { Err("мод не поставился".into()) }
            }
            Action::ReplaceMod => {
                let file = step.file.as_deref().unwrap();
                Renewal { net: &self.net, game_dir: &self.bench.0, target: &self.target, file, wish: wish_for(diag.kind) }.run().await.map(|_| ())
            }
            other => Err(format!("{other:?} не про файлы")),
        }
    }

    fn folder_mismatch(&self, after: &Value) -> Option<String> {
        let dir = &self.bench.0;
        let list = |key: &str| after[key].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::to_string).collect::<Vec<_>>();
        if !after["mods"].is_null() && list("mods") != self.bench.mods() {
            return Some(format!("папка модов: ждали {}, вышло {:?}", after["mods"], self.bench.mods()));
        }
        for (path, body) in after["files"].as_object().into_iter().flatten() {
            let now = std::fs::read_to_string(dir.join(path)).unwrap_or_default();
            if Some(now.as_str()) != body.as_str() {
                return Some(format!("{path} изменился: {now:?}"));
            }
        }
        if let Some(path) = list("gone").iter().find(|p| dir.join(p).exists()) {
            return Some(format!("{path} остался на месте"));
        }
        if let Some(path) = list("kept").iter().find(|p| !dir.join(p).exists()) {
            return Some(format!("{path} пропал"));
        }
        let mut saved = Vec::new();
        all_files(&dir.join("backups"), &mut saved);
        if after["copied"] == true && !list("gone").iter().all(|p| saved.iter().any(|s| s.file_name() == Path::new(p).file_name())) {
            return Some("копии настроек нет".into());
        }
        let world = after["world_copy"].as_str();
        if world.is_some_and(|w| WorldBackup::new(dir).copies(w).len() != 1) {
            return Some("копии мира нет".into());
        }
        None
    }
}

fn field_mismatch(want: &Value, got: &Value) -> Option<String> {
    const FIELDS: &[(&str, &str)] = &[
        ("kind", "kind"),
        ("sure", "sure"),
        ("mod", "modId"),
        ("name", "modName"),
        ("dep", "dependencyId"),
        ("java", "java"),
        ("need", "need"),
        ("world", "world"),
        ("others", "others"),
        ("pack", "path"),
        ("flaw", "flaw"),
    ];
    let file = if want["kind"] == "brokenConfig" { "path" } else { "modFile" };
    FIELDS.iter().chain(&[("file", file)]).find_map(|(key, field)| {
        (!want[key].is_null() && want[key] != got[field]).then(|| format!("{key}: ждали {}, вышло {}", want[key], got[field]))
    })
}

async fn mismatch(case: &Case) -> Option<String> {
    let loader = case.loader.as_deref().unwrap_or("fabric");
    let target = InstanceTarget { game_version: case.game.clone(), loader: case.loader.clone() };
    let run = Run { case, bench: Bench::build(case), net: shop(case, loader), target };
    let before = run.bench.mods();
    let seen = if case.checkup { run.place().look(None).diagnosis } else { run.diagnose() };
    let Some(mut diag) = seen else {
        return case.expect.as_ref().map(|want| format!("ждали {}, а доктор промолчал", want["kind"]));
    };
    offers::check(&run.net, &run.bench.0, &run.target, &mut diag).await;
    let Some(want) = &case.expect else {
        return Some(format!("ждали тишину, вышло {:?}", diag.kind));
    };
    if let Some(e) = field_mismatch(want, &serde_json::to_value(&diag).unwrap()) {
        return Some(e);
    }
    let steps: Vec<Action> = diag.steps.iter().map(|s| s.action).collect();
    let first = json!(steps.first());
    if !want["step"].is_null() && want["step"] != first {
        return Some(format!("шаг: ждали {}, вышло {steps:?}", want["step"]));
    }
    if want["auto"].as_bool().is_some_and(|auto| auto != run.repeats_by_itself(&diag)) {
        return Some(format!("сам: ждали {}", want["auto"]));
    }
    if run.bench.mods() != before {
        return Some("осмотр поменял папку модов".into());
    }
    if case.locked && diag.steps.iter().any(Step::is_change) {
        return Some("сборка под замком, а шаги её меняют".into());
    }
    if diag.log.is_empty() && !case.log.is_empty() {
        return Some("нет строк лога для окна".into());
    }
    if let Some(e) = run.untouched_mismatch(&diag) {
        return Some(e);
    }
    let after = case.after.as_ref()?;
    let wanted: Action = serde_json::from_value(after["step"].clone()).or_else(|_| serde_json::from_value(first)).unwrap();
    let Some(step) = diag.steps.iter().find(|s| s.action == wanted) else {
        return Some(format!("нет шага {wanted:?}, есть {steps:?}"));
    };
    if let Err(e) = run.take(&diag, step).await {
        return Some(format!("{wanted:?} не вышел: {e}"));
    }
    run.folder_mismatch(after).or_else(|| run.mended_mismatch(&diag, wanted))
}

fn bench_of(case: Value) -> (Case, Bench) {
    let case: Case = serde_json::from_value(case).unwrap();
    let bench = Bench::build(&case);
    (case, bench)
}

#[test]
fn refusal_and_checkup_work_without_a_log() {
    let (case, bench) = bench_of(json!({
        "name": "отказ", "game": "1.20.1", "loader": "fabric",
        "mods": [{ "file": "lamps.jar", "id": "lamps", "name": "Lamps", "version": "1.0", "needs": { "glowlib": "*" } }]
    }));
    let place = Place { row_id: "lab", game_dir: &bench.0, loader: case.loader.as_deref(), game: Some(&case.game), locked: false, tweaked: false, memory: Memory::default() };
    let refused = place.refusal().unwrap();
    assert!(refused.refused && refused.kind == CrashKind::MissingDependency);
    assert_eq!(refused.steps.iter().map(|s| s.action).collect::<Vec<_>>(), [Action::DisableMod]);
    let seen = place.look(None);
    assert_eq!(seen.verdict, Verdict::Found);
    std::fs::rename(bench.0.join("mods/lamps.jar"), bench.0.join("mods/lamps.jar.disabled")).unwrap();
    assert_eq!(place.look(Some(refused)).verdict, Verdict::Clean);
    assert_eq!(place.look(None).verdict, Verdict::Clean);
    assert!(place.refusal().is_none());
}

#[tokio::test]
async fn every_case_is_understood() {
    let mut table: Vec<(String, usize, usize)> = Vec::new();
    let mut wrong = Vec::new();
    for (group, case) in cases() {
        if table.last().is_none_or(|t| t.0 != group) {
            table.push((group.clone(), 0, 0));
        }
        let row = table.last_mut().unwrap();
        row.2 += 1;
        match mismatch(&case).await {
            None => row.1 += 1,
            Some(e) => wrong.push(format!("{group} / {}: {e}", case.name)),
        }
    }
    for (group, ok, all) in &table {
        println!("{group}: {ok} из {all}");
    }
    assert!(wrong.is_empty(), "не сошлось {}:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn every_fact_has_a_source() {
    let known: serde_json::Map<String, Value> = serde_json::from_str(include_str!("knowledge/sources.json")).unwrap();
    let used = cases().into_iter().map(|(_, c)| c.source);
    let used = used.chain(signs().iter().map(|s| s.source.clone())).chain(natives().iter().map(|s| s.source.clone())).chain(feuds().iter().map(|s| s.source.clone()));
    let lost: Vec<String> = used.filter(|s| s != "own" && !known.contains_key(s)).collect();
    assert!(lost.is_empty(), "нет источника: {lost:?}");
    assert!(!signs().is_empty() && !natives().is_empty() && !feuds().is_empty());
    assert!(known.iter().filter(|(k, _)| *k != "own").all(|(_, v)| v["url"].as_str().is_some_and(|u| u.starts_with("https://"))));
}
