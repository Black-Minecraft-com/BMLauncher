use std::sync::OnceLock;

use tauri::AppHandle;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{Atom, AtomEnum, ClientMessageEvent, ConnectionExt, EventMask, Window};
use x11rb::rust_connection::RustConnection;

const FROM_PAGER: u32 = 2;

struct Desk {
    link: RustConnection,
    root: Window,
    pid: Atom,
    clients: Atom,
    active: Atom,
}

impl Desk {
    fn open() -> Option<Self> {
        let (link, screen) = x11rb::connect(None).ok()?;
        let root = link.setup().roots.get(screen)?.root;
        let atom = |name: &[u8]| Some(link.intern_atom(false, name).ok()?.reply().ok()?.atom);
        let pid = atom(b"_NET_WM_PID")?;
        let clients = atom(b"_NET_CLIENT_LIST_STACKING")?;
        let active = atom(b"_NET_ACTIVE_WINDOW")?;
        Some(Self { link, root, pid, clients, active })
    }

    fn numbers(&self, window: Window, name: Atom, kind: AtomEnum) -> Vec<u32> {
        self.link
            .get_property(false, window, name, kind, 0, 4096)
            .ok()
            .and_then(|asked| asked.reply().ok())
            .and_then(|reply| reply.value32().map(Iterator::collect))
            .unwrap_or_default()
    }

    fn owner(&self, window: Window) -> u32 {
        self.numbers(window, self.pid, AtomEnum::CARDINAL).first().copied().unwrap_or(0)
    }

    fn raise(&self, window: Window) -> Option<()> {
        let event = ClientMessageEvent::new(32, window, self.active, [FROM_PAGER, 0, 0, 0, 0]);
        let mask = EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY;
        self.link.send_event(false, self.root, mask, event).ok()?.check().ok()
    }
}

fn desk() -> Option<&'static Desk> {
    static DESK: OnceLock<Option<Desk>> = OnceLock::new();
    DESK.get_or_init(Desk::open).as_ref()
}

fn wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some_and(|name| !name.is_empty())
        || std::env::var("XDG_SESSION_TYPE").is_ok_and(|kind| kind.eq_ignore_ascii_case("wayland"))
}

pub type Handle = Window;

pub fn refusal() -> Option<&'static str> {
    if wayland() {
        return Some("на Wayland программам нельзя поднимать чужие окна");
    }
    desk().is_none().then_some("не достучался до X11")
}

pub fn game_window(pid: u32) -> Option<Window> {
    let desk = desk()?;
    desk.numbers(desk.root, desk.clients, AtomEnum::WINDOW).into_iter().rev().find(|&window| desk.owner(window) == pid)
}

pub fn foreground_pid() -> u32 {
    let Some(desk) = desk() else {
        return 0;
    };
    match desk.numbers(desk.root, desk.active, AtomEnum::WINDOW).first() {
        Some(&window) if window != 0 => desk.owner(window),
        _ => 0,
    }
}

pub fn allow(_pid: u32) {}

pub fn raise(_app: &AppHandle, _pid: u32, window: Window) -> bool {
    desk().and_then(|desk| desk.raise(window)).is_some()
}
