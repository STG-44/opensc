# Zero Mandate — living world and NPC simulation v0.1

2026-12-13. Owner approved the living-world direction. This is a design supplement, not implemented behavior. Preserve the 16 districts, 30 chapters, campaign dates and canonical relationships from OpenSC_Campaign_and_Locations_v0.6, MasterPlan v0.9 §§24.1–24.2 and MissionDesign v0.3. Exact population sizes, routines, new NPCs and numeric settings are proposals pending scenario review.

## Principles

The world is inhabited, not a static battlefield. Civilian life continues independently of the player. The same named person, home, vehicle and belongings should remain recognizable on later visits. Civilian activities, professions, family/social links, individual personality, weather, local economy and remembered interactions matter. Keep tactical gameplay primary, not a mandatory life-management simulator. Germany in 1990–1991 is a functioning society; official institutions are neutral historical context, and fictional organizations retain their canonical roles. Do not invent new geopolitical conflicts.

## Persistent people and places

Named residents use stable NpcId (or the shared CharacterId where suitable), district, household and workplace references, appearance, wardrobe, skills, interests, disposition, routine, current activity, condition, obligations and directed relationships. Use stable PlaceId, HouseholdId, BusinessId, VehicleId and ItemInstanceId; names are not keys. Ownership and access are separate. A household can own or rent a dwelling and possess vehicles, clothes, tools and other items. Named assets remain unique; moving, sale, loss, repair or replacement is a recorded event rather than silent regeneration. Background crowds can use pooled archetypes and seeded variations; promote a relevant background person to a persistent identity before lasting interactions. Do not create duplicate identities on reload.

## Routine and activity selection

Author data-driven weekly schedules and flexible activity windows. Examples: sleep, meals, getting dressed, commuting, work, opening/closing businesses, shopping, household chores, social visits and recreation. Assign places, required resources and suitable travel modes. Occupations include mechanics, farmers, shopkeepers, healthcare staff, drivers, industrial workers and public-service staff. Ordinary variation, weekends, weather, fatigue, illness, road closures and authored events may change plans. Characters have preferences and bounded needs; not every action needs a minute-by-minute simulation. No stereotyped schedules determined by protected characteristics.

Suggested architecture: routine supplies a baseline goal, a priority/utility selector chooses appropriate available activity, a small state machine executes it using existing navigation/interaction systems. Interruptions include ordinary conversations, assistance requests, emergencies and mission constraints. Use bounded retries and fallback activities if a route/place is unavailable. Reserve limited seats, workstations and service slots. Keep actual travel/arrival times plausible. No teleporting named NPCs in view, and no schedule reset at each chapter. NPCs can refuse optional requests. Essential story information must have canonical fallback paths rather than being locked behind one routine or a trust threshold.

## Social graph and knowledge

Extend existing RelationshipSystem requirements rather than create conflicting mechanics. Track directed individual trust, district reputation, inter-organization relations and formal agreements separately. NPCs remember meaningful witnessed or credibly reported events with provenance and time; no universal knowledge, automatic trust propagation or unexplained reactions to private actions. Information sharing requires a plausible contact/event. Use bounded summary records for older routine memories; preserve authored story consequences. Family, friendship and employment links are independent of faction stance. Assistance is voluntary and depends on availability, relationship and resources. Preserve the canonical VIC break after CH15. Do not resurrect unavailable NPCs to fulfill optional services.

Canonical first demonstration: Otto in Waldbrück remembers assistance in CH01 and can offer a dry room or other approved help if available; respect later chapter consequences. No invented obligatory objectives, hostile encounter or casualty in CH01. Preserve existing mission data and side-task alternatives.

## Economy, services and traffic

Shops, workshops, farms, deliveries, clinics and other services have hours, staff, resource availability and planned work. Vehicle catalog provides regional traffic and persistent named vehicles; equipment catalog provides individual wardrobes and work tools. Start with authored stock and simple scheduled replenishment, not a complete national economic simulation. Prices and obligations use the existing DM ledger convention. Player interactions (repair, trade, contracts, assistance) produce validated transactions and durable events. Services may temporarily close or be unavailable; communicate this through period-appropriate signs, dialogue and contact methods. Emergency services respond only to plausible events or authored schedules. Do not offer automatic access to official vehicles or restricted premises.

## Simulation tiers and clock

Use one campaign calendar with local operation time; preserve existing weather, season and day/night systems. Do not advance time merely by reading strategic UI. Travel, repairs and recovery advance time explicitly; authored chapter dates and scenario constraints govern transitions. For each district maintain last simulated time, persistent deltas, pending events and reproducible random state. Catch up by processing bounded scheduled events in chronological order when time advances or a district loads; never run every missed frame. Do not double-apply transactions, relationship changes or treatment costs.

Proposed tiers (exact distances/rates require profiling):
- Active: visible/interactive NPCs, movement, animation, perception and navigation using existing systems.
- Nearby: reduced update rate for routine decisions and movement; promotion before interaction.
- Off-screen/inactive district: event-driven schedule and coarse travel/location updates, no full physics, animation or per-frame AI.

Tier transitions preserve stable IDs, location/route progress, activities, inventory and event ownership. Avoid visible popping, impossible travel, and duplicate seats or jobs. Named actors and scenario-critical objects are persistent regardless of tier. Cap concurrent path requests, use spatial indexes and stagger routine updates. Parallelize independent decision work using immutable snapshots, collect intents and apply conflicting mutations in deterministic order; no requirement to use extra threads when workload is smaller than overhead. Profile existing minimum hardware targets before adjusting budgets. Do not promise population density or FPS without measurements.

## Integration and save contract

Proposed types: WorldState, DistrictState, NpcProfile, NpcState, RoutineDefinition, ActivityState, HouseholdState, BusinessState, RelationshipEdge, ObservedEvent, ScheduledEvent. Use stable IDs in serialized state, not Bevy Entity. CampaignState owns calendar and persistent world records; runtime owns active scene projection. Stable event IDs, revision checks and atomic mutations prevent duplicate application during reload, mission outcome or catch-up. Persist random outcomes or reproducible state; do not reroll consequential events on load. Integrate vehicle, item, treatment, ledger and relationship state instead of duplicating records. Preserve legacy training and existing M01 checkpoint compatibility. Schema versions and migration are required.

## Staged implementation

1. After the campaign domain and CH01 persistence baseline, define a minimal world-state schema and deterministic schedule fixture with existing named contacts and one ordinary workplace/home activity. Reuse canonical Otto interaction; no new named story character without review.
2. Add two-visit M01 fixture: morning routine and later visit, persisted wardrobe/vehicle/location, remembered optional assistance, alternate path if unavailable. Test weather interruption and no duplicate rewards.
3. Add bounded ambient civilian traffic and a simple shop/workshop service fixture with inventory and opening hours.
4. Add households, wider relationships, event-driven off-map districts and regional population variation as subsequent maps become playable. Expand authored profiles and routines only after the vertical slice passes.

Acceptance tests: same save and inputs reproduce consequential state; a named NPC and car persist on revisit; clothes and possessions remain consistent; unrelated NPCs do not know private events; individual trust differs from district/faction reputation; voluntary aid and story fallback work; opening hours and travel/repair/recovery time follow the single calendar; off-screen catch-up applies each event once; no visible duplicate or teleport; profile worst-case pathfinding, update latency, CPU/GPU and memory on target platforms. Keep CH01 peaceful and legacy mode intact. No exact tuning, new plot facts or completed code are implied by this document.
