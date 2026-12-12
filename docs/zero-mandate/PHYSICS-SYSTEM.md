# Zero Mandate — unified game physics v0.1

2026-12-13. Owner approved the direction of a shared physics subsystem, including fictional ballistic effects, material interaction, vehicles, weather-dependent surfaces, water and ragdoll. This is a design supplement, not implemented functionality or a validated solver. Preserve the canonical campaign, peaceful CH01, legacy mode, and existing hardware targets. Reconcile with MasterPlan v0.9 before engineering work.

## Baseline inspected

The existing Bevy workspace is pinned in engine/Cargo.toml. The legacy training combat module (combat.rs) uses prototype damage and shot traces; its original executable formulas have not been established. Vehicle movement (vehicle.rs) is kinematic, with existing wheels, seating, entry/exit, and weather integration. Character collision (obstacles.rs) already sweeps against scene geometry. navigation.rs, gate/fence state and perception use existing geometry and clearance rules. See engine/docs/TACTICAL-SYSTEMS.md. These observations are from reading remote files, not from running the game. Do not claim these capabilities are already generalized to M01.

## Shared architecture

Define a consistent world-space convention, fixed simulation step separate from rendering, and a common scene-query interface. Preserve current coordinate conversions and scale for legacy imports. Proposed components: PhysicsBody, ColliderRef, SurfaceProfileId, BodyMode, ContactEvent, InteractionIntent, DamageEvent, VehicleDynamicsState, WaterRegion, PoseState. Stable campaign IDs map to ephemeral runtime entities. Keep one authority for collision and movement; do not allow animation, navigation and a second solver to move the same entity independently.

Use static scene colliders for terrain/buildings, kinematic controllers for animated actors and appropriate vehicles during the transition, dynamic rigid bodies for selected interactive props. Collision layers distinguish characters, vehicles, world, props, triggers and visual effects. Validate finite transforms, bounded impulses and overlap recovery. Fast-moving entities use suitable swept queries to avoid tunneling. Interpolation smooths presentation without changing authoritative state. Pause semantics and single-player save behavior must remain consistent with existing systems.

Do not select or add a physics crate in this design commit. Audit current dependency compatibility, supported platforms, license, build size, scene-query needs, profiling and migration cost first. Compare a small prototype with the existing solver; use an adapter and preserve functional legacy paths. A shared abstraction does not require all subsystems to use expensive rigid-body simulation.

## Characters and interactive objects

Ground movement responds to slopes, obstacles, stairs, surface and stance. Animation reflects resolved movement, not an unvalidated desired position. Maintain navigation clearance and direct-control responsiveness. Carrying, moving and dropping props or bodies use validated state and ownership; collision must not duplicate inventory items. Nearby movable furniture and ordinary objects may respond to contact, gravity and settling; distant props use static or coarse state. Door/gate pose, damage and repair consistently update collider, navigation and visibility. Reuse existing interaction and environment designs.

Ragdoll is primarily a visual transition for suitable falling, incapacitated or deceased characters. Preserve the authoritative character condition, stable identity, clothing, equipment and location. Do not let animation determine medical outcomes. Provide a bounded simplified pose when sleeping/off-screen and a safe transition back to authored animation for recovery. Avoid clipping through vehicles and terrain. No continuous full-body physics for every NPC. Character safety and medical evacuation follow the existing medical design; treatment and injury results do not depend on visual ragdoll randomness.

## Fictional ballistic and material effects

Provide readable game-level ranged interaction and consistent hit resolution against the shared scene representation. The game may show projectile travel, tracer visuals where appropriate, impact effects and authored material-dependent outcomes such as blocked, damaged or deflected. Use abstract designer-authored categories and fictional tuning; do not model real weapon/munition-specific performance, practical penetration tables, real firing solutions, or actionable ricochet calculations. Distinguish rendering effects from authoritative damage. Keep protected scenario objects and explicit noncombat constraints; peaceful CH01 is not a shooting test.

Resolve each gameplay impact once, with stable event identity, bounded work and deterministic ordering. Notify character health, object damage, sound/perception and visual effects from the same event. Avoid contradictory hit feedback, damage through invalid scene states or repeated effects on reload. Use synthetic target fixtures and non-real-world values for validation. Exact damage balance, simulated travel behavior and coverage are deferred to gameplay testing, not approved here.

## Vehicle dynamics

Use a common vehicle controller with per-family data and staged fidelity. Initial goal: reliable acceleration/braking, steering, wheel rotation, terrain following, visible suspension response, collision, slopes, reversing, seating and safe entry/exit. Later add bounded suspension/wheel contact dynamics, load effects, drivetrain distinctions (front/rear/all-wheel drive where supported), tire/surface interactions, body roll and visible damage. Game values are authored and historically informed at the vehicle level, not a promise of a professional driving simulator. Preserve direct driving and tactical commands; AI traffic and player vehicles use consistent constraints with lower-cost distant updates.

Surface profiles: asphalt, gravel, dirt, grass, mud, snow and ice. Weather and season influence fictional traction, rolling resistance and travel comfort. Wetness and accumulated snow come from existing environment state; transitions should be smooth and readable. Avoid unrelated weather resets between visits. Medical vehicle configuration and journey conditions can feed the abstract evacuation system without guaranteeing recovery. Vehicle collision or damage updates persistent condition and repair needs through existing events. Use actual seat and cargo state; no duplicated occupants or items.

## Water and weather

Separate visual water rendering from gameplay WaterRegion state. Stage shallow water, water depth categories, movement restriction, visible splashes, wetness and shoreline interaction first. Later add simplified buoyancy for eligible props/vehicles and authored currents or swimming only where required by approved scenarios. Frozen surfaces and seasonal changes require author-defined states and safe route handling; do not infer real-world safety from game behavior. No full computational fluid dynamics requirement. Wind, rain and snow influence visuals and selected game surface/prop states through the existing weather system, not a parallel weather simulation.

## Persistence and event ordering

CampaignState and district deltas own meaningful object, character and vehicle state. Runtime physics owns transient velocities, contacts, solver cache and animation. Mid-operation checkpoints save sufficient pose/velocity and event state for safe resume; between visits save durable transforms, component condition, ownership, repair jobs, and consequential outcomes. Do not persist every debris body or particle. Reconstruct colliders from authored assets and validated state. Stable event IDs prevent repeated damage, costs or inventory transfers. Use seeded outcomes where needed; do not claim bit-identical cross-platform floating-point simulation. Test equivalent consequential state within documented tolerances.

## Performance

Fixed-step update with bounded catch-up and defined overload behavior; rendering remains independent. Use broadphase/spatial indexing, sleeping, simplified colliders, instancing, LOD, query budgets and local navigation invalidation. Active nearby simulation has higher detail; background vehicles and objects use scheduled/coarse state. Parallelize independent physics queries and intent preparation where measurable, then commit conflicting authoritative mutations in a stable order. Avoid thread-per-entity, uncontrolled substeps and full-map collision rebuilds. Preserve original hardware requirements until benchmark evidence supports a change. Profile frame time, step time, contact count, memory, navigation latency and worst-case scenes; no guaranteed FPS or population counts yet.

## Staged implementation

1. Audit and regression-test current movement, weather, vehicle and scene collision. Establish shared interfaces and a small fixed-step fixture without changing legacy behavior.
2. After campaign persistence and ordinary world interaction, demonstrate one movable prop, door/gate, character movement and consistent save/reload in a peaceful M01 fixture. Add synthetic collision, material-state and fictional impact tests outside CH01.
3. Extend vehicle controller in an isolated driving fixture with existing vehicle baseline, then original T3/G-Class assets when ready; validate road/snow/mud transitions, seating and cargo.
4. Add staged water interactions, ragdoll and richer environmental effects as required by playable scenarios, only after profiling the vertical slice.

Acceptance: collision and navigation agree; no tunneling or unstable transforms in bounded synthetic tests; pause and frame-rate changes do not duplicate events; same saved inputs produce equivalent consequential state; inventory and seats remain unique; damage/repair persists; effects respect material categories; vehicles respond consistently to surface changes; water/pose transitions do not corrupt character state; legacy training and peaceful CH01 remain playable. Record actual tests and platforms. No implementation, benchmarks, real weapon parameters or chosen external physics dependency are supplied by this document.
