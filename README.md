**English** | [Português](README.pt-BR.md)

# MultiAlt Unlocked — Roblox Account Manager
![MultiAlt: choose a game and join with every selected account](site/assets/screens/choose-game.png)

<p align="center">
  <sub>Windows 10/11 · Independent GPL-3.0 community fork · <a href="https://github.com/valokana/MultiAlt/issues">Issues and feedback</a></sub>
</p>

[![GitHub stars](https://img.shields.io/github/stars/valokana/MultiAlt?style=social)](https://github.com/valokana/MultiAlt/stargazers)

**⭐ Like MultiAlt Unlocked? [Star this repository](https://github.com/valokana/MultiAlt)**. Contributions, bug reports and careful testing help keep the fork maintained.

**The multi Roblox account manager built for the best user experience.** Keep all your Roblox accounts in one place, open as many Roblox clients as you want at the same time and play on your alts without ever logging out — with Auto Rejoin, anti-AFK, server finder, friends join, encrypted storage and much more.

Fast and lightweight: rewritten from scratch in **Rust + TypeScript** with [Tauri](https://tauri.app/). No .NET, no VC++ to install.

*MultiAlt was called **RAM — Roblox Account Manager** until v0.1.8: same app, same data, it updates itself to the new name.*

Full credit to [ic3w0lf22](https://github.com/ic3w0lf22), who created the original Roblox Account Manager, and to [niccdevs](https://github.com/niccdevs), who maintained it afterwards. The original Roblox Account Manager was [archived in October 2024](https://github.com/ic3w0lf22/Roblox-Account-Manager); the upstream MultiAlt project continued that open-source lineage, and MultiAlt Unlocked is an independent GPL-3.0 fork of MultiAlt. Coming from RAM? **Add → Import Old Account Data** brings your accounts over.

Found a bug or have an idea? Open an [issue](https://github.com/valokana/MultiAlt/issues/new/choose).

# ⚠️ Warning
Never generate an "rbx-player link" because someone asked you to — anyone holding that link can join any game (or even Roblox Studio) as you, spend your Robux or get your account banned.

# Download

**No installer is published yet.** The fork is being prepared with its own application identity, data directory and update channel. Do not treat upstream MultiAlt installers or update packages as builds of MultiAlt Unlocked.

Before the first launch, close the original MultiAlt so its account, browser and app-local files are not being written while the fork copies them. The migration also copies your saved backup ZIPs and account/history exports.

# Features

### Accounts
| Feature | What it does |
| :--- | :--- |
| Many ways to add accounts | Browser login, cookie, `user:pass`, `user:pass:cookie`, drag & drop a cookie, or import the old RAM `AccountData.json` |
| Account creator | Creates free accounts in the built-in browser: the app fills in name, password, birthday and gender, you just solve the CAPTCHA. Name prefix for whole batches |
| Encrypted storage | Accounts are always encrypted on disk — with your password, or with a device key if you don't set one. Optional "remember password" |
| Groups & ordering | Drag & drop, groups, manual ordering that survives restarts, aliases up to 240 characters, descriptions, custom fields |
| Live status | See who is online, in game or in Studio, whose session expired and which accounts have been idle for 20+ days |
| Account utilities | Display name, privacy, change password/e-mail, PIN, sign out of other sessions, blocks, outfits, avatar JSON, Quick Login code |
| Make Friends | Friend all your accounts with each other (mesh) or with one account (star), with a configurable delay |
| Streamer mode | Hide usernames in the list to record or stream |
| Backups | Create, list and restore backups of accounts, settings, scripts and themes from inside the app |
| Session history | Review account sessions, joins, leaves and detected drops |
| AFK recordings | Import TinyTask recordings and play them after launch, reconnect or during AFK cycles |
| Launch presets | Save groups of accounts and destinations, then launch them manually or on a schedule |
| Avatars | Save avatar outfits, build from the free catalog and distribute outfits across accounts |

### Playing
| Feature | What it does |
| :--- | :--- |
| Multi Roblox | Run as many Roblox clients as you want at the same time |
| Multi Launch | Launch a whole selection of accounts into the same game or server, one at a time — the next one can start as soon as the previous one is in the game, instead of waiting a fixed time |
| Server finder | Scans the game's servers and picks the best one for your group: *Best fit* (fullest server where everyone still fits), fullest, emptiest or random. Region filter and "no permission" check |
| Join links | Paste any link — game, private/VIP server, share link, invite, deep link — and everyone joins |
| Friends | See each account's online friends and send the whole group to a friend's server. Follow a player by username |
| Favorites & recent | Save games with several VIP links each; recent games and servers |
| Roblox version manager | Install Roblox builds side by side and choose the one to launch. Finds Bloxstrap, Fishstrap and Voidstrap installs |
| Window grid | Arrange every Roblox window in a grid across the monitors you choose |
| Session panel | Launch queue (cancel anytime), open clients (focus, close), **why an account dropped** (lost connection, kicked — with Roblox's message —, game closed by itself or server shut down) and a live console explaining every launch, rejoin and watcher action |
| Named windows | Each Roblox window is named after its account ("account - Roblox"), so you can tell them apart in the taskbar |

### Automation
| Feature | What it does |
| :--- | :--- |
| Auto-reconnect | An account that drops goes back to the same game — and the same private server — on its own. Turn it on for every account or per account |
| Auto Rejoin | Keeps your alts inside a server: every N minutes each alt is closed and relaunched, while your main accounts stay open and are never restarted |
| AFK mode (anti-AFK) | Sends a key **or a mouse click** to each account's window every few minutes so nobody gets kicked for being idle — no rejoin, no lost progress. Click point set once for all accounts or per account |
| Watcher | Flags a Roblox window that stops responding, and closes a client that lost connection, ran low on memory or changed title (beta detection) |
| Keep the PC awake | The PC doesn't go to sleep while AFK mode, Auto Rejoin or auto-reconnect are running |
| Optimization | FPS cap, graphics, window size, process priority, EcoQoS, CPU/memory limits and FastFlags — one profile for normal play and separate ones for Auto Rejoin mains and alts |
| Pre-launch isolation | Clears cache, registry traces, MachineGuid and MAC before each launch so one account doesn't inherit another's session (Windows, only when no client is open) |
| Scripts | JavaScript automation inside the manager (sandboxed, with per-script permissions) using the `ram.*` API |
| Python automation | Run Python scripts with an editor, global functions, dashboard, explorer and inspector |
| Discord alerts | Send drop/reconnect notifications, account status and daily summaries to your webhook |
| MultiAlt Live | Show selected Roblox windows in a separate grid for OBS and streaming |
| Local Web API / Nexus | Local HTTP API and a WebSocket server for external tools and `Nexus.lua` (not in the standard installer) |

### App
| Feature | What it does |
| :--- | :--- |
| Update channel | The updater is fork-specific, but updates are not published until the fork's signing keys and release channel are configured |
| Themes | Built-in theme editor: colors, button style and fonts, with exportable presets |
| Languages | English, Portuguese and Spanish (German partial) |
| Safe video mode | If the window ever opens blank, the app recovers by itself (or hold **Shift** while opening) |

# FAQ

**Why is it flagged as a virus?**
No MultiAlt Unlocked release has been published or scanned yet. Do not treat VirusTotal or Windows Defender results for upstream MultiAlt as validation of this fork. Before the first release, the fork's own installer must be built, tested, and scanned, with the results published here.

**How do I turn on Multi Roblox?**
Settings → `General` → `Multi Roblox` (with Roblox closed).

**Why is Multi Roblox off by default?**
Byfron has said multiple clients may be seen as suspicious behavior — turn it on at your own risk.

**Can I get banned for using this?**
Roblox and individual experiences may have rules about multiple accounts and automation. Check the current Roblox Terms and the rules of each experience.

**How do I back up my accounts?**
In the app: Settings → `Backups` ([details](docs/features/backups.md)). The zip includes `AccountData.key` — the backup can't be restored without it — so **if you have no password in the app, anyone with the zip can open your accounts**. If you keep backups in the cloud, set a password first (Settings → `Privacy & security` → `Change Encryption Method` → `Open` → `Pass Lock`).

**The app opened with a blank (or black) window. What now?**
The UI is drawn by Microsoft Edge WebView2 Runtime, so reinstalling the app doesn't help. The app tries to recover: if the UI doesn't show up in 25 s it reopens with video acceleration off. To force that mode, **hold Shift** while the app opens (or add `--safe-mode` to the shortcut's *Target*). If it's still blank, repair **Microsoft Edge WebView2 Runtime** in Windows Settings → Apps → Installed apps → Modify → Repair, restart Windows and update your graphics driver. [Details](docs/features/webview-recovery.md).

**How do I leave safe video mode?**
A yellow bar at the top of the app has a **Back to normal mode** button. If it doesn't show up, delete the `webview.safemode` file next to `RAMSettings.ini` (by default in `%LOCALAPPDATA%\MultiAlt Unlocked`) and open the app again.

**Does it work on Mac?**
Not yet — macOS support is partial.

# Roadmap
MultiAlt Unlocked is in its initial fork-maintenance phase. The roadmap will be updated as features are audited, tested and verified in this repository:

- **Feature parity audit** — compare the historical GPL-3.0 source with newer upstream functionality and document what is present, partial or not implemented.
- **FAQ inside the app** — quick answers without leaving MultiAlt.
- **Your ideas** — suggestions with the most votes in [Discussions › Ideas](https://github.com/valokana/MultiAlt/discussions/categories/ideas) are the next candidates.

What MultiAlt will **not** do: anything that breaks Roblox's rules, like cheats, exploits or buying items with Robux for you.

# Community
- **Chat, help and ideas:** use [GitHub Discussions](https://github.com/valokana/MultiAlt/discussions).
- **Questions and ideas:** [Discussions](https://github.com/valokana/MultiAlt/discussions).
- **Found a bug?** Use **Send feedback** in the app, or open an [issue](https://github.com/valokana/MultiAlt/issues/new/choose).
- **Security problem?** Report it privately — see the [security policy](SECURITY.md).
- **Want to help?** Read the [contributing guide](CONTRIBUTING.md) and the [code of conduct](CODE_OF_CONDUCT.md).

# Development

```bash
bun install              # frontend dependencies
bun run tauri dev        # run the app in dev mode (hot reload)
bun run tauri build      # production build (installer)
bun run check            # typecheck + all tests (vitest + cargo test)
```

The first `tauri dev`/`tauri build` compiles every Rust crate from scratch and can take a few minutes; later builds are incremental. Developer documentation (in Portuguese) lives in [docs/](docs/README.md).

# Preview
Reference screenshots from the upstream MultiAlt interface, with account names hidden. The fork UI may differ until its own build is validated.

<table>
  <tr><td width="50%"><a href="site/assets/screens/accounts.png"><img src="site/assets/screens/accounts.png" alt="Accounts"></a><br><sub><b>Accounts</b></sub></td><td width="50%"><a href="site/assets/screens/choose-game.png"><img src="site/assets/screens/choose-game.png" alt="Choose game"></a><br><sub><b>Choose game</b></sub></td></tr>
  <tr><td width="50%"><a href="site/assets/screens/session.png"><img src="site/assets/screens/session.png" alt="Session"></a><br><sub><b>Session</b></sub></td><td width="50%"><a href="site/assets/screens/afk-clicks.png"><img src="site/assets/screens/afk-clicks.png" alt="AFK clicks"></a><br><sub><b>AFK clicks</b></sub></td></tr>
  <tr><td width="50%"><a href="site/assets/screens/auto-rejoin.png"><img src="site/assets/screens/auto-rejoin.png" alt="Auto Rejoin"></a><br><sub><b>Auto Rejoin</b></sub></td><td width="50%"><a href="site/assets/screens/avatars.png"><img src="site/assets/screens/avatars.png" alt="Avatars"></a><br><sub><b>Avatars</b></sub></td></tr>
  <tr><td width="50%"><a href="site/assets/screens/theme.png"><img src="site/assets/screens/theme.png" alt="Theme"></a><br><sub><b>Theme</b></sub></td><td width="50%"><a href="site/assets/screens/settings.png"><img src="site/assets/screens/settings.png" alt="Settings"></a><br><sub><b>Settings</b></sub></td></tr>
</table>

# Support the project
MultiAlt Unlocked is an independent, GPL-3.0 community fork. The easiest way to help: **[⭐ star the repository](https://github.com/valokana/MultiAlt)**, tell a friend who plays with alts, and report bugs through [GitHub issues](https://github.com/valokana/MultiAlt/issues) or start a topic in [GitHub Discussions](https://github.com/valokana/MultiAlt/discussions).
