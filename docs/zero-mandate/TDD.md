# Technical design — integration into OpenSC

Baseline design v0.2. Review actual branch before making changes. Keep Rust/Bevy toolchain pinned as the workspace specifies; do not upgrade merely for UI. Existing docs and code are the source of truth for implemented behavior.

## Current integration points

- [Engine overview](../../engine/README.md), [M01 playtest](../../engine/docs/M01-TERRAIN-PLAYTEST.md), [M01 layout](../../engine/assets/m01/blockout.json), [tactical systems](../../engine/docs/TACTICAL-SYSTEMS.md).
- In engine/crates/shadow-model-viewer/src/: training/m01/mission.rs holds CH01 progress and report; training/m01/save.rs has local versioned scene checkpoint; training/m01/squad.rs holds Vec members, u8 selection mask and indexed commander. roster.rs fixes portraits to two legacy characters; inventory.rs and inventory_ui.rs cover limited original training items. frontend.rs reads original menu and requires game-dir. Existing training combat, perception, vehicle and inventory functionality is not automatically available in M01.
- Reuse navigation, rendering, environmental simulation, existing world, localization and release tooling where practical. Keep original format readers isolated from new content. No wholesale file moves or crate renames in first sprint.

## Domain boundary

Start with an isolated Rust domain module or a small crate after examining workspace rules. Proposed names are not fixed API. No Bevy Entity IDs in persistent data. Use stable typed CharacterId, ItemInstanceId and ItemDefinitionId (and later VehicleId), profiles separate from state, CompanyState and CampaignState with schema version, campaign ID, revision, calendar, headquarters, roster, assets, ledger, plot/faction flags. Character state includes availability and personal container references. Money uses integer pfennigs and checked arithmetic. Inventory ownership is distinct from a single valid physical location; no duplicate IDs or invalid references.

Outside an operation, CampaignState is authoritative. Commands validate before mutation; failed commands leave state unchanged. Deployment snapshots selected people, items, mission and base revision; reserve them against simultaneous assignment. Runtime maps stable IDs to scene entities and owns active tactical changes. Checkpoint links to campaign ID/revision and deployment ID. Final MissionOutcome carries a unique ID and applies transactionally once. Re-opening a debrief must never duplicate reward, loot, injury or flags. Reject stale/mismatched outcomes; do not silently lose state on reload.

Separate versioned campaign save from legacy M01 checkpoint. Validate schema and references, reject unsupported versions and corrupt data, write atomically using temporary file and safe replacement, preserve old saves. Plan migration explicitly. Preserve legacy mode and its original-data workflow. Native content path eventually loads original profiles/models/UI/audio/maps without installed Shadow Company, even for menu; do not claim independence before this works.

## Future extensions

VehicleState, compatible VehicleConfiguration, seat assignments and cargo containers use the same stable item/ownership model. Reserve each seat and person only once. MedicalStatus, InjuryRecord, EvacuationJob, TreatmentPlan and LedgerEntry/ObligationId track costs, time and outcomes. Proposed game states Available -> Injured -> Evacuating -> Treatment -> Rehabilitation -> Available / RestrictedDuty / Retired; death separate when allowed. Legal transitions, atomic seat/person reservation, no double charge or deployment while unavailable. Persist random results or their deterministic state; never reroll when reading reports. Compare ordinary vs medical transport with controlled fixtures: medically equipped vehicle cannot worsen modeled complication risk all else equal, medic bonus only if assigned/available. No real clinical doses or probabilities. Test medical events separately from peaceful CH01.

## Living-world integration

See [living world](LIVING-WORLD.md) for the proposed stable-ID district and NPC state, schedule/activity model, relationship memory, event-driven catch-up and active/nearby/off-screen simulation tiers. Extend canonical RelationshipSystem and CampaignState rather than maintain parallel authoritative stores. Deterministically commit intents and scheduled events once. Use existing weather, time, navigation and interaction systems. Profile before tuning budgets; protect mission-critical interactions and legacy checkpoints.

## Interactive environment integration

See [world interaction](WORLD-INTERACTION.md) for proposed stable object/component IDs, sparse district deltas, event-based damage/repair, synchronized visual/collision/navigation state and bounded physics. Reuse current gate/fence and navigation systems where practical. Integrate object inventory, ownership, service and repair state with the authoritative campaign and district records. No per-fragment persistent physics or uncontrolled full-map rebuilds; measure performance before expansion.

## Dialogue integration

See [dialogue system](DIALOGUE-SYSTEM.md). Use data-driven localized node graphs, side-effect-free conditions and typed validated commands; stable conversation, fact, offer and agreement IDs; meaningful journal history and idempotent effects. Reuse canonical relationship, evidence, campaign, inventory and ledger systems. Validate graph references and required story alternatives. No network or generative AI dependency for dialogue.

## Shared physics integration

See [physics system](PHYSICS-SYSTEM.md). Establish a common scene-query and fixed-step interface before changing existing controllers. Use stable IDs and coherent contact/damage/repair events, bounded runtime bodies, shared material/surface profiles and explicit state authority. Keep simulation separate from rendering and persistent campaign data. Audit dependency compatibility before selecting a solver; do not add one solely for design. Validate legacy regressions and synthetic fixtures, with measured performance.

## Audio integration

See [audio system](AUDIO-SYSTEM.md). Build on existing procedural weather audio and legacy hearing. Use data-driven emitters, listener modes, bus preferences, stable consequential sound events and bounded playback/geometry queries; keep gameplay hearing independent of device/mixer settings. Reconstruct loops from scene state, not audio handles. Audit backend/platform compatibility before promising spatial or multichannel features. Preserve legacy regression tests and measure actual output routing, performance and device fallback.

## World editor integration

See [world editor](WORLD-EDITOR.md). Share versioned map/scenario definitions, stable IDs and validation between editor, CLI and game runtime. Keep authoring baseline, scenario overrides and persistent district deltas separate. Preserve M01 coordinate conversion and save migration. Use isolated scratch playtests, atomic authoring saves, reversible edits, explicit migrations, reproducible builds and rights-aware asset manifests. Evaluate UI/dependency choices before implementation. Public mod packages are data-only by default and require separate compatibility and security validation.

## Raster graphics integration

See [graphics system](GRAPHICS-SYSTEM.md). Current scope is raster-only on all platforms and quality tiers: no hardware/software ray-traced rendering, RT settings or required RT extensions. Existing geometry queries for gameplay and screen-space effects remain valid. Reuse Bevy PBR/weather, shadow maps and environment probes; evaluate raster SSR/planar reflections and fog with fallbacks. Separate visual LOD from simulation, and implement actual sector streaming only after profiling and persistence validation. Preserve pinned dependencies and native platform targets until audited.

## AI integration

See [AI system](AI-SYSTEM.md). Reuse existing perception/hearing/navigation, stable character IDs, authoritative command validation and persistent knowledge/relationship records. Proposed layered role/routine, bounded goal selection and activity execution share a common model; independent decision jobs use immutable snapshots with ordered intent commits. Keep player authority and deterministic consequential state, bounded path/perception budgets and developer-only diagnostics. Exact architecture and difficulty weights require fixture testing.

## Animation integration

See [animation system](ANIMATION-SYSTEM.md). Keep existing SMF/BMF adapters and introduce a native versioned skeleton/clip contract with validated garment weights and sockets. Separate pose evaluation from movement authority; bounded IK and blend/LOD evaluation are presentation, while interaction markers dispatch validated idempotent commands. Persist meaningful action phase and stable references, not runtime bone handles. Measure skinning and pose cost before expanding the asset library.

## Character progression integration

See [personnel progression](CHARACTER-PROGRESSION.md). Use stable skill/qualification/role definitions and validated experience/training events within existing campaign state. Separate base competence, current condition and effective capability; qualification is not implied by a numeric skill. Reserve participant time and ledger funds atomically; apply completion and career events once. Keep legacy profile/skill behavior isolated and validate schema migrations. Personnel views read the authoritative state.

## Economy integration

See [company economy](ECONOMY-SYSTEM.md). Use integer pfennigs, a balanced authoritative journal, stable transaction/obligation IDs, explicit cash vs accrual and reservation state, and atomic validated payment/inventory/contract commands. Calendar catch-up applies obligations once; UI reports derive from ledger. Preserve canonical contract transitions and save compatibility. Advanced historical policies and distress outcomes require research and scenario review.

## Character needs integration

See [character needs](CHARACTER-NEEDS.md). Use bounded condition records, activity intervals, authoritative weather/exposure and pure readiness queries. Integrate elapsed simulation time, not render frames; persist pending rest/provision jobs and apply validated inventory/ledger/condition events once. Reuse existing condition, relationship and calendar authorities. Schedule off-screen needs coarsely; prevent duplicate consumption and accommodation conflicts. Preserve pause, legacy saves and short-operation usability.

## Strategic logistics integration

See [logistics system](LOGISTICS-SYSTEM.md). Use versioned authored graph definitions, explicit transit locations, stable travel/shipment/reservation IDs and bounded route queries. Revalidate estimates before committing people, vehicles, cargo, funds and service capacity. Calendar events advance journeys and atomically reconcile arrival, costs and resource state once. Reuse inventory, condition, medical and ledger authorities; no duplicate locations or per-frame distant travel. Preserve canonical mission transitions, M01 revisit and legacy checkpoints.

## Communications integration

See [communications system](COMMUNICATIONS-SYSTEM.md). Use stable message/document/receipt IDs, per-recipient delivery state and knowledge provenance. Reuse existing fact, journal, inventory, calendar, agreement and ledger authorities. Apply validated receipt and analysis effects once; no omniscient state, duplicate items or actual RF/network dependency. Bounded event queues and explicit delivery failure preserve save compatibility, player control and authored alternatives.

## Historical metadata and validation

See [historical standard](HISTORICAL-STANDARD.md). Reuse MasterPlan HistoricalProfile with explicit date precision, variant/region availability, evidence scope, review and separate licensing/naming clearance. Share metadata validation with the World Editor and headless CI; pending placeholders are internal only, rejected/out-of-period placements fail independent release checks. Preserve stable IDs and legacy import. Do not treat a source link as permission to redistribute an asset.

## Presentation

Use real Bevy UI components, localized text and authored icons; do not use screenshot as interactive background. Default 16:9, test 1280x720, 1920x1080 and 21:9; preserve existing localization and use Russian/English for new content first. Scalable roster selection, no constant weapon panel, one roster in field inventory, no hidden-enemy information. Connect views to validated commands. Start with simple 2D screens; cinematic 3D previews are not a prerequisite for the vertical slice.

## Validation and release

Run applicable existing checks:
```sh
cargo fmt --manifest-path engine/Cargo.toml --all --check
cargo test --manifest-path engine/Cargo.toml --workspace --locked
cargo clippy --manifest-path engine/Cargo.toml --workspace --all-targets --locked -- -D warnings
```
Add domain unit tests for ID uniqueness, validation, serialization, money, atomic commands and idempotence. Check scene load/save, objectives, repeat visit, selection/formation, direct control, weather, legacy training and HUD. Use isolated profiles in native integration checks. Preserve CI platform matrix, profile CPU/GPU/memory and frame/input latency; parallelize independent work where measurable. Do not claim tested platforms or frame rates without actual results.

Keep MIT project code and dependency/terrain/font notices; retain M01 terrain attribution from repository. Never distribute original game archives. Track each new asset's provenance, license, version and release status. Concept images are visual references, not production 3D assets. Names/logos and third-party marks need clearance before release. Server channels and binary releases require separate instruction under AGENTS.md.
