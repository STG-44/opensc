# Zero Mandate and OpenSC Legacy

ZAIKIN Interactive develops two Rust and Bevy games in this repository.
[Zero Mandate](docs/zero-mandate/README.md) is an original tactical campaign.
OpenSC Legacy is a reimplementation of Shadow Company: Left for Dead.
Both share engine code and a native launcher. They have separate entry
points, release packages and active installations.

[Zero Mandate download](https://shadow-test.zaikinagroup.ru/downloads/zero-mandate/) ·
[Launcher downloads](https://shadow-test.zaikinagroup.ru/#downloads) ·
[Engine](engine/README.md) · [Contributing](CONTRIBUTING.md) ·
[Changelog](CHANGELOG.md) · [OpenSC in Russian](README.ru.md)

## Install the launcher

[ZAIKIN Interactive 0.4.6](https://shadow-test.zaikinagroup.ru/#downloads)
is available for Windows x64, Linux x64, Intel Macs and Apple Silicon.
Install it manually once when upgrading from 0.4.3 or 0.4.5. Older clients
trust the previous signing key. The new launcher checks for signed updates
automatically. The game builds available for each platform are listed below.

## Play Zero Mandate

The **Test** channel in launcher 0.4.6 offers an Intel Mac build of the
first chapter, Still Water. Select Test and start a campaign from the menu. All game resources are included.
Use F5 to save and F9 to resume. See the [playtest guide](docs/zero-mandate/PLAYTEST.md)
for controls, the return visit and known limits. **Prod** is empty.

To run from source, use the engine workspace toolchain.

```sh
cd engine
cargo run --release --locked -p shadow-model-viewer --bin zero-mandate
```

## Play OpenSC Legacy

1. Choose **Legacy** in launcher 0.4.6 or **Stable** in older clients.
2. Select your own game installation or a supported MDF/MDS or ISO image.
   The launcher copies the supported data into the managed library.
3. Let the launcher install the engine, then select **Play → Training**.

The Legacy prototype supports training. Its full campaign and complete
compatibility with the original executable are still in development.
Original game archives remain outside release packages.

The launcher checks for updates on startup, before Play and every five
minutes while open. It remembers the selected channel and shared language.
Launcher self-updates require a signed release.
[Import details in Russian](docs/IMPORTING-RU.md) · [Update channels](docs/UPDATE-CHANNELS.md) · [Languages](docs/LOCALIZATION.md).

## OpenSC Legacy features

| Area | Implementation |
| --- | --- |
| Original resources | GUT archives, SMF models, BMF animation, MTF placement, PCX terrain and textures |
| Menus | Animated backgrounds and buttons, Unicode fonts, 15 UI languages, AVI playback with sound |
| Tactical controls | John and recruited Jack, selection, stances, group movement and obstacle detours |
| Training | Weapons and items, medical kit, armor, body carrying, fences, gates, Hummer and evacuation |
| Inventory | Original panel layout, equipment, backpack grid, ammunition indicators and skills |
| Radar | Live team markers, detected enemies, camera footprint, map lock/rotation, zoom and dragging |
| Visibility | Shared team sight, terrain/scenery occlusion and persistent radar exploration |
| Delivery | Verified versioned downloads, automatic updates and a private bug-report service |

The renderer uses Bevy's **wgpu** backend; Vulkan is verified on Linux.
The UI supports modern **16:9 and 21:9** windows starting at **1280×720**.

## Platforms

| Component | Build targets |
| --- | --- |
| Engine | Linux x86-64 / ARM64, Windows x86-64, macOS Intel / Apple Silicon |
| Launcher | Linux x86-64, Windows x86-64, macOS Intel / Apple Silicon |
| Update/report server | Linux container |

[Engine CI](https://github.com/STG-44/opensc/actions/workflows/engine.yml) builds
and checks all five Legacy engine targets. Native rendering and injected mouse/UI
scenarios are exercised on Linux; Windows and macOS still need hands-on
rendering checks. Current Linux engine packages target glibc 2.35+, while
launcher packages require glibc 2.39+. Compatibility with every distribution
and musl-based systems is not yet guaranteed.

## Repository

| Path | Purpose |
| --- | --- |
| [`engine/`](engine/README.md) | Rust **1.99.0**, Bevy **0.20.0**, resource readers, tools and game runtime |
| [`src/`](src/) | Native launcher, original-data import and update client |
| [`server/`](server/README.md) | Rust/Axum file delivery and private SQLite bug reports |
| [`crates/report-protocol/`](crates/report-protocol/) | Shared report validation |
| [`scripts/`](scripts/) | Packaging, release checks and installers |
| [`deploy/`](deploy/README.md) | Website and deployment references |

```mermaid
flowchart LR
    Original[Player's original data] --> Catalog[Asset catalog]
    Overrides[Replacement assets] --> Catalog
    Catalog --> Engine[Bevy game runtime]
    Server[Update server] --> Launcher[ZAIKIN Interactive launcher]
    Launcher -->|Legacy| Engine
    Launcher -->|Test| Campaign[Zero Mandate]
```

Start with the [contributor guide](CONTRIBUTING.md) and
[radar, visibility and navigation](engine/docs/TACTICAL-SYSTEMS.md).
Detailed implementation/research notes remain in the [Russian engine guide](engine/README.ru.md).

## Report a problem

Use the launcher's report function or [open an issue](https://github.com/STG-44/opensc/issues/new/choose).
Include the engine/launcher version, platform, reproduction steps and expected
result. A screenshot or short video helps with rendering and UI problems.

## Attribution and licensing

OpenSC is an independent recreation, not an official or endorsed release.
Original game data and trademarks belong to their respective owners.
Dependency and font notices are included in packaged builds.

Project-owned source code is licensed under the [MIT License](LICENSE).
Dependencies, fonts and original game assets retain their respective terms.
