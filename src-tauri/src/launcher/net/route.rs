use std::net::{TcpStream, ToSocketAddrs};
use std::sync::{Condvar, Mutex, MutexGuard, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use super::{apply, ProxyPrefs, PROXY_TEST_URL};

const EVENT: &str = "proxy-state";
const FIRST_ANSWER: Duration = Duration::from_millis(2500);
const KNOCK: Duration = Duration::from_millis(2000);
const TRIAL: Duration = Duration::from_secs(8);
const GOOD_FOR: Duration = Duration::from_secs(60);
const BAD_FOR: Duration = Duration::from_secs(20);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum Trouble {
    Empty,
    Silent,
    Login,
}

struct Known {
    prefs: ProxyPrefs,
    trouble: Option<Trouble>,
    ready: bool,
    checking: bool,
    since: Instant,
}

#[derive(Default)]
pub(super) struct Watch {
    known: Mutex<Option<Known>>,
    turned: Condvar,
}

static WATCH: Watch = Watch { known: Mutex::new(None), turned: Condvar::new() };
static APP: OnceLock<AppHandle> = OnceLock::new();

pub fn watch(app: &AppHandle) {
    let _ = APP.set(app.clone());
}

pub(super) fn trouble(prefs: &ProxyPrefs) -> Option<Trouble> {
    WATCH.trouble(prefs, PROXY_TEST_URL)
}

fn unfinished(prefs: &ProxyPrefs) -> Option<Trouble> {
    (prefs.host.trim().is_empty() || prefs.port == 0 || apply(reqwest::Client::builder(), prefs).is_err()).then_some(Trouble::Empty)
}

fn knock(prefs: &ProxyPrefs) -> Option<Trouble> {
    let host = prefs.host.trim().trim_start_matches('[').trim_end_matches(']');
    let answers = (host, prefs.port)
        .to_socket_addrs()
        .map(|mut list| list.any(|addr| TcpStream::connect_timeout(&addr, KNOCK).is_ok()))
        .unwrap_or(false);
    (!answers).then_some(Trouble::Silent)
}

fn trial(prefs: &ProxyPrefs, url: &str) -> Option<Trouble> {
    let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
    let client = apply(reqwest::Client::builder(), prefs).ok()?.timeout(TRIAL).build().ok()?;
    match runtime.block_on(async { client.head(url).send().await }) {
        Ok(reply) => (reply.status().as_u16() == 407).then_some(Trouble::Login),
        Err(e) if format!("{e:?}").to_lowercase().replace([' ', '_'], "").contains("proxyauth") => Some(Trouble::Login),
        Err(e) => (e.is_connect() || e.is_timeout()).then_some(Trouble::Silent),
    }
}

impl Watch {
    fn lock(&self) -> MutexGuard<'_, Option<Known>> {
        self.known.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn trouble(&'static self, prefs: &ProxyPrefs, url: &'static str) -> Option<Trouble> {
        if !prefs.enabled {
            *self.lock() = None;
            return None;
        }
        if let Some(trouble) = unfinished(prefs) {
            return Some(trouble);
        }
        let prefs = ProxyPrefs { off: Vec::new(), ..prefs.clone() };
        let mut known = self.lock();
        match known.as_mut().filter(|k| k.prefs == prefs) {
            Some(k) => {
                let fresh = if k.trouble.is_some() { BAD_FOR } else { GOOD_FOR };
                if k.ready && !k.checking && k.since.elapsed() > fresh {
                    k.checking = true;
                    self.check(prefs.clone(), url);
                }
            }
            None => {
                *known = Some(Known { prefs: prefs.clone(), trouble: None, ready: false, checking: true, since: Instant::now() });
                self.check(prefs.clone(), url);
            }
        }
        let waiting = |k: &mut Option<Known>| k.as_ref().is_some_and(|k| k.prefs == prefs && !k.ready);
        let (known, _) = self.turned.wait_timeout_while(known, FIRST_ANSWER, waiting).unwrap_or_else(|e| e.into_inner());
        match known.as_ref().filter(|k| k.prefs == prefs) {
            Some(k) if k.ready => k.trouble,
            _ => Some(Trouble::Silent),
        }
    }

    fn check(&'static self, prefs: ProxyPrefs, url: &'static str) {
        std::thread::spawn(move || {
            let mut found = knock(&prefs);
            if found.is_none() {
                self.learn(&prefs, None, false);
                found = trial(&prefs, url);
            }
            self.learn(&prefs, found, true);
        });
    }

    fn learn(&self, prefs: &ProxyPrefs, trouble: Option<Trouble>, last: bool) {
        let mut known = self.lock();
        let Some(k) = known.as_mut().filter(|k| &k.prefs == prefs) else { return };
        if !last && k.ready {
            return;
        }
        let changed = k.trouble != trouble;
        k.trouble = trouble;
        k.ready = true;
        if last {
            k.checking = false;
            k.since = Instant::now();
        }
        drop(known);
        self.turned.notify_all();
        if changed {
            crate::launcher::launcher_log::append_line(match trouble {
                Some(Trouble::Login) => "Прокси просит логин и пароль, иду напрямую",
                Some(_) => "Прокси не отвечает, иду напрямую",
                None => "Прокси снова работает",
            });
            if let Some(app) = APP.get() {
                let _ = app.emit(EVENT, trouble);
            }
        }
    }
}

#[tauri::command]
pub async fn proxy_state() -> Option<Trouble> {
    tokio::task::spawn_blocking(|| trouble(&crate::launcher::home::load_home().map(|h| h.proxy).unwrap_or_default())).await.ok().flatten()
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn yard() -> &'static Watch {
        Box::leak(Box::default())
    }

    fn at(port: u16) -> ProxyPrefs {
        ProxyPrefs { enabled: true, kind: "http".into(), host: "127.0.0.1".into(), port, ..Default::default() }
    }

    fn proxy(answer: &'static str) -> u16 {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = door.local_addr().unwrap().port();
        std::thread::spawn(move || {
            for guest in door.incoming() {
                let mut guest = guest.unwrap();
                std::thread::spawn(move || {
                    let mut said = [0u8; 2048];
                    if guest.read(&mut said).unwrap_or(0) > 0 {
                        let _ = guest.write_all(answer.as_bytes());
                    }
                });
            }
        });
        port
    }

    fn settled(watch: &'static Watch, prefs: &ProxyPrefs, url: &'static str) -> Option<Trouble> {
        watch.trouble(prefs, url);
        for _ in 0..100 {
            if watch.lock().as_ref().is_some_and(|k| !k.checking) {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
        watch.trouble(prefs, url)
    }

    #[test]
    fn a_proxy_without_an_address_does_not_block() {
        let watch = yard();
        let blank = ProxyPrefs { enabled: true, ..Default::default() };
        assert_eq!(watch.trouble(&blank, "http://example.test/"), Some(Trouble::Empty));
        assert_eq!(watch.trouble(&ProxyPrefs { host: "10.0.0.1".into(), ..blank }, "http://example.test/"), Some(Trouble::Empty));
        assert_eq!(watch.trouble(&ProxyPrefs::default(), "http://example.test/"), None);
    }

    #[test]
    fn a_dead_proxy_is_known_from_the_first_request() {
        let port = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(yard().trouble(&at(port), "http://example.test/"), Some(Trouble::Silent));
    }

    #[test]
    fn a_working_proxy_stays_in_use() {
        let port = proxy("HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        assert_eq!(settled(yard(), &at(port), "http://example.test/"), None);
    }

    #[test]
    fn a_proxy_that_wants_a_password_is_passed_by() {
        let port = proxy("HTTP/1.1 407 Proxy Authentication Required\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        assert_eq!(settled(yard(), &at(port), "http://example.test/"), Some(Trouble::Login));
        assert_eq!(settled(yard(), &at(port), "https://example.test/"), Some(Trouble::Login));
    }

    #[test]
    fn a_new_address_is_checked_anew() {
        let watch = yard();
        let dead = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        assert_eq!(watch.trouble(&at(dead), "http://example.test/"), Some(Trouble::Silent));
        let port = proxy("HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
        assert_eq!(settled(watch, &at(port), "http://example.test/"), None);
    }
}
