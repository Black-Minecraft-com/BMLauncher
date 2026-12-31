<p align="center"><img src="static/logo.png" width="128" alt="BM Launcher logo: a grass block with claw marks"></p>

<h1 align="center">BM Launcher: a free Minecraft launcher</h1>

<p align="center"><b>Any version, mods, modpacks, skins and cosmetics. All of it is free, and we mean all.</b><br>
Windows, Linux and macOS. No ads, no subscriptions, no bundled programs.</p>

<p align="center"><a href="README.md">Русский</a> · <b>English</b></p>

<p align="center"><b>Download for free:</b></p>

<p align="center">
<a href="https://playbm.app/install/windows"><img src="docs/images/windows.svg" height="70" alt="Download for Windows"></a>
<a href="https://playbm.app/install/linux"><img src="docs/images/linux.svg" height="70" alt="Download for Linux"></a>
<a href="https://playbm.app/install/mac"><img src="docs/images/mac.svg" height="70" alt="Download for macOS"></a>
</p>

<p align="center">
<a href="https://github.com/Black-Minecraft-com/BMLauncher/releases/latest"><img src="https://img.shields.io/github/v/release/Black-Minecraft-com/BMLauncher?label=version&color=ef7fae" alt="Latest version"></a>
<a href="LICENSE"><img src="https://img.shields.io/github/license/Black-Minecraft-com/BMLauncher?color=3fb464" alt="Code licence"></a>
</p>

<p align="center"><img src="docs/images/en/home.webp" width="900" alt="BM Launcher home screen: recent instances and the Play button"></p>

Hi! This is BM Launcher, a launcher for Minecraft: Java Edition made by players for players. Download it, pick a version, press Play. It installs Java, the mod loader and everything else itself. And if something breaks, Pixel the cat reads the log and tells you how to fix it.

## Free. Completely

- **No paid features.** Cosmetics, world copies, calls and playing with a friend are all open from the start.
- **No ads.** Not in the launcher and not in the installer. No bundled programs either.
- **No surprise servers.** We add nothing to your server list.

If someone asks for money for BM Launcher, it is not us.

## Play with friends without Radmin or Hamachi

You do not need Radmin VPN, Hamachi, your own server or open ports in the router. All you need is BM Launcher on your computer and on your friend's.

1. **Open your world to LAN.** The launcher copies a link by itself.
2. **Send the link to your friend.** They paste it into their launcher.
3. **Press "Let in".** The launcher sets up the same instance with the same mods for your friend and starts the game right in your world.

Add a friend to your list, and you do not even need the link:

- **"Play together".** Pick a friend, and the launcher starts the instance, waits for the world and invites them itself.
- **Calls.** Talk right in the launcher, just the two of you or as a group. The microphone is off until you turn it on.
- **Mods keep up by themselves.** Changed something in the instance? Your friend downloads only what is new and keeps their worlds and settings.
- **You can see who is online.** And when you want some quiet, press the "Do not disturb" bell.

![The window for inviting a friend, with the link ready](docs/images/en/friend.webp)

The world stays on your computer, and you let each guest in yourself. All of this is free. [How to play with friends, step by step](docs/en/friends.md)

## Safe for kids

Make a desktop shortcut for your child, and you set the rules:

- **Time.** Choose how many minutes a day they can play. When time is up, the world is saved and the game closes.
- **No servers.** If they try to join a server, the game closes.
- **One world only.** The shortcut opens it right away, and other worlds are out of reach.
- **A world copy before each game.** The house burned down? Bring it back.
- **A question at the door.** Opening the launcher itself takes solving a multiplication. Seconds for an adult, a wall for a little one.

![A shortcut for a child: time, multiplayer, one world and copies](docs/images/en/kids.webp)

The launcher has no text chat and no purchases. [Page for parents](docs/en/kids.md)

## Your worlds will not get lost

Every instance has its own folder, so versions and mods do not get mixed up. Turn on copies, and after each game your worlds go to your cloud, your server or another drive. A creeper blew up the house? Restore a copy, and you keep the current world too.

## What is yours stays yours

- **The launcher does not see your Microsoft password.** You enter it on Microsoft's site, in your own browser.
- **Sign-in keys stay on your computer.** They are not sent to us.
- **Crash logs do not go anywhere by themselves.** Only you can send one.
- **Statistics are anonymous, and you can turn them off.** What else is sent and how to turn it off is written plainly [on one page](docs/en/privacy.md).

## Protected from tampering

- Every update has a digital signature. The launcher will not install a foreign or changed file.
- Java and mods from the catalogues are compared with a checksum when the file has one. If it does not match, the file does not get into the game.
- You can lock a finished instance so that nobody removes its mods by accident.

## Freedom

- Sign in with Microsoft or Ely.by, or just play with a nickname.
- Install mods for Fabric, Forge, NeoForge and Quilt from Modrinth and CurseForge, or add your own files.
- Bring your instances from another launcher. The originals stay where they are.
- Change the theme, background, colour and menu, move everything to another drive, or carry the launcher on a USB stick.

## What else is inside

<table>
<tr>
<td width="50%"><img src="docs/images/en/cosmetics.webp" alt="Cosmetics editor with wings, hats and tails"><br><b>Cosmetics.</b> Wings, hats, tails, pets and capes. Everyone who also has BM Launcher can see them.</td>
<td width="50%"><img src="docs/images/en/workshop.webp" alt="Workshop with banners, coloured text, recipes and gear"><br><b>Workshop.</b> Make banners, recipes, gear, paintings and skins with your mouse, with no commands to memorise.</td>
</tr>
<tr>
<td width="50%"><img src="docs/images/en/crash.webp" alt="Pixel explains which mod is missing"><br><b>Crash repair.</b> Pixel finds the cause in the log and offers a button to fix it.</td>
<td width="50%"><img src="docs/images/en/backups.webp" alt="World copies in the launcher"><br><b>World copies.</b> They go to your cloud, your server or another drive. If something breaks, you get the world back.</td>
</tr>
</table>

[All features](docs/en/features.md)

## All the code is here

The launcher works with your worlds and your account, so you can read its code yourself. Here is where to look:

| What to check | File |
|---|---|
| How it signs in to Microsoft | [msa.rs](src-tauri/src/launcher/msa.rs) |
| Where account keys are kept | [account_store.rs](src-tauri/src/launcher/account_store.rs) |
| What is in the anonymous statistics | [pulse.rs](src-tauri/src/launcher/pulse.rs) |
| What other BM Launcher players can see | [wearer.rs](src-tauri/src/launcher/wearer.rs) |
| How updates are checked | [self_update.rs](src-tauri/src/launcher/self_update.rs) |
| How the kids mode works | [kid_guard.rs](src-tauri/src/launcher/kid_guard.rs) |
| How world copies are made | [world_cloud](src-tauri/src/launcher/world_cloud) |

The cosmetics mod has its own repository: [BM Cosmetics](https://github.com/Black-Minecraft-com/BM-Cosmetics). GitHub builds the downloads [right from this code](.github/workflows).

## Read more

- [Features](docs/en/features.md)
- [Playing with friends](docs/en/friends.md)
- [For parents](docs/en/kids.md)
- [Privacy and security](docs/en/privacy.md)
- [Where files come from](docs/en/files.md)
- [Questions and problems](docs/en/help.md)
- [Rights to the code and art](docs/en/rights.md)

## Found a bug or have an idea?

[Write to us](https://github.com/Black-Minecraft-com/BMLauncher/issues/new/choose): choose a topic and fill in a few fields. News and chat are on [Telegram](https://t.me/blackmcom), mostly in Russian.

## Rights

The code is under [GPL-3.0](LICENSE). It does not cover the BM Launcher name, the logo, Pixel or our art: you may not sell them or take them for yourself without permission. [More about rights](docs/en/rights.md).

BM Launcher is not an official Minecraft product and is not affiliated with Mojang or Microsoft.
