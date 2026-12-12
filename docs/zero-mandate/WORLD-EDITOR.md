# Zero Mandate World Editor — design v0.1

2026-12-13. Owner approved an integrated map and scenario authoring tool. Working product name: Zero Mandate World Editor. Initial purpose is internal development; a public editor/mod SDK is a later goal subject to stability, licensing, security and owner approval. This document proposes requirements, not existing functionality. Preserve the 16-district/30-chapter campaign, original-content direction, peaceful CH01 and legacy OpenSC compatibility.

## Baseline inspected

- engine/assets/m01/blockout.json is a versioned authored layout with CH01, climate, revisit settings, arrival, road, headquarters dimensions and interaction IDs.
- engine/assets/m01/landscape.json contains seeded landscape, roads and building placements. M01 terrain playtest notes describe a 4 x 4 km district and 51 additional exterior building studies, not 51 playable interiors.
- training/m01/blockout.rs reads and validates its layout, and applies the known coordinate offset when using the bundled world. Preserve this transform and earlier checkpoints; do not silently shift coordinates or regenerate IDs.
- engine/crates/shadow-tools/src/main.rs provides existing CLI inspection/conversion commands for original maps, missions, models and other formats. It is not yet the proposed interactive editor. Terrain generation scripts and diagnostic playtest options already exist.
- Inspect full local code and MasterPlan v0.9 / MissionDesign v0.3 before choosing module boundaries. Do not replace tested pipelines without a demonstrated need. These observations are based on source reading, not an executed build.

## Core architecture: one district, many scenarios

MapDefinition contains the authored baseline geometry, terrain, water, roads, vegetation, structures, interiors, object placements, navigation affordances, zones and stable IDs. MissionScenario references a map ID/version and defines date/time, climate, entry/exit, selected actors, objectives, conditional events, starting state overrides, completion outcomes and canonical constraints. DistrictDelta contains persistent changes from gameplay, not authoring edits. Keep these three layers separate. A later visit uses the same map data plus recorded deltas and the appropriate scenario, not a duplicated map. CH01 and its 08:00 revisit are the first fixture.

Shared versioned definitions should be consumed by editor, validator, packager and runtime. Rendering and scene queries should reuse the Bevy engine where practical. Avoid editor-only preview behavior that contradicts actual game loading. Proposed dedicated Rust binary or crate with a small shared data library; name and UI framework are not fixed. Evaluate the pinned Bevy version and existing UI before adding dependencies. Editor-only tooling must not inflate the shipped game runtime or change the launcher channels.

## Workspace and proposed UI

A desktop workspace with a central 3D viewport, optional orthographic map view, scene hierarchy, property inspector, asset library, contextual tool bar, timeline/scenario view and diagnostics panel. Use the established visual identity for branding but prioritize legibility and professional authoring ergonomics over decorative in-game effects. Support selection, multi-selection, transforms, snapping, duplicate with new IDs, search/filter, grouping and visibility/lock controls. Provide undo/redo for authoring commands, dirty-state tracking, autosave/recovery and explicit save/export. Store editor preferences independently. Keyboard/mouse shortcuts and localization (English/Russian first) are proposed.

## Authoring modules

| Module | Scope |
|---|---|
| Terrain | Heightfield import, non-destructive elevation brushes, terrain materials, slopes and preview; attributed survey provenance and offline baking |
| Roads and water | Splines, road surface and junctions, paths, shorelines, authored water regions and terrain alignment |
| Vegetation | Seeded region painting, manual placement, season variants, exclusion masks, adjustable density and LOD preview |
| Architecture | Original modular buildings, floors, rooms, doors/windows, furniture, roof visibility, collision and interaction affordances |
| Asset library | Vehicles, characters, garments, equipment, props, materials, audio; stable definition IDs, thumbnails, tags, era and license metadata |
| NPCs | Spawn/place, appearance, household/workplace, wardrobe/vehicle links, routines, waypoints, services, directed relationships |
| Environment | Date/time, day/night, weather profiles and transitions, lighting, visibility, ambient audio and room/zone references |
| Interactive objects | Access, containers, ordinary actions, component condition, authored damage/repair and fictional service-state references |
| Scenario | Briefing, objectives, optional tasks, triggers, timed/conditional events, success/partial success/failure, entry/exit, repeat visits and explicit fallback |
| Dialogue | Authored localized node/choice graph, knowledge conditions, approved effects, promises and agreement references |
| Validation | Structured error/warning list, object/field navigation, reachability, performance and historical/content checks |
| Playtest | Start the actual game runtime from a chosen scenario or scratch preview using isolated save state; inspect selected events and outcomes |

Use bounded, typed, data-driven conditions and effects; do not require arbitrary scripting for normal scenarios. A graph editor can follow a simple property/JSON-based authoring flow. Exact tools and field coverage grow only when supported by tested runtime systems. The editor must not advertise unsupported features as playable.

## Terrain and asset workflow

Import common heightmap formats and georeferenced data through existing or reviewed offline conversion tools, preserving source metadata, license, vertical origin, coordinate convention and units. Keep original source separate from generated runtime data. Allow reproducible deterministic baking with stable seeds; non-destructive edits use explicit layers and cannot silently overwrite attributed source grids. Preserve M01 terrain notice and existing coordinate migration. Support ordinary asset imports such as glTF/GLB after format and engine compatibility tests. Original authored assets and documented licenses only; private legacy archives and original Shadow Company materials are excluded from independent content and public packages. Asset library should index rights, provenance, era constraints, dependencies, and production status; unresolved references may be preview placeholders but cannot pass release validation.

## Validation, undo and packaging

All authoring mutations are commands with explicit target IDs, validation and reversible changes where practical. Duplicate objects receive distinct IDs and reference remapping only when explicitly intended. Preserve existing stable references on ordinary edits. Validate uniqueness, finite coordinates/transforms, bounds, missing dependencies, unsupported versions, incompatible items, scenario dates, owner/access constraints, missing localization, broken dialogue edges, objectives without completion/fallback paths, invalid spawn/approach points, inconsistent collision/navigation, and unsupported runtime features. Distinguish static validation from actual playtest evidence; do not claim all branches reachable based solely on graph analysis. Structured diagnostics should be usable from GUI and command line for CI. Release validation includes asset rights/provenance and content manifest.

Save authoring files atomically, keep recoverable backups and explicit schema migrations. Never write into the live campaign save or installed legacy resources during preview. Use scratch profiles and explicit confirmation for replacing authored assets. Prefer readable version-controlled data and reproducible build outputs. Project manifest references map/scenario versions, dependencies and licenses; packaging uses validated assets and a deterministic manifest. No game-server deployment or binary release is authorized by an editor export.

## Modding direction

Plan a documented, versioned data/content extension interface with isolated project directories and namespaces; stable IDs must not collide with the base campaign. Allow custom maps, scenarios, campaigns, dialogue, vehicles and equipment through supported data/asset definitions as runtime support becomes available. Validate manifests, compatibility, paths, size limits, dependencies and rights. Reject absolute paths, traversal, unexpected executable code and untrusted arbitrary scripts by default. Data-only packages first, no automatic distribution, network service, multiplayer or public marketplace implied. Separate modded saves where compatibility requires it; removing a required mod gives a clear diagnostic rather than corrupting a save. The internal editor is the priority; public SDK and distribution policy are later decisions.

## Production sequence and tests

1. After stable campaign schema work, audit existing layout/landscape/terrain tools and extract or adapt a minimal shared schema and headless validator. Round-trip current M01 layout without semantic changes; preserve original IDs, offset and checkpoint compatibility. Use text/property editing if faster than building a full GUI.
2. Build a small editor MVP for M01: viewport, asset/scene list, transforms, property inspector, save/undo, date/weather/scenario preview and actual scratch-profile playtest. Verify the current CH01 and repeat visit. Do not block the vertical slice on a complete editor.
3. Add terrain/road/vegetation and modular interior authoring, scenario graph and dialogue tools, navigation checks and asset provenance, incrementally as runtime features arrive. Author M02/M03 with the shared pipeline when the vertical slice passes.
4. Expand the tool for remaining districts and public data-only mods only after schema stability, usability, rights review, validation and packaging tests.

Acceptance: existing M01 data loads unchanged; edit/save/reload retains IDs and coordinates; undo restores the prior authoring state; one map previews CH01 and revisit without geometry duplication; invalid references produce actionable diagnostics; editor and runtime agree on supported scene/scenario features; playtest never changes the live campaign save; versioned packages validate and can be rebuilt; no original private assets leak; legacy training remains unaffected; editor usability and runtime performance are measured. Exact GUI framework, import list, budgets, public SDK scope and release timing remain open.
