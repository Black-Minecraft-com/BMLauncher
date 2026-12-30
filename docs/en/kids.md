**English** · [Русский](../ru/kids.md) · [Back to the main page](../../README.en.md)

# Minecraft for a child: a page for parents

In BM Launcher you can make your child their own desktop shortcut. A double click takes them straight into the game, with the rules you have set. It is free, like everything in the launcher.

![Setting up a shortcut for a child](../images/en/kids.webp)

## What you can limit

| Setting | What it does |
|---|---|
| Play time | You set the minutes per day. When they run out, the world is saved and the game closes until tomorrow |
| No multiplayer | Trying to join a server closes the game right away |
| This world only | The shortcut opens one world. Leaving it closes the game |
| Copy the world before every session | The latest copies are kept, and you can restore the world |
| Do not show the launcher | The child sees only the game |

## How to turn it on

1. Open “My instances” and find the instance.
2. Press “⋯” and choose “Desktop shortcut”.
3. Choose an account and a world, open “For kids” and turn on what you need.
4. Press “Create shortcut”.
5. In the launcher settings, turn on **“Question before opening the launcher”**. Without it the child can open the launcher itself and start the game without limits.

You can make several shortcuts, so each child has their own world and rules.

## Who they can talk to

The launcher has no text chat and no purchases. Strangers can be met on servers inside the game itself, and you can block multiplayer. Until the question is answered, friends, calls and playing by link are closed too.

## What this mode cannot do

- It is a helper, not parental control for the whole computer. An older child may find a way around it.
- The rules work only when the game is started from this shortcut.
- The game can open a world right away only on newer Minecraft versions. The launcher shows whether yours fits when you make the shortcut.

For strict limits, use Windows or Microsoft family settings as well.

The code of the kids mode is public: [kid_guard.rs](../../src-tauri/src/launcher/kid_guard.rs).
