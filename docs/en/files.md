**English** · [Русский](../ru/files.md) · [Back to the main page](../../README.en.md)

# Where files come from

## The launcher itself

Download it from [playbm.app](https://playbm.app) or from [Releases on GitHub](https://github.com/Black-Minecraft-com/BMLauncher/releases). There are no other official places.

GitHub builds the files for Windows, Linux and macOS from the code in this repository. The [build instructions](../../.github/workflows) are public.

Updates have a digital signature. The launcher checks it before installing, so a replaced or broken file will not be installed. Code: [self_update.rs](../../src-tauri/src/launcher/self_update.rs).

The Windows installer does not have a paid publisher certificate yet, so the system may show a warning. [What to do about it](help.md#windows-shows-a-blue-window). The VirusTotal report for the latest installer is on the [security page](https://playbm.app/security).

## The game and everything for it

| What | Where from |
|---|---|
| Minecraft, libraries and sounds | Mojang's servers |
| Mod loaders | servers of Fabric, Quilt, Forge and NeoForge; some data for installing Forge is on our server |
| Java | Eclipse Temurin, or Azul Zulu, BellSoft Liberica or SapMachine if you choose them |
| Mods, modpacks, shaders and more | Modrinth and CurseForge |
| Server catalogue | Modrinth |
| Ely.by sign-in and skins | Ely.by and the authlib-injector library |
| Cosmetics mod and list, ready skins | our servers |

If Modrinth does not respond, the launcher tries its mirror, `mod.mcimirror.top`. On Macs with an Apple chip, some libraries for old versions may come from our server or from GitHub.

## How files are checked

Many files have a checksum, which is like a fingerprint. If a downloaded file does not match it, the launcher will not install the file.

- **Java** is always compared with the vendor's checksum.
- **The cosmetics mod** is compared with the checksum from a list, and the list itself is signed.
- **Mods, game files and libraries** are checked when the source provides a checksum. Not every file has one.

A checksum shows that a file arrived intact. It does not prove that a mod is safe: a mod is a program written by someone else. Choose well-known mods and do not install files from strangers.

## If sites do not open

In the launcher's settings you can enter your own proxy and choose which services use it. It does not affect the game itself or the rest of the computer.
