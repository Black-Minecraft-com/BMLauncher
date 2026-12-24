use std::path::Path;

use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct GpuInfo {
    pub name: String,
    pub memory_mb: u64,
    pub fast: bool,
    pub saver: bool,
}

pub fn list() -> Vec<GpuInfo> {
    adapters::list()
}

pub fn launch_env() -> Vec<(String, String)> {
    adapters::launch_env()
}

pub struct GpuPreference;

impl GpuPreference {
    pub fn before_launch(java_executable: &str, enabled: bool) {
        if enabled {
            platform::prefer_high_performance(Path::new(java_executable));
        } else {
            platform::forget_all();
        }
    }

    pub fn on_settings_saved(enabled: bool) {
        if !enabled {
            platform::forget_all();
        }
    }
}

#[cfg(windows)]
mod platform {
    use std::collections::BTreeSet;
    use std::ffi::OsStr;
    use std::os::windows::ffi::OsStrExt;
    use std::path::{Path, PathBuf};
    use std::sync::Mutex;

    use windows_sys::Win32::Foundation::ERROR_SUCCESS;
    use windows_sys::Win32::System::Registry::{
        RegDeleteKeyValueW, RegGetValueW, RegSetKeyValueW, HKEY_CURRENT_USER, REG_SZ, RRF_RT_REG_SZ,
    };

    use crate::launcher::paths;

    const KEY: &str = "Software\\Microsoft\\DirectX\\UserGpuPreferences";
    const HIGH_PERFORMANCE: &str = "GpuPreference=2;";

    static LOCK: Mutex<()> = Mutex::new(());

    fn wide(s: &str) -> Vec<u16> {
        OsStr::new(s).encode_wide().chain(std::iter::once(0)).collect()
    }

    fn ledger_path() -> Option<PathBuf> {
        paths::launcher_settings_dir().ok().map(|d| d.join("gpu_preferences.json"))
    }

    fn read_ledger() -> BTreeSet<String> {
        ledger_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| serde_json::from_str(&raw).ok())
            .unwrap_or_default()
    }

    fn write_ledger(set: &BTreeSet<String>) {
        let Some(p) = ledger_path() else {
            return;
        };
        if set.is_empty() {
            let _ = std::fs::remove_file(p);
            return;
        }
        if let Ok(body) = serde_json::to_vec_pretty(set) {
            let _ = std::fs::write(p, body);
        }
    }

    fn read_value(name: &str) -> Option<String> {
        let key = wide(KEY);
        let value = wide(name);
        let mut buf = vec![0u16; 256];
        let mut size = (buf.len() * 2) as u32;
        let rc = unsafe {
            RegGetValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                value.as_ptr(),
                RRF_RT_REG_SZ,
                std::ptr::null_mut(),
                buf.as_mut_ptr().cast(),
                &mut size,
            )
        };
        if rc != ERROR_SUCCESS {
            return None;
        }
        let len = (size as usize / 2).min(buf.len());
        let text = String::from_utf16_lossy(&buf[..len]);
        Some(text.trim_end_matches('\0').to_string())
    }

    fn write_value(name: &str, data: &str) -> bool {
        let key = wide(KEY);
        let value = wide(name);
        let body = wide(data);
        let rc = unsafe {
            RegSetKeyValueW(
                HKEY_CURRENT_USER,
                key.as_ptr(),
                value.as_ptr(),
                REG_SZ,
                body.as_ptr().cast(),
                (body.len() * 2) as u32,
            )
        };
        rc == ERROR_SUCCESS
    }

    fn delete_value(name: &str) {
        let key = wide(KEY);
        let value = wide(name);
        unsafe {
            RegDeleteKeyValueW(HKEY_CURRENT_USER, key.as_ptr(), value.as_ptr());
        }
    }

    fn executable_name(path: &Path) -> Option<String> {
        if !path.is_absolute() || !path.is_file() {
            return None;
        }
        let text = path.to_str()?.replace('/', "\\");
        let text = text.strip_prefix("\\\\?\\").map(str::to_string).unwrap_or(text);
        text.to_lowercase().ends_with(".exe").then_some(text)
    }

    pub fn prefer_high_performance(java: &Path) {
        let Some(name) = executable_name(java) else {
            return;
        };
        let _guard = LOCK.lock();
        let mut ledger = read_ledger();
        if read_value(&name).is_none() && write_value(&name, HIGH_PERFORMANCE) && ledger.insert(name) {
            write_ledger(&ledger);
        }
    }

    pub fn forget_all() {
        let _guard = LOCK.lock();
        let ledger = read_ledger();
        if ledger.is_empty() {
            return;
        }
        for name in &ledger {
            if read_value(name).as_deref() == Some(HIGH_PERFORMANCE) {
                delete_value(name);
            }
        }
        write_ledger(&BTreeSet::new());
    }
}

#[cfg(windows)]
mod adapters {
    use windows::Win32::Graphics::Dxgi::{
        CreateDXGIFactory1, IDXGIAdapter1, IDXGIFactory6, DXGI_ADAPTER_FLAG_SOFTWARE, DXGI_GPU_PREFERENCE, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE,
        DXGI_GPU_PREFERENCE_MINIMUM_POWER,
    };

    use super::GpuInfo;

    const MAX_ADAPTERS: u32 = 16;
    const BYTES_IN_MB: u64 = 1024 * 1024;

    struct Found {
        luid: (u32, i32),
        name: String,
        memory_mb: u64,
    }

    fn ordered(factory: &IDXGIFactory6, preference: DXGI_GPU_PREFERENCE) -> Vec<Found> {
        let mut out = Vec::new();
        for i in 0..MAX_ADAPTERS {
            let Ok(adapter) = (unsafe { factory.EnumAdapterByGpuPreference::<IDXGIAdapter1>(i, preference) }) else {
                break;
            };
            let Ok(desc) = (unsafe { adapter.GetDesc1() }) else {
                continue;
            };
            if desc.Flags & DXGI_ADAPTER_FLAG_SOFTWARE.0 as u32 != 0 {
                continue;
            }
            let len = desc.Description.iter().position(|c| *c == 0).unwrap_or(desc.Description.len());
            out.push(Found {
                luid: (desc.AdapterLuid.LowPart, desc.AdapterLuid.HighPart),
                name: String::from_utf16_lossy(&desc.Description[..len]).trim().to_string(),
                memory_mb: desc.DedicatedVideoMemory as u64 / BYTES_IN_MB,
            });
        }
        out
    }

    pub fn launch_env() -> Vec<(String, String)> {
        Vec::new()
    }

    pub fn list() -> Vec<GpuInfo> {
        let Ok(factory) = (unsafe { CreateDXGIFactory1::<IDXGIFactory6>() }) else {
            return Vec::new();
        };
        let fast = ordered(&factory, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE);
        let saver = ordered(&factory, DXGI_GPU_PREFERENCE_MINIMUM_POWER);
        let two = fast.len() > 1;
        let fast_luid = fast.first().map(|f| f.luid);
        let saver_luid = saver.first().map(|f| f.luid);
        let mut seen = Vec::new();
        fast.into_iter()
            .filter(|f| {
                let fresh = !seen.contains(&f.luid);
                seen.push(f.luid);
                fresh
            })
            .map(|f| GpuInfo {
                fast: two && Some(f.luid) == fast_luid,
                saver: two && Some(f.luid) == saver_luid,
                name: f.name,
                memory_mb: f.memory_mb,
            })
            .collect()
    }
}

#[cfg(target_os = "linux")]
mod adapters {
    use std::path::Path;

    use super::sysfs;
    use super::GpuInfo;

    fn nvidia_vram() -> Vec<(String, u64)> {
        let Ok(out) = std::process::Command::new("nvidia-smi")
            .args(["--query-gpu=pci.bus_id,memory.total", "--format=csv,noheader,nounits"])
            .output()
        else {
            return Vec::new();
        };
        sysfs::parse_nvidia_smi(&String::from_utf8_lossy(&out.stdout))
    }

    pub fn list() -> Vec<GpuInfo> {
        let mut cards = sysfs::cards(Path::new(sysfs::DRM));
        if cards.iter().any(|c| c.vendor == sysfs::NVIDIA && c.vram_mb == 0) {
            sysfs::fill_vram(&mut cards, &nvidia_vram());
        }
        sysfs::infos(&cards)
    }

    pub fn launch_env() -> Vec<(String, String)> {
        sysfs::offload_env(&sysfs::cards(Path::new(sysfs::DRM)))
    }
}

#[cfg(not(any(windows, target_os = "linux")))]
mod adapters {
    pub fn list() -> Vec<super::GpuInfo> {
        Vec::new()
    }

    pub fn launch_env() -> Vec<(String, String)> {
        Vec::new()
    }
}

#[cfg(any(target_os = "linux", test))]
#[cfg_attr(not(target_os = "linux"), allow(dead_code))]
mod sysfs {
    use std::fs;
    use std::path::Path;

    use super::GpuInfo;

    pub const DRM: &str = "/sys/class/drm";
    const PCI_IDS: [&str; 3] = ["/usr/share/hwdata/pci.ids", "/usr/share/misc/pci.ids", "/usr/share/pci.ids"];
    pub const NVIDIA: u16 = 0x10de;
    const AMD: u16 = 0x1002;
    const INTEL: u16 = 0x8086;
    const BYTES_IN_MB: u64 = 1024 * 1024;

    #[derive(Debug, Clone, PartialEq)]
    pub struct Card {
        pub vendor: u16,
        pub device: u16,
        pub boot: bool,
        pub vram_mb: u64,
        pub slot: String,
        pub driver: String,
    }

    fn hex(path: &Path) -> Option<u16> {
        let raw = fs::read_to_string(path).ok()?;
        u16::from_str_radix(raw.trim().trim_start_matches("0x"), 16).ok()
    }

    fn link_name(path: &Path) -> String {
        fs::read_link(path)
            .ok()
            .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
            .unwrap_or_default()
    }

    pub fn cards(root: &Path) -> Vec<Card> {
        let Ok(entries) = fs::read_dir(root) else {
            return Vec::new();
        };
        let mut names: Vec<String> = entries
            .flatten()
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .filter(|n| n.strip_prefix("card").is_some_and(|rest| !rest.is_empty() && rest.chars().all(|c| c.is_ascii_digit())))
            .collect();
        names.sort();
        let mut out: Vec<Card> = Vec::new();
        for name in names {
            let dev = root.join(&name).join("device");
            let (Some(vendor), Some(device)) = (hex(&dev.join("vendor")), hex(&dev.join("device"))) else {
                continue;
            };
            let slot = fs::canonicalize(&dev)
                .ok()
                .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                .filter(|s| s.contains(':'))
                .unwrap_or_else(|| name.clone());
            if out.iter().any(|c| c.slot == slot) {
                continue;
            }
            let vram = fs::read_to_string(dev.join("mem_info_vram_total")).ok().and_then(|v| v.trim().parse::<u64>().ok()).unwrap_or(0);
            out.push(Card {
                vendor,
                device,
                boot: fs::read_to_string(dev.join("boot_vga")).is_ok_and(|v| v.trim() == "1"),
                vram_mb: vram / BYTES_IN_MB,
                slot,
                driver: link_name(&dev.join("driver")),
            });
        }
        out
    }

    pub fn parse_nvidia_smi(text: &str) -> Vec<(String, u64)> {
        text.lines()
            .filter_map(|line| {
                let (bus, mb) = line.split_once(',')?;
                let bus = bus.trim().to_lowercase();
                let bus = bus.get(bus.len().checked_sub(12)?..)?.to_string();
                Some((bus, mb.trim().parse().ok()?))
            })
            .collect()
    }

    pub fn fill_vram(cards: &mut [Card], known: &[(String, u64)]) {
        for card in cards.iter_mut().filter(|c| c.vram_mb == 0) {
            if let Some((_, mb)) = known.iter().find(|(bus, _)| card.slot.to_lowercase().ends_with(bus.as_str())) {
                card.vram_mb = *mb;
            }
        }
    }

    fn vendor_name(vendor: u16) -> Option<&'static str> {
        match vendor {
            NVIDIA => Some("NVIDIA"),
            AMD => Some("AMD"),
            INTEL => Some("Intel"),
            _ => None,
        }
    }

    pub fn pci_lookup(text: &str, vendor: u16, device: u16) -> Option<String> {
        let vendor_tag = format!("{vendor:04x} ");
        let device_tag = format!("\t{device:04x} ");
        let mut inside = false;
        for line in text.lines() {
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            if !line.starts_with('\t') {
                if inside {
                    return None;
                }
                inside = line.starts_with(&vendor_tag);
                continue;
            }
            if !inside || line.starts_with("\t\t") {
                continue;
            }
            if let Some(name) = line.strip_prefix(&device_tag) {
                let name = name.trim();
                let short = name
                    .find('[')
                    .and_then(|a| name[a + 1..].find(']').map(|b| &name[a + 1..a + 1 + b]))
                    .unwrap_or(name);
                return Some(short.trim().to_string());
            }
        }
        None
    }

    fn name_with(card: &Card, model: Option<String>) -> String {
        let brand = vendor_name(card.vendor).map(str::to_string).unwrap_or_else(|| format!("{:04x}", card.vendor));
        match model {
            Some(m) if m.to_lowercase().starts_with(&brand.to_lowercase()) => m,
            Some(m) => format!("{brand} {m}"),
            None => format!("{brand} {:04x}", card.device),
        }
    }

    fn name_of(card: &Card) -> String {
        let model = PCI_IDS.iter().find_map(|p| fs::read_to_string(p).ok().and_then(|t| pci_lookup(&t, card.vendor, card.device)));
        name_with(card, model)
    }

    pub fn fast_index(cards: &[Card]) -> Option<usize> {
        if cards.len() < 2 {
            return None;
        }
        (0..cards.len()).max_by_key(|&i| (!cards[i].boot, cards[i].vendor != INTEL, cards[i].vram_mb))
    }

    fn saver_index(cards: &[Card], fast: usize) -> Option<usize> {
        cards.iter().position(|c| c.boot).filter(|&i| i != fast).or_else(|| (0..cards.len()).find(|&i| i != fast))
    }

    fn infos_named(cards: &[Card], name: impl Fn(&Card) -> String) -> Vec<GpuInfo> {
        let fast = fast_index(cards);
        let saver = fast.and_then(|f| saver_index(cards, f));
        cards
            .iter()
            .enumerate()
            .map(|(i, c)| GpuInfo {
                name: name(c),
                memory_mb: c.vram_mb,
                fast: Some(i) == fast,
                saver: Some(i) == saver,
            })
            .collect()
    }

    pub fn infos(cards: &[Card]) -> Vec<GpuInfo> {
        infos_named(cards, name_of)
    }

    pub fn offload_env(cards: &[Card]) -> Vec<(String, String)> {
        let Some(card) = fast_index(cards).map(|i| &cards[i]) else {
            return Vec::new();
        };
        if card.boot {
            return Vec::new();
        }
        if card.vendor == NVIDIA && card.driver == "nvidia" {
            return vec![
                ("__NV_PRIME_RENDER_OFFLOAD".into(), "1".into()),
                ("__GLX_VENDOR_LIBRARY_NAME".into(), "nvidia".into()),
                ("__VK_LAYER_NV_optimus".into(), "NVIDIA_only".into()),
            ];
        }
        vec![("DRI_PRIME".into(), format!("pci-{}", card.slot.replace([':', '.'], "_")))]
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        fn card(vendor: u16, boot: bool, driver: &str, slot: &str) -> Card {
            Card { vendor, device: 0x1234, boot, vram_mb: 0, slot: slot.into(), driver: driver.into() }
        }

        #[test]
        fn names_come_from_pci_ids_brackets() {
            let ids = "# c\n10de  NVIDIA Corporation\n\t2803  AD106 [GeForce RTX 4060 Ti]\n\t\t1043 8870  sub\n8086  Intel Corporation\n\t46a6  Alder Lake-P GT2 [Iris Xe Graphics]\n\t46a8  Plain Name\n";
            assert_eq!(pci_lookup(ids, 0x10de, 0x2803).as_deref(), Some("GeForce RTX 4060 Ti"));
            assert_eq!(pci_lookup(ids, 0x8086, 0x46a6).as_deref(), Some("Iris Xe Graphics"));
            assert_eq!(pci_lookup(ids, 0x8086, 0x46a8).as_deref(), Some("Plain Name"));
            assert_eq!(pci_lookup(ids, 0x10de, 0x46a6), None);
            let c = card(NVIDIA, false, "nvidia", "x");
            assert_eq!(name_with(&c, Some("GeForce RTX 4060 Ti".into())), "NVIDIA GeForce RTX 4060 Ti");
            assert_eq!(name_with(&card(INTEL, true, "i915", "y"), None), "Intel 1234");
        }

        #[test]
        fn laptop_with_intel_and_nvidia_offloads_to_nvidia() {
            let cards = vec![card(INTEL, true, "i915", "0000:00:02.0"), card(NVIDIA, false, "nvidia", "0000:01:00.0")];
            let list = infos_named(&cards, |c| format!("{:04x}", c.vendor));
            assert!(list[1].fast && list[0].saver);
            assert!(offload_env(&cards).iter().any(|(k, v)| k == "__NV_PRIME_RENDER_OFFLOAD" && v == "1"));
        }

        #[test]
        fn amd_or_nouveau_uses_dri_prime_with_slot() {
            let cards = vec![card(INTEL, true, "i915", "0000:00:02.0"), card(AMD, false, "amdgpu", "0000:03:00.0")];
            assert_eq!(offload_env(&cards), vec![("DRI_PRIME".to_string(), "pci-0000_03_00_0".to_string())]);
            let nouveau = vec![card(INTEL, true, "i915", "0000:00:02.0"), card(NVIDIA, false, "nouveau", "0000:01:00.0")];
            assert_eq!(offload_env(&nouveau)[0].0, "DRI_PRIME");
        }

        #[test]
        fn test_laptop_amd_vega_and_gtx_1050() {
            let ids = "1002  Advanced Micro Devices, Inc. [AMD/ATI]\n\t15d8  Picasso/Raven 2 [Radeon Vega Series / Radeon Vega Mobile Series]\n10de  NVIDIA Corporation\n\t1c92  GP107M [GeForce GTX 1050 Mobile]\n8086  Intel Corporation\n\t15d8  Ethernet Connection (4) I219-V\n";
            let amd = Card { vendor: AMD, device: 0x15d8, boot: true, vram_mb: 2048, slot: "0000:05:00.0".into(), driver: "amdgpu".into() };
            let mut nv = Card { vendor: NVIDIA, device: 0x1c92, boot: false, vram_mb: 0, slot: "0000:01:00.0".into(), driver: "nvidia".into() };
            assert_eq!(name_with(&amd, pci_lookup(ids, AMD, 0x15d8)), "AMD Radeon Vega Series / Radeon Vega Mobile Series");
            assert_eq!(name_with(&nv, pci_lookup(ids, NVIDIA, 0x1c92)), "NVIDIA GeForce GTX 1050 Mobile");
            let smi = parse_nvidia_smi("00000000:01:00.0, 4096\n");
            fill_vram(std::slice::from_mut(&mut nv), &smi);
            assert_eq!(nv.vram_mb, 4096);
            let cards = vec![amd, nv];
            let list = infos_named(&cards, |c| format!("{:04x}", c.vendor));
            assert!(list[1].fast && list[0].saver);
            assert_eq!(offload_env(&cards)[1], ("__GLX_VENDOR_LIBRARY_NAME".to_string(), "nvidia".to_string()));
        }

        #[test]
        fn single_card_changes_nothing() {
            let cards = vec![card(NVIDIA, true, "nvidia", "0000:01:00.0")];
            assert!(offload_env(&cards).is_empty());
            let list = infos_named(&cards, |_| "x".into());
            assert!(!list[0].fast && !list[0].saver);
        }

        #[test]
        fn reads_cards_from_sysfs_layout() {
            let root = std::env::temp_dir().join(format!("bm-drm-{}", std::process::id()));
            let _ = fs::remove_dir_all(&root);
            for (name, vendor, boot) in [("card0", "0x8086", "1"), ("card1", "0x10de", "0"), ("card1-HDMI-A-1", "0x10de", "0")] {
                let dev = root.join(name).join("device");
                fs::create_dir_all(&dev).unwrap();
                fs::write(dev.join("vendor"), vendor).unwrap();
                fs::write(dev.join("device"), "0x2803").unwrap();
                fs::write(dev.join("boot_vga"), boot).unwrap();
            }
            let found = cards(&root);
            let _ = fs::remove_dir_all(&root);
            assert_eq!(found.len(), 2);
            assert!(found[0].boot && found[1].vendor == NVIDIA);
        }
    }
}

#[cfg(not(windows))]
mod platform {
    use std::path::Path;

    pub fn prefer_high_performance(_java: &Path) {}

    pub fn forget_all() {}
}

#[cfg(test)]
mod tests {
    #[test]
    fn gpus_have_names_and_one_fast_at_most() {
        let gpus = super::list();
        println!("{gpus:?}");
        assert!(gpus.iter().all(|g| !g.name.is_empty()));
        assert!(gpus.iter().filter(|g| g.fast).count() <= 1);
        assert!(gpus.iter().filter(|g| g.saver).count() <= 1);
    }
}
