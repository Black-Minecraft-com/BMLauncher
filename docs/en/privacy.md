**English** · [Русский](../ru/privacy.md) · [Back to the main page](../../README.en.md)

# Privacy and security

This page describes what the released version of the launcher does. Links to the code are next to the claims so that you can check them. The official policy is at [playbm.app/privacy](https://playbm.app/privacy).

## In short

- The launcher does not see your Microsoft password.
- Sign-in keys are kept on your computer and are not sent to our servers.
- There are no ads and no automatic crash reports.
- Anonymous statistics and a mark that you play with BM Launcher are sent to our servers by default. You can turn off both.
- Worlds leave your computer only if you turn on copies or invite a friend.

## Signing in and accounts

**Microsoft.** Microsoft's page opens in your browser. You enter the password and codes there, and the launcher gets a key that can start the game. Code: [msa.rs](../../src-tauri/src/launcher/msa.rs).

**Ely.by.** You enter the login and password in the launcher, and they go straight to Ely.by. The password is not saved, only the sign-in key is. Code: [ely.rs](../../src-tauri/src/launcher/ely.rs).

**A nickname without signing in.** There is no password at all.

**Where the keys are.** In the launcher's folder, in the file `accounts.dat`. On Windows it is encrypted by the system and opens only from your Windows account. On Linux and macOS it is not encrypted, but other users of the computer cannot read it. Code: [account_store.rs](../../src-tauri/src/launcher/account_store.rs).

Signing out removes the key from the computer. You can also revoke access to a Microsoft account [on Microsoft's site](https://account.live.com/consent/Manage).

## What is sent to our servers

### Anonymous statistics

They show how many people play and where newcomers get stuck.

- Once a day: the launcher was opened, a game was played, the launcher version and the system.
- Whether this is a new install, whether there was an update, whether it is the first start this week, and whether the player came back a week after installing. In the last case the week of the install is sent too.
- Every five minutes while a game is open: someone is playing now.
- For a newcomer, once each: opened the launcher, signed in, downloaded the game, pressed Play, the game started, did not start or crashed.

There is no nickname, email or computer ID. The IP address is not written to the statistics.

**How to turn it off:** “Anonymous statistics” in the settings. After that nothing from this list is sent. Code: [pulse.rs](../../src-tauri/src/launcher/pulse.rs).

### The “plays with BM Launcher” mark

It lets other players with our mod see Pixel's face next to your name in the player list. The mark is on from the start and is sent when you start the game, **even if you wear no cosmetics**.

These are sent with it:

- the player ID (UUID). When you play without signing in, Minecraft computes it from the nickname, so anyone who knows the nickname can work out the ID;
- if you are signed in, also the ID for the same nickname without signing in;
- a random key of this computer, so that nobody else can change your record;
- proof that it is really you: a player certificate from Mojang, or the nickname and a one-time code for Ely.by.

Sign-in keys are not included.

**How to turn it off:** “Show in game that I play with BM Launcher” in the settings.

### Cosmetics, cape and pseudo-skin

If you wear them and allow others to see them, the list of items, the cape's drawing or number and the pseudo-skin picture are sent along with the mark. Anyone who has the picture's code can download it.

**How to turn it off:** “Show my cosmetics”, and “Show to other players?” for the pseudo-skin.

Code that sends the mark and cosmetics: [wearer.rs](../../src-tauri/src/launcher/wearer.rs).

### How long it is kept

The mark and cosmetics are kept as one record. If you do not play, it is deleted after about 60 days. To remove it sooner, turn off the mark and stop showing cosmetics and the pseudo-skin, then start the game.

### What the cosmetics mod asks for

During the game the mod sends the IDs of players near you to playbm.app to find out what they are wearing. The mod's code [is also public](https://github.com/Black-Minecraft-com/BM-Cosmetics).

### Updates and lists

The launcher asks us whether there is a new version, and gets the cosmetics list, ready skins and data for installing Forge. You can turn off update checks.

## What is sent to other services

Any service a program contacts sees your IP address, just like any website you open. Apart from downloads, this is what is sent:

- **Modrinth and CurseForge** receive fingerprints of mod files. The launcher uses them to find out which mod it is and whether there is an update.
- **Discord.** The launcher passes a status to the Discord app on your computer: the version, nickname and loader. The server address is not shown at first. You can turn the status off completely.
- **A log site.** A log is sent only when you press “Share” and send it yourself. Before that the launcher hides IP addresses, emails, sign-in keys and the user name in paths. Anyone with the link can see the log, so look through it first. Code: [game_log.rs](../../src-tauri/src/launcher/game_log.rs).
- **Your cloud or server.** World copies go there directly, not through us. Passwords and keys for storages are kept encrypted on your computer. Plain FTP sends everything without encryption, so SFTP or FTPS is a better choice.

[A separate page](files.md) explains where downloads come from.

## Friends and playing by link

Launchers connect to each other through the open library [iroh](https://github.com/n0-computer/iroh) and the servers of its authors, the company n0. Everything between launchers is encrypted. The n0 servers see IP addresses and the amount of data, but not what is inside.

- With a normal connection, you and your friend can find out each other's IP address. The “Hide IP addresses” switch sends everything through a relay, which is slower.
- When you open a world to LAN, the link is prepared and copied automatically. You can turn this off. Do not show the link on a stream.
- A guest you let in receives the instance name, game version, loader and list of mods.
- Friends see your nickname, avatar, colour, status and whether you are online.
- The launcher does not record calls. The microphone is off until you turn it on.

Code: [world_call](../../src-tauri/src/launcher/world_call), [friends](../../src-tauri/src/launcher/friends).

## What is kept on your computer

- Windows: `%APPDATA%\BMLauncher`
- Linux: `~/.config/BMLauncher`
- macOS: `~/Library/Application Support/BMLauncher`
- Portable version: a data folder next to the program

It holds accounts, settings, logs, and your instances unless you moved them elsewhere. The proxy address, login and password are kept in the settings **without encryption**.

[How to remove everything](help.md#how-to-remove-the-launcher-and-all-data)
