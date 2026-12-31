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


## Stage a complete Zero Mandate Test release

Run [Build Zero Mandate Test](../.github/workflows/zero-mandate.yml) on main.
Each job tests the engine, builds the standalone executable, packages it and
checks that a new campaign enters CH01. Download the five artifacts from the
same successful run. Verify their GitHub digests and extract each inner
`zero-mandate.zip` into a separate directory. The game does not use the
launcher installer archives. Check the source inventory against the intended
engine checkout before staging.

Use the five-platform guard from the repository root, with a fresh output
directory and the chosen game version in `VERSION`.

```sh
python3 scripts/publish_release.py --all-zero-mandate \
  --version "$VERSION" --notes "Still Water" --output "$STAGING/updates" \
  --package "windows-x86_64=$BUILDS/windows-x86_64" \
  --package "linux-x86_64=$BUILDS/linux-x86_64" \
  --package "linux-aarch64=$BUILDS/linux-aarch64" \
  --package "macos-x86_64=$BUILDS/macos-x86_64" \
  --package "macos-aarch64=$BUILDS/macos-aarch64"
```

The guard checks the package inventory, native executable format, target,
release profile and agreement on source hashes and build ID. Individual
development packages can still be staged separately. Staging is local.
Following approval and upload, use the current channel promotion tool to
update the Test pointer and the [marked site fields](../deploy/README.md).
