# ZAIKIN Interactive launcher channels

Version 0.4.5 separates the two games and their active installations.
The launcher keeps its existing profile and application identifier so an
upgrade preserves the language, custom URLs, original data and overrides.

| Channel | Product | Manifest in /updates/ | Installation relative to the launcher profile |
| --- | --- | --- | --- |
| Test | Zero Mandate, first chapter | `manifest-test-v1.json` | `zero-mandate/test` |
| Legacy | OpenSC, original data required | `manifest-legacy-v1.json` | existing profile root |
| Prod | Reserved, no release | `manifest-prod-v1.json` | `zero-mandate/prod` |

A fresh installation opens Test. Existing Stable and pre-channel profiles
open Legacy. New game preferences migrate to Test. The old Stable and
New game URLs remain available to old clients. The unqualified
`manifest-v1.json` follows Legacy. Prod has its own v1 manifest with a
null release. It cannot fall back to either game.

Test starts `zero-mandate --campaign menu --language CODE` with no external
resource path. Only Legacy imports original archives. The launcher checks
on startup and before play, then silently every five minutes. A failed
background check backs off to ten, twenty and thirty minutes. A channel
change persists immediately and uses that channel's installed pointer.
The next scheduled check or play request checks the selected URL.
Only verified, previously confirmed content can run offline.

## Publication

Build the dedicated `zero-mandate` binary with the locked engine workspace.
Use `engine/scripts/package-game.py --zero-mandate` and the target's Cargo
metadata. Stage the resulting package with `scripts/publish_release.py`.
Reject mismatched targets, unexpected files, external data and mixed products.
Upload immutable payloads before using `scripts/publish_engine_channel.py`.
Guard each existing pointer with its current SHA-256, including the old
client alias when publishing Legacy. Keep the prior manifests for rollback.
The script verifies file sizes, digests and product entry points.

Launcher updates use the independent [signed index](LAUNCHER-UPDATES.md).
A manually distributed installer does not change the trusted key or signed
index. Only publish an automatic update after signing and verification.
