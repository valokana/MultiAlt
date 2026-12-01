# MultiAlt Unlocked — project baseline

## Project intent

MultiAlt Unlocked is an independent, community-maintained fork of MultiAlt. The goal is to maintain a usable free edition and keep user-facing functionality implemented by this fork available without introducing a paid entitlement requirement for those fork-maintained features.

This repository is a derivative work. Preserve upstream copyright and license notices, keep the GPL-3.0 license, and clearly identify modifications. Do not copy closed/proprietary code or bypass an upstream activation or licensing service. Features should be implemented from the GPL-licensed source or independently.

## Source baseline

- Upstream repository: https://github.com/luanmacea/MultiAlt
- Baseline commit: `12863fd3251265008f63459071e80bf1692d09de`
- Baseline source reference: v2.5.1-era source tree (the release points to this exact commit; use the SHA rather than relying on the ambiguous `v2.5.1-beta` tag).
- Manifest versions in this source tree: `package.json`, `src-tauri/Cargo.toml`, and `src-tauri/tauri.conf.json` each currently declare `2.0.0`. The v2.5.1-era label records upstream release provenance, not those internal manifest values.
- License: GPL-3.0 (see [LICENSE](../../LICENSE)).
- Working branch: `unlocked/2.5.1-base`
- Fork identity: `MultiAlt Unlocked` (`org.multialt.unlocked`), with a separate WiX upgrade code and `%LOCALAPPDATA%\\MultiAlt Unlocked` data folder.
- The first launch copies supported files and directories from the original `%LOCALAPPDATA%\\Roblox Account Manager` profile, including `backups/` (user ZIP archives) and `exports/` (account/history exports). No source files are deleted; existing destination files are not overwritten.
- Auxiliary version/isolations data (`RAMVersions.json`, `RobloxVersions/`, `IsolationBackup/`) is copied to the fork's `%LOCALAPPDATA%\\MultiAlt Unlocked` root.
- Tauri app-local data is also copied from the old identifier directory `com.luanmacea.roblox-account-manager` to `org.multialt.unlocked`, preserving Python runtime, Chromium profiles and WebView2 local data.
- Folder migration merges existing directories, copies only missing files via a temporary file followed by rename, never deletes the source, and can retry a failed directory migration on a later call. Close the upstream app before the fork's first launch so files are not being modified during migration.
- Updater manifests now resolve from this fork's `update-manifests` branch. A release must not be published until the upstream public signing key is replaced with a fork-owned keypair and the release workflow is audited.
- `createUpdaterArtifacts` is currently disabled so local MSI builds do not depend on signing material. The Tauri updater public key is still inherited in `tauri.conf.json`; it must be replaced with a new fork-owned public key before any release, with the matching private key stored outside the repository.
- The inherited release workflow now stays disabled unless the repository variable `MULTIALT_UNLOCKED_RELEASES_ENABLED=true` is explicitly set. Before enabling it, configure the fork-owned `TAURI_SIGNING_PUBLIC_KEY` and `TAURI_SIGNING_PRIVATE_KEY`; the workflow rejects missing keys and the known upstream public key. The inherited upstream site deployment is likewise disabled unless `MULTIALT_UNLOCKED_SITE_ENABLED=true`; the upstream Discord release-announcement workflow was removed.

The baseline contains the old feature implementations and does not contain the newer `src/pro` or `src-tauri/src/license` entitlement architecture. It is intentionally used as the foundation rather than trying to cherry-pick across unrelated/rebased upstream history.

## Baseline feature inventory

The following implementations are present in the baseline source tree:

| Area | Source entry points | Notes |
| --- | --- | --- |
| Auto Reconnect | `src-tauri/src/commands/reconnect.rs` | Reopens a dropped app-launched client for its previous destination; distinct from periodic Auto Rejoin. |
| AFK recordings | `src-tauri/src/commands/recordings.rs`, `src-tauri/src/data/recordings.rs` | Includes recording storage/playback and TinyTask import paths. |
| Session history | `src-tauri/src/commands/session_history.rs`, `src-tauri/src/data/session_history.rs` | Records session events and drop context; not the same as a later aggregated Drop Report dashboard. |
| Discord alerts/status | `src-tauri/src/commands/webhook.rs`, `src-tauri/src/commands/discord_status.rs` | User-provided Discord webhook, notifications and status/summary loop. |
| Live view | `src-tauri/src/commands/live_view.rs` | Separate Live window/view; not the later always-on-top overlay. |
| Memory ceiling | `src-tauri/src/commands/memory_ceiling.rs` | Per-client memory limit/trim and optional close behavior; not identical to a later Memory Growth Restart feature. |
| Python automation | `src-tauri/src/python/` | Python runtime, workspace, bridge, runs, dashboard, explorer and inspector modules. |
| Auto Rejoin / AFK | `src-tauri/src/commands/` | Keep periodic rejoin, AFK clicks and related behavior distinct from Auto Reconnect. |

Do not label these older features as exact equivalents of newer CPU-control, overlay, memory-growth-restart, or aggregated analytics capabilities without a separate implementation and tests.

## Build editions in the baseline

The baseline Cargo feature declarations are:

- `standard = ["avatar-batch", "live-audio", "memory-trim", "python-scripts", "python-dev-pipe"]`
- `full = ["standard", "nexus", "webserver"]`
- `default = ["full"]`

In this baseline, `full` means `standard` plus Nexus and Web API. It is not the newer PRO entitlement system. Preserve this distinction when documenting builds; do not silently equate the old editions with a subscription.

## Feature parity

The detailed source-presence comparison against the current upstream PRO catalog is in [FEATURE_PARITY.md](FEATURE_PARITY.md). It distinguishes historical equivalents from similarly named features with a different scope.

## Initial safety and release constraints

Before producing a public installer, the fork must get its own product identity and distribution configuration. In particular, review:

- Tauri `productName`, `identifier`, Windows WiX `upgradeCode`, and publisher metadata;
- updater public key, endpoints, update manifests, and release workflow;
- README download links, badges, site/Discord links, and project ownership references;
- package/Cargo/Tauri versions and lockfiles.

Do not ship an installer that could be mistaken for, overwrite, or attempt to update the upstream MultiAlt installation. Do not reuse upstream signing keys or updater endpoints. A local unsigned development build is not a distributable signed release.

## Work plan

1. **Baseline established:** complete — branch created from the exact source commit above and the upstream GPL-3.0 license preserved.
2. **Reproducible build:** pending — inspect toolchain/CI, run frontend checks and Rust checks, and record actual results. Do not claim a build passed until it has run.
3. **Fork identity (initial pass complete):** the product name, Tauri identifier, WiX upgrade code, data folder, updater repository, and README download guidance now belong to this fork. Signing-key setup and release-workflow audit remain blocked.
4. **Feature audit:** pending — map the baseline implementations to the current upstream feature catalog, marking each as present, partial, missing, or deliberately not equivalent.
5. **Maintenance:** add tests around restored/ported behavior and keep changes isolated in feature-specific commits.
6. **Release:** publish only from this fork, with its own signing material and update channel.

## First implementation priorities

After the fork identity and build are safe, prioritize preserving and testing the baseline functionality: Auto Reconnect, AFK recordings, session history, Discord webhook/status, Live view, Memory Ceiling, and Python automation. Port newer bug fixes only after checking their dependencies and adapting them to this branch; there is no shared Git ancestor suitable for a blind cherry-pick.

## Verification record

This document is an inventory based on source inspection. No local build, installer, runtime test, or antivirus scan is claimed by this commit.
