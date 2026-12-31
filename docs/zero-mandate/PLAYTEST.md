# Zero Mandate local playtest

This is a development build of CH01, Still Water. It uses the bundled
4 × 4 km M01 terrain, original procedural characters and the shared Bevy
renderer. No Shadow Company installation, download, launcher channel or
game server is needed.

From the repository root, with the workspace Rust toolchain installed, run

```sh
cargo run --manifest-path engine/Cargo.toml --locked -p shadow-model-viewer --bin zero-mandate -- --language en
```

Use `--language ru` for Russian. The menu offers N for a new arrival, F9 to
continue or Escape to quit. Use `--campaign new` or `--campaign continue`
for direct access. The Test channel starts the same standalone executable.
OpenSC Legacy retains its own `shadow-game` entry point, original data
import, training and separate scene checkpoints.

## One chapter and a return visit

1. Select a character or drag a box. Shift extends selection. Use 1 or 2
   for individual characters and 3 for both. K promotes a single selection,
   G regroups, End or Ctrl enters direct control, Escape pauses the field.
   The bottom row works on the map and in supplies. Click a name to
   select that person. Shift-click adds another person on the map.
   A gold line marks the commander. Select one other member and press
   K or click Promote to transfer command. All selects the whole squad.
   Narrow windows keep the selection cards and keyboard shortcuts.
   Larger test groups use the arrows to page through members.
2. Click to move or inspect. R toggles the roof. It also opens automatically
   when a squad member enters HQ. Aim at the room and rotate the camera
   to lower the nearest walls. You can click visible furniture above the
   sill. People still need the doorway to cross a wall. The door stays
   closed if you closed it before rotating. Read the lease at the
   desk, register property at the cabinet, compare the archive records
   and report at the briefing table. Helping Otto with his lamp before
   leaving is optional. His roadside hours in this playtest are
   05:15–06:30, 08:00–11:00 and 16:00–18:00 on the HUD clock. Heavy
   precipitation or thunder can interrupt them. Click the notice in his
   absence. Reading it leaves the repair locked. Talk to Otto to pause
   the scene and answer by clicking or pressing a number. Choose 1 to
   help, 2 or Escape to speak later, or 3 to decline for this arrival.
   Acceptance makes the lamp accessible even if he steps away. Only
   fixing it counts as help. Refusal has no penalty.

   Stop the selected character near the HQ entrance and press E to close
   or open the door. Keep the doorway clear of other members. If an order
   fails while the door is shut, move near the entrance, press E and give
   the order again. At the lease desk after reading the document, E
   switches the ceiling lights and L moves the reading lamp between two
   positions. Inspecting the cabinet opens it. Press E there to slide the
   panel closed or open. The stockroom inventory is available through HQ
   regardless of the panel position.

3. Tab opens HQ. The briefing table opens the debrief on success. Use
   1 for the debrief, 2 for personnel, 3 for supplies, 4 for finances or
   5 for the archive. The archive lists discovered records, where to
   find each paper and how the selected person learned about it. Q
   switches the person. A team briefing shares findings without adding
   personal readings. The elapsed time is relative to arrival.
   Finance shows posted cash, obligations and amounts due. The opening
   advance and rent have no approved amount or posting. I opens supplies
   directly. The Carrying line lists the items issued to this person.
   Switch the recipient with Q or click a name below. After the team
   report, issue the work jacket (J) or first aid kit (M). Press E or
   click Put on in supplies to wear the issued jacket. Press E again to
   take it off without returning it. The field model and the Carrying
   line show the change. Select the same item again to return it.
   Issuing a worn jacket to someone else removes it from the first wearer.
   The recipient carries the same instance. Ownership stays with the company.
   Tab or Escape returns to the map. Home returns to the approach without
   deleting the campaign.
4. F5 saves and F9 loads. After the report, V starts the morning visit.
   Talk to Otto again. If helped, he can offer a dry room. The room does
   not enter company property. The team cannot post a second result.
5. Ctrl+X exits. Save first. Starting a new campaign keeps the old file
   until an explicit save to the same slot.

The default slot is `game/zero-mandate.json` under the Zero Mandate user
data directory. An existing OpenSC campaign slot stays usable in place.
Override the slot with `--campaign-file PATH` or set `ZERO_MANDATE_HOME`
to a disposable directory for isolated playtests. Older test scripts using
`OPENSC_HOME` remain supported. Campaign format 8
validates the journal, conversation, archive, clothing and contact history.
It migrates versions 1–7. Previously issued jackets remain carried. The entrance, light switch, cabinet and lamp are
saved for the next visit. Earlier saves start with the entrance open,
cabinet shut and lighting controlled by the lease. Documents from older saves have no attributed
readers until inspected again. Prior reports retain the settlement time.
Loading closes an unanswered prompt. Older accepted requests have an
unknown speaker.
Older saves retain their assignments and any recorded lamp repair or room
offer. The roadside contact follows the saved time and weather. A corrupt
save or unknown version is rejected. Keep backups of development saves.

## Sound

Use the minus and plus keys on the number row to change volume in
ten-point steps. The percentage appears in the menu and briefly after
a change in the field. The setting controls weather, footsteps and the
original sliding door, cabinet and light switch sounds. Test the fixtures with E
at the corresponding object. Pause freezes playback. Reloading a save
should not replay previous actions. The listener stays near the camera
target and follows the controlled person in direct mode.

Walk from the gravel approach across the grass and into HQ. Listen for
the change from floorboards to the rug. Both characters make spatial
footsteps, including a follower moving under formation orders. In direct
control, hold Shift to run or use Page Down to crouch. Running brings
faster, louder steps. Crouching softens them. Crawling, standing still
and pushing against a closed door produce no boot strikes.

The village also has asphalt, stone paving and dirt trails. Accumulated
wetness can turn grass and trail sounds to mud. Snow cover overrides
outdoor footsteps. The indoor floor stays dry. These original synthesized
effects and mix thresholds are provisional. The current synthesized
sounds are placeholders awaiting replacement.

In drizzle, move the camera target into HQ or walk inside in direct
control. Rain and wind should fade under the sound of drops on the
roof. Stop just inside the entrance and toggle the door with E. Closing
it reduces outdoor sound. Opening it should be most audible near the
door. The roof visibility shortcut R and camera zoom have no acoustic
effect. Reload indoors and check that the room mix starts there without
an outdoor burst or an earlier thunderclap.

The level is stored in `game/zero-mandate-audio.json` in the
game profile. A corrupt file is preserved and changes then apply
only for this session. Automatic screenshot captures are silent.

## Diagnostics

```sh
python3 engine/scripts/check_zm_campaign.py PATH_TO_ZERO_MANDATE
```

This runs several processes from a temporary directory with an empty user
profile and no original game path. It exercises settlement, revisit, reload,
file separation, refusal, postponement and damaged saves. Diagnostics
accept `otto:later`, `otto:decline` or `otto:accept` in the inspection list.
Plain `otto` keeps the original automated acceptance path when possible.
Campaign `--player-json` reports include a transient `footsteps` list.
Each contact identifies the character, boot position, surface, variant
and gain before volume adjustment. Use its frame number to index that
member's `trace_metres` at 60 Hz. Frame zero is the initial position.
Campaign saves exclude these events.
With `--player-json`, explicitly passing
`--campaign-file` also writes the simulation's final snapshot to that path.
For a rendering check use `--campaign continue --campaign-view personnel`
or set the view to `hq`, `archive`, `finance` or `inventory` with `--window 1280x720 --screenshot OUTPUT.png`.

The recruitment exercise is isolated from CH01. Run it from `engine/`
with `cargo test --locked -p shadow-model-viewer --lib campaign::tests::hiring`.
It uses fictional terms to check consent, authority, capacity, expiry,
the first guaranteed wage and save replay. CH01 has no hiring policy or
approved starting cash.

## M01 visual reference checks

The private Waldbrück 1985–1991 catalogue lists 236 references. Use the IDs
below to find the source cards, dates and licence notes. These are review
pointers. The package excludes the reference images and their brand marks.

- Check the reservoir against R001–R003, R006 and R007. R004 shows a
  tunnel portal with pale trim, small capped lamps and a wooded slope
  above the retaining wall. Inspect the slope in silhouette and from below.
- Compare the rural approach with R087, R120 and R165. In R120 a strip
  of rough cobbles separates two paved tracks. A worn earthen margin
  runs along a raised grass verge. Keep the gravel HQ access distinct
  from village paving and check the transition to taller meadow grass.
- Compare mixed masonry and timber homes with R012 and R013, the grocery
  storefront proportions with R014 and the paving transitions with R232.
  Check the bicycle at the bakery, both pump labels at the filling station
  and the kiosk windows in daylight and after rain. The three storefronts
  are exterior studies. Purchasing and refuelling are outside this pass.
- Compare the village frontage with R028–R031. R028 shows timber
  framing over low masonry, shuttered windows, small roof openings and
  tile repairs. Vary the roof and window lines from house to house.
- R086 can inform twilight values. The fog and fuel station examples
  illustrate light spread and canopy proportions. They do not establish
  the presence of a particular brand, pump or sign in Waldbrück.

Check location and capture date against the chapter calendar before use.
The reference library stays outside source control and release packages.

## Camera and sector checks

- Centre the pointer over the field. After the camera settles, a scroll of
  48 logical pixels should match one wheel step. At 200% scale that is
  96 physical pixels. On macOS, spread two fingers to zoom in and pinch
  to zoom out. Try a small correction immediately after a fast gesture.
  The first reversed input should cancel the previous motion.
- Up to five wheel steps can remain pending. A single frame applies at
  most two. Check both limits of the interactive orbit (2.5–180 m), then
  reverse direction. Resting against a limit should leave no delay.
  Explicit screenshot poses and the automated camera route are independent.
- Try scrolling over the left panel, the squad buttons and a drag selection.
  Switch to direct control, open HQ, press Home, reload or switch windows
  during zoom. Returning to the field should not replay a stored gesture.
  Test keyboard zoom and confirm that Legacy retains its original controls.
- At 05:51 in clear weather, compare `1764,5,-2380,2.38,0.30,54` and
  `1764,5,-2380,2.38,0.30,140`. Look for a horizontal light boundary across
  the reservoir. Repeat at 13:00 to check bank reflections and tree shadows.
- Move continuously between HQ and the village, then back. Look for
  missing tree groups, holes or cracks in the [terrain sectors](../../engine/docs/MAP-LIMITS.md).
  Grass can fill in over several frames. Verify the actors, objectives
  and inventory survive camera movement.
- Move the running game between displays at 100%, 125%, 150% and 200% if
  available. Try both directions, with and without resizing the window. On
  Auto and Low the 3D scene uses the window's logical size above 120% scale.
  Medium and High keep native resolution. The HUD stays at native resolution
  throughout. Look for a missing frame or duplicate HUD when the scale changes.
- At each scale, drag a selection box around both actors and click a landmark
  away from the centre. Confirm that the commander reaches it and the other
  member follows. Open HQ after switching displays and check its controls.
- Use the same window, weather, camera, quality and build profile for
  comparisons. Timed 120-frame captures include startup, image readback
  and shutdown. Measure interactive frame times separately.

## Measure camera motion

Use a release build and a fresh output path. This route is available in
the standalone new campaign. It ignores player input and uses a fixed-size
render target, independent of Retina scaling. It neither loads nor writes
a campaign save. Run the same command at 5.85 hours for the dawn comparison.

```sh
zero-mandate --campaign new --language en --window 1280x720 --weather clear --time-of-day 13 --day-length 0 --benchmark-json noon.json
zero-mandate --campaign new --language en --window 1280x720 --weather clear --time-of-day 13 --day-length 120 --benchmark-json moving-clock.json
zero-mandate --campaign new --language en --window 1280x720 --weather mission --day-length 120 --benchmark-json arrival.json
```

After 90 warmup frames the camera moves from the lakeside approach to HQ,
crosses the woods, enters the village and zooms out on the return. Each leg
has 96 intervals. The JSON reports wall time between camera updates, including
render backpressure, aggregate throughput, nearest-rank percentiles and raw
milliseconds. Compare the same hardware, settings and route revision. Count
frames over 60 ms alongside p95 and average FPS. Check the return leg
separately because its zoom changes camera altitude. The last two runs
use a running clock. They reproduce starting conditions, but a slower run
can advance the sun further. This does not measure display presentation
or isolated GPU time.

### Compare startup and repeat launches

Run the same packaged application twice with fresh report paths. Keep the
same camera, clock, graphics settings and window size. Leave system caches
alone. A first run can already benefit from earlier shader compilation.

The `startup` object records cumulative milliseconds from entry into M01.
The origin excludes OS launch, argument parsing and other earlier work.

| Marker | Meaning |
| --- | --- |
| `scene_prepared_ms` | Terrain and scene preparation returned. |
| `app_configured_ms` | Campaign state, plugins and systems have been configured. |
| `pre_startup_ms` | The pre-startup schedule is running. |
| `first_update_ms` | The route receives its first update after startup systems. |
| `route_start_ms` | The 90 warmup intervals have finished and route measurement begins. |

The 90 values in `startup.warmup_frame_ms` sum to the difference between
the last two markers. The separate `warmup_renders` list follows render
schedule order. Each entry times the render set, including pipeline queue
processing and command submission, and counts ready, pending and failed
pipelines immediately afterward. Some errors may be retried. The main and
render threads can overlap. Do not add their durations together. These
samples cannot isolate shader compiler time or establish when a frame
appeared on the monitor.

Each render sample also reports `before_graph_ms`, the part of
`render_ms` that elapsed before Bevy entered its root render graph.
This includes pipeline queue processing. The `ready_now` object groups
pipelines that became ready on this frame by label. A label can describe
several variants. A pipeline that leaves the ready state and later
returns is counted again.

### Check startup in a native window

Launch the menu, a new campaign and a saved game in separate processes.
Look for the Still Water illustration, localized chapter name and loading
message in the game window. Try clicking over a squad member, scrolling
and pressing F5 during loading. No order, zoom or save should carry over.
Once the scene is visible, confirm that the clock advances and controls
work. The menu keeps its own pause until the player enters the chapter.
Check the dock, the treeline and the HUD for missing objects. Minimize
and restore the window during startup as a separate test.

The loading screen shares the launcher's embedded artwork. The engine
package records the repository asset `assets/still-water-launcher.png`
under `shared/still-water-launcher.png` in its source inventory.
The standalone game does not need a launcher installation.

To trace an interactive launch on macOS or Linux, run the following
command from a terminal. On Windows, set the same environment variable
for the process. Keep the window visible. Use the same display, scale,
quality, time and starting camera for each comparison.

```sh
profile=$(mktemp -d) || exit 1
ZERO_MANDATE_HOME="$profile" ZERO_MANDATE_TRACE_STARTUP=1 zero-mandate \
  --campaign new --campaign-file "$profile/test.json" --language ru \
  --window 1280x720 --weather clear --time-of-day 13 --day-length 0 \
  --camera-orbit 1778,6,-2384,2.35,0.55,44
```

The game writes up to 12 lines prefixed with `M01 startup` to standard
error and stays playable. The regular camera benchmark and screenshots
ignore this switch. Each JSON record includes the physical surface size,
render sample and elapsed time from M01 entry. On a 2× display, expect
a 2560 × 1440 surface for this window.

On macOS, also look for `M01 native cover attached`. AppKit can attach
the image to the existing window before Metal offers its first drawable.
This marker measures the attachment request. It cannot tell when the
compositor first displayed the image. `M01 loading artwork submitted`
refers to the later GPU pass. The two use the same illustration.

Use the first `present_scheduled: true` as a marker for the point at
which Bevy handed a surface texture to the presentation queue. Check
`loading_screen` on **scheduled** frames only. Record the first loading
frame and the first scene frame separately. If either does not occur
in the sample, report that value as unavailable. GPU completion, monitor
scanout and whether the player saw the scene require separate checks.
Keep initial launches separate from repeated runs and record the range
alongside the median. Do not clear the system shader cache.

### Diagnose a slow camera frame

The `stages` array lines up with `frame_ms` after warmup. For example,
the 320th through 345th samples on the return zoom use indices 319 to
344 inclusive in both arrays. Timing is enabled only by `--benchmark-json`.

| Field | Measurement |
| --- | --- |
| `landscape_ms` | Elapsed span around terrain, grass and woodland streaming after the camera moves. This can include concurrent work and deferred commands. |
| `meshes_changed`, `meshes_removed` | Scene-wide counts of added or changed Mesh3d components and removals, including despawns. These do not measure GPU uploads. |
| `render_wait_ms` | Main thread wait for the previous render world to return before extracting the current scene. |
| `extract_ms` | Time to synchronize and extract the scene for rendering. |

A missing timing hook produces `null`. Other game systems, window events
and scheduling contribute to the remainder. Compare the slowest frames
with both their own and the previous frame's mesh counts. A long wait
can reflect render-thread work or a graphics driver stall. These timings
alone cannot identify a specific GPU pass.

On Intel macOS the standalone campaign checks the previous frame's
completion after the current frame has been submitted. This can change
the distribution of render waits. Include the first run, report the
number of frames over 60 ms and compare both p95 and average FPS.
Repeat the zoom with the trackpad in a visible window to check input
response. Look for missing geometry, lag and a change of pace as the
camera passes the treetops. The 50 ms wait budget applies to a single
completion check and does not guarantee a maximum frame time.

## Check weather during camera movement

On the moving-clock route, compare `meshes_changed` and `extract_ms`
with the same settings and route in the previous build. Wind alone should
no longer mark the whole forest as changed every frame. Streaming terrain
and grass, moving actors, water and windows can still affect the counts.
Check frame times separately, including samples 320–345 on the return.

For a visual check, start near HQ, look through a tree crown at its shadow
on the ground and switch from clear weather to rain. Watch the leaves and
their shadows move together. Check wet foliage, darkening walls, puddles
on the road and the gloss on windows. Move toward the village and back
to stream in fresh grass. Save during rain, change the weather, wait for
snow to accumulate and reload. The first restored view should show the
saved conditions, including on the grass that returned with the camera.
Pause and check that wind and wetness stop advancing.

## Check sky lighting in Auto

On hardware where Auto selects Medium, compare a fixed clear view at 13:00
with explicit Medium at the same render size. Watch the shaded side of the
van, the windows and tree shadows. Save with F5. Open the weather panel
with F6, switch presets with F7 and change the hour with F8. Close the
panel with F6 and reload with F9. Check for black surfaces or lighting
left over from the previous conditions. Return to the landing to check the
reflection of the bank as the camera moves.

On hardware where Auto selects Medium, stable sky lighting can reuse
full-resolution filtered textures for up to two seconds. The interval
drops to 250 ms during gradual changes in lighting or weather and after
a 16 m change in camera altitude. An abrupt lighting change, a lightning
flash or a restore triggers an immediate refresh. The moving sky, direct
shadows, fog and planar reflection update independently. Explicit Medium
and High still filter sky lighting every frame.

Watch a running clock near dawn and check a quick zoom from the entrance
to the wide village view and back. Compare shaded surfaces during the
transition and look for a delayed jump in their brightness.

## Repeatable M01 rendering checks

Run the local game with a separate test profile and these arguments.
For the road crest compare the wet menu view with a clear noon inspection.
Check these camera orbits using the command below.

| View | Orbit |
| --- | --- |
| HQ motor court | `1782,5.7,-2381,2.27,0.38,21` |
| Uphill view back to the jetty | `1770,5,-2366,0.45,0.32,25` |
| Remote pasture | `840,36,-1584,1.05,0.23,14` |
| Wooded ridge | `2484,44,-3052,-0.75,0.48,45` |

Move across a sector boundary and back. Grass should stay rooted and
reappear in the same locations. Check the clear road, waterline, parking
bays and walking surface. The shoulder must follow the slope and share
its shading. Wet gravel should show no triangular stripes.
The camera target, yaw, pitch and distance stay fixed across revisions.
Use the same resolution, time, weather and language for comparisons.

```sh
zero-mandate --campaign new --language en --window 1280x720 --weather clear --time-of-day 13 --day-length 0 --camera-orbit 1778,6,-2384,2.35,0.55,44 --screenshot arrival.png
```

| View | Replace the camera values with | Inspect |
| --- | --- | --- |
| HQ approach | `1782,5.7,-2381,2.27,0.38,21` | Fading shoulders, tire marks, worn ground and doorway access |
| Roadside cover | `1783.92,6.6,-2384.1,1.02,0.46,3.52` | Skids, grain, metal straps, handles and picking |
| Roadside notice | `1786,5.94,-2384,0.52,0.19,4.9` | Pinned sheets, rain cap and contact visibility at 13:00 |
| HQ entrance | `1778,5.6,-2380,2.27,0.26,14` | Shutters, timber grain, ridge caps, chimney courses and porch lamp |
| Parked van | `1782.5,5,-2376.4,0.96,0.26,8` | Paint, glass, wheels, roof ribs and the gravel edge |
| Waterline | `1762,4.55,-2392,0.98,0.39,9` | Gravel continuity, moving ripples over the bed and reed roots |
| Landing | `1760,5,-2396,1.13,0.31,19` | Pilings, rope, shoreline gravel, reed beds and ripples |
| Skiff | `1762.3,4.7,-2399,0.92,0.49,7.35` | Oars, hull, waterline and reflected dock |
| Lakefront | `1766,5,-2393,2.55,0.53,44` | Opposite bank, wave filtering and paths to the HQ |
| Woodland | `1746,7,-2361,2.96,0.39,55` | Silhouettes, undergrowth and moving foliage |
| Village fork | `2127.1,80,-2225.9,0.63,0.54,4.1` | Resting magpie, branch attachment and bark |
| Bakery | `2110,5,-2272,0.42,0.32,21` | Display windows, entrance, bicycle and dormers |
| Filling station | `2322,5,-2179,-0.69,0.20,22` | Two pumps, canopy, kiosk and road access |
| Wet street | `2137,5,-2213,1.06,0.29,26` | Kerbs, repairs, gutters, fog and reflections |
| Village | `2139,5,-2214,0.8,0.43,47` | Leaf gaps, shadows, trunk position, distant treeline and roof pitch |

Change the output name for each capture. Try rain at 18:00 and snow at
10:00 with `--weather-quality low`. On M01 this setting also selects
a single 100 m sun shadow cascade with hardware filtering. Compare close
shadows at the HQ entrance with Medium or High, which restore the 20 m
and 100 m cascades and Gaussian filtering. Auto follows the resolved
weather profile. Watch the van, roof and trees for flickering shadow
edges during zoom. A general graphics quality selector remains pending.

Orbit the landing in clear conditions. Medium and High use a small
planar reflection of the static bank near the landing. Look for upright
piles meeting their reflections at the waterline. Low keeps sky and
celestial highlights only. Check the transition when leaving the HQ
area and switching weather quality. At the waterline, check that the
gravel continues from the bank into the first few centimetres of water.
Inspect it again in rain on Low. The visible stones should stay in place
as ripples pass, with less detail in deeper water. Pause and resume.
Ripples and reeds should follow the weather clock. Walk up to a perched
bird in daylight and check that it can reach a second branch. The skiff
and birds are scenery.

In gameplay, enter the HQ, then rotate the camera. The chimney, ridge
and gables should disappear with the roof. Window frames should follow
the wall cut. Doors, the lease desk and the exit should stay usable.
At night, switch the interior lights off and on after taking the lease.
The lit panes follow the switch. The approach and street lights follow
twilight independently. Move between the HQ and village, watching for
missing trees, floating trunks or repeated swapping at the same distance.

For a repeatable interior check use a new temporary directory with an
empty test profile. The first command writes a disposable save there.

```sh
zero-mandate --campaign new --campaign-file office.json --m01-inspect lease-desk --player-seconds 40 --player-json desk.json --time-of-day 22 --day-length 0 --weather clear --camera-orbit 1772,5.5,-2380,2.27,0.71,13
zero-mandate --campaign continue --campaign-file office.json --screenshot room.png
```

Compare the ten room-side windows with the corresponding exterior frames
while orbiting in gameplay. The near frames, sills and skirting should
disappear when their walls lower. Check the gap at the east door and
the clearance behind the cabinet. The windows use the local panorama
to suggest the view through the glass. They remain solid. Near the desk,
E toggles the ceiling lights and L moves the independent reading lamp.

Repeat the two commands with fresh file names and `--time-of-day 13`.
Compare the floor and desks with the sunlit grass outside. Hiding the
roof should preserve the shade inside the room and the roof shadow in
the yard. Check a second angle and Low as well.

At 08:00 in clear weather, turn the room lights off and compare the
desk and cabinet from the orbit above and `1772,5.5,-2380,-0.7,0.55,12`.
Two patches of sunlight should stay on the same floorboards as the
west wall lowers. Look for the crossbars in the shadows on Auto.
Repeat at 16:00 with the east wall lowered. Use E near the entrance to
open and close the door. Check that light through the door follows both
leaves, even when the door is shown at ankle height. Reload a closed
door and check the floor again. Moving the camera should never expose
an entire strip of sunlit floor along a hidden wall.

Orbit the van and the HQ to compare the angle of the reflections.
The windows use two shared panoramas of terrain and tree crowns, one
for the approach and one for the village. The fabric behind the panes
is a shading approximation. Check that cars stay dark when the village
lights come on. Wet glass retains beads as rain ends. Pause during rain
and check that moving streaks freeze. The road edges should blend into
grass without changing the lane, parking or footstep boundaries.

Select the roadside case from the approach. The soldier should still
take cover at the original marker without acquiring an item. At the
notice, inspect the localized text and check the transition to Otto's
outdoor routine. The marks on the paper are decorative.

The [texture sources and prompts](../../engine/assets/m01/materials/provenance.json)
record the original albedos. The renderer derives four normal maps from
local contrast. Distant trees use
crossed cutouts. These are provisional materials. Review asset fidelity,
LOD transitions and frame times on each target before release.

## Content and limits

Keller and Weber use temporary original articulated models and locomotion
clips. Movement, stance transitions, terrain, routing and control adapters
are shared with OpenSC. Their clothing is a development fixture pending
period review. The original game catalog is bypassed for every campaign
entry. The M01 elevation source and attribution are in the
[terrain notice](../../engine/assets/m01/TERRAIN-NOTICE.txt). The fictional
district layout is not a reconstruction of individual real properties.

The stockroom covers the two objects in CH01.item.05. Only the jacket
can be worn. Additional layers, usable medical items, live hiring and
priced contracts remain open. No opening
payment is fabricated. This playtest is short of the
independent 0.1 release gate.
