use reqwest::{RequestBuilder, Response};
use tauri::http;

use super::fight::{Fight, Stand};
use super::{asked_to_wait, host_of, online, shaky};
use crate::launcher::content::describe_error;
use crate::launcher::jobs::{self, Kind, Trouble};

const ROUNDS_ONLINE: u32 = 2;
const ROUNDS_BUSY: u32 = 4;

async fn whole(req: RequestBuilder) -> reqwest::Result<Response> {
    let resp = req.send().await?;
    let mut copy = http::Response::builder().status(resp.status());
    if let Some(headers) = copy.headers_mut() {
        *headers = resp.headers().clone();
        headers.remove(http::header::TRANSFER_ENCODING);
    }
    let body = resp.bytes().await?;
    Ok(Response::from(copy.body(body).unwrap_or_default()))
}

pub(crate) async fn send(req: RequestBuilder) -> Result<reqwest::Result<Response>, String> {
    let patient = jobs::current().is_some_and(|j| !j.is(Kind::Launch));
    let Some(first) = req.try_clone().filter(|_| patient) else { return jobs::or_cancel(whole(req)).await };
    let _net = jobs::loading();
    let host = first.build().map(|r| host_of(r.url().as_str())).unwrap_or_default();
    let mut fight = Fight::new(host, Stand::Last);
    let mut tries = 0;
    loop {
        jobs::unpaused().await?;
        let Some(copy) = req.try_clone() else { return jobs::or_cancel(whole(req)).await };
        let out = jobs::or_cancel(whole(copy)).await?;
        tries += 1;
        let (trouble, asked, why) = match &out {
            Ok(r) if shaky(r.status().as_u16()) && tries < ROUNDS_BUSY => {
                (Trouble::Server, asked_to_wait(r.headers()), format!("ответ {}", r.status().as_u16()))
            }
            Err(e) if tries < ROUNDS_ONLINE || !jobs::or_cancel(online::check()).await? => (Trouble::Network, None, describe_error(e)),
            _ => return Ok(out),
        };
        if !fight.wait(trouble, asked, &why).await? {
            return Ok(out);
        }
    }
}
