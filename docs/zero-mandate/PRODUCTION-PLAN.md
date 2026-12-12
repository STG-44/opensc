# Zero Mandate — production baseline and vertical slice 0.1

2026-12-13. Owner approved closing the initial broad design phase and moving to implementation. This document consolidates execution order without replacing canonical Campaign and Locations v0.6, MasterPlan v0.9 or MissionDesign v0.3. The subsystem documents remain the detailed design references. No new campaign, content counts, hardware requirements or release authorization. The current graphics scope remains raster-only.

## Definition of vertical slice 0.1

An independent original-content playable loop: new campaign -> briefing -> peaceful CH01 in M01 Still Water (existing 4 x 4 km district, focused authored area) -> review lease -> register property -> compare archive documents -> report to team -> actual debrief -> persistent rented HQ -> save/reload -> return visit. Preserve optional Otto lamp repair and remembered help; a dry room is an offer, not automatically acquired property. Preserve existing temporary two-character controls until original roster/rig content is ready. No mandatory firefight, invented injury, invented starting balance or payment. Other canonical optional tasks may be staged without changing main objectives.

Required at the independent demo gate: original or appropriately licensed menu, character rigs/wardrobe, necessary props, localized UI and sound; no installed original-game requirement; responsive multi-selection and direct control, active pause, individual inventory, minimal hiring/ledger/HQ view, stable identity and transactional mission outcome, persistent world/relationship fixture, separate campaign save, representative raster Low performance checks. Only necessary art and systems, not entire catalogs. The existing legacy training and M01 checkpoint must still work. A technical internal playtest may use current temporary content; it is not the independent demo.

Deferred from 0.1: full 16 maps/30 chapters, all 339 catalog candidates, all 36 skills, full property market/insurance/debt, detailed medical careers, multi-region freight, full GUI editor/mod SDK, advanced AI, all vehicle modules, surround, expensive effects and detailed ragdoll. No RT at any tier.

## Milestones and gates

| Phase | Deliverable | Exit condition |
|---|---|---|
| A | Domain baseline and resource dependency audit | ZM-001 validated independently; ZM-006 dependency inventory started |
| B | CH01 campaign adapter, saves, stable squad and HQ | Repeat report/outcome/reload cannot duplicate lease, funds, flags or people; existing scene checkpoint preserved |
| C | Minimal independent asset pipeline | Native menu/scene path, original character fixture, historical metadata and focused M01 reference register; no private original archives |
| D | 0.1 vertical slice | Complete CH01/revisit loop, original assets, basic inventory/ledger/hiring, UI, weather/raster/audio and performance checks; release review if later authorized |
| E | Connected operations | First regional expansion, bounded economy, transport, medical, skills and service integration, consistent calendar |
| F | Full campaign and extensions | Incremental remaining districts, approved content, advanced systems, historical/rights and platform review; no release date implied |

## Task dependencies

Direct prerequisites below are proposed engineering dependencies, not a requirement to complete the entire earlier feature before starting an isolated fixture. For split tasks, only the needed minimal interface is a hard prerequisite. ZM-032 minimal journal can be developed alongside ZM-001–005; full wage/lease UI follows the HQ. ZM-006, 040 and raster/asset audits can proceed in parallel with domain work. ZM-041 is a per-release content gate, not a requirement for every optional system to ship. Review dependencies when local code or canonical documents reveal a conflict.

| Task | Direct prerequisite IDs | Phase |
|---|---|---|
| ZM-001 | None | A |
| ZM-002 | ZM-001 | B |
| ZM-003 | ZM-001, ZM-002 | B |
| ZM-004 | ZM-001, ZM-002 | B |
| ZM-005 | ZM-003, ZM-004 | B |
| ZM-006 | None | A/C |
| ZM-007 | ZM-001, ZM-003 | D/E |
| ZM-008 | ZM-007 | E/F |
| ZM-009 | ZM-003, ZM-007, ZM-032 | E |
| ZM-010 | ZM-005, ZM-009, ZM-032 | E |
| ZM-011 | ZM-004, ZM-005, ZM-007 | D |
| ZM-012 | ZM-003 | D |
| ZM-013 | ZM-012, ZM-007, ZM-032, ZM-036 | E/F |
| ZM-014 | ZM-003 | D |
| ZM-015 | ZM-014, ZM-018, ZM-032 | E/F |
| ZM-016 | ZM-003, ZM-012 | D |
| ZM-017 | ZM-016, ZM-005, ZM-032 | D/E |
| ZM-018 | ZM-006, ZM-014 | D |
| ZM-019 | ZM-018, ZM-007, ZM-024 | E/F |
| ZM-020 | ZM-014, ZM-006 | D |
| ZM-021 | ZM-020, ZM-019, ZM-013 | F |
| ZM-022 | ZM-001, ZM-006 | C/D |
| ZM-023 | ZM-022, ZM-016, ZM-014, ZM-040 | F |
| ZM-024 | ZM-006 | C/D |
| ZM-025 | ZM-024, ZM-018, ZM-022 | E/F |
| ZM-026 | ZM-012, ZM-016, ZM-018 | D/E |
| ZM-027 | ZM-026, ZM-009, ZM-030 | E/F |
| ZM-028 | ZM-006, ZM-024 | C/D |
| ZM-029 | ZM-028, ZM-014, ZM-007, ZM-009 | E/F |
| ZM-030 | ZM-001, ZM-005 | D/E |
| ZM-031 | ZM-030, ZM-032, ZM-009, ZM-017 | E/F |
| ZM-032 | ZM-001 | B/D |
| ZM-033 | ZM-032, ZM-007, ZM-017 | E/F |
| ZM-034 | ZM-001, ZM-003, ZM-007, ZM-032 | D/E |
| ZM-035 | ZM-034, ZM-012, ZM-026 | E/F |
| ZM-036 | ZM-001, ZM-003, ZM-007, ZM-032 | E |
| ZM-037 | ZM-036, ZM-013, ZM-009 | F |
| ZM-038 | ZM-002, ZM-003, ZM-016 | D |
| ZM-039 | ZM-038, ZM-007, ZM-036, ZM-026 | E/F |
| ZM-040 | ZM-006 | C |
| ZM-041 | ZM-040, ZM-006 | D/F |

Dependency graph check: 41 unique task IDs, all referenced prerequisites present, acyclic under topological sorting. This is a documentation check, not a build.

## First engineering task: ZM-001

Use a small pure Rust domain library inside the existing shadow-model-viewer package; no Bevy entities, asset loading, scene UI or new dependencies. The inspected package already depends on serde/serde_json. It has binaries but no src/lib.rs at the inspected revision. Proposed new lib.rs exports campaign; later ZM-002 connects the adapter to shadow-game. Keep the workspace/lockfile and legacy binaries unchanged.

Minimum: typed nonzero IDs, separate profile references, company roster, unique item ownership/location, checked integer pfennigs, revisioned CampaignState, active deployment reservation, MissionOutcome with unique ID and validated member references, exactly-once settlement and serialization round trip. A stored identical outcome replay is a no-op; conflicting reuse of ID or stale/wrong campaign/deployment/revision is rejected without mutation. A single active deployment is a deliberate first-slice limitation; multiple groups, real journal, item transfers, calendar dates and disk saves are later tasks. Proposed elapsed time is campaign-relative minutes, not an invented date or time zone. The CH01 adapter must map actual canonical string IDs and source progress; do not introduce new story flags merely from the generic fixture.

A candidate source patch is provided in [drafts/ZM-001.patch](drafts/ZM-001.patch). It adds a library target and pure campaign module with tests. It is deliberately stored as non-executable review material, not applied to main: the authoring environment lacks the Rust toolchain and the user's local worktree. Review before applying. On the development computer inspect git status/current head and local canonical documents, ensure no conflicting lib/module already exists, and run baseline checks. Then:

```sh
git apply --check docs/zero-mandate/drafts/ZM-001.patch
git apply docs/zero-mandate/drafts/ZM-001.patch
cargo fmt --manifest-path engine/Cargo.toml --all
cargo test --manifest-path engine/Cargo.toml -p shadow-model-viewer --lib --locked
cargo clippy --manifest-path engine/Cargo.toml -p shadow-model-viewer --lib --all-targets --locked -- -D warnings
```

Run the existing appropriate workspace/legacy checks as well before publishing executable changes. If the patch conflicts, adapt it rather than overwriting local work. Verify actual results, record limitations and update DEVELOPMENT-STATUS.md. Do not mark ZM-001 done until the tests and applicable checks pass. Next ZM-002 only after that. Do not deploy or change launcher channels.

## Definition of done for each engineering change

Small scoped change; review canonical and source contracts; test invariants and failure cases; record actual commands and results; preserve legacy and data compatibility; update status in same validated commit; no unsupported FPS, compatibility or historical claims. For new content, verify original/licensed assets and HistoricalProfile. Keep major design expansion deferred until the vertical slice is playable.
