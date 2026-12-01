# Feature parity audit — historical GPL baseline vs. current PRO catalog

This is a **source-presence audit**, not a runtime certification. It compares the GPL-3.0 source at `12863fd3251265008f63459071e80bf1692d09de` with the feature catalog currently present in upstream `main` (`src/pro/catalog.ts`). It does not imply that similarly named older features are exact replacements for newer features.

Legend:
- **Present** — the historical source has the corresponding capability.
- **Partial / different scope** — related code exists, but the newer capability is broader or has a different interface/contract.
- **Not found in baseline** — no corresponding implementation was found in the inspected source tree.

## Present in the historical baseline

| Current catalog feature | Baseline source / evidence | Assessment |
|---|---|---|
| Auto Reconnect | `src-tauri/src/commands/reconnect.rs`; `docs/features/watcher.md` | Present. Reopens an app-launched Roblox client after a detected drop. Distinct from periodic Auto Rejoin. |
| AFK recordings | `commands/recordings.rs`, `data/recordings.rs`, `docs/features/recordings.md` | Present. Includes playback slots, TinyTask `.rec` import, after-launch and after-reconnect triggers. |
| Python scripts | `src-tauri/src/python/`, `src-tauri/python-sdk/`, `docs/features/python-automation.md` | Present. Python runtime, workspace, bridge, explorer, dashboard and inspector are in the source. |
| Discord alerts | `commands/webhook.rs`, `commands/discord_status.rs`, `docs/features/webhook.md` | Present. User-configured webhook, event notifications, status message and daily summary. |
| MultiAlt Live | `commands/live_view.rs`, `platform/windows/live_view.rs`, `docs/features/live.md` | Present. A separate Live grid/window is in the baseline. |
| Memory limit | `commands/memory_ceiling.rs`, `platform/windows/memory_trim.rs`, `docs/features/watcher.md` | Present. Per-client memory ceiling, Windows working-set trim and optional close-over-limit behavior. |
| CPU control | `platform/windows/optimization.rs`, `docs/features/performance.md` | Present in profile-driven form: process priority and Job Object CPU hard cap are implemented. The newer UI/controls may differ. |
| Background windows | `commands/focus_follow.rs`, `platform/windows/focus_follow.rs`, `platform/windows/live_audio.rs` | Present. Can trim memory for background Roblox clients and mute their audio; the baseline Cargo `standard` feature includes `memory-trim` and `live-audio`. |
| Best window size | `General.GridAutoFit` in `docs/features/settings.md`; `docs/features/ui-layout.md` | Present. Automatically selects a grid cell size that fits the windows across selected monitors. |
| Per-account settings | `src/components/accounts/AccountLaunchOverrides.tsx`, `platform/windows/client_settings.rs` | Present. Per-account launch overrides exist. |
| Batch actions | `commands/account_check.rs`, `commands/follow_user.rs`, `commands/account_api.rs`, `docs/features/accounts.md` | Present in the older UI. Includes account checks, friendship/follow actions and bulk password/e-mail operations. |
| Launch presets | `commands/launch_presets.rs`, `data/launch_presets.rs`, `docs/features/presets.md` | Present. Includes saved presets and scheduling. |
| Session history | `commands/session_history.rs`, `data/session_history.rs`, `docs/features/history.md` | Present. Records session joins, leaves and drop context. |
| Backups | `commands/backups.rs`, `docs/features/backups.md` | Present. Creates, lists and restores backups, with safety backup before restore. |
| Account creation | `src-tauri/src/chromium/signup.rs`, `signup_session.rs`, `docs/features/account-creation.md` | Present. Browser-assisted Roblox sign-up exists; a paid third-party generator is a separate, disabled-by-default path. |
| Avatars | `commands/avatars.rs`, `commands/avatar_batch.rs`, `docs/features/avatars.md` | Present in this baseline's default/full build. The Cargo `standard` feature list also includes `avatar-batch`; verify the exact release profile when packaging. |
| Groups | `commands/groups.rs`, `src/components/pages/GroupsPage.tsx`, `docs/features/groups.md` | Present. Includes group search and sequential batch join. |
| FastFlag presets | `src/utils/fastFlagPresets.ts`, `docs/features/performance.md` | Present. Includes graphics presets such as Nuke rendering, More FPS and Less video memory. |
| JavaScript scripts | `src/components/pages/ScriptsPage.tsx`, `src/scripting/`, `docs/features/scripts.md` | Present as a user JavaScript automation page with an editor and runtime. It is not necessarily identical to every enhancement in the newer PRO JavaScript workspace. |

## Partial or different scope

| Current catalog feature | Related baseline code | Why it is not an exact equivalence |
|---|---|---|
| Account status | `commands/account_check.rs`, `commands/agreements.rs` | The old app can check session validity and moderation state, and handles Roblox terms separately. The newer catalog describes a consolidated verdict/details workflow. |
| JavaScript workspace | `ScriptsPage.tsx`, `scripting/workerSource.ts`, `scripting/security.ts` | A JavaScript script editor/runtime exists, but the newer PRO description includes a richer Explorer, global functions, terminal and editor integrations. Verify each sub-feature independently. |
| Roblox website / WebView | `src-tauri/src/chromium/`, `docs/features/chromium.md` | The baseline has login and per-account Chromium windows. The inspected docs do not establish the newer in-app Roblox website page as an equivalent. |
| Drop report | `commands/session_history.rs`, `data/session_history.rs`, `docs/features/history.md` | Drop events and reason context are recorded, but the newer aggregated analytics dashboard (ranked reasons, timeline and diagnosis) is not the same thing. |
| Memory growth restart | `commands/memory_ceiling.rs` | Old Memory Ceiling trims working sets and can close a client that remains over a configured limit. It does **not** implement the newer “restart after memory growth” policy. |
| Overlay | `commands/live_view.rs`, `src/live/` | The baseline Live feature is a separate grid window for streaming. It is not the newer small always-on-top status overlay. |

## Not found in the inspected baseline

| Current catalog feature | Notes |
|---|---|
| Easy setup / one-click optimization | No matching end-to-end optimization wizard was found. Existing optimization settings are separate controls. |
| VIP link check | No corresponding automated validation feature was found. Existing favorites can store VIP server links. |
| Find my maximum / Easy setup max | No matching capacity-detection workflow was found. |
| Hide from recordings / capture privacy | The old app can hide account names in its list; that is not the same as excluding the app window/overlay from OBS or screen capture. |
| Custom gradient | No matching custom-gradient theme capability was found. |
| Usage report | No matching measured per-client usage analytics/report was found. |

## Build-edition note

The historical `src-tauri/Cargo.toml` declares:

```toml
default = ["full"]
standard = ["avatar-batch", "live-audio", "memory-trim", "python-scripts", "python-dev-pipe"]
full = ["standard", "nexus", "webserver"]
```

In this historical project, `full` means `standard` plus Nexus and Web API. It is not the newer PRO subscription model. The release workflow and feature flags still need to be reviewed before producing a distributable fork installer.

## Verification limits

- This document was made by inspecting source and feature documentation at the exact historical commit.
- It does not claim that every feature builds or works on the current Windows/Roblox release.
- GitHub Actions typecheck/tests are separate evidence and must be checked by commit.
- No local MSI, runtime test with Roblox, code-signing, updater-key setup or VirusTotal scan is claimed here.
