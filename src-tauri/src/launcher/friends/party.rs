use super::{valid, voice::Event};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex, MutexGuard},
};
use tauri::ipc::Channel;
use tokio::sync::{mpsc, oneshot, watch};

pub(super) const MAX: usize = 8;
const QUEUE: usize = 16;
const AUDIO: u8 = 1;
const ROSTER: u8 = 2;
const HEAD: usize = 5;
const OLD: &str = "voice.oldFriend";
const FULL: &str = "voice.full";

#[derive(Clone, PartialEq, Serialize, Deserialize)]
struct Member {
    id: u32,
    name: String,
}

#[derive(Serialize, Deserialize)]
struct Roster {
    me: u32,
    others: Vec<Member>,
}

#[derive(Clone, PartialEq, Serialize)]
pub struct Voice {
    id: u32,
    name: String,
    friend: Option<String>,
    direct: Option<bool>,
    calling: bool,
}

struct Link {
    friend: String,
    name: String,
    seat: u32,
    party: bool,
    beyond: Vec<Member>,
    direct: Option<bool>,
    frames: mpsc::Sender<Vec<u8>>,
    roster: watch::Sender<Vec<u8>>,
    _cut: oneshot::Sender<()>,
}

struct Waited {
    seat: u32,
    name: String,
    _cancel: oneshot::Sender<()>,
}

#[derive(Default)]
struct Inner {
    events: Option<Channel<Event>>,
    links: BTreeMap<u64, Link>,
    calling: BTreeMap<String, Waited>,
    next: u64,
    shown: Vec<Voice>,
}

pub(super) struct Hub {
    me: u32,
    inner: Mutex<Inner>,
    over: watch::Sender<bool>,
}

pub(super) struct Seat {
    pub number: u64,
    pub frames: mpsc::Receiver<Vec<u8>>,
    pub roster: watch::Receiver<Vec<u8>>,
    pub cut: oneshot::Receiver<()>,
}

fn spoken(id: u32, frame: &[u8]) -> Vec<u8> {
    let mut packet = Vec::with_capacity(HEAD + frame.len());
    packet.push(AUDIO);
    packet.extend(id.to_be_bytes());
    packet.extend(frame);
    packet
}

impl Inner {
    fn size(&self) -> usize {
        1 + self.calling.len() + self.links.values().map(|l| 1 + l.beyond.len()).sum::<usize>()
    }

    fn members(&self, except: u64) -> Vec<Member> {
        self.links
            .iter()
            .filter(|(number, _)| **number != except)
            .flat_map(|(_, l)| std::iter::once(Member { id: l.seat, name: l.name.clone() }).chain(l.beyond.iter().cloned()))
            .collect()
    }

    fn tell(&self, event: Event) {
        if let Some(events) = &self.events {
            let _ = events.send(event);
        }
    }

    fn refresh(&mut self, me: u32) {
        for (number, link) in self.links.iter().filter(|(_, l)| l.party) {
            let roster = Roster { me, others: self.members(*number) };
            let mut packet = vec![ROSTER];
            packet.extend(serde_json::to_vec(&roster).unwrap_or_default());
            link.roster.send_if_modified(|old| {
                let news = *old != packet;
                *old = packet;
                news
            });
        }
        let mut now: Vec<Voice> = Vec::new();
        for link in self.links.values() {
            now.push(Voice { id: link.seat, name: link.name.clone(), friend: Some(link.friend.clone()), direct: link.direct, calling: false });
            now.extend(link.beyond.iter().map(|m| Voice { id: m.id, name: m.name.clone(), friend: None, direct: None, calling: false }));
        }
        now.extend(self.calling.iter().map(|(friend, w)| Voice { id: w.seat, name: w.name.clone(), friend: Some(friend.clone()), direct: None, calling: true }));
        if now != self.shown {
            self.shown = now.clone();
            self.tell(Event::Party(now));
        }
    }
}

impl Hub {
    pub(super) fn new() -> Arc<Self> {
        Arc::new(Self { me: rand::random(), inner: Mutex::default(), over: watch::Sender::new(false) })
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(|e| e.into_inner())
    }

    pub(super) fn listen(&self, events: Channel<Event>) {
        self.lock().events = Some(events);
    }

    fn ended(&self) -> bool {
        *self.over.borrow()
    }

    pub(super) async fn done(&self) {
        let _ = self.over.subscribe().wait_for(|over| *over).await;
    }

    pub(super) fn idle(&self) -> bool {
        let inner = self.lock();
        inner.links.is_empty() && inner.calling.is_empty()
    }

    pub(super) fn close(&self) {
        let mut inner = self.lock();
        if self.over.send_replace(true) {
            return;
        }
        inner.links.clear();
        inner.calling.clear();
        inner.tell(Event::End);
        inner.events = None;
    }

    pub(super) fn expect(&self, friend: &str, name: &str) -> Result<oneshot::Receiver<()>, String> {
        let mut inner = self.lock();
        if self.ended() || inner.links.is_empty() {
            return Err(super::voice::FAILED.into());
        }
        if inner.calling.contains_key(friend) || inner.links.values().any(|l| l.friend == friend) {
            return Err(super::voice::BUSY.into());
        }
        if inner.links.values().any(|l| !l.party) {
            return Err(OLD.into());
        }
        if inner.size() >= MAX {
            return Err(FULL.into());
        }
        let (cancel, cancelled) = oneshot::channel();
        inner.calling.insert(friend.into(), Waited { seat: rand::random(), name: name.into(), _cancel: cancel });
        inner.refresh(self.me);
        Ok(cancelled)
    }

    pub(super) fn missed(&self, friend: &str) {
        let mut inner = self.lock();
        inner.calling.remove(friend);
        inner.refresh(self.me);
    }

    pub(super) fn cut(&self, friend: &str) {
        let mut inner = self.lock();
        inner.calling.remove(friend);
        inner.links.retain(|_, l| l.friend != friend);
        inner.refresh(self.me);
    }

    pub(super) fn join(&self, friend: &str, name: &str, party: bool) -> Option<Seat> {
        let mut inner = self.lock();
        if self.ended() {
            return None;
        }
        inner.calling.remove(friend);
        if inner.links.is_empty() {
            inner.tell(Event::Live);
        }
        let number = inner.next;
        inner.next += 1;
        let (sender, frames) = mpsc::channel(QUEUE);
        let (roster_in, roster) = watch::channel(Vec::new());
        let (cancel, cut) = oneshot::channel();
        inner.links.insert(
            number,
            Link { friend: friend.into(), name: name.into(), seat: rand::random(), party, beyond: Vec::new(), direct: None, frames: sender, roster: roster_in, _cut: cancel },
        );
        inner.refresh(self.me);
        Some(Seat { number, frames, roster, cut })
    }

    pub(super) fn leave(&self, number: u64) {
        let mut inner = self.lock();
        inner.links.remove(&number);
        inner.refresh(self.me);
    }

    pub(super) fn straight(&self, number: u64, direct: bool) {
        let mut inner = self.lock();
        if let Some(link) = inner.links.get_mut(&number) {
            link.direct = Some(direct);
        }
        inner.refresh(self.me);
    }

    pub(super) fn speak(&self, frame: Vec<u8>) {
        let packet = spoken(self.me, &frame);
        for link in self.lock().links.values() {
            let _ = link.frames.try_send(if link.party { packet.clone() } else { frame.clone() });
        }
    }

    pub(super) fn hear(&self, number: u64, packet: Vec<u8>) -> Option<()> {
        let mut inner = self.lock();
        let link = inner.links.get(&number)?;
        if !link.party {
            inner.tell(Event::Audio(link.seat, packet));
            return Some(());
        }
        match *packet.first()? {
            AUDIO => {
                let (head, frame) = packet.split_at_checked(HEAD)?;
                let id = u32::from_be_bytes(head[1..].try_into().ok()?);
                if frame.is_empty() || frame.len() > super::voice::MAX_FRAME {
                    return None;
                }
                if link.seat != id && !link.beyond.iter().any(|m| m.id == id) {
                    return Some(());
                }
                inner.tell(Event::Audio(id, frame.to_vec()));
                for (_, other) in inner.links.iter().filter(|(n, l)| **n != number && l.party) {
                    let _ = other.frames.try_send(packet.clone());
                }
                Some(())
            }
            ROSTER => {
                let roster: Roster = serde_json::from_slice(&packet[1..]).ok()?;
                let mut taken: BTreeSet<u32> = inner.members(number).into_iter().map(|m| m.id).collect();
                taken.insert(self.me);
                if !taken.insert(roster.me) {
                    return None;
                }
                let room = MAX.saturating_sub(taken.len());
                let beyond: Vec<Member> = roster.others.into_iter().filter(|m| valid(&m.name) && taken.insert(m.id)).take(room).collect();
                let link = inner.links.get_mut(&number)?;
                link.seat = roster.me;
                link.beyond = beyond;
                inner.refresh(self.me);
                Some(())
            }
            _ => Some(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn wire(a: &Hub, from: &mut Seat, b: &Hub, to: &Seat) {
        loop {
            let packet = if from.roster.has_changed().unwrap_or(false) {
                from.roster.borrow_and_update().clone()
            } else if let Ok(packet) = from.frames.try_recv() {
                packet
            } else {
                break;
            };
            assert!(b.hear(to.number, packet).is_some());
        }
        assert!(!a.ended());
    }

    fn names(hub: &Hub) -> Vec<String> {
        let mut names: Vec<String> = hub.lock().shown.iter().map(|v| v.name.clone()).collect();
        names.sort();
        names
    }

    fn ears(hub: &Hub) -> std::sync::mpsc::Receiver<serde_json::Value> {
        let (sender, receiver) = std::sync::mpsc::channel();
        hub.listen(Channel::new(move |value| {
            let _ = sender.send(value.deserialize().unwrap());
            Ok(())
        }));
        receiver
    }

    fn heard(ears: &std::sync::mpsc::Receiver<serde_json::Value>) -> Vec<serde_json::Value> {
        ears.try_iter().filter_map(|v| v.get("audio").cloned()).collect()
    }

    #[test]
    fn voices_pass_through_the_middle_friend() {
        let (a, b, c) = (Hub::new(), Hub::new(), Hub::new());
        let (at_a, at_b, at_c) = (ears(&a), ears(&b), ears(&c));
        let mut ab = a.join("b", "Boris", true).unwrap();
        let mut ba = b.join("a", "Anna", true).unwrap();
        wire(&a, &mut ab, &b, &ba);
        wire(&b, &mut ba, &a, &ab);
        assert!(b.expect("a", "Anna").is_err());
        let _waiting = b.expect("c", "Clara").unwrap();
        assert!(b.expect("c", "Clara").is_err());
        let mut bc = b.join("c", "Clara", true).unwrap();
        let mut cb = c.join("b", "Boris", true).unwrap();
        wire(&b, &mut bc, &c, &cb);
        wire(&c, &mut cb, &b, &bc);
        wire(&b, &mut ba, &a, &ab);
        assert_eq!(names(&a), ["Boris", "Clara"]);
        assert_eq!(names(&b), ["Anna", "Clara"]);
        assert_eq!(names(&c), ["Anna", "Boris"]);

        a.speak(vec![7, 7]);
        wire(&a, &mut ab, &b, &ba);
        wire(&b, &mut bc, &c, &cb);
        let said = serde_json::json!([a.me, [7, 7]]);
        assert_eq!(heard(&at_b), std::slice::from_ref(&said));
        assert_eq!(heard(&at_c), [said]);
        assert!(heard(&at_a).is_empty());

        assert!(b.hear(ba.number, spoken(12345, &[1])).is_some());
        assert!(heard(&at_b).is_empty());
        assert!(b.hear(ba.number, vec![ROSTER, b'{']).is_none());

        b.cut("a");
        wire(&b, &mut bc, &c, &cb);
        assert_eq!(names(&c), ["Boris"]);
        b.leave(bc.number);
        assert!(b.idle());
        b.close();
        b.close();
        assert_eq!(at_b.try_iter().filter(|v| v == "end").count(), 1);
        assert!(b.join("a", "Anna", true).is_none());
    }

    #[test]
    fn crowd_and_old_launchers_are_limited() {
        let hub = Hub::new();
        assert!(hub.expect("x", "X").is_err());
        let first = hub.join("0", "F0", true).unwrap();
        let mut others: Vec<Member> = (0..20).map(|id| Member { id: id + 10, name: format!("G{id}") }).collect();
        others.push(Member { id: 99, name: "плохой\nник".into() });
        let mut packet = vec![ROSTER];
        packet.extend(serde_json::to_vec(&Roster { me: 5, others }).unwrap());
        assert!(hub.hear(first.number, packet).is_some());
        assert_eq!(hub.lock().size(), MAX);
        assert_eq!(hub.expect("1", "F1").unwrap_err(), FULL);

        let hub = Hub::new();
        let mut old = hub.join("0", "F0", false).unwrap();
        hub.speak(vec![1, 2]);
        assert_eq!(old.frames.try_recv().unwrap(), [1, 2]);
        assert!(old.roster.borrow().is_empty());
        assert_eq!(hub.expect("1", "F1").unwrap_err(), OLD);
    }
}
