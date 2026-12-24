use std::collections::HashSet;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Link {
    pub local: u16,
    pub remote: u16,
}

#[cfg(windows)]
pub fn of(pid: u32) -> Option<HashSet<Link>> {
    use windows_sys::Win32::NetworkManagement::IpHelper::{
        GetExtendedTcpTable, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID, MIB_TCP_STATE_ESTAB, TCP_TABLE_OWNER_PID_CONNECTIONS,
    };
    use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6};

    fn table(family: u16) -> Option<Vec<u32>> {
        let mut size = 0u32;
        for _ in 0..6 {
            let mut buf = vec![0u32; size as usize / 4 + 1];
            let code = unsafe {
                GetExtendedTcpTable(buf.as_mut_ptr().cast(), &mut size, 0, family as u32, TCP_TABLE_OWNER_PID_CONNECTIONS, 0)
            };
            match code {
                0 => return Some(buf),
                122 => size += 4096,
                _ => return None,
            }
        }
        None
    }

    fn rows<T: Copy>(buf: &[u32]) -> Vec<T> {
        let room = buf.len().saturating_sub(1) * 4 / std::mem::size_of::<T>();
        let count = (buf.first().copied().unwrap_or(0) as usize).min(room);
        (0..count)
            .map(|i| unsafe { std::ptr::read_unaligned(buf.as_ptr().add(1).cast::<T>().add(i)) })
            .collect()
    }

    let port = |raw: u32| u16::from_be(raw as u16);
    let established = MIB_TCP_STATE_ESTAB as u32;
    let mut out = HashSet::new();
    for r in rows::<MIB_TCPROW_OWNER_PID>(&table(AF_INET)?) {
        if r.dwOwningPid == pid && r.dwState == established {
            out.insert(Link { local: port(r.dwLocalPort), remote: port(r.dwRemotePort) });
        }
    }
    for r in rows::<MIB_TCP6ROW_OWNER_PID>(&table(AF_INET6).unwrap_or_default()) {
        if r.dwOwningPid == pid && r.dwState == established {
            out.insert(Link { local: port(r.dwLocalPort), remote: port(r.dwRemotePort) });
        }
    }
    Some(out)
}

#[cfg(target_os = "linux")]
pub fn of(pid: u32) -> Option<HashSet<Link>> {
    let sockets: HashSet<String> = std::fs::read_dir(format!("/proc/{pid}/fd"))
        .ok()?
        .flatten()
        .filter_map(|fd| std::fs::read_link(fd.path()).ok())
        .filter_map(|to| Some(to.to_str()?.strip_prefix("socket:[")?.strip_suffix(']')?.to_string()))
        .collect();
    let mut out = HashSet::new();
    for name in ["tcp", "tcp6"] {
        let text = std::fs::read_to_string(format!("/proc/{pid}/net/{name}")).unwrap_or_default();
        out.extend(from_proc(&text, &sockets));
    }
    Some(out)
}

#[cfg(target_os = "macos")]
pub fn of(pid: u32) -> Option<HashSet<Link>> {
    let out = std::process::Command::new("/usr/sbin/lsof")
        .args(["-nP", "-a", "-p", &pid.to_string(), "-iTCP", "-sTCP:ESTABLISHED", "-Fn"])
        .output()
        .ok()?;
    Some(from_lsof(&String::from_utf8_lossy(&out.stdout)))
}

#[cfg(any(target_os = "linux", test))]
fn from_proc(text: &str, sockets: &HashSet<String>) -> Vec<Link> {
    let port = |address: &str| u16::from_str_radix(address.rsplit_once(':')?.1, 16).ok();
    text.lines()
        .skip(1)
        .filter_map(|line| {
            let cols: Vec<&str> = line.split_whitespace().collect();
            if cols.get(3) != Some(&"01") || !sockets.contains(*cols.get(9)?) {
                return None;
            }
            Some(Link { local: port(cols[1])?, remote: port(cols[2])? })
        })
        .collect()
}

#[cfg(any(target_os = "macos", test))]
fn from_lsof(text: &str) -> HashSet<Link> {
    let port = |address: &str| address.rsplit_once(':')?.1.parse().ok();
    text.lines()
        .filter_map(|line| {
            let (local, remote) = line.strip_prefix('n')?.split_once("->")?;
            Some(Link { local: port(local)?, remote: port(remote)? })
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sees_its_own_connection_appear_and_go() {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        let here = || of(std::process::id()).unwrap().iter().any(|l| l.remote == port);
        assert!(!here());
        let client = std::net::TcpStream::connect(("127.0.0.1", port)).unwrap();
        let accepted = server.accept().unwrap();
        assert!(here());
        drop(client);
        drop(accepted);
        assert!(!here());
    }

    #[test]
    fn reads_linux_and_mac_listings() {
        let proc = "  sl  local_address rem_address   st tx_queue rx_queue tr tm->when retrnsmt   uid  timeout inode\n   0: 0100007F:C001 0100007F:63DD 01 00000000:00000000 00:00000000 00000000  1000        0 777 1 0 20 4 30 10 -1\n   1: 0100007F:C002 0100007F:63DD 01 00000000:00000000 00:00000000 00000000  1000        0 888 1 0 20 4 30 10 -1\n   2: 0100007F:C003 0100007F:63DD 06 00000000:00000000 00:00000000 00000000  1000        0 777 1 0 20 4 30 10 -1\n";
        assert_eq!(from_proc(proc, &HashSet::from(["777".to_string()])), vec![Link { local: 0xC001, remote: 25565 }]);
        let lsof = "p501\nf12\nn192.168.1.5:52011->203.0.113.7:25565\nf13\nn[::1]:52012->[::1]:443\n";
        assert_eq!(from_lsof(lsof), HashSet::from([Link { local: 52011, remote: 25565 }, Link { local: 52012, remote: 443 }]));
    }
}
