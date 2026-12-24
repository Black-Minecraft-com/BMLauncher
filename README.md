<p align="center"><img src="static/logo.png" width="128" alt="BM Launcher"></p>

# BM Launcher

Лаунчер Minecraft на Rust для Windows, Linux и macOS. Скачать готовый: [playbm.app](https://playbm.app)

[English below](#english)

## Весь код здесь

Лаунчер работает с твоими мирами и аккаунтом, поэтому его код можно прочитать самому.

| Вопрос | Ответ | Где смотреть |
|---|---|---|
| Как входит в Microsoft | Через страницу Microsoft в браузере, пароль лаунчер не видит | [msa.rs](src-tauri/src/launcher/msa.rs) |
| Где лежат входы в аккаунты | На твоём компьютере | [account_store.rs](src-tauri/src/launcher/account_store.rs) |
| Можно ли играть по нику | Да, без входа в Microsoft. На серверы с проверкой лицензии с таким ником не пустит | [accounts.rs](src-tauri/src/launcher/commands/accounts.rs) |
| Как проверяется мод косметики | По подписи и контрольной сумме перед запуском игры | [cosmetics_mod.rs](src-tauri/src/launcher/cosmetics_mod.rs) |

Мод косметики лежит отдельно: [BM-Cosmetics](https://github.com/Black-Minecraft-com/BM-Cosmetics)

## Вопросы, баги, идеи

[Написать нам](https://github.com/Black-Minecraft-com/BMLauncher/issues/new/choose): выбери, что у тебя, и заполни пару полей.

## Собрать самому

Нужны Node.js, Rust и [то, что просит Tauri](https://tauri.app/start/prerequisites/).

| Что | Команда |
|---|---|
| Поставить зависимости | `npm ci` |
| Скачать стандартные скины с сервера Mojang | `node scripts/default-skins.mjs` |
| Запустить на Windows | `npm run tauri:dev:win` |
| Запустить на Linux и macOS | `npm run tauri:dev` |
| Собрать программу без установщика | `npx tauri build --no-bundle` |
| Проверки интерфейса | `npm run check` и `npm test` |
| Проверки ядра (без ключа CurseForge одна, `key_is_built_in`, не пройдёт) | `cargo test` в папке `src-tauri` |

Чего нет в репозитории: стандартных скинов, они принадлежат Mojang, звука мурчания Пикселя и ключей. Без ключей не работают CurseForge и облачные диски, остальное работает. Свои ключи задаются при сборке: `BM_CURSEFORGE_KEY`, `BM_GOOGLE_CLIENT_ID`, `BM_GOOGLE_CLIENT_SECRET`, `BM_DROPBOX_CLIENT_ID`, `BM_YANDEX_CLIENT_ID`.

## Права

Код под лицензией [GPL-3.0](LICENSE): его можно брать и менять, но свою версию тоже нужно открыть. Анимации из Modrinth описаны в [NOTICE.md](src/lib/skins/modrinth/NOTICE.md), флаги взяты из [flag-icons](src/lib/i18n/flags/LICENSE-flag-icons).

Лицензия не распространяется на название BM Launcher, логотип, Пикселя, скины «Коготь» и «Царапка», фотографии команды и рисунки косметики. Для своей версии возьми другое имя, другой логотип и свой ID приложения Microsoft (`BLAU_MSA_CLIENT_ID`).

BM Launcher не связан с Mojang и Microsoft. Minecraft принадлежит Mojang.

## Подпись файлов

Мы подаём заявку на бесплатную подпись кода от [SignPath Foundation](https://signpath.org). Пока её не одобрили, установщик для Windows не подписан. Подробности ниже: [Code signing policy](#code-signing-policy).

## English

A Minecraft launcher written in Rust for Windows, Linux and macOS. Get the ready build at [playbm.app](https://playbm.app).

All of the launcher’s code is here. Microsoft sign-in happens on Microsoft’s own page in your browser, so the launcher never sees that password. You can also play with just a nickname, without signing in to Microsoft; servers that check the licence will not let such a player in.

To build it: `npm ci`, then `node scripts/default-skins.mjs` (downloads the default skins from Mojang), then `npx tauri build --no-bundle`. The default skins, Pixel’s purring sound and our service keys are not in the repository. Without the keys, CurseForge and cloud drives do not work.

The code is under [GPL-3.0](LICENSE). The licence does not cover the BM Launcher name, the logo, Pixel, the “Claw” and “Scratch” skins, the team photos or the cosmetics art. A fork needs its own name, logo and Microsoft app ID (`BLAU_MSA_CLIENT_ID`).

BM Launcher is not affiliated with Mojang or Microsoft. Minecraft belongs to Mojang.

**Questions, bugs, ideas:** [write to us](https://github.com/Black-Minecraft-com/BMLauncher/issues/new/choose).

## Code signing policy

We are applying to the [SignPath Foundation](https://signpath.org) programme for open source projects. Until the application is approved, the Windows installer is not signed. Once it is approved, Windows releases will use free code signing provided by [SignPath.io](https://signpath.io), certificate by [SignPath Foundation](https://signpath.org).

- Committers and reviewers: [b0b0b0](https://github.com/b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0)
- Approvers: [b0b0b0](https://github.com/b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0b0)
- Privacy policy: [playbm.app/privacy](https://playbm.app/privacy)

Windows, Linux and macOS files are built by GitHub Actions from this repository, see [the workflows](.github/workflows). Files for download are in [Releases](https://github.com/Black-Minecraft-com/BMLauncher/releases).
