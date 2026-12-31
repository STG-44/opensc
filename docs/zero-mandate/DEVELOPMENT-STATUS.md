# Development status — shared handoff

Updated 2026-12-12. Inspected remote baseline before documentation: 76b8092243c950861db3139a0635053a7ec66758 (main). This documentation commit does not change executable source.

## Existing verified-by-reading baseline

- OpenSC Rust/Bevy workspace and existing launcher/update infrastructure.
- M01 Still Water 4 x 4 km terrain and rented HQ, two temporary legacy actors, CH01 document interactions, report, Otto side interaction, revisit and scene checkpoint. See linked code and playtest guide in TDD.
- Existing legacy training systems (not all available in M01). Current frontend still depends on original game resources.
- Design v0.2 and 14 visual directions agreed with qualifications; implementation remains outstanding.

## 2026-12-13 — vehicle catalog design update

Owner approved the full 83-entry [vehicle catalog](VEHICLE-CATALOG.md), including civilian traffic and regional variation, persistent individual vehicles, market/ownership distinctions and staged asset production. Selected historical era constraints checked against manufacturer and museum sources; local fleet presence, rights, prices and remaining variant research are open. Documentation only; no vehicle assets, code, compilation, server changes or tests. ZM-001 remains the next engineering task; do not expand mass asset production before the vertical slice.

## 2026-12-13 — arsenal design update

Owner requested an extensive period-authentic arsenal. Added [initial arsenal catalog](ARSENAL-CATALOG.md) with 91 named reference families/variants, civilian and noncombat equipment, historical/ownership gates, source anchors and implementation requirements. Individual selections are proposed pending historical verification; no new assets, code, tests or deployments. ZM-001 remains next.

## 2026-12-13 — clothing, uniforms and equipment design update

Owner requested clothing, equipment and uniforms. Added [equipment catalog](EQUIPMENT-CATALOG.md) with 165 proposed item families/reference variants, layered appearance and persistent pockets, civilian wardrobe variety, historical uniform gates and staged production. Selected official/museum references checked; individual variants, local issue, art rights, and balance remain open. Documentation only; no code, asset creation, tests or deployment. ZM-001 remains next.

## 2026-12-13 — living world design update

Owner approved independent NPC routines, professions, property, social links, remembered actions, weather reactions, services and persistence. Added [living world design](LIVING-WORLD.md), linked GDD/TDD, and staged ZM-012/013. Cross-checked canonical campaign v0.6 relationship principles and Otto example from the owner-held document; MasterPlan and MissionDesign still require local reconciliation. Proposed simulation types and tuning are not implemented. Docs only; no builds, tests, assets or deployment. ZM-001 remains next.

## 2026-12-13 — interactive environment design update

Owner approved interactive and destructible surroundings. Added [world interaction design](WORLD-INTERACTION.md), updated GDD/TDD and staged ZM-014/015. Reviewed campaign v0.6 persistence and first-demo constraints and current tactical systems notes on scenery/gates/navigation. Detailed damage model, budgets, object coverage and implementation sequence are proposed, not verified code. No build, tests, asset creation or deployment. ZM-001 remains next.

## 2026-12-13 — dialogue and negotiation design update

Owner approved dialogue and NPC interaction direction. Added [dialogue design](DIALOGUE-SYSTEM.md), linked GDD/TDD and staged ZM-016/017. Cross-checked campaign v0.6 relationship principles, Otto example, mandatory information fallback and canonical VIC break. Proposed graph model, UI, negotiation lifecycle and skills require implementation/scenario review. No new canonical scripts, executable changes, assets, tests or deployment. ZM-001 remains next.

## 2026-12-13 — unified physics design update

Owner approved a shared game physics direction. Added [physics design](PHYSICS-SYSTEM.md), linked GDD/TDD and staged ZM-018/019. Read engine workspace manifest, combat.rs, vehicle.rs, obstacles.rs and tactical systems documentation; existing combat/vehicle behavior is prototype/kinematic and training-scoped. Proposed fixed-step interface, fictional material effects, vehicle/weather interaction, water and pose behavior require tests and solver evaluation. No executable changes, dependencies, benchmarks, builds, tests or deployment. ZM-001 remains next.

## 2026-12-13 — audio design update

Owner approved spatial audio, headphone/multichannel direction, vehicle and surface sounds, environmental acoustics, weather/civilian ambience, adaptive music and NPC hearing integration. Added [audio design](AUDIO-SYSTEM.md), linked GDD/TDD and staged ZM-020/021. Read environment/audio.rs, hearing.rs, engine crate manifest and weather/tactical documentation; current procedural weather audio and legacy hearing are not a complete spatial sound engine. No source changes, backend selection, recordings, tests, device validation, benchmarks or deployment. ZM-001 remains next.

## 2026-12-13 — world editor design update

Owner approved a dedicated world and scenario editor, with eventual player-created content support. Added [editor design](WORLD-EDITOR.md), linked GDD/TDD and staged ZM-022/023. Read M01 layout/landscape data, blockout loader, shadow-tools CLI and terrain playtest notes. Existing authoring data and tools are a baseline, not a finished editor. Proposed shared schema, GUI, validation, isolated playtest and data-only mod packaging require implementation and review. No executable changes, dependencies, builds, tests or deployment. ZM-001 remains next.

## 2026-12-13 — raster graphics design update

Owner approved scalable graphics with no ray tracing for current development (including optional quality settings). Added [graphics design](GRAPHICS-SYSTEM.md), linked GDD/TDD and staged ZM-024/025. Reviewed current rendering, map limits, weather, vehicle weather, performance notes, workspace manifest, surface shader integration and relevant MasterPlan v0.9 hardware/graphics excerpts. Proposed raster reflection/fog options and quality levels are not implemented or benchmarked by this change. No code, dependency, assets, build, tests or deployment. ZM-001 remains next.

## 2026-12-13 — AI design update

Owner approved individual and group AI for civilians, company personnel, opponents and independent organizations; fair difficulty based on behavior. Added [AI design](AI-SYSTEM.md), linked GDD/TDD and staged ZM-026/027. Reviewed tactical systems documentation and canonical campaign/MasterPlan relationship excerpts. Proposed layered decisions, player authority, memory, condition and organization policies require implementation and balancing. No executable changes, dependencies, training, tests, benchmarks or deployment. ZM-001 remains next.

## 2026-12-13 — animation design update

Owner approved unified animation direction, smooth blending, IK, terrain-adaptive movement, condition, interaction, vehicle/casualty transport, dialogue gestures and ragdoll. Added [animation design](ANIMATION-SYSTEM.md), linked GDD/TDD and staged ZM-028/029. Reviewed motion.rs, rig.rs, player.rs and BMF, movement, body-carry and performance documentation. Legacy rigid-part clips/blending are a baseline, not native skinned characters or live casualty transport. Proposed skeleton/clip contract, interaction markers and LOD require testing. No source changes, assets, dependency decisions, builds, tests or deployment. ZM-001 remains next.

## 2026-12-13 — personnel progression design update

Owner agreed to continue classless skills and individual careers. Added [personnel progression design](CHARACTER-PROGRESSION.md) with 36 proposed competencies, separate attributes/condition/qualifications, verified experience, training reservations and voluntary reassignment; linked GDD/TDD and staged ZM-030/031. Reviewed GDD, MasterPlan v0.9 excerpts, roster.rs and legacy medical documentation. Numeric bands, catalog selection and progression tuning remain proposals. No source changes, biographies, assets, builds, tests or deployment. ZM-001 remains next.

## 2026-12-13 — expanded economy design update

Owner approved company economy direction. Added [economy design](ECONOMY-SYSTEM.md), linked GDD/TDD and staged ZM-032/033. Reviewed existing GDD/TDD and campaign v0.6 §8 excerpts; preserve modest rented HQ, DM ledger, canonical VIC break and optional contracts. Proposed balanced journal, bank/cash, settlement, employment, assets, tax/insurance abstraction and distress model require implementation; historical rates, prices and bankruptcy outcomes remain open. No source changes, numeric balance, builds, tests or deployment. ZM-001 remains next.

## 2026-12-13 — character needs design update

Owner approved food, hydration, sleep, hygiene, rest, thermal comfort, psychological condition and team relationships without excessive micromanagement. Added [character needs design](CHARACTER-NEEDS.md), linked GDD/TDD and staged ZM-034/035. Reviewed MasterPlan v0.9 §20.3, personnel and equipment documents. Proposed autonomous provisioning, bounded readiness, shelter/accommodation, elapsed-time persistence and team cohesion require implementation and balance. No new code, assets, numerical tuning, builds, tests or deployment. ZM-001 remains next.

## 2026-12-13 — strategic logistics design update

Owner approved connecting the 16 districts through persistent strategic travel and logistics. Added [logistics design](LOGISTICS-SYSTEM.md), linked GDD/TDD and staged ZM-036/037. Reviewed current roadmap/economy and campaign/MasterPlan map-scale excerpts. Proposed graph, transit state, reservations, shipments, fuel/time, regional services and recovery share existing domain authorities. Exact geography, era-specific routes/schedules, prices and transport availability remain open; no code, assets, tests or deployment. ZM-001 remains next.

## 2026-12-13 — communications design update

Owner approved period communications and information management. Added [communications design](COMMUNICATIONS-SYSTEM.md), linked GDD/TDD and staged ZM-038/039. Reviewed dialogue/equipment definitions and MissionDesign v0.3 CH01 document/report excerpts. Proposed abstract channel availability, per-recipient delivery, provenance, correspondence and analysis share existing knowledge/inventory/calendar authorities; historical equipment and services, UI and tuning remain open. No source changes, assets, builds, tests or deployment. ZM-001 remains next.

## 2026-12-13 — historical authenticity standard

Owner approved a unified historical standard. Added [historical standard](HISTORICAL-STANDARD.md), linked GDD/TDD and staged ZM-040/041. Reviewed MasterPlan v0.9 A.9 and Campaign v0.6 §2 excerpts, and checked Bundesbank, Federal Government, LeMO, Deutsche Bahn and Haus der Geschichte institutional references for limited historical anchors and research directions. Proposed HistoricalProfile workflow, M01 reference priorities and release gates require implementation. No individual audit of all 339 catalog candidates, legal clearance, new assets, source changes, builds, tests or deployment. ZM-001 remains next.

## 2026-12-13 — production transition and ZM-001 candidate

Owner approved transition to implementation. Added [production plan](PRODUCTION-PLAN.md) with all 41 task dependencies and 0.1 acceptance gates. Checked graph uniqueness, reference completeness and acyclicity. Read actual workspace/package manifests, game.rs, M01 mission/checkpoint modules and canonical CH01 excerpts. Prepared [ZM-001 candidate patch](drafts/ZM-001.patch) adding a pure campaign library and six unit-test functions, but it is not applied to executable source: this environment has no cargo/rustc or user's local worktree. It has not been compiled, formatted or tested. Review and apply locally only after baseline checks; no claim that ZM-001 is complete. No deployment or server changes.

## 2026-12-13 — M01 / ART01 village exterior playtest on main

The owner requested different homes and a review of parked cars. This work
started on 76b8092 and was reconciled with the documentation at 5a495e1.
All 51 existing sites and road centrelines are unchanged. The 25 cottages
now use five facade and roof variants. All 26 homes and nine service or
civic buildings have an approach from the road. Three building terraces
and five roadside bays use local grading. The main street has paths behind
the parking bays, shop and clinic details and lamps. The [playtest guide](../../engine/docs/M01-TERRAIN-PLAYTEST.md)
records the limited historical evidence and pending variants.

Local checks on macOS using the transfer toolchain from `engine/` passed.

- `cargo fmt --all --check`, `cargo test --workspace --locked` (766 passed),
  `cargo clippy --workspace --all-targets --locked -- -D warnings` and
  `cargo build --locked -p shadow-model-viewer --bin shadow-game`.
- Checked the projected roof area and shelter triangles, travel direction,
  crossfall, passage on each side of the five cars, garden boundaries and
  routes through the gates to all 35 front steps.
- Reviewed Low daytime and evening renders on Mac. Replayed both Otto
  branches and the revisit, loaded and re-saved five older checkpoints,
  and compared the unchanged legacy training scene report byte for byte.

Only HQ has an accessible interior. Cars are scenery. Old positions inside
new obstacles can fail save validation. The historical register is preliminary.
No fleet selection, full HistoricalProfile validator, performance benchmark,
new campaign library, server update or public binary release is included.
ZM-001 remains next. The draft passed `git apply --check` only.

## 2026-12-13 — ZM-001 complete and ZM-006 dependency inventory started (main)

Adapted the reviewed draft as the package's pure Rust campaign library. Typed
IDs, checked pfennigs and minutes, roster, item owners and locations, one
reservation and exactly-once settlement are independent of Bevy entities and
UI. Deserialization replays deployments and settlements in order, rejecting
unavailable members, invalid reservations, conflicting IDs and stale revisions.
This avoids trusting derived totals or cloning the complete history per command.
No dependency or lockfile change. The draft is historical and should not be applied again.

On Intel macOS the baseline passed 766 workspace tests. After the change
`cargo fmt --all --check`, the locked package library tests (10),
`cargo clippy -p shadow-model-viewer --lib --all-targets --locked -- -D warnings`,
`cargo test --workspace --locked` (776) and workspace all-target Clippy
with warnings denied passed. Other platforms are delegated to CI.

Initial ZM-006 audit of the original resource dependencies

- `game.rs` defaults to the archive-backed `frontend.rs`. Provide a native entry
  and original localized screens without changing this Legacy entry.
- `training.rs` opens a catalog before M01. Branch before opening it.
  The M01 grid, procedural landscape, climate and chapter layout are bundled.
- `training/m01.rs` derives both temporary players from a legacy mission and
  MTF. Replace the templates, profiles, textures, rig and clips with original
  fixtures while retaining the movement, stance and selection adapters.
- Legacy roster portraits, inventory art and audio must remain isolated.
  Verify the independent path with no game directory, overrides or legacy
  environment, including actual rendering and a save/revisit cycle.

No chapter adapter or disk save in this change. No deployment.

## 2026-12-19 — ZM-002 on main — Settle Still Water from the existing CH01 report

Added the opt-in `--campaign new` adapter. The four existing objectives,
optional Otto interaction, leased M01 base, archive mismatch and archivist
lead feed one campaign result. Early or duplicate reports and a return
visit cannot settle it again. No starting payment or new chapter content.

macOS Intel checks passed with `cargo fmt --all --check`, `cargo test
--workspace --locked` (780), workspace all-target Clippy with warnings
denied and a locked shadow-game build. A 110-second player simulation
through Otto, the lamp, all four objectives and a repeated report produced
one settlement. The original training scene JSON matched the baseline
byte for byte. Two temporary actors still require the original game
directory. Campaign disk persistence follows in ZM-003.

## 2026-12-19 — ZM-003 on main — Save the campaign journal and CH01 scene atomically

Use `--campaign new` or `--campaign continue` with the temporary game
directory. F5 and F9 use `game/zero-mandate.json` under the profile,
separate from OpenSC checkpoints. Override with `--campaign-file PATH`.
Player diagnostics write a snapshot only when that path is explicit.
Use `--m01-revisit on` with continue after reporting, or V in gameplay.

Format 1 stores the validated journal, its campaign/revision/deployment
link, the team, pending orders, weather, camera and chapter together.
A bounded read, checksum and CH01 replay precede restoration. Unrecognized
files are refused. Writes sync a sibling temporary file before replacement.

macOS Intel passed workspace formatting, 782 locked tests, all-target
Clippy with warnings denied and the locked shadow-game build.
`python3 engine/scripts/check_zm_campaign.py GAME --game-dir DATA`
verified a multi-process arrival, report, revisit, reload, file collisions,
truncation, version, checksum and link failures. The OpenSC playtest passed
both Otto branches and five older map checkpoint migrations. The active
chapter still uses two temporary actors. Other platforms remain unverified locally.

## 2026-12-19 — ZM-004 on main — Keep squad control bound to character identities

CH01 assigns typed identities to the two spawn roles. Selection and
promotion operate on members directly. The legacy eight-bit mask remains
in the OpenSC checkpoint. Campaign format 2 records identities and
individual selection. Loading translates commander, camera follow,
selection, orders and positions together. Format 1 migrates its fixed pair.

macOS Intel passed workspace formatting, 784 locked tests, all-target
Clippy with warnings denied and the locked shadow-game build. The new
fixtures cover 2, 8, 12 and 70 members, promotion, duplicate IDs,
reversed spawn order and format 1 migration. The separate-process CH01
script, OpenSC return routes and five older scene migrations passed.
Only the two-person party is playable. Large-unit rendering, pathfinding
performance and roster UI still need field tests. CI skipped at owner request.

## 2026-12-19 — ZM-005 on main — Show the live HQ debrief and personnel in CH01

Tab opens HQ. The report opens its debrief automatically. The two
localized tabs show the lease, archive lead, elapsed time at settlement,
Otto's offer when made, commander and assignment or availability. Use
the buttons or 1 and 2, then Tab or Escape to return. The overlay freezes
squad movement and mission weather without changing the saved pause.
Use `--campaign-view hq` or `--campaign-view personnel` for UI checks.

macOS Intel passed workspace formatting, 788 locked tests, strict
all-target Clippy, the locked shadow-game build, the multi-process CH01
test, both OpenSC return routes and five checkpoint migrations. Rendered
the Russian debrief at 1280 × 720 after loading a completed campaign.
Current actor names and models are still temporary. Hiring, inventory and
financial terms are outside this view. GitHub builds skipped.

## 2026-12-19 — ZM-006 on main — Launch Still Water with an original menu and native actors

The [local playtest](PLAYTEST.md) now supports `--campaign menu`, `new`
and `continue` before any original catalog access. The title screen uses
the live M01 scene with temporary portrait lights. Keller and Weber use
original articulated meshes, procedural locomotion, posture transitions
and the existing player and group controls. The two former playtest
models migrate only for the matching roles. Legacy entry points remain.

macOS Intel passed formatting, 792 locked workspace tests, strict
all-target Clippy and a locked shadow-game build. Ran the CH01 script from
an empty directory with an isolated profile and no original game path,
including settlement, revisit, reload and negative cases. Loaded a
pre-native completed chapter with both roles intact. Rendered the Russian
menu and a close field view at 1280 × 720. The Legacy training export
matched byte for byte. Both return routes and five older scene migrations
passed. CI was skipped. No server or binary publication.

These are provisional characters and clothing. Full art, asset review,
inventory, hiring, ledger, performance and other platform tests remain.
The independent launch is a development playtest, short of demo 0.1.

## 2026-12-19 — ZM-040 on main — Screen historical variants and rights for the M01 reference register

Added the [M01 register](../../engine/assets/m01/history.json) and a
renderer-independent HistoricalProfile screen for year, region, scenario,
variant, evidence links, scoped review notes, authenticity and permissions.
The vehicle research entry assigns no vehicle to the company. Existing
fixtures still require art and rights review. The screen covers recorded
profiles only, with year precision. Full placement review remains ZM-041.

macOS Intel passed workspace formatting, 15 library tests, 797 locked
workspace tests including the library, strict all-target Clippy and
the locked shadow-game build. The screen_m01 example admitted all 11
development entries and correctly rejected all 11 in release mode.
Checked the terrain notice, mission brief and Volkswagen model data
within their documented scope. No release clearance. CI skipped.

## 2026-12-19 — ZM-007 on main — Track cargo and seats and issue the CH01 cabinet supplies

Company items have a single location separate from ownership. The
journal validates transfers, capacity and passenger reservations. The
transport fixture retains condition and fuel but grants no vehicle to the
company. After reporting, I opens the cabinet, Q switches recipient and
J or M issues or returns the work jacket or first aid kit. Campaign
format 3 migrates the earlier two journal formats after replay. Tactical
wear, consumption, full transport simulation and prices remain open.

macOS Intel passed workspace formatting, 804 locked workspace tests,
strict all-target Clippy, a locked shadow-game build and the CH01 script.
Tests include live input, stable item ownership after reload and invalid
seat and fuel cases. Legacy return routes and five older checkpoint
migrations passed. Training JSON matched byte for byte. A locked Mac
returned black window screenshots, so campaign diagnostics now use an
offscreen texture. Verified the Russian inventory at 1280 × 720 after
loading a pre-inventory save. The diagnostic camera still needs a
shadow LOD origin. CI skipped.

## 2026-12-20 — ZM-032 on main — Reconcile HQ finances with campaign events

Added the minimal journal for the 0.1 playtest. Accepted mission changes,
opening cash, wages and rent produce balanced postings in pfennigs.
Accrual and payment are independent, keyed by obligation and checked on
replay. The fourth HQ tab shows posted cash, liabilities and amounts due.
CH01 still has no priced advance, wages or rent. Economic amounts appear
only in tests pending authored terms. Recurring contracts and hiring
are outstanding. Set the offscreen camera as the shadow LOD origin.

macOS Intel passed workspace formatting, 807 locked tests, strict
all-target Clippy, the locked shadow-game build, separate-process CH01,
legacy return routes, five older save migrations and the byte-identical
training export. Verified the Russian finance view at 1280 × 720.
CI skipped at the owner's request.

## 2026-12-20 — ZM-012 on main — Give Otto a weather-dependent routine and persistent encounters

Added the minimal two-visit M01 fixture. Otto's schedule uses the HUD clock
and blended precipitation. A clickable notice occupies the same approach
when he is away. Reading it records a separate event and leaves all main
objectives playable. Version 4 migrates versions 1–3 from recorded help and
room offers. The work coat and notice are original development props.
Hours and thresholds are playtest values. Home, workplace and shelter are
logical locations only. Travel animation and civilian traffic are open.

macOS Intel passed workspace formatting, 813 locked tests, strict all-target
Clippy, the locked shadow-game build, separate-process CH01 including night
and downpour, v3 resumption, both legacy routes, five checkpoint migrations
and a byte-identical training export. Inspected Russian 1280 × 720 captures
at 08:02 and 12:02. All 13 profiles passed development screening only.
Historical and rights review remain open. CI skipped at the owner's request.

## 2026-12-20 — ZM-016 on main — Let the player answer Otto before accepting the repair

Added an authored RU and EN roadside conversation with a paused field,
clickable answers, number keys and Escape. The reply and actual speaker
survive reload and appear at HQ. Deferring preserves the choice. Refusal
has no penalty. Only a completed repair can lead to the dry room offer.
Campaign format 5 migrates older requests with an unknown speaker. Dialogue
wording is provisional. Negotiation, voice and other speakers remain open.

macOS Intel passed workspace formatting, 817 locked tests, strict all-target
Clippy, the locked shadow-game build, both legacy routes, five checkpoint
migrations and the unchanged training export. The independent process test
covered each reply, a return after refusal and invalid speaker or decision
data. Inspected the Russian dialogue at 1280 × 720 after loading an approach
order. CI skipped at the owner's request.

## 2026-12-20 — ZM-038 on main — Trace CH01 document readings and team briefing receipts

The fifth HQ page lists discovered sources and distinguishes personal
readings from a briefing. Q switches the person. Only a settled report
records the speaker, team recipients and minute. The archive keeps one
reading per person and source. Version 6 imports older discoveries without
inventing individual readers. The fixture covers the two assigned actors
and three existing records. Remote delivery, lost copies, external contact
retries and any new story scenes remain open.

macOS Intel passed formatting, 821 locked workspace tests, strict all-target
Clippy, the locked shadow-game build, separate-process CH01 including
altered readers, recipients and timestamps, a v3 migration, both legacy
routes, five older checkpoints and unchanged training JSON. Inspected the
Russian 1280 × 720 archive and shortened the tabs to fit on one line.
CI skipped at the owner's request.

## 2026-12-20 — ZM-014 on main — Persist interactive HQ fittings and respect closed entrances

Added the ordinary interaction fixture for M01. Door panels, movement,
route checks and picking use the same passage state. The door cannot close
on either member. A closed entrance rejects orders across the threshold
before pathfinding. The desk controls ceiling lights and a movable lamp.
Reading the inventory opens a sliding cabinet. Original furniture and floor
details share the landscape mesh builder. Campaign format 7 migrates six
earlier versions. The lamp has two positions. The isolated environment
damage fixture and animated transitions remain open. CH01 stays peaceful.

macOS Intel passed workspace formatting, 825 locked tests, strict all-target
Clippy, the locked shadow-game build, separate-process CH01 including closed
entry after reload, both legacy routes, five older checkpoints and identical
training JSON. Inspected the Russian 1280 × 720 interior after reload.
All 13 historical profiles passed development screening only. CI skipped
at the owner's request.

## 2026-12-20 — ZM-011 on main — Share the adaptive squad roster between field and inventory

Added a shared member strip to the native CH01 field and supplies views.
The field shows selection, commander and stance. Click, Shift-click,
promote, select all and page controls share existing squad commands.
Supplies show actual issued items and support recipient selection by
card or Q. The left panel keeps objectives and order feedback. Cards are
text-only. The playtest still uses two people and cabinet transfers.
Wardrobe use, medical actions and release portraits remain open.

On macOS Intel, formatting, 831 locked workspace tests, strict all-target
Clippy and the locked game build passed. Tested layouts for 2, 8, 12, 19
and 70 members and input isolation from the map and dialogue. Inspected
Russian 1280 × 720 field and supplies, Russian 1920 × 1080 and English
1680 × 720. Separate-process CH01, migration, both Legacy routes, five
older checkpoints and the byte-identical training export passed. CI
skipped at the owner's request.

## 2026-12-20 — ZM-017 on main — Validate fixed hiring offers and post the first wage once

Added an opt-in company hiring policy and immutable proposals from
candidates in the campaign journal. The designated representative can
accept or decline at HQ. Expiry uses elapsed campaign minutes. Signing
rechecks availability, authority, revision, capacity and funds after
existing commitments. A single event adds the person and a guaranteed
wage payable on the specified date. Payment, replay and subsequent
deployment reuse the existing ledger and roster. The six new tests use
fictional terms. No CH01 money, timeline or people changed. Authored
recruitment UI, approved candidates and amounts, service negotiation,
personal relationships and recurring payroll remain open.

macOS Intel passed formatting, 837 locked workspace tests, strict
all-target Clippy and the locked game build. Separate-process CH01,
migration, both Legacy routes, five older checkpoints and the identical
training export passed. CI skipped at the owner's request.

## 2026-12-20 — ZM-011 on main — Equip the issued work jacket on either CH01 actor

The native supplies view supports wearing and removing the company
jacket with E or a button. Its location records one wearer and slot.
Transfers remove it from the previous wearer. The original articulated
models switch five meshes without resetting motion. Campaign format 8
replays older journals, including existing issues, without automatically
equipping clothing. The new historical profile needs period and rights
review. Other layers and medical use remain open.

macOS Intel passed formatting, 840 locked workspace tests, strict
all-target Clippy, the game build, separate-process CH01, migration
including a v7 jacket issue and v3 settlement, both Legacy return
routes, five older checkpoints and identical training JSON. Checked
Russian and English 1280 × 720 field views and Russian supplies. A low
camera can still look into the foreground wall. CI skipped at the
owner's request.

## 2026-12-20 — ZM-014 on main — Cut away near HQ walls and keep interior picking consistent

The independent interior view lowers the foreground walls when looking
into HQ with the roof open. A low sill marks each obstruction. Door
panels, frames, windows, beams and exterior fittings follow the visible
side. Camera picking uses the same cut while collision, shelter, path
checks and the saved door state keep their full geometry. The cut is
instant. This fixture covers HQ only. The local damage fixture remains open.

macOS Intel passed formatting, 844 locked workspace tests, strict
all-target Clippy, the game build, separate-process campaign replay,
both Legacy return routes, five earlier checkpoints and identical
training JSON. Inspected both actors in the low east view, the other
three sides and a corner with the door shut at 1280 × 720. A first
pass exposed a floating beam from the scenery batch. The corrected
views hide it with the wall. CI skipped at the owner's request.

## 2026-12-20 — ZM-020 on main — Add spatial HQ sounds and remember native playback volume

Reused the weather gain and pause rules in the independent CH01 path.
The sliding door, cabinet and switch have original generated mono WAV
cues at their world positions. The spatial listener follows the viewed
ground or directly controlled member. Playback changes do not drive AI
hearing. Minus and plus change the shared level. Settings use a small
separate atomic file. Loading, active pause, missing output, damaged
settings and silent screenshots have explicit handling. Production mix,
footsteps, vehicles, interiors, channel routing and hardware listening
tests remain open. No external recordings or new dependencies.

macOS Intel passed formatting, 854 locked workspace tests, strict
all-target Clippy, the locked game build, separate-process CH01,
migration, both Legacy routes, five older checkpoints and byte-identical
training JSON. Checked generated PCM levels, edge samples, keyboard gain,
a device-free voice lifecycle and settings file protection. Inspected
Russian and English menus and the field at 1280 × 720. Windows, Linux,
Apple Silicon and physical speaker output were not checked. CI skipped
at the owner's request.

## 2026-12-20 — ZM-020 on main — Play spatial footsteps from resolved CH01 movement and surface materials

Keller and Weber emit transient boot contacts after movement and
collisions. Native gait phase and resolved distance drive cadence.
The animated support foot samples the HQ floor and rug or a scene
index built from the rendered roads, shoulders, paving and paths.
Accumulated wetness and snow affect outdoor sounds. Three original
generated mono clips per surface share the existing listener, volume
and pause behavior. No gameplay hearing, save format or Legacy changes.

Campaign diagnostics now expose contacts alongside position traces.
On Intel macOS, 175 contacts across four routes coincided with actual
movement. Checked direct control against a closed door, formation
movement, reset, pause, muted playback, all 27 waveforms and cadence
at 24, 60 and 120 Hz. Inspected the Russian field at 1280 × 720.

Formatting, 866 locked workspace tests, strict all-target Clippy, the
locked game build, separate-process CH01, v3 and v7 migration, both
Legacy routes, five older checkpoints and byte-identical training JSON
passed locally. CI skipped at the owner's request. The mix and weather
thresholds are provisional. Clothing and crawling sounds, wading
(currently blocked by the shoreline), speaker tests, Windows, Linux
and Apple Silicon remain open.

## 2026-12-20 — ZM-020 on main — Blend outdoor weather with the HQ interior and sliding door

The native camera listener uses the real HQ footprint and entrance.
Door state, distance and a time-based fade mix the original weather
loops with temporary synthesized roof impacts. Roof cutaway and zoom
have no effect. Loading restores the location and removes previous
thunder, including when no audio device is present. Legacy scenes use
the outdoor mix. Weather simulation and gameplay hearing are unchanged.
The owner wants the provisional effects replaced later.

Intel macOS passed formatting, 874 locked workspace tests, strict
all-target Clippy, the locked game build, separate-process CH01,
v3 and v7 migration, both Legacy routes, five older checkpoints and
byte-identical training JSON. Verified direct control, tactical focus,
door distance, pause, mute, restore and the 1280 × 720 arrival view.
Physical speaker checks, the final mix and other platforms remain open.
CI skipped at the owner's request.

## 2026-12-21 — ZM-024 on main — Detail the M01 headquarters, service van and autumn woodland

The first ZM-024 art pass covers the M01 approach, the rented HQ and
the surrounding village. The owner set AAA visual quality as the target
and prioritized environment models and textures before further audio
work. Four new original source images and two independently generated
shared images feed nine raster materials and four contrast-derived
normal maps. The full filtered pixel data is about 59 MiB before GPU
allocation overhead. Native compute tasks prepare the maps at startup.

Timber joinery, shutters, ridge caps and masonry follow the existing
cutaway. Outdoor lights follow solar twilight. Office glazing also
respects lease and interior power. The parked service van has a new
body, glazing and wheel geometry. Eight shared near-tree variants and
distant silhouettes use the existing tree placements, with separate
switching distances on entry and exit. Navigation and saves are unchanged.
See [rendering checks](PLAYTEST.md#repeatable-m01-rendering-checks)
and [art sources](../../engine/assets/m01/materials/provenance.json).

On Intel macOS 15.8.4, formatting, 886 locked workspace tests, strict
all-target Clippy, the locked game build, separate-process CH01, v3
and v7 migration, both Legacy routes, five older checkpoints and
byte-identical training JSON passed. Python 3.12 passed 12 publication
tests locally. Two Linux-only signing tests were skipped. Reviewed
1280 × 720 captures of the village, HQ approach, van, interior cutaway,
evening rain and snow with weather quality set to Low. CI skipped at the owner's request.

This pass is provisional. Glass has baked color gradients. Ground and
building surfaces still repeat, and vegetation can switch visibly.
Final authored PBR maps, close-up detail, release frame times and
loading budgets, Windows, Linux and Apple Silicon validation remain open.

## 2026-12-26 — ZM-024 on main — Vary woodland stands and animate vegetation and perched magpies

M01 selects 24 shared near-tree forms in mixed stands, with varied
branching, understory and coordinated distant silhouettes. Root
positions and collision stay fixed. A shared GPU wind deformation
follows weather time in both the main pass and shadows. Bark and
foliage respond to wetness and drying. Cosmetic magpies perch on
branch forks and can fly to a second seat as the squad approaches.

Intel macOS passed formatting, 894 locked workspace tests, strict
all-target Clippy, the locked build, separate-process CH01, v3 and
v7 migration, both Legacy routes, five older checkpoints and
byte-identical training JSON. Reviewed 1280 × 720 hill, village and
perch views. Flight timing and pause were unit tested. Other platforms
and release performance remain open. CI skipped at the owner's request.

Fire and vehicle impacts still require persistent damage, collision
and route updates. No such events or wildlife simulation were added.

## 2026-12-26 — ZM-024 on main — Model the M01 landing and reflect the lakeshore in weather-driven water

The M01 water mesh reuses the survey diagonal and signed depths.
Shallows, the exposed gravel strip, cobbles and wind-driven reed beds
follow the bank. The original ramp and lamp positions are preserved.
The landing has timber supports, bindings, hardware and a moored
clinker-style skiff with seats and oars. The boat is static scenery.

Waves use a filtered periodic slope texture and the weather clock.
The shader responds to wind, rain, cloud cover and the sun and moon.
Medium and High weather quality add a 512 × 256 raster reflection of
the landing and simplified static scenery. The pass fades out between
70 and 125 m from the landing. Low uses sky and celestial highlights.
There is no second simulation, dynamic actor reflection or ray tracing.
Movement, mission progress and save formats are unchanged.

Intel macOS passed formatting, 902 locked workspace tests, strict
all-target Clippy, the locked game build, separate-process CH01,
v3 and v7 migration, both Legacy routes, five older checkpoints and
byte-identical training JSON. Reviewed 1280 × 720 lake, pier and
skiff captures, including clear morning on High and rain on Low.
Projection, shoreline fit, reed anchoring and wave filtering have
regression tests. See [camera checks](PLAYTEST.md#repeatable-m01-rendering-checks).
Release frame times, other platforms and final art review remain open.
CI skipped at the owner's request.

## 2026-12-26 — ZM-024 on main — Detail the M01 approach and add weather-responsive windows

Added a timber packing case with skids, hardware and stencilled
handling marks and a two-sheet roadside notice under a rain cap.
The case keeps its original collision and cover point. The notice
still follows Otto's routine. Documented both props in the historical
register, with period and release review pending.

Road verges, wheel tracks and worn ground follow the terrain triangles.
Grass tufts move with the reeds. Surface classification and navigation
still use the original boundaries. Two panoramas built in parallel at
startup approximate the local hills, lake and trees in building and
vehicle glass. The raster material responds to view angle, weather and
light. Droplets fade with wetness. Curtains simulate depth behind
opaque panes. The reflections omit moving objects and characters.

On Intel macOS, formatting, the locked game build, 910 locked workspace
tests and strict all-target Clippy passed. The separate-process CH01
check now verifies that the soldier reaches cover and gains no items.
Verified v3 and v7 migration, both Legacy routes, five older saves and
byte-identical training JSON. The development screen accepted 15 historical profiles.
Reviewed 1280 × 720 [camera checks](PLAYTEST.md#repeatable-m01-rendering-checks)
in daylight, rain on Low and after dark. Other platforms, release
performance and final art review remain open. CI skipped at the owner's
request.

## 2026-12-26 — ZM-024 on main — Smooth the M01 approach and ship a standalone campaign launcher

Rounded the full 4 × 4 km survey before sector splitting. The filter
respects shoreline triangles, foundations and object contacts. A longer
cut above the arrival road and continuous road normals soften the slope
seen from the menu and motor court. On each four-metre axis, count a
vertex when adjacent elevation changes differ by more than one metre.
That count fell from 19,393 to 2,482 across the grid, including underwater
terrain, and from 65 to 1 around the approach. The protected bank remains.
Old checkpoints on the former ground follow the new height. Invalid poses
still fail validation.

Grass streams in repeatable 16 m patches around the camera, with two
levels of detail, bounded worker tasks, wind and weather. The ground
material continues beyond the blade range. Paths, roads, building pads,
parked vehicles and water retain clear areas. See [playtest views and
reference notes](PLAYTEST.md#m01-visual-reference-checks).

The dedicated `zero-mandate` binary boots directly into the campaign menu
and uses a separate profile for new players. Launcher 0.4.5 separates
Test, Legacy and Prod installations. The existing OpenSC frontend and
original files stay available through Legacy. The self-contained campaign
package excludes the Legacy environment pack. See [channel policy](../UPDATE-CHANNELS.md).

Intel macOS passed 916 locked engine workspace tests, 59 launcher tests,
format checks and strict Clippy. All 18 publication tests passed on Linux.
Checked the installed app, a clean campaign through settlement and revisit,
old saves, both Legacy routes and byte-identical training JSON. Verified
local macOS signatures, the disk image and the standalone game menu. The
manual installer is ad hoc signed. The signed launcher update index stays
unchanged. Windows, Linux and Apple Silicon game packages remain open.
GitHub builds were skipped at the owner's request.

## 2026-12-27 — ZM-024 — Publish the first standalone Intel Mac test

Released [launcher 0.4.5 for Intel Macs](https://shadow-test.zaikinagroup.ru/downloads/zero-mandate/)
as a manual DMG and ZIP. Test serves `0.1.0-zm-test.20261226.1` from
`6838b64`. Legacy and the original client alias serve the five-platform
OpenSC release `0.1.0-test.20261124.1`. Prod has a null release. Old
Stable and New game URLs and the signed 0.4.3 launcher index are intact.
The installer has a local macOS signature and has no Apple notarization.

Verified every public Test payload and both installers over HTTPS against
their SHA-256 digests. On Intel macOS, the packaged launcher retained
preferences across two native restarts, checked all three public channels,
verified the signed index and repaired a damaged local test file from
the published release. The verified game reopened at the campaign menu.
Checked the 236 entries in the private photo library against its manifest.
The archive, the separate seven photographs and the catalogue stay local.

## 2026-12-27 — ZM-024 — Prepare the four-platform launcher

Launcher 0.4.6 starts a new Ed25519 trust chain with an isolated update
index and cache. Existing installations require one manual upgrade.
Installer checks now use the ZAIKIN Interactive app name. Retained the
Windows installer identity and the macOS bundle identifier. Local Intel
Mac checks passed all 59 launcher tests, formatting, strict Clippy and
16 publication tests. Two OpenSSL tests run on Linux. Four native builds,
signature verification and web publication are pending.

## 2026-12-27 — ZM-024 on main — Waldbrück streets and shops

Reworked 25 village homes, the grocery, gutters, roof details and street
surfaces. Added a bakery with a bicycle and a two-pump station with a
kiosk. The 53 buildings outside HQ are exterior studies. Trading and
refuelling are still open. No reference photographs or logos are packaged.
The Intel Mac workspace run passed 918 tests, formatting and strict Clippy.
The development history screen accepted all 17 profiles. Historical review,
rights and names still block a final art release. Inspected the bakery,
station and a rainy street in native captures. This is a source change only.
Next, profile M01 zoom and sector rendering around the lakeside HQ.

## 2026-12-27 — ZM-024 on main — Publish launcher 0.4.6

[CI run 52025513180](https://github.com/STG-44/opensc/actions/runs/52025513180)
passed for all four targets after correcting a stale Legacy spawn-error
assertion on Linux and Windows. Verified the four artifact digests, source
manifest and binary targets for f73ef57. Signed the v2 index off-server.
Checked Intel Mac DMG installation, the live signature and rejection of
the other key. A disposable profile using the new trust root and a simulated
lower version tested delivery, GUI handoff, cached restart, settings retention
and repair of a damaged executable. This does not upgrade a v1 client.

Published ten downloads, eight self-update files and revised web pages.
Verified all 28 published files over HTTPS, then compared public pages,
metadata, both signed indices and three channel manifests from Intel macOS.
Browser layout checks passed on all three pages at five viewport widths.
The v1 index and game manifests are unchanged. Test still targets Intel
Mac only and Prod is empty. Next, verify the M01 camera and terrain changes.

## 2026-12-27 — ZM-024 on main — Stabilize zoom and stream local landscape detail

Still Water now interprets trackpad pixels separately from wheel steps,
limits the effect of a single frame and keeps the tactical camera between
2.5 and 180 m. Below-horizon sunlight no longer illuminates the far shore
beyond the last shadow cascade at 05:51. Twilight, ambient light and local
lamps remain. Checked clear dawn at 54 and 140 m and daylight at 13:00.

The [terrain renderer](../../engine/docs/MAP-LIMITS.md) now builds survey
meshes near the camera. At HQ the initial 32 detailed sectors and 368
horizon sectors contain 318,976 terrain triangles, down from 2,000,000
before visibility culling. The terrain grid, roads, buildings and gameplay
state stay in memory. Trees switch detail individually. Grass construction
is limited to eight patches per frame. A fast pan can expose the base turf
while new blades arrive. Distant silhouettes can still change with distance.

On high-DPI displays, Auto and Low render the world at logical size and
the HUD at physical size. Medium and High preserve native 3D resolution.
Only High keeps multisampling. See the [camera checks](PLAYTEST.md#camera-and-sector-checks).

Intel macOS passed the release build, formatting, strict workspace Clippy
and 930 workspace tests. At the stationary 05:51 HQ view in a 1280 × 720
Retina window, Metal frame counters measured 5.36 fps on the previous local
release and 21.69 fps on the optimized Auto build before the clock rounding
fix. A locked display prevented repeating the window measurement. The final
120-frame offscreen capture took 10.65 s versus 15.16 s for the verified
Test executable, including startup and shutdown. Peak resident memory fell
from 904 to 794 MB. Inspected the final 12, 54 and 180 m captures. The bright
boundary was absent. These stationary samples do not measure panning.
Live trackpad and cross-platform checks remain open. No game update shipped.

## 2026-12-28 — ZM-024 on main — Profile M01 camera motion and split static geometry

Added a [repeatable route](PLAYTEST.md#measure-camera-motion) and a depth
prepass for the M01 landscape. Split building, glass, vehicle, road and
verge geometry into 100 m cells, keeping triangle winding, colours, normals,
UVs and tangents. Collision, movement and saved state use the same data.

Intel Mac release, 1280 × 720 offscreen, clear weather, Auto, 384 moving
frames after warmup. At 13:00 the control measured 17.12 fps with p95
119.9 ms. Depth alone reached 21.07 fps, partitioning alone 17.43 fps,
and both together 21.71–23.85 fps. The final build measured 23.80 fps
with p95 87.1 ms and a 183.3 ms peak at noon. At 05:51 it reached
30.03 fps with p95 67.8 ms. These are single-machine throughput samples.
Spikes during camera movement remain. Inspected HQ, village and drizzle
captures. The Intel workspace passed formatting, strict Clippy and 936
tests. The locally staged game reported CH01 without original resources.

Added a manual four-target Zero Mandate workflow. It packages the dedicated
campaign executable and checks CH01 on each runner. Artifacts remain
separate from the Legacy workflow. No server promotion occurs.

## 2026-12-28 — ZM-024 on main — Refresh launcher 0.4.6

Separated Test, Legacy and Prod in the native dashboard with independent
art, a context-sensitive primary action, release notes, actual platforms and
download sizes from the manifest, activity history and file repair. Retained
the signed self-update path and quiet five-minute checks. Added a persistent
automatic download preference, transfer ETA and pause, resume and cancel
controls. A pause holds the active stream and is subject to network timeouts.
It does not survive process exit. Selecting a channel or manually downloading
a game does not queue a launch. Localized the new actions in all 15 locales.

On Intel macOS, formatting, strict Clippy, 63 launcher tests and three shared
localization tests passed. Inspected the native Test, Legacy and empty Prod
screens, including manual and automatic transfers. The local release passed
the installer, signature, DMG and ZIP checks. A clean isolated profile
installed the standalone game from a loopback feed and verified all files.
No public binaries changed. Existing 0.4.6 clients require a higher version
for automatic launcher replacement. Check native packages on all four
platforms before distribution.

## 2026-12-28 — ZM-024 on main — Separate launcher and game availability

Published three Russian pages after backing up the previous HTML. All
four installer rows show launcher 0.4.6. Test currently advertises the Intel
Mac build of Zero Mandate. Legacy supports all four launcher platforms and
Prod remains empty. Updated the promotion tool to derive the Test version
and platform labels from the validated manifest on the next Test promotion.

Checked all three pages at ten widths with both the current manifest and
a four-platform fixture, plus homepage navigation and links at twelve
widths. Publication tests passed (19 passed, two Linux-only skips on macOS),
including rollback on a simulated page write failure. HTTPS checks matched
all three HTML files, all ten launcher links, the Still Water image and the
four launcher/game feeds. Server-side checks confirmed that all 24 guarded
update and checksum files stayed unchanged. No game or launcher binary was
published. Check the native workflows for the standalone game and launcher
before staging any release.

## 2026-12-28 — ZM-024 on main — Verify a complete Test candidate

[Zero Mandate build 52173567996](https://github.com/STG-44/opensc/actions/runs/52173567996)
passed on Windows x64, Linux x64, Intel macOS and Apple Silicon. All four
jobs exercised CH01. Checked GitHub artifact digests and the engine source
inventory against the local b7e2ebe build. The optional `--all-zero-mandate`
guard on the staging tool checks all four architectures and matching build
provenance while preserving single-platform development workflows.

A clean Intel Mac launcher profile installed the 20-file candidate from a
loopback server. SHA-256 verification and a new-campaign CH01 check passed.
The guarded staging command reproduced the same manifest byte for byte.
Publication tests passed on Intel macOS (22 passed, two Linux-only skips).
No production or test pointer was changed. A separate owner instruction is
needed for game distribution. The ARM launcher job is independent of the
four native game jobs.

## 2026-12-28 — ZM-024 on main — Validate dashboard packages and paused transfers

Verified the Windows x64, Linux x64 and Intel Mac artifacts from
[launcher build 52174760154](https://github.com/STG-44/opensc/actions/runs/52174760154).
GitHub reported an ARM runner capacity issue. Cross-compiled the ARM64
launcher on Intel macOS. All four packages share the same launcher source
inventory and version. The local preview contains ten installer and archive
files with SHA-256 checksums. Checked both Mac disk images, signatures and
ZIPs. The Intel installer passed the native launch check. ARM64 has static
validation only and needs a native run before distribution.

Added a regression test for pausing between game files while a previous
verified installation remains active. On Intel macOS all 64 launcher tests,
formatting and strict Clippy passed. No public 0.4.6 artifact was replaced.

## 2026-12-28 — ZM-024 on main — Tune Low sun shadows for Still Water

Measured the moving camera route on Intel macOS offscreen at 1280×720,
clear weather and 13:00. Auto controls ran at 23.91 and 23.95 FPS. Local
diagnostic builds suppressed one feature at a time. Removing grass yielded
25.32 FPS, removing the planar reflection 24.03 FPS and removing sun shadows
29.60 FPS. These switches are absent from the game.

Still Water now uses a single 100 m sun shadow cascade and hardware 2×2
filtering on Low. Close shadow edges look sharper. Medium and High retain
Gaussian filtering and both cascades. Auto follows the resolved profile.
Legacy lighting is unchanged. On the same route Low improved from 33.44
to 35.93 and 35.80 FPS across two runs. The 95th percentile frame time
fell from 37.45 ms to 34.55 and 34.75 ms. Auto still showed long frames
at 23.91 FPS and 89.33 ms at the 95th percentile.

Checked HQ captures before and after the change and launched CH01 from
the local Intel preview. All 938 engine tests, formatting and strict
workspace Clippy passed, including a test for restoring both cascades
and filtering after quality changes. The four-platform Test candidate
from b7e2ebe predates this change. Public packages remain unchanged.

## 2026-12-29 — ZM-024 on main — Reuse filtered sky lighting and follow display changes

In the standalone campaign, Auto on a hardware adapter reuses the two
full-resolution filtered sky textures for up to 250 ms. Large lighting
changes, lightning and save restoration trigger early refreshes. Explicit
quality settings, Legacy, direct lighting and planar reflections retain
their update behaviour. The camera now switches between a logical-size
canvas and native rendering when moving between display scales.

Intel Mac release, clear weather, 1280 × 720 offscreen, 384 moving frames.
At 13:00 the previous build measured 23.49 FPS with a 95th percentile of
88.12 ms. The two new runs measured 27.37 and 27.04 FPS with 69.12 and
61.02 ms. Frames over 60 ms fell from 81 to 33 and 22. At 05:51 the
result improved from 30.26 to 35.72 FPS, from 68.38 to 52.88 ms at the
95th percentile and from 49 to 5 frames over 60 ms. Fast pans still spike.

Checked daytime HQ, dawn landing and rainy village captures. Intel macOS
passed 946 engine tests, formatting, strict workspace Clippy, local app
signature verification and the CH01 cross-process campaign checks.
Simulated display changes, box selection and movement orders at 100%,
125%, 150% and 200%. Physical monitor transfers and other GPUs remain
untested. No public packages changed.

## 2026-12-29 — ZM-024 on main — Furnish HQ window reveals and continue gravel under water

Added room-side joinery, sills, fittings, skirting and ten panes matched
to the outer frames. The inward glass samples the existing HQ panorama
and suggests a view through the window. The walls retain their collision
and visibility rules. Underwater gravel now uses the same material image,
world scale and wet tint as the bank. The ripples soften at the edge and
the optical depth controls refraction and loss of detail.

Compared lit and unlit views at 22:00, a moved desk lamp, the entrance,
the midday room, a close bank view, dawn reflections and Low in rain.
The midday check exposed a remaining problem with direct sun when the
roof is hidden. At 1280 × 720 offscreen, the Auto route measured 26.89
FPS at 13:00 (27.42 before this pass) and 36.17 at 05:51 on Intel macOS.
All 952 engine tests, formatting and strict workspace Clippy passed.
The locally signed preview passed the CH01 cross-process checks. Other
targets and physical monitor transfers still need testing.

## 2026-12-29 — ZM-024 on main — Preserve the HQ roof shadow in cutaway views

The standalone campaign keeps the six roof triangles in the sun's existing
cascade pass. The shadow caster shares the visible mesh and stays independent
of the tactical cutaway. This requires no additional camera or shadow map.

Checked the room at 13:00 on Auto and Low, the reverse angle, the exterior,
the light switch, a moved desk lamp and the landing. The hidden roof now
shades the floor and desks. At 22:00 the mean luminance of three fixed
patches stayed unchanged. Low sun may still enter through lowered walls.

Compared with 5f8996b, the full set of changes measured 23.49 to 26.99 FPS
at 13:00 and 30.26 to 36.10 FPS at 05:51. Frames over 60 ms fell from 81
to 23 and from 49 to 6 respectively. Each run covered 384 moving frames
after warmup on Intel macOS at 1280 × 720 offscreen, Auto, clear weather.
These are local samples. Other GPUs and physical display changes are pending.

All 954 engine tests, formatting and strict workspace Clippy passed. The
locally signed preview passed the CH01 cross-process checks, including
save protection. No public build was deployed.

## 2026-12-29 — ZM-024 on main — Keep window and entrance shadows during cutaways

The campaign now builds a single full-height sunlight mesh from the six
physical wall sections and the ten visible window positions. The existing
roof shadow layer carries masonry, sills, mullions and transoms. A separate
entrance caster follows the sliding door state. Only the sun sees these
meshes. Window panoramas, picking, AI, collision and Legacy are unchanged.

Compared opposite angles at 08:00, 10:00, 16:00 and 18:00 on Intel macOS.
The two morning window projections stay beside the desk and cabinet when
the foreground wall changes. At 16:00 opening the door admitted light
up to the rug. Checked Low at 08:00 and 16:00. Its single cascade resolves
less sash detail. At 22:00 three room samples retained the same mean
brightness. The local signed preview passed the CH01 cross-process checks.
All 958 workspace tests, formatting and strict Clippy passed. No deployment.

## 2026-12-29 — ZM-024 on main — Adapt the Auto sky filter to lighting changes

Auto on a hardware adapter now reuses the full-resolution sky lighting
for up to two seconds under steady conditions. Gradual changes in sky
lighting, weather or camera altitude shorten the interval to 250 ms.
Large changes, lightning, a new map and save restoration retain early
refreshes. The visible sky, sun shadows, water and explicit quality
settings retain their normal update rates.

Compared local Intel macOS release builds with the same new HQ shadows,
1280 × 720 offscreen, Auto, 90 warmup frames and 384 measured frames per
run. The table reports throughput, nearest-rank frame times and counts
over 60 ms. The four clear daylight pairs alternate build order. Their
combined row pools 1,536 samples per build. Running clocks start at the
same time and use 120 real minutes per game day.

| Start | FPS before / after | p95 ms before / after | Over 60 ms before / after |
| --- | --- | --- | --- |
| Mission weather, running clock | 34.96 / 35.95 | 52.22 / 43.11 | 2 / 1 |
| Clear 13:00, running clock, four pairs | 27.33 / 27.54 | 70.18 / 65.77 | 132 / 115 |
| Clear 13:00, fixed | 26.39 / 27.25 | 61.69 / 60.01 | 22 / 20 |
| Clear 05:51, fixed | 35.90 / 36.26 | 53.23 / 49.64 | 6 / 2 |

Daytime throughput changed little. The worst daytime frame was 199.62 ms
on the second return zoom, up from a previous maximum of 124.45 ms.
The other three new peaks were 120.92, 119.00 and 120.03 ms. Fast pans
still hitch. The cause of that outlier is unconfirmed.

Checked morning views from opposite sides, the 16:00 door comparison,
midday and night interiors and the bank. Formatting, strict workspace
Clippy and 960 engine tests passed. The signed local Intel preview
passed cross-process CH01 checks. Only the built-in Retina display was
available. No public build or server channel changed.

## 2026-12-29 — ZM-024 on main — Measure the camera return zoom

The optional CH01 route now records the landscape update span, render
handoff wait, scene extraction time and Mesh3d change/removal counts for
each frame. The standard game does not install these probes. Extraction
wraps the original Bevy callbacks and reports missing timing hooks as null.

Two Intel Mac Auto runs with a clear 13:00 start and running clock at
1280 × 720 offscreen measured 27.62 and 27.27 FPS. On samples 320–345
the landscape span peaked at 1.22 and 1.38 ms, extraction at 0.72 and
0.79 ms and render wait at 79.50 and 80.31 ms. The earlier 199.62 ms
outlier did not recur. These are wall times, not GPU timestamps.

The mesh change count periodically increases by about 770. Bevy also
marks meshes changed when a shared material changes. This warrants a
controlled comparison with stable weather bindings. Formatting, strict
workspace Clippy, 964 tests and CH01 checks in the signed local preview
passed. The two reports each contained 384 aligned measurements with
non-overlapping spans. No public deployment.

## 2026-12-29 — ZM-024 on main — Share landscape weather data and pace frames on Intel Macs

The standalone campaign now reuses four GPU uniforms for wind, plants,
draining surfaces and puddles. Extraction copies a weather snapshot.
The renderer writes changed values during resource preparation. Ground
updates retain their 0.2 s interval and refresh immediately on restore.
Wind still follows the simulation every frame. The existing surface,
vegetation and shadow shaders, quality settings, save format and OpenSC
Legacy material path are unchanged.

On Intel macOS only, the campaign places a completion marker after
rendering and waits up to 50 ms for the previous marker. This allows
CPU work to overlap the current GPU frame. The wait is conditional on
unfinished work. A device restart clears the marker. Other targets retain
Bevy's original submission schedule.

Compared local Intel macOS releases before and after the change using
Auto at 1280 × 720 offscreen and 120 minutes per game day. Each run
uses 90 warmup frames followed by 384 samples. The daylight results
pool four runs per build with a clear 13:00 start. The return and
zoom rows are subsets of those runs. Arrival uses one run per build.

| Route | FPS before / after | p95 ms | Peak ms | Over 60 ms |
| --- | --- | --- | --- | --- |
| Daylight | 27.54 / 27.23 | 65.89 / 53.99 | 118.10 / 67.06 | 107 / 5 |
| Return | 26.67 / 26.63 | 74.66 / 55.25 | 118.10 / 67.06 | 46 / 2 |
| Zoom, samples 320–345 | 27.28 / 25.63 | 80.46 / 56.90 | 118.10 / 60.00 | 13 / 0 |
| Arrival, mission weather | 36.47 / 38.39 | 50.85 / 31.20 | 100.83 / 49.09 | 4 / 0 |

Daylight means before and after were 835.86 / 26.60 changed Mesh3d
components per frame, 4.23 / 4.23 removals and 0.60 / 0.61 ms for extraction.
Mesh counts include material changes and do not measure GPU uploads.
Render handoff wait averaged 32.19 / 32.03 ms. An intermediate trial that
wrote to the queue during extraction took up to 38.90 ms in extraction
and had a separate 640.67 ms frame in the village. Its cause remains
unconfirmed. Final extraction peaks were 1.24 / 2.80 ms.

Sharing the uniforms alone increased daylight throughput to 28.77 FPS
but produced 254 frames over 60 ms. With pacing, the first run reached
22.38 FPS and the next three reached 29.36, 29.37 and 29.33 FPS. All
five long frames occurred on the first run. The pooled result shows
more consistent frame times with a small loss of throughput. Offscreen
results cannot establish live input latency or monitor presentation time.

A separate clear daylight comparison of the locally signed Intel apps
measured 28.02 / 29.36 FPS, 69.59 / 41.98 ms p95 and 44 / 0 frames
over 60 ms. A repeat of the new app measured 29.30 FPS, 41.16 ms p95
and a 49.82 ms peak. End-to-end time for the new app including startup,
warmup, measurement and exit was 67.36 s on first launch and 22.38 s
on repeat. A sample during the initial delay showed Metal compiling
render pipelines. The cost of each startup step remains unmeasured.

Verified 207 source hashes in the signed app, checked the CH01 save,
settlement and return-visit flows and compared wet, snowy, clear, night,
shore and HQ cutaway captures. At the same hour with 1.1 s between wind
samples the tree region changed while the wall remained stable. Formatting,
strict workspace Clippy and 972 tests passed. No public deployment.

## 2026-12-30 — ZM-024 on main — Smooth tactical zoom and measure M01 startup

The interactive campaign now converts wheel steps, scaled pixel events
and pinch gestures separately before smoothing the combined input. At
normal frame rates a single step travels about 95% of its distance in
100 ms. Pending motion is limited to five steps and each frame applies
at most two. Reversing direction cancels residual motion. Focus changes,
blocked input and camera resets clear the queue. The automated route,
explicit screenshot poses and OpenSC Legacy retain their prior controls.

The camera benchmark now records M01 setup, the first update, 90 warmup
intervals and a separate series of 90 render timings with pipeline counts.
All three packaged Intel macOS runs used Auto at 1280 × 720 offscreen,
a 120-minute day and 384 measured intervals after warmup. Daylight used
clear weather at 13:00. Existing system caches were left intact. Times
through route start are cumulative from M01 entry.

| Run | Scene ready, ms | First update, ms | Route start, ms | FPS | p95, ms | Over 60 ms |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Daylight | 170.7 | 1740.6 | 8578.6 | 29.36 | 41.26 | 1 |
| Daylight repeat | 316.3 | 1581.3 | 8553.2 | 29.37 | 40.03 | 0 |
| Arrival | 199.2 | 1342.0 | 7888.9 | 38.50 | 32.15 | 0 |

The second and third daylight render samples took 1.47–1.50 s and
1.17 s as the ready count rose from 13 to 102 to 120. No pipeline
errors were recorded. These CPU intervals include queue processing
and submission and can overlap main-world updates. First visible
frame latency and isolated compiler time remain unknown.

The first native window capture stayed blank and could not receive
input. The external volume also briefly became unavailable. The cause
is unconfirmed. A fresh launch on the Radeon Pro 555X displayed M01
on Retina. A synthetic scroll over HQ moved the camera from 44 m to
26.68735 m with the buildings, trees and bank still visible. An F5 save
in a disposable profile retained the exact camera pose across a separate
continue process. Live reverse scrolling could not be verified after
window automation lost access.

Workspace formatting, strict all-target Clippy and 982 tests passed.
Tests covered event bursts at 15–120 Hz, direction changes, blocked
gestures, mixed input at 1×, 1.5× and 2× scale and the Legacy input path.
Verified the local app signature, all 208 source hashes and the CH01
cross-process campaign checks. No public deployment.

## 2026-12-30 — ZM-024 on main — Avoid transient sky pipelines at M01 startup

The campaign now prepares 13 sets of material textures on Bevy workers
while the renderer and window initialize. Startup consumes the result
once and registers assets in their previous order. Atmospheric views
use empty environment bindings while the sky maps upload. This lets
Bevy compile the final mesh pipeline variants immediately. The empty
bindings contribute no light and never overwrite uploaded maps.

The benchmark now records time before render graph entry and counts
newly ready pipelines by label. The optional native window trace in
[PLAYTEST.md](PLAYTEST.md) covers the first 12 render samples.

Compared signed Intel Mac packages on the Radeon Pro 555X. The baseline
was `96dc377` with the same instrumentation. Ran four fresh processes per
package with warm system caches, disposable profiles, Russian UI, Auto
quality, a 1280 × 720 window on a 2560 × 1440 Retina surface, clear skies,
a fixed 13:00 clock and the 44 m HQ camera.

| Native startup measurement | Baseline | Updated |
| --- | ---: | ---: |
| Median M01 entry to first scheduled presentation | 4939.5 ms | 3849.6 ms |
| Range across four runs | 4918.9–5925.1 ms | 3805.2–4752.5 ms |
| Median time before graph entry on render sample 3 | 1091.12 ms | 0.06 ms |
| Newly ready pipelines on sample 3 | 18 | 0 |
| Ready pipelines by sample 12 | 124 | 106 |

All eight runs first scheduled presentation on sample 4 with no pipeline
errors. The 22.1% reduction applies to this warm startup interval only.
Process launch, GPU completion and physical display timing remain unmeasured.
Initial Metal compilation can still take tens of seconds.

The offscreen 1280 × 720 route after warmup averaged 29.21 FPS in clear
daylight (41.65 ms p95) and 38.54 FPS at mission arrival (32.33 ms p95).
Low quality retained 98 pipelines in both builds. Compared five pairs of
captures covering HQ, rain, snow, the cutaway interior and dock reflections.
In a separate native window, synthetic reverse scrolling from 44 m to
72.54375 m kept the HQ, trees, squad and jetty visible. F5 saved that
pose and a separate continue process retained it.

Workspace formatting, 986 tests, strict all-target Clippy and the offline
release build passed. Verified the local app signature, all 208 source
hashes and the cross-process CH01 campaign checks. No public deployment.

## 2026-12-31 — ZM-024 on main — Show localized artwork during CH01 startup

Interactive Zero Mandate launches compose the studio's Still Water art
once on a worker, with the chapter title and loading message in the
selected language. The standalone binary embeds the image and fonts.
AppKit can attach the image to the existing macOS window before Metal
provides a drawable. The render pass uses the same image on all platforms.
The game pauses virtual time and discards startup input until the scene
is ready. Legacy, automated player reports, captures and benchmarks skip
the loading screen.

The overlay waits for two drawable frames with an empty pipeline queue.
A 30 s fallback starts on the first drawable and requires the renderer to
keep advancing. It cannot bound driver stalls. [PLAYTEST.md](PLAYTEST.md)
explains how to trace the window, artwork and scene separately.

Compared four alternating launches per signed Intel Mac package against
`879511e` on a Radeon Pro 555X. Each used a fresh profile, warm system
caches, Russian UI, Auto quality, clear weather at 13:00 and the 44 m HQ
camera in a 1280 × 720 window on a 2560 × 1440 surface.

| Time from M01 entry | Median | Range |
| --- | ---: | ---: |
| Previous first scheduled scene | 4922 ms | 4391–6222 ms |
| AppKit image attachment | 1060 ms | 987–1793 ms |
| First scheduled GPU artwork | 4727 ms | 4453–5796 ms |
| First scheduled scene with the new loading screen | 4774 ms | 4502–5851 ms |

All four updated runs switched from artwork to scene without a pipeline
error or a return to the artwork in the first 12 samples. The timing ranges
overlap. These measurements establish early feedback in the window.
Physical display time and a cold startup speedup remain unverified. In a
separate High menu run during a concurrent build, AppKit attached at 2.08 s
and the renderer scheduled the scene at 67.16 s.

Checked menu, new and continued games in separate processes. Inspected
the HQ and squad in the native window. An F5 save retained its 13:00 clock
and camera on reload. The 384-frame offscreen clear route averaged 27.13
FPS with a 47.85 ms p95. Workspace formatting, 994 tests, strict all-target
Clippy, the Intel release build and an Apple Silicon cargo check passed.
Verified the app signature, all 212 source hashes and the CH01 campaign
checks. The publication suite passed 22 tests and skipped two Linux checks.
No public deployment.

## 2026-12-31 — ZM-024 on main — Build forest geometry on the compute pool

Still Water now prepares the 24 shared tree forms and nonempty woodland
sectors in parallel. Each distant tree reserves space for two quads.
The calling system registers assets in the original order. Tree positions,
perches, material choices, wind weights, collision and the 82/101 m detail
thresholds are unchanged. The distant batches remain resident.

An isolated optimized harness on Intel macOS used six Bevy workers,
400 synthetic sectors of 200 trees each and all 24 forms. It checked
geometry equality before timing ten builds per variant in alternating
order. Median CPU mesh preparation fell from 16.96 to 4.42 ms. This
excludes GPU uploads, shader compilation and presentation.

Compared five offscreen captures with the pre-loading-screen build at
1280 × 720. Checked the HQ in clear weather, rain and snow, its cutaway
interior and the jetty. The animated water differed between captures.
Native window traces confirmed the loading frame followed by the scene
for a new game, a continued game and the High menu. Two of five initial
new-game trials had no drawable in the first 12 samples. A separate
extended run submitted the GPU artwork after 83.64 s. The inactive window
appeared blank before that submission. Background startup still needs work.

The clear 13:00 camera route used Auto at 1280 × 720, a 120-minute day
and 384 measured frames after 90 warmup frames on the Radeon Pro 555X.

| Run in order | FPS | p95 ms | Frames over 60 ms | Slowest ms |
| --- | ---: | ---: | ---: | ---: |
| 8a897bd | 27.13 | 47.85 | 2 | 82.89 |
| Parallel forest 1 | 26.45 | 51.08 | 7 | 205.14 |
| Parallel forest 2 | 22.88 | 55.61 | 7 | 154.88 |
| 8a897bd repeat | 22.83 | 54.29 | 5 | 131.59 |
| Parallel forest 3 | 27.04 | 50.83 | 4 | 198.19 |

The results show no consistent frame rate gain. The slowest frames in
the three updated runs spent 188.36, 145.93 and 137.55 ms waiting for the
previous render world. Terrain and vegetation updates took 0.79, 0.05
and 0.67 ms in those frames. The specific render work remains unidentified.

Workspace formatting, 998 tests, strict all-target Clippy, the Intel
release build and Apple Silicon cargo check passed. Verified the signed
local app, 212 input hashes and the cross-process CH01 checks. No upload
to the update server.

## 2026-12-31 — Test publication preparation

Added native Linux ARM64 to the standalone campaign workflow and the
complete-release check. Each release must contain all five game targets
from one source revision and build ID. Added a test rejecting an x86-64
ELF in the AArch64 package. The publication suite passed 23 tests on macOS
and skipped two Linux checks. Verified the five workflow entries locally.
The launcher distribution remains at 0.4.6 on its four existing targets.
The game release is pending native validation and server promotion.

## 2026-12-31 — Zero Mandate Test published

Published `0.1.0-zm-test.20261231.1` from [run 52923333734](https://github.com/STG-44/opensc/actions/runs/52923333734)
at `67593ae59e2735e57f8bf2fcc71ff31ee1affaaf`. The native Windows x64,
Linux x64, Linux ARM64, macOS Intel and Apple Silicon jobs passed the
workspace checks and started CH01 headlessly. Checked all five artifact
digests and the 212 source inputs in each package. Verified the macOS
code signatures and tested an isolated clean install with the distributed
0.4.6 launcher on Intel macOS. The campaign checks passed. A separate
profile upgraded from `0.1.0-zm-test.20261226.1` through the public Test
endpoint, passed SHA-256 verification and resumed its previous CH01 save
with the same campaign ID.

Verified 25 game files and the Linux ARM64 standalone archive over HTTPS.
The [campaign page](https://shadow-test.zaikinagroup.ru/downloads/zero-mandate/)
links the archive and checksum because launcher 0.4.6 ships on the other
four platforms. Verified the three live pages, Test release and status
records. Preserved the prior release and rollback copies. The launcher
index, OpenSC Legacy, original client alias and empty Prod are unchanged.

Development is paused at the owner's request. The work below remains open.

## Current next task

ZM-024. Profile the render thread during slow camera frames and cold
pipeline compilation. Measure the first visible frame. Check minimize
and restore during startup, physical trackpad gestures and monitor
transfers. Repeat the weather and camera route on Apple Silicon, Windows
and Linux. The opening briefing, tree damage and final audio and art
remain open.

## Checks and blockers at the original design handoff

Read remote tree, AGENTS.md, engine manifests and selected source/docs; reviewed owner-held GDD/TDD v0.2. No build, tests or native execution performed for this docs-only handoff. Local worktree/unpushed changes and full MasterPlan/MissionDesign were not inspected. Original resource dependencies, final company name and trademark clearance, gameplay balance and historical details remain open. Full Russian GDD/TDD and all PNG mockups are in the separate owner-held archive, not in this repository. Other sessions should obtain those files when detailed comparison is necessary.

## Update protocol

For each engineering milestone, record date, task ID, commit or branch, implementation summary, actual command/test results and platforms, known limitations, next task. Update this file in the same commit. Distinguish approved design, implemented feature and verified behavior. Do not claim deployment without separate authorization.
