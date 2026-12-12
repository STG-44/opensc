# Zero Mandate — interactive and destructible environment v0.1

2026-12-13. Owner approved environmental interaction and destruction as a design direction. This supplement preserves the existing campaign, living-world requirements and OpenSC compatibility. Specific simulation algorithms, production budgets, examples and object classes below are proposed implementation details, not completed features or new story facts.

## Design goal

A place is more than static scenery: buildings, doors, windows, furniture, lighting, vegetation, vehicles and ordinary objects have readable functions and meaningful state. Prefer consistent rules and visible consequences over scripted spectacle. Interactions support everyday activities, investigation, logistics, rescue and tactical play. Peaceful CH01 remains peaceful. Do not introduce a fight, outage or destructive objective merely to demonstrate systems.

## Object classes

| Class | Proposed interactions | Persistent or gameplay-relevant state |
|---|---|---|
| Doors, windows, shutters, gates | Open, close, use authorized key, inspect, repair | Pose, access, damage, obstruction, visual state |
| Furniture and storage | Sit, move suitable objects, open drawers, inspect containers, transfer items | Position, contents, ownership, condition |
| Buildings and structures | Enter authored interiors, interact with fittings, repair, experience authored damage | Component condition, usable entrances, room availability, cover and collision state |
| Fences and small barriers | Open gate, inspect, repair, move appropriate barriers | Condition, passage, navigation and sight obstruction |
| Lighting and household devices | Switch on/off, use ordinary controls, replace or repair eligible items | On/off, availability, condition, power dependency |
| Fictional power/service network | Observe service status, use normal switches, request authorized repairs | Abstract connected zones, outages, restoration and service state |
| Vehicles and equipment | Enter, exit, drive, load, unload, inspect and repair | Stable vehicle identity, seats, cargo, fuel, condition, location |
| Trees, bushes, crops and terrain surface | Movement interaction, weather response, authored physical damage where useful | Significant altered vegetation, surface condition, seasonal appearance |
| Small props | Pick up, put down, carry, rotate, drop, use where defined | Ownership, item location, condition; temporary effects may expire |
| Environmental hazards | Observe and respond to authored fire, smoke, spills or unsafe areas; request emergency assistance | Abstract hazard state, area accessibility, service response and recovery |

Not all scenery is portable or destructible. Mark object capabilities explicitly; communicate them consistently through context prompts and visible state. Interactions depend on reach, access, capacity, current actor state and legitimate permissions. Use authored fictional power and hazard rules, not real infrastructure schematics or operational sabotage procedures.

## Destruction model

Use a scalable component-based model. Small props may have rigid-body motion and simple condition states; doors, windows, furniture and barriers use authored intact/damaged/broken/repaired representations and appropriate collider changes. Larger buildings can eventually use authored modular damage states (wall/roof/interior sections) and controlled collapse effects where scenario and performance allow. No promise of fully simulated structural engineering, unrestricted terrain deformation or every building collapsing at launch. Mark structural, decorative and mission-critical components separately; do not treat each brick as a persistent rigid body.

Gameplay results derive from a common abstract DamageEvent model. Materials can have authored response categories such as wood, glass, metal, masonry and earth, with fictional game values for damage, visibility, collision and cover. Visual debris, dust and sound communicate results; nonessential effects expire and do not determine authoritative damage. Do not encode real demolition methods, engineering thresholds or instructions. Avoid unrelated property damage as a default mission objective.

When an object changes, update its appearance, collision, navigation, visibility, audio/environmental effects and interactions coherently. Stage critical updates before allowing dependent movement or interactions. A visibly broken object must not retain its intact interaction behavior; a visual-only effect must not create a phantom obstacle. Support path invalidation and bounded local rebuilds rather than rebuilding the entire map. AI and player commands use the same current affordances and cannot exploit stale collision/navigation state.

## Ownership, repairs and living-world consequences

Buildings and objects have owners or responsible organizations where relevant. A damaged shop may close, a resident may move temporarily, a workshop may need repair time, and official services may respond to an observed incident in accordance with scenario rules. NPCs do not automatically know who caused damage; use the existing directed relationship and witnessed/credible-event system. Consequences can include repair cost, lost access, delayed work, compensation and changes in personal trust or local reputation, not an arbitrary universal morality score. Repairs are ordinary authorized tasks with abstract labor, parts, cost and duration; no real hazardous procedures.

Repairs and restoration can happen independently of the player through scheduled events. On revisit, show the appropriate repaired, damaged or replaced state based on elapsed campaign time and available resources. A building damaged earlier does not magically reset on mission load, but may plausibly have been repaired. Preserve unique possessions and evidence through valid moves or state transitions. If a mission-critical object or route is lost, use an authored fallback, alternate task outcome or explicit protected-object rule; no impossible silent quest lock.

## Persistence and implementation contract

Proposed stable types: WorldObjectId, ObjectDefinitionId, ComponentId, ObjectState, AccessState, ConditionState, DistrictDelta, DamageEvent, RepairJob and ServiceZoneState. Persistent data stores authored identity, owner, location/transform when relevant, component state, inventory references, service availability, changed navigation affordances, last event/revision and pending repair jobs. Never store Bevy Entity IDs as persistent references. Save authored base map plus sparse durable deltas; reconstruct active mesh, collision and navigation from definitions and deltas on load. Temporary debris and particles need not persist unless promoted to a meaningful object with a stable ID.

Use a single authoritative world state integrated with CampaignState and DistrictState; runtime is the active scene projection. Validate object commands before mutation. Stage events and apply conflicting changes in deterministic order. Reserve object ownership/containers consistently with inventory and vehicle systems; moves must not duplicate or erase items. Stable event IDs, save version and revision checks prevent repeated repair charges or damage on reload. Preserve previous saves and original OpenSC mechanics. Inspect existing fence/gate/path avoidance and scene checkpoint behavior before deciding adapters; do not rewrite those systems without evidence.

## Rendering and performance

Use reusable original assets, modular meshes, material variants and LOD. Nearby meaningful objects receive interaction and physics detail; distant objects use coarse state and authored representations. Sleep inactive bodies, cap dynamic debris and particle/audio budgets, use spatial broadphase, local navigation invalidation and batched rendering. Parallelize independent queries and event preparation where profiling demonstrates benefit; serialize conflicting authoritative mutations. Ensure save size grows with meaningful changes rather than the number of particles. Keep CPU/GPU/RAM targets from MasterPlan; measure actual frame time, navigation latency, worst-case active objects and save/load behavior before expanding scope.

## Implementation stages and acceptance

1. After stable campaign state and save integration, implement a minimal M01 fixture: ordinary door/gate, light switch, accessible container and one movable object. Reuse the canonical Otto lamp repair if compatible with existing mission logic; no new mandatory task.
2. Add a safe isolated test scene for damage states, broken/repaired window or fence, collision and navigation refresh, object ownership and persistence. This is a test fixture, not a CH01 combat event.
3. Link repair and ordinary fictional service states to the calendar, ledger, NPC routines and two-visit district fixture. Validate consequences and mission fallback.
4. Add modular building damage and richer environment/vehicle/vegetation effects only after the vertical slice and performance budget are established. Expand the object library across later districts in stages.

Acceptance: open/closed state survives save/load; moved item and contents remain unique; object appearance and interaction state agree; broken/repaired object changes collision and routes consistently; a named property retains its state across visits or changes through a recorded repair; service/repair jobs are applied once and use calendar/ledger; NPC knowledge is not omniscient; no required story path is silently blocked; peaceful CH01 and legacy training still work. Test scene reload, interrupted interactions, invalid references, concurrent commands, repeat visit, rollback and worst-case frame time. Exact damage values, destructible coverage, simulation budgets and release scope remain to be determined.
