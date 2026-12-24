use std::time::{Duration, Instant};

use super::{UNIT, online};
use crate::launcher::jobs::{self, Kind, Trouble};
use crate::launcher::launcher_log;

const LONGEST: u32 = 30;
const ASKED_MAX: u32 = 120;
const ROUNDS: u32 = 8;
const QUICK_ROUNDS: u32 = 3;
const LAUNCH_PATIENCE: u32 = 45;
const ASK_ONLINE_FROM: u32 = 3;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Stand {
    Last,
    Launch,
    Quick,
    Once,
}

pub(super) struct Fight {
    host: String,
    stand: Stand,
    strikes: u32,
    since: Option<Instant>,
}

fn pause_after(strikes: u32) -> Duration {
    UNIT * (1u32 << strikes.saturating_sub(1).min(5)).min(LONGEST)
}

impl Fight {
    pub(super) fn over(host: String) -> Self {
        let stand = match jobs::current() {
            None => Stand::Quick,
            Some(j) if j.gave_up_on(&host) => Stand::Once,
            Some(j) if j.is(Kind::Launch) => Stand::Launch,
            Some(_) => Stand::Last,
        };
        Self::new(host, stand)
    }

    pub(super) fn new(host: String, stand: Stand) -> Self {
        Self { host, stand, strikes: 0, since: None }
    }

    pub(super) fn moved(&mut self) {
        self.strikes = 0;
        self.since = None;
    }

    pub(super) fn next(&mut self, trouble: Trouble, online: bool, asked: Option<Duration>) -> Option<Duration> {
        self.strikes += 1;
        let since = *self.since.get_or_insert_with(Instant::now);
        let offline = trouble == Trouble::Network && !online;
        let over = match self.stand {
            Stand::Once => true,
            Stand::Quick => self.strikes >= QUICK_ROUNDS,
            Stand::Launch => since.elapsed() >= UNIT * LAUNCH_PATIENCE || (!offline && self.strikes >= ROUNDS),
            Stand::Last => !offline && self.strikes >= ROUNDS,
        };
        (!over).then(|| pause_after(self.strikes).max(asked.unwrap_or_default()).min(UNIT * ASKED_MAX))
    }

    pub(super) async fn wait(&mut self, trouble: Trouble, asked: Option<Duration>, why: &str) -> Result<bool, String> {
        let ask = trouble == Trouble::Network && self.stand != Stand::Once && self.strikes + 1 >= ASK_ONLINE_FROM;
        let online = !ask || jobs::or_cancel(online::check()).await?;
        let job = jobs::current();
        let Some(pause) = self.next(trouble, online, asked) else {
            if let Some(j) = &job {
                j.give_up_on(&self.host);
            }
            return Ok(false);
        };
        let pause = pause.mul_f32(0.85 + rand::random::<f32>() * 0.3);
        launcher_log::append_line(&format!("Связь: {} — попытка {}, жду {:.1} с: {why}", self.host, self.strikes, pause.as_secs_f32()));
        let Some(job) = job else {
            tokio::time::sleep(pause).await;
            return Ok(true);
        };
        job.trouble(if online { trouble } else { Trouble::Offline }, self.strikes, pause);
        jobs::nap(pause).await?;
        Ok(true)
    }
}
