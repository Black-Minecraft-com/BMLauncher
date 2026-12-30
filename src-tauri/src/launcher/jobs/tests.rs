use std::future::Future;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Arc;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::Notify;

use super::history::History;
use super::journal::Journal;
use super::registry::{cancel, clear, list, restored, run_here};
use super::view::{JobState, JobView};
use super::{Kind, Spec, Task, also, cancelled, carry, current, hold, or_cancel, row_free, row_key, seal, unpaused};
use crate::launcher::console_bus::{ProgressVariant, tr};
use crate::launcher::content;

const TICK: Duration = Duration::from_millis(5);

fn on(title: &str, row: &str) -> Spec {
    let mut spec = Spec::new(Kind::Mod, title);
    spec.row = Some(row.to_string());
    spec.locks = vec![row_key(row)];
    spec
}

fn find(title: &str) -> Option<JobView> {
    list().into_iter().find(|j| j.title == title)
}

async fn until(title: &str, ok: impl Fn(&JobView) -> bool) -> JobView {
    for _ in 0..1000 {
        if let Some(j) = find(title).filter(&ok) {
            return j;
        }
        tokio::time::sleep(TICK).await;
    }
    panic!("«{title}» так и не дождались");
}

async fn in_state(title: &str, state: JobState) -> JobView {
    until(title, |j| j.state == state).await
}

fn waits(gate: &Arc<Notify>) -> impl Future<Output = Result<(), String>> + Send + 'static {
    let gate = gate.clone();
    async move { or_cancel(gate.notified()).await }
}

fn temp(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("bm-jobs-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

#[tokio::test(flavor = "multi_thread")]
async fn cancelling_one_leaves_the_other_working() {
    let gate = Arc::new(Notify::new());
    let a = tokio::spawn(run_here(on("отмена-а", "c-a"), waits(&gate)));
    let b = tokio::spawn(run_here(on("отмена-б", "c-b"), waits(&gate)));
    let first = in_state("отмена-а", JobState::Running).await;
    in_state("отмена-б", JobState::Running).await;
    assert!(cancel(first.id));
    assert_eq!(a.await.unwrap(), Err("Отменено".to_string()));
    assert!(find("отмена-а").is_none());
    assert_eq!(find("отмена-б").unwrap().state, JobState::Running);
    gate.notify_one();
    assert_eq!(b.await.unwrap(), Ok(()));
    assert_eq!(find("отмена-б").unwrap().state, JobState::Done);
}

#[tokio::test(flavor = "multi_thread")]
async fn finished_job_remembers_what_it_brought_along() {
    let work = async {
        for name in ["Immersive Vehicles", "Cloth Config", "Immersive Vehicles"] {
            also(name);
        }
        Ok(())
    };
    assert_eq!(run_here(on("пак-с-довеском", "x-a"), work).await, Ok(()));
    assert_eq!(find("пак-с-довеском").unwrap().extras, ["Immersive Vehicles", "Cloth Config"]);
}

#[tokio::test(flavor = "multi_thread")]
async fn one_build_works_in_turn_and_others_do_not_wait() {
    let (one, two) = (Arc::new(Notify::new()), Arc::new(Notify::new()));
    let a = tokio::spawn(run_here(on("очередь-1", "q"), waits(&one)));
    in_state("очередь-1", JobState::Running).await;
    let b = tokio::spawn(run_here(on("очередь-2", "q"), waits(&two)));
    in_state("очередь-2", JobState::Queued).await;
    let other = tokio::spawn(run_here(on("очередь-мимо", "q-other"), async { Ok(()) }));
    assert_eq!(other.await.unwrap(), Ok(()));
    assert_eq!(find("очередь-2").unwrap().state, JobState::Queued);
    assert!(row_free("q").is_err());
    one.notify_one();
    a.await.unwrap().unwrap();
    in_state("очередь-2", JobState::Running).await;
    two.notify_one();
    b.await.unwrap().unwrap();
    assert!(row_free("q").is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn queued_work_is_cancelled_without_starting() {
    let gate = Arc::new(Notify::new());
    let a = tokio::spawn(run_here(on("ждун-1", "w"), waits(&gate)));
    in_state("ждун-1", JobState::Running).await;
    let started = Arc::new(AtomicU32::new(0));
    let mark = started.clone();
    let b = tokio::spawn(run_here(on("ждун-2", "w"), async move {
        mark.fetch_add(1, Ordering::SeqCst);
        Ok(())
    }));
    let second = in_state("ждун-2", JobState::Queued).await;
    assert!(cancel(second.id));
    assert!(b.await.unwrap().is_err());
    assert_eq!(started.load(Ordering::SeqCst), 0);
    gate.notify_one();
    a.await.unwrap().unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn shared_file_is_fetched_once_for_two_builds() {
    let dir = temp("shared");
    let file = dir.join("lib.jar");
    let fetched = Arc::new(AtomicU32::new(0));
    let work = |title: &str, row: &str| {
        let (file, fetched) = (file.clone(), fetched.clone());
        tokio::spawn(run_here(on(title, row), async move {
            let _shared = hold("shared:lib".into()).await?;
            if !file.exists() {
                fetched.fetch_add(1, Ordering::SeqCst);
                tokio::time::sleep(Duration::from_millis(40)).await;
                crate::launcher::whole_file::save(&file, b"jar").await?;
            }
            Ok(())
        }))
    };
    let (a, b) = (work("общий-1", "s-1"), work("общий-2", "s-2"));
    a.await.unwrap().unwrap();
    b.await.unwrap().unwrap();
    assert_eq!(fetched.load(Ordering::SeqCst), 1);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test(flavor = "multi_thread")]
async fn same_work_may_take_its_own_lock_again() {
    let out = run_here(on("свой-замок", "own"), async {
        let _again = hold(row_key("own")).await?;
        row_free("own")
    });
    assert_eq!(tokio::time::timeout(Duration::from_secs(5), out).await.unwrap(), Ok(()));
    assert!(row_free("own").is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn sealed_work_refuses_to_stop() {
    let gate = Arc::new(Notify::new());
    let inner = gate.clone();
    let job = tokio::spawn(run_here(on("перенос", "seal"), async move {
        seal()?;
        inner.notified().await;
        if cancelled() { Err("прервали".into()) } else { Ok(()) }
    }));
    let view = until("перенос", |j| j.state == JobState::Running && !j.cancelable).await;
    assert!(!cancel(view.id));
    gate.notify_one();
    assert_eq!(job.await.unwrap(), Ok(()));
}

#[tokio::test(flavor = "multi_thread")]
async fn failure_keeps_its_reason_and_can_be_repeated() {
    let spec = on("сломалось", "fail").retry(Task::Version { version_id: "1.20.1".into() });
    let out: Result<(), String> = run_here(spec, async { Err("нет сети".into()) }).await;
    assert!(out.is_err());
    let view = find("сломалось").unwrap();
    assert_eq!(view.error.as_deref(), Some("нет сети"));
    assert!(view.can_retry);
    clear(Some(view.id));
    assert!(find("сломалось").is_none());
}

#[tokio::test(flavor = "multi_thread")]
async fn panic_frees_the_build() {
    let job = tokio::spawn(run_here(on("паника", "panic"), async {
        if current().is_some() {
            panic!("нарочно");
        }
        Ok(())
    }));
    assert!(job.await.is_err());
    assert_eq!(find("паника").unwrap().state, JobState::Failed);
    assert!(row_free("panic").is_ok());
}

#[tokio::test(flavor = "multi_thread")]
async fn progress_belongs_to_its_work_even_in_helpers() {
    let work = |title: &str, row: &str, bytes: u64| {
        run_here(on(title, row), async move {
            let job = current().unwrap();
            job.sized(100);
            job.progress("content", 0, 1, tr("progress.downloadingName", serde_json::json!({})), ProgressVariant::Determinate);
            tokio::spawn(carry(async move { current().unwrap().count(bytes) })).await.unwrap();
            let v = job.view();
            assert_eq!((v.done, v.total, v.bytes), (bytes, 100, bytes));
            Ok(())
        })
    };
    let (a, b) = tokio::join!(work("байты-1", "b-1", 30), work("байты-2", "b-2", 70));
    a.unwrap();
    b.unwrap();
}

#[tokio::test(flavor = "multi_thread")]
async fn launch_stays_out_of_the_crate_until_it_downloads() {
    let gate = Arc::new(Notify::new());
    let inner = gate.clone();
    let mut spec = Spec::new(Kind::Launch, "запуск");
    spec.locks = vec![row_key("play")];
    let job = tokio::spawn(run_here(spec, async move {
        inner.notified().await;
        current().unwrap().count(10);
        inner.notified().await;
        Ok(())
    }));
    assert!(!in_state("запуск", JobState::Running).await.visible);
    gate.notify_one();
    until("запуск", |j| j.visible).await;
    gate.notify_one();
    job.await.unwrap().unwrap();
    assert!(find("запуск").is_none());
}

async fn server(reply: &'static [u8], hang: bool) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/file.jar", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut s, _)) = listener.accept().await {
            tokio::spawn(async move {
                let mut head = [0u8; 1024];
                let _ = s.read(&mut head).await;
                let _ = s.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 1000\r\n\r\n").await;
                let _ = s.write_all(reply).await;
                if hang {
                    tokio::time::sleep(Duration::from_secs(60)).await;
                }
            });
        }
    });
    url
}

fn direct() -> reqwest::Client {
    let _ = rustls::crypto::ring::default_provider().install_default();
    reqwest::Client::builder().no_proxy().build().unwrap()
}

#[tokio::test(flavor = "multi_thread")]
async fn broken_network_fails_the_work_and_leaves_no_file() {
    let dir = temp("broken");
    let dest = dir.join("mod.jar");
    let url = server(b"half", false).await;
    let target = dest.clone();
    let out = run_here(on("обрыв", "net"), async move { content::download_verified(&direct(), &[url], "", &target).await }).await;
    assert!(out.is_err());
    assert_eq!(find("обрыв").unwrap().state, JobState::Failed);
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test(flavor = "multi_thread")]
async fn cancel_interrupts_a_silent_server_at_once() {
    let dir = temp("silent");
    let dest = dir.join("mod.jar");
    let url = server(b"half", true).await;
    let target = dest.clone();
    let job = tokio::spawn(run_here(on("молчун", "silent"), async move {
        content::download_verified(&direct(), &[url], "", &target).await
    }));
    let view = until("молчун", |j| j.bytes == 4).await;
    assert!(cancel(view.id));
    let out = tokio::time::timeout(Duration::from_secs(5), job).await.unwrap().unwrap();
    assert_eq!(out, Err("Отменено".to_string()));
    assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 0);
    let _ = std::fs::remove_dir_all(dir);
}

#[test]
fn journal_remembers_what_was_left_and_forgets_what_is_done() {
    let dir = temp("journal");
    let path = Some(dir.join("unfinished.json"));
    let task = |id: &str| Task::Version { version_id: id.into() };
    let mut book = Journal::open(path.clone());
    book.began(&task("a"), "а", false);
    book.began(&task("b"), "б", false);
    book.began(&task("c"), "в", false);
    book.paused(&task("b"), true);
    book.ended(&task("c"), false);

    let mut next = Journal::open(path.clone());
    let left = next.take_left();
    assert_eq!(left.iter().map(|e| (e.title.as_str(), e.paused)).collect::<Vec<_>>(), [("а", false), ("б", true)]);
    assert!(next.take_left().is_empty());
    next.ended(&task("a"), true);
    next.ended(&task("b"), false);
    assert_eq!(Journal::open(path.clone()).take_left().len(), 1);
    next.began(&task("a"), "а", false);
    next.ended(&task("a"), true);
    assert!(Journal::open(path.clone()).take_left().is_empty());
    std::fs::write(dir.join("unfinished.json"), b"{broken").unwrap();
    assert!(Journal::open(path).take_left().is_empty());
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test(flavor = "multi_thread")]
async fn restored_work_may_start_on_pause_and_wakes_when_others_need_it() {
    let work = restored(true, async {
        run_here(on("вернулась", "back"), async {
            let _shared = hold("java:back".into()).await?;
            unpaused().await
        })
        .await
    });
    let work = tokio::spawn(work);
    let view = until("вернулась", |j| j.paused && j.restored).await;
    assert_eq!(view.state, JobState::Running);
    let other = run_here(on("другая", "back-2"), async { hold("java:back".into()).await.map(drop) });
    assert_eq!(tokio::time::timeout(Duration::from_secs(5), other).await.unwrap(), Ok(()));
    assert_eq!(work.await.unwrap(), Ok(()));
}

#[tokio::test]
async fn finished_downloads_survive_a_restart() {
    let dir = temp("history");
    let file = dir.join("downloads.json");
    run_here(on("Память", "past-row"), async {
        let job = current().unwrap();
        for n in 0..3u64 {
            job.progress("a", n, 3, tr("progress.init", serde_json::Value::Null), ProgressVariant::Determinate);
        }
        Ok(())
    })
    .await
    .unwrap();
    let done = find("Память").unwrap();
    assert_eq!(done.steps.len(), 1);
    let mut n = 100;
    let mut number = || {
        n += 1;
        n
    };
    History::open(Some(file.clone()), &mut number).save(&vec![done; 70]);
    let mut book = History::open(Some(file.clone()), &mut number);
    let past = book.past();
    assert_eq!(past.len(), 70);
    assert!(past.iter().all(|j| j.past && !j.can_retry && j.state == JobState::Done && j.steps.len() == 1));
    assert_eq!(book.forget(Some(past[0].id)), vec![past[0].id]);
    assert_eq!(book.save(&[]).len(), 9);
    assert_eq!(History::open(Some(file.clone()), &mut number).past().len(), 60);
    std::fs::write(&file, b"[{\"id\":1},7").unwrap();
    assert!(History::open(Some(file), &mut number).past().is_empty());
}
