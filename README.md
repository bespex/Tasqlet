# Tasqlet

Focus and notes in your Linux tray: capture a thought or a link in seconds, see what is next at a
glance, and open the ticket, mail or file of the current task with one click.

One task is in focus. Everything else stays calm: a short queue of what comes then, and ideas
that grow over days. Local data, no cloud, and no time tracking. An AI assistant
such as Claude can read your tasks and work on the one in focus when you ask it to ([MCP](#ai-assistants-mcp)).

## Install

### Desktop (Linux)

Ubuntu 24.04+, Linux Mint 22+, Debian 13+ (`x86_64`).

- **APT repository (recommended):** set up the [be spex APT repository](https://bespex.run/apt/)
  once so updates arrive with `sudo apt upgrade`:
  ```sh
  sudo apt install tasqlet
  ```
- **`.deb` package:** download `tasqlet_*_amd64.deb` from the
  [latest release](https://github.com/bespex/Tasqlet/releases/latest) and run
  `sudo apt install ./tasqlet_*_amd64.deb`.
- **AppImage:** download `Tasqlet_*_amd64.AppImage` from the same release, make it executable
  (`chmod +x Tasqlet_*_amd64.AppImage`) and run it (checks for updates itself).

### Android

Requires **Android 13 or newer** (see [`android/README.md`](android/README.md)).

- **Obtainium (automatic updates):** import
  [`obtainium-spexlets.json`](https://bespex.github.io/obtainium-spexlets.json) in
  [Obtainium](https://obtainium.imranr.dev/) (tracks the `android-v*` releases).
- **Direct APK:** download `tasqlet-<version>.apk` from the
  [releases](https://github.com/bespex/Tasqlet/releases) named *Tasqlet Android*, open it on your
  phone and allow installation from your browser.
- **F-Droid / IzzyOnDroid:** planned.

> **Google Play Protect:** On first install outside the Play Store, Play Protect may ask for
> confirmation. You can verify the APK against its `.sha256` file or with
> `gh attestation verify <file> --owner bespex`.

### First-time setup & pairing Desktop ↔ Phone

1. Start **Tasqlet** from the application menu: it lives in the tray. On X11 set a shortcut in the
   settings (gear icon); on Wayland bind `tasqlet --toggle` to a key of your desktop. Autostart at
   login is in the settings too.
2. Drop files or links from the file manager or the browser onto an entry: they become its
   resources. Pin the popover (pin icon) so it stays open while you drag.
3. To sync with **Tasqlet Android**: configure your encrypted sync storage (S3/WebDAV/compatible
   storage) in Tasqlet Desktop settings, open the pairing QR code and scan it in Tasqlet Android.

### Command line

```sh
tasqlet add "Check the build !fri" --link https://ci.example.com/42   # end of the focus list
tasqlet add "Simplify the onboarding" --idea                          # also --now
tasqlet add "Offer: 2 open points" --plain --link mid:a@example.org --name "Mail from Anna"   # the title as it stands
tasqlet current [--json]          # the current task and its resources
tasqlet list [--state focus|idea|done] [--json]
tasqlet open [N]                  # resource N of the current task, or all
```

With Tasqlet running, the commands go to it (and show at once, with undo); otherwise they work on the
data files directly.

### AI assistants (MCP)

`tasqlet mcp` serves your entries to an AI assistant over MCP (stdio). It can find, list and read all
tasks and ideas, finished ones too ("what did I finish this month?"). It can change only the task in
focus (#1): take a task into focus first, then refer to it ("review my task", "split it into steps").
On request it can add, remove, reorder, reword and tick checklist items, sharpen the title,
add to the note, attach links and files, and add a new task (end of the focus list) or an
idea. It cannot start, finish, reorder or delete tasks. Each change
shows in the popover marked "AI", with undo.

The server runs locally as a program the assistant starts itself: no network port, no token. Set it
up once.

Claude Code, for all your projects (check with `claude mcp list`, or `/mcp` in a session):

```sh
claude mcp add --scope user tasqlet -- tasqlet mcp
```

Claude Desktop and other MCP clients: a server that runs the command `tasqlet mcp`. For Claude
Desktop in `~/.config/Claude/claude_desktop_config.json`, then restart it:

```json
{ "mcpServers": { "tasqlet": { "command": "tasqlet", "args": ["mcp"] } } }
```

The prompt `review_task` asks the assistant to review the task in focus.

The plan and the concept are in [`desktop/docs/`](desktop/docs/) (German).

## Development

Requirements: Rust (stable), Node.js 22, and the Tauri system libraries
(`libwebkit2gtk-4.1-dev`, `librsvg2-dev`).

One repository for both apps: `crates/` (core and sync), `desktop/` (this app),
[`android/`](android/README.md) (the companion app).

```sh
cd desktop
npm install
npm run dev          # UI in the browser with mock data, http://localhost:1430
./run.sh             # the desktop app with hot reload (--release: optimized build)
npm run check        # svelte-check and prettier
npm test             # frontend tests
cargo test --workspace
```

Part of [be spex](https://bespex.github.io) – apps for the way you work.

## License

MIT
