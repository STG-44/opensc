# Zero Mandate — character and organization AI v0.1

2026-12-13. Owner approved AI design for civilians, company employees, opponents and independent organizations: individual initiative, perception, memory, experience, group coordination, morale, fear, fatigue, withdrawal, surrender and care for injured characters. Difficulty should primarily reflect credible behavior rather than inflated enemy health. This document proposes implementation details, not completed features, numerical balance or new plot facts. Reconcile with MasterPlan v0.9 and MissionDesign v0.3 before coding. Preserve the campaign's 16 districts, 30 chapters, peaceful CH01, legacy mode and raster-only graphics scope.

## Existing baseline and scope

The remote engine/docs/TACTICAL-SYSTEMS.md describes legacy training perception, radar exploration, ground navigation and short-lived hearing memory. The guard's turn toward a sound is a first reaction, not complete NPC AI; navigation is not crowd or vehicle pathfinding. Existing documented features are scoped to training unless verified in M01. This session read documentation, not an executed build. Inspect actual modules and local changes before adapting them.

## Design principles

- Treat every persistent character as an individual with role, preferences, knowledge, relationships, competence, physical condition and obligations. Behavior is not determined solely by faction or job.
- AI operates on its own observations and authorized reports, not the full world database. A character can be mistaken, uncertain, distracted or unavailable.
- Civilians continue their work and routines, respond to events, seek appropriate help and may decline requests. They are not combat units by default.
- Company members obey valid player orders within physical and scenario constraints, with bounded initiative for ordinary work, safety, assistance and emergencies. Preserve direct control and active pause.
- Other organizations follow authored goals, legitimate resources, contracts and canonical relations. An employee's personal trust differs from the organization's stance. No negative relationship score automatically starts violence.
- Use offline, deterministic or reproducibly seeded game logic as the baseline. No mandatory LLM, cloud inference, training pipeline or online connection.

## Decision architecture

Proposed layered model:
1. Perception adapter produces observations from existing visual/hearing systems, interactions and authorized messages.
2. Individual knowledge store records facts, uncertainty, source, timestamp and expiry; separate observed facts from beliefs.
3. Routine/role and authored scenario policy supply eligible goals. A bounded utility selector or equivalent rule system chooses among valid activities.
4. Small state machines or behavior trees execute activities using existing navigation, inventory, dialogue, vehicle and interaction commands.
5. Event results update memory, condition and relationships through validated authoritative commands.

Use a common data model rather than separate incompatible civilian and company brains. Role-specific activity libraries remain data-driven. Select architecture after a small fixture; utility selection and behavior trees are proposals, not mandated libraries. Avoid unbounded planning, continuous replanning, or a unique thread per actor. Failed activities return a reason and use a bounded retry or fallback. Introduce hysteresis/cooldowns to prevent rapid oscillation. Authored mission constraints take precedence over optional routines; never silently create new objectives.

## Individuality and development

Separate immutable profile, current condition and learned competencies. Proposed attributes include attention, self-control, initiative, sociability, reliability, risk aversion and preferred activities. Learned skills include driving, maintenance, medical support, communication, languages, navigation and game-specific professional competencies. Do not equate personality with a fixed class. Experience accrues through completed meaningful activities and training; no repeated-action farming, unlimited instant learning or autonomous rewrite of game rules. NPCs retain identities and experiences between visits. Exact scales and progress rates remain balancing work.

Fatigue, pain, health, morale, fear/stress and social support influence eligible actions and their game-level reliability. They are separate state variables, not a single health bonus. Give clear animation, dialogue or status cues when an employee cannot perform an order. Rest, treatment, recovery and supportive interactions link to the approved calendar and medical systems. Do not infer mental or physical characteristics from demographic stereotypes.

## Player control and group behavior

Provide explicit command authority: direct player control, queued player order, delegated group task, approved autonomous routine and emergency interruption. A valid direct player command takes priority over optional AI choices; unavailable characters cannot execute impossible tasks. Display meaningful refusals or interruptions with a reason. Delegated autonomy is optional and reversible. Proposed controls include hold position, follow, ordinary task assignment, authorized assistance and safe regrouping. Group state tracks membership, shared objectives, available resources and observations actually communicated. No instantaneous group knowledge without an authored communication link. Avoid duplicating inventory, vehicle seats or jobs during concurrent actions.

NPCs can make credible game-level choices to stop an encounter, withdraw, surrender, request assistance or care for an injured character when permitted by scenario. Surrender and incapacitation are distinct durable gameplay states; no automatic return to active duty on reload. Player-facing interaction, medical care, consent where relevant and debrief must respect these states. Civilian emergency responses are ordinary authored safety behaviors. Keep encounter decisions abstract and fictional; this is not a model of real operational tactics, targeting, or methods of defeating people.

## Difficulty and fairness

Difficulty changes proposed game-level reaction variability, decision consistency, frequency of avoidable mistakes, coordination reliability and optional player assistance, subject to testing. Higher difficulty does not grant omniscience, information through solid geometry, unlimited supplies, impossible movement, invisible reinforcements or fabricated damage resistance. The same underlying condition, collision and inventory rules apply to all characters. Do not inflate enemy health as the primary difficulty mechanism. Separate accessibility (input assistance, UI information, pause options) from NPC behavior. Exact presets and balancing require owner review.

## Organizations and social decisions

Use existing directed relationship and agreement model. Organization-level AI is event-driven, constrained by authored goals, resources, authority and canonical chapter transitions. It can propose services, decline agreements, allocate staff and respond to documented outcomes within game rules. Do not simulate a geopolitical war or invent new hostile factions. Preserve the VIC contract break after CH15 irrespective of personal trust. Separate private observations, reported facts, district reputation, personal trust and formal commitments. No automatic sharing across all members, no high-trust gate on essential story information. Use existing dialogue/ledger/mission interfaces rather than duplicate authority.

## Persistence, scheduling and debugging

Proposed stable records: CharacterId, AgentProfile, AgentState, ObservationId, BeliefState, GoalId, ActivityState, GroupId, GroupState and DecisionEventId. Durable records store meaningful memory, current activity, relevant commitments, condition, knowledge and reproducible random state; transient search queues, handles and Bevy Entity IDs remain runtime-only. Reuse CampaignState, DistrictState, RelationshipSystem and dialogue knowledge store. Consequential actions are validated and applied once with event IDs and revision checks. Mid-mission checkpoints save sufficient state for safe resume; off-screen routines use chronological events rather than missed per-frame decisions.

Use detailed active agents, reduced-frequency nearby agents and event-driven off-screen districts. Stage independent decisions on immutable snapshots and commit conflicting intents in stable order. Budget navigation queries and perception updates, use spatial indexing, stagger activity evaluation, cancel obsolete jobs and prevent main-thread blocking. Preserve minimum hardware targets; measure actual workload on populated scenes. Graphics settings and audio volume never change authoritative perception rules.

Developer diagnostics should show current goal, available activities, chosen reason, observations/provenance, blocked commands, decision age, group membership, update tier and performance counters. Normal player UI shows only known information and meaningful status; hidden beliefs and secret values are developer-only. World Editor authors roles/routines and validates references, permitted actions and scenario constraints. No mandatory procedural dialogue or online AI.

## Production sequence

1. After campaign state/save baseline, audit current perception, hearing, navigation and player order adapters; build an isolated deterministic decision fixture with ordinary tasks, failed navigation, interruption and memory.
2. Extend peaceful M01 with a small routine and assistance fixture around existing Otto interaction and a repeat visit. Verify observed versus unknown events, individual trust and alternate paths. Do not add a combat encounter.
3. Integrate company task delegation, condition/morale cues, group state and medical assistance when the relevant domain systems are ready. Test withdrawal/surrender states in isolated fictional fixtures and approved later scenarios.
4. Expand authored roles, organization responses and difficulty settings after vertical-slice profiling. Keep data-driven behavior and original content; no mass NPC production or ML training prerequisite.

Acceptance: agents cannot act on unknown facts; perception expires appropriately; no hidden visual contacts from hearing; valid player control remains responsive; failed tasks recover without infinite loops; persistent memory and condition survive reload; group resource reservations remain unique; voluntary help/refusal and essential story alternatives work; difficulty does not rely on health inflation or hidden rule exceptions; same inputs yield equivalent consequential state; CPU/pathfinding budgets measured on reference hardware; legacy training and peaceful CH01 preserved. Specific behavior weights, difficulty values, role counts, libraries and performance guarantees remain open.
