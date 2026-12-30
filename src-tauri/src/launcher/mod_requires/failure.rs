use crate::launcher::content::InstanceTarget;
use crate::launcher::instance_lock::LOCKED;

use super::model::{DepNeed, JarInfo};

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Refusal {
    NotFound,
    Nowhere,
    ByHand(String),
    NoVersion,
    Offline(String),
    Locked,
    Outdated,
    Disabled,
    Replace(String),
    Broken(String),
}

pub(super) fn label(n: &DepNeed) -> String {
    n.name.clone().unwrap_or_else(|| n.id.clone())
}

pub(super) fn known_as(n: &DepNeed, jar: &JarInfo) -> String {
    let named = jar.own.iter().find(|p| p.id == n.id).and_then(|p| p.name.as_deref()).map(str::trim);
    named.filter(|name| !name.is_empty()).map_or_else(|| label(n), str::to_string)
}

pub(super) fn explain(n: &DepNeed, target: &InstanceTarget, refusal: &Refusal) -> String {
    let name = label(n);
    let why = match refusal {
        Refusal::Locked => return LOCKED.into(),
        Refusal::NotFound => format!("Не нашёл мод «{name}» на Modrinth"),
        Refusal::Nowhere => format!("Не нашёл мод «{name}» на Modrinth и CurseForge"),
        Refusal::ByHand(_) => format!("Автор разрешил скачивать мод «{name}» только с сайта CurseForge"),
        Refusal::NoVersion => match n.min.as_deref() {
            Some(min) => format!("У мода «{name}» нет версии {min} или новее под Minecraft {}", target.label()),
            None => format!("У мода «{name}» нет версии под Minecraft {}", target.label()),
        },
        Refusal::Offline(_) => format!("Не скачался мод «{name}», проверь интернет"),
        Refusal::Outdated => match n.min.as_deref() {
            Some(min) => format!("Мод «{name}» пора обновить до {min} или новее"),
            None => format!("Мод «{name}» нужен другой версии"),
        },
        Refusal::Disabled => format!("Мод «{name}» выключен в этой сборке"),
        Refusal::Replace(file) => format!("Для мода «{name}» нужно заменить файл «{file}», без спроса не трогаю"),
        Refusal::Broken(e) => format!("Не получилось положить мод «{name}» в сборку: {e}"),
    };
    if n.by.is_empty() {
        why
    } else {
        format!("{why} — нужен для «{}»", n.by.join(", "))
    }
}
