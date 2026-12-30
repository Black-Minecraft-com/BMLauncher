#[cfg(windows)]
pub fn wanted() -> Vec<String> {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};

    let mut count = 0u32;
    let mut size = 0u32;
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut size) } == 0 {
        return Vec::new();
    }
    let mut names = vec![0u16; size as usize];
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut size) } == 0 {
        return Vec::new();
    }
    names.split(|c| *c == 0).filter(|name| !name.is_empty()).map(String::from_utf16_lossy).collect()
}

#[cfg(target_os = "linux")]
pub fn wanted() -> Vec<String> {
    from_settings(|name| std::env::var(name).ok())
}

#[cfg(not(any(windows, target_os = "linux")))]
pub fn wanted() -> Vec<String> {
    Vec::new()
}

#[cfg(any(test, target_os = "linux"))]
fn from_settings(read: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let Some(main) = ["LC_ALL", "LC_MESSAGES", "LANG"].iter().find_map(|name| read(name).filter(|v| !v.is_empty())) else {
        return Vec::new();
    };
    let Some(main) = tag(&main) else {
        return Vec::new();
    };
    let listed = read("LANGUAGE").unwrap_or_default();
    let mut tags: Vec<String> = Vec::new();
    for found in listed.split(':').filter_map(tag).chain([main]) {
        if !tags.contains(&found) {
            tags.push(found);
        }
    }
    tags
}

#[cfg(any(test, target_os = "linux"))]
fn tag(locale: &str) -> Option<String> {
    let name = locale.split(['.', '@']).next()?.trim();
    if name.is_empty() || name == "C" || name == "POSIX" {
        return None;
    }
    Some(name.replace('_', "-"))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(vars: &'static [(&'static str, &'static str)]) -> Vec<String> {
        from_settings(|name| vars.iter().find(|(n, _)| *n == name).map(|(_, v)| v.to_string()))
    }

    #[test]
    fn linux_settings_become_language_tags() {
        assert_eq!(read(&[("LANG", "kk_KZ.UTF-8")]), ["kk-KZ"]);
        assert_eq!(read(&[("LANG", "ru_RU.UTF-8"), ("LANGUAGE", "be_BY:ru")]), ["be-BY", "ru", "ru-RU"]);
        assert_eq!(read(&[("LC_ALL", "zh_TW"), ("LANG", "en_US.UTF-8")]), ["zh-TW"]);
        assert_eq!(read(&[("LC_ALL", ""), ("LANG", "sr_RS@latin")]), ["sr-RS"]);
        assert!(read(&[("LANG", "C.UTF-8"), ("LANGUAGE", "ru")]).is_empty());
        assert!(read(&[]).is_empty());
    }

    #[cfg(windows)]
    #[test]
    fn windows_names_its_languages() {
        let tags = wanted();
        assert!(!tags.is_empty());
        assert!(tags.iter().all(|t| t.len() >= 2 && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-')), "{tags:?}");
    }
}
