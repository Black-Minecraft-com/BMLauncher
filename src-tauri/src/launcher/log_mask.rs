use std::net::{Ipv4Addr, Ipv6Addr};
use std::sync::LazyLock;

use regex::{Captures, Match, Regex};

const IP: &str = "<IP>";
const TOKEN: &str = "<TOKEN>";
const EMAIL: &str = "<EMAIL>";

static CREDENTIALS: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"://[^\s/@:]+:[^\s/@]+@").unwrap());
static JWT: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\beyJ[A-Za-z0-9_-]{8,}(?:\.[A-Za-z0-9_-]+)+").unwrap());
static NAMED_TOKEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r#"(?i)(\bbearer\s+|\b(?:access|refresh|id|client)_?token["']?\s*[:=]\s*["']?)([A-Za-z0-9_.~+/-]{16,}=*)"#).unwrap()
});
static MAIL: LazyLock<Regex> =
    LazyLock::new(|| Regex::new(r"\b[A-Za-z0-9._%+-]+@([A-Za-z0-9-]+)(?:\.[A-Za-z0-9-]+)*\.([A-Za-z]{2,})\b").unwrap());
static V4: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9]+(?:\.[0-9]+){3,}").unwrap());
static V6: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"[0-9A-Fa-f]*:[0-9A-Fa-f:]*:[0-9A-Fa-f]*").unwrap());

pub fn mask(text: &str) -> String {
    let out = CREDENTIALS.replace_all(text, "://<LOGIN>@");
    let out = JWT.replace_all(&out, TOKEN);
    let out = NAMED_TOKEN.replace_all(&out, format!("${{1}}{TOKEN}"));
    let out = MAIL.replace_all(&out, |c: &Captures| if is_mail(c) { EMAIL.to_string() } else { c[0].to_string() });
    let out = replace_found(&V6, &out, masked_v6);
    replace_found(&V4, &out, masked_v4)
}

fn replace_found(re: &Regex, text: &str, with: fn(&str, &Match) -> Option<String>) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = 0;
    for m in re.find_iter(text) {
        let Some(new) = with(text, &m) else { continue };
        out.push_str(&text[last..m.start()]);
        out.push_str(&new);
        last = m.end();
    }
    out.push_str(&text[last..]);
    out
}

fn is_mail(c: &Captures) -> bool {
    let numeric_host = c[1].chars().all(|ch| ch.is_ascii_digit());
    let file = ["jar", "json", "class", "zip", "toml"].contains(&c[2].to_ascii_lowercase().as_str());
    !numeric_host && !file
}

fn masked_v4(text: &str, m: &Match) -> Option<String> {
    let ip: Ipv4Addr = m.as_str().parse().ok()?;
    if ip.is_loopback() || ip.is_unspecified() || ip.is_private() || ip.is_link_local() {
        return None;
    }
    let before = &text[..m.start()];
    let after = &text[m.end()..];
    let prev = before.chars().next_back();
    let mut rest = after.chars();
    let next = rest.next();
    let second = rest.next();
    if prev.is_some_and(|c| c.is_alphanumeric() || matches!(c, '_' | '-' | '.' | '@' | '+')) {
        return None;
    }
    let glued = match next {
        Some('.') | Some('-') => second.is_some_and(char::is_alphanumeric),
        Some(c) => c.is_alphanumeric() || matches!(c, '_' | '+'),
        None => false,
    };
    if glued {
        return None;
    }
    if next == Some(':') && second.is_some_and(|c| c.is_ascii_digit()) {
        return Some(IP.into());
    }
    let in_path = matches!(prev, Some('/' | '\\')) && matches!(next, Some('/' | '\\')) && !before.ends_with("://");
    if in_path || is_version(before) {
        return None;
    }
    Some(IP.into())
}

fn is_version(before: &str) -> bool {
    let line = before.rsplit('\n').next().unwrap_or("");
    let lead = line.trim_start();
    if lead.starts_with("- ") || lead.starts_with("|-") || lead.starts_with("\\-") || line.trim_end().ends_with('|') {
        return true;
    }
    let word = line.trim_end_matches([' ', ':', '=', '"', '\'']).rsplit(|c: char| !c.is_alphanumeric()).next().unwrap_or("");
    let word = word.to_ascii_lowercase();
    word.ends_with("version") || matches!(word.as_str(), "vm" | "ver" | "java" | "build")
}

fn masked_v6(text: &str, m: &Match) -> Option<String> {
    let prev = text[..m.start()].chars().next_back();
    let next = text[m.end()..].chars().next();
    if prev.is_some_and(|c| c.is_alphanumeric() || c == '_') || next.is_some_and(|c| c.is_alphanumeric() || c == '_') {
        return None;
    }
    let found = m.as_str();
    let (address, tail) = match found.strip_suffix(':') {
        Some(cut) if !cut.ends_with(':') => (cut, ":".to_string()),
        _ => match found.rsplit_once(':') {
            Some((host, port)) if found.split(':').count() == 9 && !found.contains("::") => (host, format!(":{port}")),
            _ => (found, String::new()),
        },
    };
    let ip: Ipv6Addr = address.parse().ok()?;
    let groups = address.split(':').filter(|g| !g.is_empty()).count();
    let real = groups >= 3 || address.split(':').next().is_some_and(|g| g.len() == 4 && g.contains(|c: char| c.is_ascii_digit()));
    if ip.is_loopback() || ip.is_unspecified() || !real {
        return None;
    }
    Some(format!("{IP}{tail}"))
}

#[cfg(test)]
mod tests {
    use super::mask;

    fn same(text: &str) {
        assert_eq!(mask(text), text);
    }

    #[test]
    fn addresses_are_hidden_and_ports_stay() {
        assert_eq!(mask("Connecting to 93.184.216.34, 25565"), "Connecting to <IP>, 25565");
        assert_eq!(mask("Steve[/93.184.216.34:50123] logged in"), "Steve[/<IP>:50123] logged in");
        assert_eq!(mask("play.example.com/93.184.216.34:25565"), "play.example.com/<IP>:25565");
        assert_eq!(mask("host [172.67.161.211, 104.21.58.163]"), "host [<IP>, <IP>]");
        assert_eq!(mask("http://93.184.216.34/map and 8.8.4.4."), "http://<IP>/map and <IP>.");
        assert_eq!(mask("[12:00:01] /[2a02:6b8:0:0:0:0:2:242]:25565"), "[12:00:01] /[<IP>]:25565");
        assert_eq!(mask("/2a02:6b8:0:0:0:0:2:242:25565 left"), "/<IP>:25565 left");
        assert_eq!(mask("from 2a02::1 and fe80::1ff:fe23:4567:890a%eth0"), "from <IP> and <IP>%eth0");
    }

    #[test]
    fn versions_times_and_local_addresses_stay() {
        same("[12:00:01] [main/INFO]: ModLauncher 10.0.9 starting: java version 21.0.13.1 by Eclipse");
        same("OpenJDK 64-Bit Server VM 21.0.13.1+2-LTS");
        same("\t- jei 19.21.0.247");
        same("\t|-- fabric-foo 1.2.3.4");
        same("jei-1.20.1-forge-15.2.0.27.jar |Just Enough Items |jei |15.2.0.27 |DONE");
        same("libraries/com/foo/1.2.3.4/foo-1.2.3.4.jar");
        same("sessionHost='http://127.0.0.1:58516/https, ::1, 0.0.0.0:25565");
        same("std::vector a::b Foo::bar 12:00:01: done, OS 10.0.26300.1");
        same("TRANSFORMER/minecraft@1.20.1/net.minecraft.client cpw.mods@2.1.10 Object@1a2b3c");
    }

    #[test]
    fn home_network_stays_but_its_neighbours_do_not() {
        same("192.168.0.55:25565 10.0.0.2 172.16.0.1 172.31.255.1 169.254.10.1");
        assert_eq!(mask("192.167.0.1 192.169.0.1 172.32.0.1 11.0.0.1 26.10.20.30"), "<IP> <IP> <IP> <IP> <IP>");
    }

    #[test]
    fn mails_and_tokens_are_hidden() {
        assert_eq!(mask("login steve.block@example.com ok"), "login <EMAIL> ok");
        assert_eq!(mask("proxy http://steve:secret@proxy.example.com:8080"), "proxy http://<LOGIN>@proxy.example.com:8080");
        assert_eq!(mask("Authorization: Bearer abcdefghijklmnop1234"), "Authorization: Bearer <TOKEN>");
        assert_eq!(mask("{\"accessToken\":\"abcdefghijklmnop1234\"}"), "{\"accessToken\":\"<TOKEN>\"}");
        assert_eq!(mask("jwt eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.abc_-1 end"), "jwt <TOKEN> end");
    }
}
