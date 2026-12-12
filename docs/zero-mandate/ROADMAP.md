# Implementation roadmap

This is a proposal for sequencing approved design, not an assertion of completed work or dates. Task IDs follow GDD/TDD v0.2 section 10.1 (the informal chat list used a different numbering; use this list for coordination).

| Task | Scope | Acceptance |
|---|---|---|
| ZM-001 | Typed stable IDs, minimal serializable CampaignState, CompanyState, MissionOutcome | Unique IDs, validated references, serialization tests; independent of UI |
| ZM-002 | CH01 adapter: lease and report | Canonical tasks unchanged; repeat report/revisit cannot duplicate effects |
| ZM-003 | Separate campaign save/load | Version check, corruption handling, atomic save, round trip; legacy saves untouched |
| ZM-004 | Stable-ID squad adapter | Existing two-character flow preserved; larger roster selection and commander changes tested |
| ZM-005 | Minimal HQ/personnel views | Display actual persistent state and availability after reload |
| ZM-006 | Audit original resource dependencies and native content path | Dependency inventory and replacement tasks; independent launch test when ready |
| ZM-007 | Shared transport and containers | Seat and item uniqueness, persistent condition, fuel and cargo |
| ZM-008 | Vehicle modules including medical configuration | Compatibility, capacity, time, cost and visual state match |
| ZM-009 | Injury, evacuation, treatment and calendar obligations | Persistent availability and costs; comparative risk and no duplicated charges |
| ZM-010 | Debrief and suitable voluntary HQ roles | Real outcome report; permanent restrictions and role transitions persist |
| ZM-011 | Adaptive tactical HUD and field inventory | 2/8/12+ roster scenarios, resolution and input checks, no weapon panel outside inventory |
| ZM-012 | Minimal persistent NPC routines and two-visit M01 fixture | Stable identities, time, remembered voluntary help, no duplicate events, canonical CH01 |
| ZM-013 | Living-world services, traffic and off-screen district simulation | Bounded updates, persistent property, reproducible catch-up, measured performance |
| ZM-014 | Persistent interactive objects and local environment damage fixture | Coherent interaction, visuals, collision and navigation; save/revisit consistency; peaceful CH01 |
| ZM-015 | Repairs, service states and staged modular destruction | Calendar/ledger/relationship integration, story fallbacks, measured performance |
| ZM-016 | Authored dialogue and persistent knowledge fixture | Localized choices, canonical CH01, refusal and repeat visit, no duplicated effects |
| ZM-017 | Service, recruitment and contract negotiation | Validated terms and acceptance, expiry, ledger and relationship integration |
| ZM-018 | Shared physics interface and bounded collision fixture | Fixed-step/pause behavior, collision/navigation agreement, legacy regression, persistent events |
| ZM-019 | Staged vehicle dynamics and environmental physics | Surface response, safe occupancy, water/pose and fictional material effects, measured budgets |
| ZM-020 | Shared audio event boundary, mixer and peaceful M01 soundscape | Surface steps, weather, listener transitions, volume persistence, hearing independence, legacy regression |
| ZM-021 | Vehicle audio, acoustic zones, adaptive music and optional surround | Original assets, bounded playback, measured device/channel support and performance |
| ZM-022 | Shared map/scenario schema, validator and M01 editor MVP | Round-trip existing layout, stable IDs, isolated preview, undo, actual CH01/revisit playtest |
| ZM-023 | Extended world/scenario authoring and eventual mod packaging | Shared runtime definitions, validated graphs/assets, reproducible packages, rights and compatibility gates |
| ZM-024 | Raster graphics baseline, PBR/weather and quality presets | No RT at any tier, representative M01 benchmark, legacy and platform checks |
| ZM-025 | Staged raster reflections, water, fog, vegetation and streaming | Graceful fallback, persistent sector state, measured CPU/GPU/memory budgets |
| ZM-026 | Shared AI decision fixture and persistent character knowledge | Bounded decisions, no omniscience, player authority, repeat visit, legacy regression |
| ZM-027 | Group autonomy, condition, organizational responses and difficulty | Validated resource reservations, surrender/withdrawal states, fair difficulty, measured CPU budgets |
| ZM-028 | Native humanoid rig, locomotion blending and foot IK fixture | Original assets, collision-resolved movement, wardrobe sockets, pause/direct control and legacy checks |
| ZM-029 | Interaction animation, condition, vehicle/carry poses and LOD | Idempotent commits, valid seat/item reservations, safe pose transitions, measured performance |
| ZM-030 | Classless skill and experience baseline, personnel dossier | Stable definitions, condition/qualification separation, meaningful event credit once, save/reload |
| ZM-031 | Training, qualifications and voluntary career changes | Time/funds reservations, role eligibility, interruption, career history and no duplicated costs |
| ZM-032 | Minimal company ledger, contract settlement, wages and lease obligations | Checked DM arithmetic, balanced entries, idempotent calendar/payment, reconciled finance view |
| ZM-033 | Asset lifecycle, suppliers, insurance, debt and financial distress | Atomic ownership/payment, transparent forecasts, historical and scenario review, no campaign softlocks |
| ZM-034 | Persistent readiness, rest and automatic provisioning | Elapsed-time/pause consistency, real consumables, no duplicate charges or conflicting assignments |
| ZM-035 | Thermal comfort, hygiene, accommodation and team cohesion | Weather/clothing integration, known-event relationships, recoverable shortages, bounded simulation |

First implement ZM-001, then CH01 and save integration (ZM-002/003), then squad/views (ZM-004/005); audit resources in parallel when practical. Refine with MasterPlan and current code. Full inventory/catalog, simple hiring and ledger are needed for the first complete vertical slice; implement minimal pieces before advanced vehicle/medical features. Prefer small tested commits. ZM-012 can begin after ZM-001–003, using only a small M01 fixture; ZM-013 expands after relevant inventory/transport systems and the vertical slice. ZM-014 begins with a small ordinary interaction fixture after ZM-001–003; ZM-015 follows relevant world/ledger systems, with larger structural effects after the vertical slice. ZM-016 can begin after ZM-001–003 alongside the small M01 routine fixture; ZM-017 follows the relevant ledger/service/recruitment foundations. ZM-018 begins with baseline audit and a small fixture coordinated with ZM-014; ZM-019 follows relevant transport/weather systems and vertical-slice profiling. ZM-020 starts with an audit and small audio fixture, coordinated with M01 and world interaction; ZM-021 expands alongside transport, living-world and physics systems after profiling. ZM-022 starts with a minimal schema/CLI audit alongside ZM-001–003; GUI work must not block the first vertical slice. ZM-023 expands as runtime features stabilize, with public modding deferred. ZM-024 begins with existing-renderer audit/benchmarks alongside vertical-slice work; ZM-025 expands after budgets and world/editor contracts are validated. Ray tracing is out of scope until explicitly reconsidered by the owner. ZM-026 starts with perception/navigation audit and a small routine fixture coordinated with ZM-012/016 after campaign baseline; ZM-027 expands with personnel, medical and relationship systems after vertical-slice testing. ZM-028 begins with the native content audit (ZM-006) and a small locomotion fixture; ZM-029 follows relevant interaction, transport and medical foundations. Do not require a complete animation library for the first vertical slice. ZM-030 begins with a small skill subset after ZM-001–005; ZM-031 follows calendar, ledger, recruitment and medical integration. The proposed catalog is not a prerequisite for the first vertical slice. ZM-032 supplies a minimal ledger alongside ZM-001–005 and is a dependency for the relevant recruitment, service and training features; ZM-033 follows the vertical slice and owner review of advanced consequences. ZM-034 starts with a small condition fixture after ZM-001–005 and integrates inventory/calendar/ledger as available; ZM-035 expands after world, personnel, medical and AI foundations. Do not block the vertical slice on detailed needs. Task IDs are coordination labels, not strict serial dependencies.

Milestones: A domain baseline; B CH01 persistence; C independent original content; D vertical slice 0.1 (new game -> briefing -> M01 -> debrief -> HQ -> save/load); E two connected original operations with economics, basic medical transport and base management; F full campaign and advanced systems, polish and rights checks. No promise of a release date. Do not expand map production or build an elaborate base before the first vertical slice passes.
