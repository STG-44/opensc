# Changelog

Launcher and game versions are independent.

## Launcher 0.4.6 — 2026-12-27

- Distribute the ZAIKIN Interactive launcher for Windows x64, Linux x64
  and macOS on both Intel and Apple Silicon.
- Keep the OpenSC Legacy installation separate from Zero Mandate Test.
  The current Zero Mandate build targets Intel Macs. Prod remains empty.
- Start a new [signing key and update feed](docs/LAUNCHER-UPDATES.md).
  Upgrade manually once from earlier versions, including 0.4.3 and 0.4.5.
  The original signed index remains available to older clients.

## Engine 0.1.0-test.20261124.1 — 2026-11-24

- Press F6 during training to open controls for weather and time of day.
- Blend dense fog into the sky at the horizon.

## Launcher 0.4.3 — 2026-11-13

- Preserve the selected channel, language and future preferences across restarts and launcher handoffs.
- Open a verified newer cached launcher before reading the user profile, including offline starts.
- Check the launcher before updating or starting the game.
- Check silently every five minutes while open; back off to thirty minutes on failures without replacing ready text or disabling Play.
- Reuse unchanged verified files across releases and repair damaged installations without resetting preferences.

See [the update lifecycle](docs/LAUNCHER-UPDATES.md).

## Engine 0.1.0-test.20261113.1 — 2026-11-13

- Preview weather, time of day, and quality settings in the Test channel.
- Improve daylight fill on Low so shaded vehicles retain visible detail.
- Smooth snow coverage and wet surfaces.

## Launcher 0.4.2 and engine 0.1.0-test.20261103.3 — 2026-11-03

- Check updates on launcher opening and before Play, with no periodic polling.
- Save an explicit Stable/Test engine channel; default new and migrated profiles to Stable.
- Complete the selected channel update before starting the game, including switching back to an older stable release.
- Simplify launcher settings and remove duplicate main-screen actions.
- Share a saved language between the launcher and game across 15 UI locales, including Ukrainian, Simplified Chinese and Traditional Chinese.
- Bundle CJK UI fonts and preserve dynamic values and controls in translated text.

See [channel policy](docs/UPDATE-CHANNELS.md) and [translation scope](docs/LOCALIZATION.md).

## Engine 0.1.0-test.20261103.2 — 2026-11-03

- Restore live team markers, detected enemies and the camera footprint on the radar.
- Add north-up and camera-relative views, zoom and camera dragging with shared coordinates.
- Add obstacle detours for John and recruited Jack, continuous clearance and path revalidation.
- Detect enemies using original perception parameters, skills, stance, height and line of sight.
- Preserve explored radar terrain, hide lost contacts and prevent camera-only exploration.
- Provide English project/contributor documentation alongside Russian guides.

See [tactical systems](engine/docs/TACTICAL-SYSTEMS.md) for exact limits.

## Engine 0.1.0-test.20261103.1 — 2026-11-03

- Restore the original inventory layout, character browsing and skills.
- Show equipped weapons, rounds and grenades below portraits.
- Fill the backpack grid to the right frame on wide screens.
- Preserve running during interactions and use the original walking cycle.
- Add body placement animation and collision with crates, tables and barrels.
- Repair mirrored rear labels on original GRANITE and weapon crates.

## Launcher 0.4.1

- Import game folders, MDF/MDS and ISO into a managed library.
- Check for engine updates automatically and install verified versioned packages.
- Preserve original data and settings independently of executable updates.

Earlier notes remain in the [Russian project history](README.ru.md).
