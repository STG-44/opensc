# Zero Mandate — spatial audio, soundscape and music v0.1

2026-12-13. Owner approved the audio-engine direction. This is a design supplement, not a claim of implemented surround support, acoustic simulation, new recordings or measured performance. Preserve existing OpenSC functionality, the canonical peaceful CH01 and MasterPlan hardware requirements.

## Existing baseline (source inspection)

- engine/crates/shadow-model-viewer/Cargo.toml enables Bevy audio/WAV and uses hound.
- environment/audio.rs generates original procedural mono rain, wind and thunder WAV buffers, loops rain/wind, follows weather gain and pause, and plays thunder when the weather controller emits a new generation. Its source includes a PCM validity test, not executed in this design session.
- hearing.rs implements a separate legacy training hearing state, short-lived sound memory and movement/shot stimuli. It uses resolved movement, handles pause, and has no geometry attenuation. Its legacy actor IDs and source-derived parameters are not yet a generalized campaign sound model.
- engine/docs/TACTICAL-SYSTEMS.md documents separation of audible and visual contacts; audio volume does not change AI hearing. engine/docs/WEATHER-DESIGN.md documents weather/thunder integration.
- Audit the rest of the playback paths, menu/music, device support and preferences in the local worktree before changing them. No source or dependency changes are made here.

## Player experience and audio output

Use one coherent 3D soundscape. World emitters have spatial positions; UI sounds, narrator and music use nonspatial buses unless deliberately authored otherwise. Provide stereo as a dependable baseline, optional headphone spatialization and native multichannel output (5.1/7.1 where supported by the chosen backend, OS and device). Do not advertise native surround until real channel-routing and hardware tests pass. Do not label stereo virtual surround as discrete multichannel. Respect OS device layout, downmix correctly, provide stereo/mono fallback and handle device removal or missing output without a crash. Headphones use optional binaural rendering after testing, not mandatory processing or double spatialization.

A single listener is derived from the actual player camera: tactical view uses a bounded virtual listening position near the viewed ground/selected context rather than raw high-altitude camera distance; direct control follows the controlled character or vehicle viewpoint. Smooth transitions when changing camera mode, focus or zoom. Never give the listener omniscient access to sounds inconsistent with the game's perception rules. Dialogue and critical cues remain intelligible; audio does not reveal hidden identities or exact unseen tactical contacts.

## Sound library and ambient life

| Group | Proposed sources and behavior |
|---|---|
| Footsteps and movement | Surface-dependent steps on asphalt, wood, stone, gravel, grass, mud, snow and shallow water; footwear and actual gait, clothing and carried equipment where relevant |
| Vehicles | Family-specific engine character, idle/start/stop, speed/load variation, gearbox, tire/road contact, suspension, doors, interior/exterior perspective, wipers and weather |
| Buildings and props | Doors, windows, furniture, switches, tools, containers, workshops and ordinary machinery; material-appropriate collision and repair feedback |
| Nature and weather | Wind, rain, thunder, roof/window rain, trees, water, birds and seasonal wildlife; smooth transitions from existing environment state |
| Civilian life | Conversations, deliveries, farming, industry, traffic, dogs and distant activity based on NPC schedules and district character |
| Tactical events | Authored fictional equipment and impact cues; clear feedback tied to gameplay events, not real-world propagation or weapon-performance models |
| Voice and radio | Authored dialogue, optional localized voiceover, period radio/telephone character, subtitles and intelligibility |
| Music and UI | Original musical score, subtle contextual layers, menu and interface feedback, optional silence |

Do not fill every quiet moment. A rainy early morning in Waldbrück should have different texture from a busy afternoon or winter night. Ambient emitters follow world time, weather, location and actual activity; avoid playing a closed workshop or absent vehicle as if active. No invented CH01 battle or alarms.

Vehicle audio profiles should reuse families where justified, not one generic motor for the whole catalog. Distinguish petrol/diesel, different engine families and interior/exterior listening, using authored recordings or synthesis/blends. Exact era/model references and assets require research; no promise of a unique recording for each of the 83 vehicle catalog entries. Link audible engine state to actual vehicle state, not UI throttle alone. No engine loop while an engine is off. Road noise follows movement and surface; occupant perspective responds to cabin and weather state.

Footstep triggers follow resolved displacement and animation/contact events, not blocked movement commands or teleport/reset. Choose variants with bounded repetition and consistent timing. Collision and object events use the same authoritative physics event, with no duplicate playback or gameplay consequences.

## Acoustic environment

Use a staged, game-oriented acoustic representation: distance/panning first; simple authored occlusion/low-pass when a wall or closed door separates source and listener; room/zone reverb and portal transitions later. Distinguish open outdoors, small furnished rooms, industrial halls, enclosed vehicle cabins, tunnels and other authored spaces. Opening a door or moving outdoors changes the sound smoothly. Echoes and reflections are optional approximations; no requirement for full wave simulation. Reuse current scene geometry and object state; cache and budget queries. No full-map propagation each frame or real-world tactical audibility predictions.

## Gameplay sound and NPC hearing

Audio presentation and gameplay hearing are distinct consumers of a shared abstract SoundEvent. The authoritative event contains stable ID when consequential, source reference, position, category, game intensity class, time and lifetime. It may inform NPC hearing, activity reactions and journal-worthy consequences through the existing perception/relationship systems. Presentation consumes the event separately with chosen asset, gain, spatialization and effects. Muting the game, changing music volume, headset mode or output device never changes NPC awareness. Ambient music and UI have no in-world stimuli. Do not equate audio output decibels or physical propagation with game detection.

Extend legacy hearing through an adapter, replacing legacy actor indices with stable character IDs in the independent campaign. Use bounded authored game audibility classes, not real weapon acoustic range or operational detection guidance. NPCs react only to events they could plausibly perceive under authored game rules; sound memory is time-limited and distinct from visual identification. Sound must not mark unseen NPCs as exact visual contacts or expose undiscovered terrain. A remembered noise is not continuous knowledge of a moving source. Preserve current pause/expiry/reset regressions and existing legacy mode.

## Mixer, dynamic music and accessibility

Proposed buses: Master, Music, Ambience/Weather, Effects, Vehicles, Dialogue/Radio, UI. Independent persistent volume controls and mute; optional dynamic-range presets (night/normal/wide), captions/subtitles and accessibility indicators for important sounds within allowed game knowledge. Smooth gain changes and crossfades; avoid hard clipping, excessive peaks, and sudden loudness jumps. Pause freezes gameplay sound events appropriately; menu audio and music follow explicitly defined policy. Resume without accumulating or replaying expired one-shots. Support user choice of output mode when available; preserve settings across updates and profile migration.

Music is original and supports exploration, investigation, uncertainty, tension and resolution through authored cues and smooth transitions. Respect narrative context, avoid announcing unseen threats by music changes, do not loop incessantly, allow music off. Period-appropriate instrumentation and sound palette without copying the Shadow Company soundtrack or third-party songs. Optional licensed period radio music is deferred pending rights and budget; no use of recordings without permission.

## Implementation and performance

Proposed interfaces: AudioEvent, SoundEvent, SoundDefinition, AudioEmitter, AudioListenerMode, AudioBus, AcousticZone, VehicleAudioProfile, SurfaceAudioProfile, MusicCue and AudioPreferences. Names are not fixed API. Use data-driven definitions with localization, asset references, gain limits, loop/one-shot rules, priority and provenance. One-shot event IDs prevent duplicate presentation on repeated simulation notifications; reconstruct durable loops from active world state after scene load, rather than saving playback handles. Persist user settings separately from campaign. Bevy Entity/audio handles are runtime only. Keep original data paths and legacy playback isolated from the independent original-content path.

Audit pinned Bevy and candidate audio backends for spatialization, effects, multichannel, supported formats, streaming, latency, device changes, platform support and licenses. Do not choose a new dependency until a small comparison fixture passes. Use a bounded voice pool with priority, distance-based virtualization and smooth activation; stream music/long ambience if supported, cache short samples, limit geometry updates and reverb zones, avoid blocking audio callbacks with game logic or disk I/O. Keep rendering and simulation independent of audio frame cadence. Profile CPU, memory, decode/stream latency, voice counts, underruns and frame times on target platforms. No fixed number of voices or promised 7.1 support before measured tests.

## Stages and acceptance

1. Audit existing playback, procedural weather and hearing regressions. Introduce shared event/presentation boundary and a small original sound library, stereo, mixer and volume persistence. Reuse existing weather integration.
2. Peaceful M01 soundscape fixture: surface steps, rain/wind, house door, one ordinary vehicle, interior/exterior transitions and quiet village ambiance. Verify active pause, camera listener transitions, scene reload and independent NPC hearing.
3. Add family-specific vehicle audio and region/time/season-based civilian soundscape, original music and basic occlusion/reverb. Integrate with living-world, dialogue and physics systems as they become available.
4. Prototype headphone binaural and discrete 5.1/7.1 output, verify channel routing and downmix on real hardware across supported platforms. Add only supported features; report fallback behavior and limitations.

Acceptance: valid original assets and provenance; no duplicate events, blocked footsteps or stale loops; pause and volume behavior consistent; no hidden-information leak; AI hearing unchanged by audio settings; smooth listener/zone transitions; weather and vehicle sounds match simulation state; stereo fallback works; multichannel only claimed after explicit tests; performance measured; peaceful CH01 and legacy training preserved. All new music, sounds and voice assets require original authorship or documented licenses. Numeric mix, backend, audio formats, budget and production assets remain open.
