# Zero Mandate — character animation and interaction v0.1

2026-12-13. Owner approved a unified animation direction: smooth blending, inverse kinematics, terrain-adaptive feet, individual gait, condition-dependent movement, furniture and prop interaction, vehicle entry/exit, casualty transport, dialogue gestures and ragdoll transitions. This supplement specifies proposed design and acceptance, not implemented features. Preserve legacy OpenSC, peaceful CH01, canonical campaign, existing performance targets and raster-only rendering.

## Existing baseline inspected

- motion.rs implements BMF clip conversion, bone-ID mapping, pose interpolation/blending and root travel; rig.rs attaches rigid original SMF parts to a hierarchy. This legacy rig is not yet the weighted skinned character pipeline proposed for new content.
- player.rs has clip playback, posture transitions, movement routes, equipment parts and carry-related fields. Existing motion/collision behavior is a useful adapter baseline.
- engine/docs/BMF-RU.md documents preview blending, root motion, source-space conversion and clip validation. engine/docs/MOVEMENT-COLLISION-RU.md documents animation-driven movement with continuous collision. Later tactical documentation may supersede older limitations; inspect current code before changes.
- engine/docs/BODY-CARRY-RU.md documents a legacy training body-carry sequence and callback-based state transitions, not live injured-ally evacuation.
- engine/docs/PERFORMANCE.md records existing root-travel optimization and walking loop validation. These are source/document observations; no build or animation tests were executed in this session.

## Native characters and animation assets

Use an original, versioned humanoid skeleton contract with consistent bone names/IDs, hierarchy, rest poses, coordinate system and units. Support compatible body shapes, heights, faces, hair and weighted skinned garments. Use attachment sockets for hands, head, belt, back and other equipment locations; validate socket and skeleton compatibility. Keep legacy SMF/BMF conversion isolated; never require installed original animations for independent Zero Mandate content. Prefer reusable original glTF/GLB rigs and clips after importer validation, with authored metadata for loop, contact phase, event markers and compatible rig. Retarget only between validated compatible skeletons; avoid treating bone-name matching as sufficient. Preserve source, author, license and conversion metadata. Motion capture is optional, not a prerequisite.

The character model must reflect actual wardrobe and inventory state. Layered clothing follows the common skeleton with body-specific fitting, occlusion of hidden garment surfaces and validated weights. Gear follows attachment transforms; items may have bounded secondary motion, without full cloth simulation for all NPCs. Character identity is independent of clothes and animation. Use diverse body proportions and age-appropriate civilian rigs where needed; do not place children in combat roles.

## Locomotion and blending

Proposed graph: grounded idle, start/stop, walk, run, turn, crouch, prone where appropriate, seated and task/interaction states. Include directional locomotion, turning in place, transitions between postures, additive upper-body gestures and bounded look-at. Blend using resolved movement velocity, direction, stance and conditions; maintain phase continuity across compatible cyclic motions. Do not restart a walk loop on each same-mode order. Use distinct loop clips and stop clips. Individual posture and gait variation can be authored through profiles, not hundreds of unique full clip sets.

Choose explicit movement authority per activity. Existing legacy root-motion clips retain their adapter. Native locomotion may use collision-resolved controller movement with animation driven by actual displacement; authored interaction root motion may propose a bounded transform that the controller validates. Animation cannot independently teleport an actor or override navigation/collision. Avoid foot sliding after a blocked order, inappropriate running in place, sudden facing snaps and double application of root motion. Keep direct control responsive; no excessive transition lockout. Active pause freezes gameplay animation and pending interaction progress consistently, except explicitly non-gameplay UI previews.

## IK and terrain

Apply bounded inverse kinematics after base pose evaluation for foot placement, knee alignment, pelvis offset, and selected hand/prop contacts. Use the actual collision/terrain query interface rather than a separate visual-only terrain truth. Foot contact phases distinguish planted and swinging feet. Smooth correction, clamp reach, handle steep slopes and stairs with valid fallbacks. No forcing limbs to unreachable targets; do not move the authoritative actor solely to make a visual pose fit. IK is cosmetic unless a validated interaction command explicitly changes gameplay state. Disable or simplify unnecessary IK at distance. Test low FPS, uneven terrain, blocked paths and stance changes.

## Condition-dependent motion

Animation reflects the persistent character's approved health, fatigue, morale and mobility limitations. Examples: tired idle, slower gait where simulation already limits movement, a guarded or limping locomotion profile, assisted movement and rest. Do not use animation to determine an injury, medical diagnosis or recovery outcome. The medical/condition system determines permitted actions and actual speed; the animation graph selects suitable authored poses. Avoid exaggerated or stereotyped behavior. Treatment/recovery transitions update availability and visual motion consistently, including after reload.

## Interaction animation

Author reusable interaction contracts with actor approach anchor, orientation, object/seat/socket references, compatible clips, visual contact markers and explicit gameplay commit phase. Examples: opening a door, using a switch, reading documents, retrieving a stored item, sitting, ordinary repair, using a telephone, entering/exiting a vehicle and transporting an injured character with appropriate equipment. Use valid approach points and reserved objects/seats. Do not force unreachable alignment or invent a new CH01 objective.

Approach -> reserve -> align -> play -> validated commit -> recovery/cancel is a proposed generic lifecycle. A pickup or transfer happens once at the authorized event, not merely when an animation begins or a marker repeats. Cancel before commit leaves the original object state intact; cancel after commit reconciles with the committed state. If actor, object, route or seat becomes unavailable, release reservations and report failure. Multi-actor actions coordinate roles and shared anchors; do not duplicate or orphan a person/item. For carrying injured people, use the existing medical and transport model; animation represents state, not real-world rescue instructions. Vehicle entry/exit respects seat occupancy and valid world positions, with door and seated poses tied to actual vehicle state. Stretcher and vehicle variations are staged, not universal compatibility claims.

## Dialogue and pose transitions

Use authored conversational idle, turn, nod, hand gestures, seated variants, gaze targets and modest facial expressions. Optional facial blend shapes or bone-based expressions and lip sync can follow recorded dialogue after rights and localization checks. No mandatory full motion capture or facial system for the first demo. Do not animate an NPC as speaking if not participating; gestures must remain consistent with actual role, equipment and current activity. Keep subtitles and localization independent of animation duration where appropriate.

Integrate with the physics design for controlled transition between authored pose and ragdoll on suitable falls/incapacitation/death states. Ragdoll is not authoritative health state. Preserve actor ID, belongings, world location and seat/carry relationships. Use bounded joint constraints and sleeping simplified poses; recovery to animation only when condition permits and placement is valid. Avoid pose explosions, invalid transforms and bodies disappearing through geometry. No need for a full ragdoll for every distant NPC.

## Runtime, persistence and performance

Proposed types: SkeletonDefinitionId, ClipId, AnimationProfile, MotionState, PoseGraph, AttachmentSocket, InteractionAnimation, ContactMarker and AnimationLod. Store stable actor/asset references, movement authority, meaningful action phase, already-applied event IDs and sufficient clip phase to resume a checkpoint safely. Transient bone matrices, runtime entities, IK caches and blend buffers are rebuilt from definitions. Save outcomes once via validated world commands, never from repeated visual callbacks. Legacy saves and import paths remain supported.

Separate evaluation from presentation; use shared immutable clip assets, cached bindings, preallocated pose buffers and validated skeleton lengths. Evaluate independent poses in parallel when profiling supports it, then commit authoritative events in deterministic order. Use animation LOD: nearby characters full pose and bounded IK; distant visible characters reduced update rate/interpolation and simplified skeleton/effects where supported; off-screen characters coarse activity state only. No per-actor thread or persistent full bone simulation off-map. Maintain gameplay state regardless of render quality. Profile CPU pose/IK cost, skinning GPU cost, memory, draw calls and frame pacing on representative populated M01 and reference hardware. Do not introduce vendor-specific GPU features or RT.

## Production sequence

1. Audit current motion/rig/playback, stance, collision and body carry regressions. Define native skeleton/clip metadata and an original humanoid fixture with idle, walk, run, start/stop, turn and blend tests. Preserve legacy loader.
2. Add native locomotion and basic foot IK on peaceful M01 terrain; test stairs/uneven ground, blocked paths, pause/direct control, clothing attachments and save/load. Start with small original wardrobe and common rigs.
3. Add ordinary object/door/seat interaction and dialogue gestures with marker-driven validated effects. Integrate vehicle and medical carry animation as corresponding systems arrive. Test cancellation and reservation conflicts.
4. Expand condition-dependent locomotion, facial animation, retargeting, ragdoll transitions and animation LOD after profiling. Build the full asset library incrementally with playable scenarios, not before the vertical slice.

Acceptance: no visible major joint breaks or uncontrolled sliding in tested fixtures; compatible pose blending and contact markers; stable actor position and movement authority; collision/navigation agree; IK falls back safely; wardrobe and sockets match actual items; interaction effects occur once and cancel safely; vehicle seats/carry state unique; fatigue/injury visuals match condition; save/reload and pause preserve meaningful actions; native character works without original game assets; legacy mode preserved; performance measured. Exact graph architecture, skeleton count, asset pipeline, IK solver, clip budget and tuning remain implementation decisions.
