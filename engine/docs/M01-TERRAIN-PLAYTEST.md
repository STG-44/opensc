# M01 Still Water terrain playtest

The bundled **New game** mission uses the full 4 × 4 km Still Water terrain.
Ground orders, walking, camera clearance and the rendered terrain share a
single elevation grid. The squad uses two temporary characters from the
local game installation when there is room at the spawn.

## Landscape prototype

The headquarters remains the accessible interior. The 51 additional buildings
include 26 homes, three boathouses, two stops, a church, a clinic, a shop,
an inn and service buildings. They are exterior studies. The van, landing
and skiff are set dressing. The waterline still stops movement. Review the
map layout and reference views with the owner before detailed asset production.

OpenSC generates its village modules, forest silhouettes, shoreline props,
ground colours and ripple maps at runtime. These shapes and materials
are original to OpenSC. The terrain comes from the attributed survey.
`engine/assets/m01/landscape.json` stores the forest seed, roads, building types
and locations in east/north metres from the southwest corner. The original
approach road and interactive objects come from `blockout.json`, shifted
1,500 m east and north. Roof surfaces shield the buildings from precipitation.
Road strips follow each terrain triangle. See [map limits](MAP-LIMITS.md)
for details about rendering and streaming.

On load, old checkpoints translate soldiers, orders, formation trails and
the camera together. The loader validates the result against the current
map, including obstacles. A save that places a soldier inside a new obstacle
can fail validation. Keep a copy of the original when testing migration.

## Prepare the terrain

Both runtime grids are checked in. To reproduce the 4 km grid, place
`m01-terrain-4km.tif` and `m01-core-1km.tif` in the same directory, then run
the command below from the repository root.

```sh
python3 engine/scripts/build_m01_terrain.py /path/to/terrain
```

The builder checks both source hashes, coordinate systems and bounds. It
samples the 5 m overview and 1 m central cutout at 4 m spacing. The 48 m
blend lies inside the central boundary, keeping the original samples around
the headquarters unchanged. See [the terrain notice](../assets/m01/TERRAIN-NOTICE.txt)
for attribution and bounds.

To reproduce only the earlier 1 km test grid, use the command below.
The offline exporter needs Python, Rasterio and NumPy. It accepts an unrotated,
north-up GeoTIFF with metre coordinates and one elevation band. The input and
its source manifest stay with the local map assets.

```sh
python3 engine/scripts/export_heightfield.py /path/to/m01-core-1km.tif /path/to/m01.heightfield \
  --spacing 4 --height-origin 420 --spawn 180 450
```

The sample site uses the LVermGeo Sachsen-Anhalt DGM1 data attributed to
© GeoBasis-DE / LVermGeo ST under Datenlizenz Deutschland – Namensnennung 2.0.
Keep the dataset attribution, source query and conversion details alongside
any derived terrain you distribute.

The heightfield starts with the bytes `OpenSC heightfield 1\n`, then two
little-endian `u32` dimensions and three little-endian `f32` values for sample
spacing, spawn easting and spawn northing in metres. The remainder is
little-endian `f32` elevations relative to the chosen vertical origin. Samples
run west to east as columns and south to north as rows. The playable extent is
the sample count times the spacing. The outermost cell repeats the last sample.

## Run the playtest

The **New game** channel starts the mission bundled with the installed engine.
The direct equivalent is `shadow-game --game-dir /path/to/local/game --new-game on`.

For the original 1 km test area, pass the grid and layout explicitly.

```sh
shadow-game --game-dir /path/to/local/game --m01-terrain /path/to/m01.heightfield \
  --m01-layout engine/assets/m01/blockout.json
```

Click a character or drag a selection box. Shift adds the box to the current
selection and toggles a clicked character. Use 1 or 2 to select one member,
or 3 to select both. To appoint the commander, select one member and press K.
The gold ring marks the current commander. Selection alone leaves the
commander in place.

Click the ground to walk, double-click to run and Shift-click to queue a move.
A group order goes to the commander. Members in formation follow the route
the commander actually takes, including through doors. Giving the other
member an individual order takes that member out of formation. G brings
the squad back together. A plain ground click replaces the selected orders.
H stops the selection and, when the commander stops, any members following
the commander. With the layout loaded, orders report unreachable ground
such as the lake. T follows the selected character with the camera.

End switches between tactical orders and direct control. Holding Ctrl uses
direct control temporarily. WASD or the arrow keys move relative to the
camera and Shift runs. With both members selected, direct control goes to
the commander. The other member follows or continues an individual order.
PgUp and PgDn step between stances. Space toggles prone and standing.

In tactical mode, pan with WASD or a right drag, rotate and tilt with the
arrow keys, and zoom with the wheel. Home returns to the spawn. F6 opens the
weather panel. R toggles the headquarters roof, which clears automatically
while the character is inside.

## Context actions

Hover over an exposed object to see its action. A left click sends the
designated character to the object's approach point. Use R to reveal the
headquarters interior before selecting a document from outside.

- The desk holds the lease agreement (`CH01.item.01`).
- The cabinet holds the property inventory (`CH01.item.03`).
- The archive box holds the manifest copy (`CH01.item.04`).
- Clicking the roadside crate sends the character to its cover point and
  crouches there.
- The briefing table accepts a report once the lease is accepted, the
  property registered and the two archive records compared.

Furniture blocks movement, and walls and visible roofs hide objects from
picking. Reading records each document once per playtest. Use
`--m01-inspect lease-desk --player-json /tmp/m01-lease.json --player-seconds 25`
to inspect the same approach and completion through the playtest executable.
The layout defines each object's public ID, footprint, approach and action.

## CH01 arrival

The layout's `chapter` activates the briefing and objectives. The journal
tracks the four tasks and records the outcome when the squad reports. The
cabinet and archive box can be inspected in either order. An early report
leaves the chapter active and a second report leaves the completed result
in place. During arrival, Home resets the squad and objectives.

The default scenario starts at 05:36 with fog, drizzle and wet ground.
From 05:45 to 06:45 the fog lifts and drizzle fades into overcast daylight
as the game clock advances. This is authored in the layout's `climate`
field. The clock beside the mission title uses the same time as the sky.
The entrance and desk stay lit at arrival. The headquarters ceiling
lights switch on when the squad accepts the lease.
Wet soil and roof tiles darken as they drain. The road can develop puddles.
F6 opens weather controls, F7 previews another preset and F8 previews an
hour. Shift+F6 restores the original settings and resumes the authored
conditions when the original preset was `mission`. F4 pauses or resumes
the game clock. Relaunch the playtest to start the scenario weather over.

### Otto and the return visit

Look for Otto carrying a lantern by the road. Talk to him and click the
unlit lamp or its amber ring. The repair is optional. The lamp turns on and stays lit when
you come back. You can still finish the repair after giving the report, up
until you leave. Inspecting the lamp before meeting Otto gives a hint.

After the report, press **V** to return to the same location at 08:00 in
clear weather. The layout's optional `revisit.climate` sets the new start
time, weather and surface wetness. The visit preserves the lease, findings,
commander, selection and formation. It clears movement orders and brings
the team back to the approach. Home now brings the team to the approach
without resetting the completed chapter. Save before pressing V to keep a
way back to the arrival phase.

Speak to Otto again. If you repaired his lamp and `revisit.dry_room_available`
is true, he offers a dry room. The journal records the offer. The room
itself is not playable yet. Skipping the repair leaves the main outcome
unchanged. The return is a free visit on M01 and has no new chapter goals.

### Checkpoint

F5 saves the chapter to a local slot. F9 resumes it with the current orders,
commander, camera, objectives, clock and weather. The bundled campaign
keeps the slot in the OpenSC user profile. The standalone terrain playtest
keeps it beside the heightfield. Use `--m01-save FILE.json` for a custom slot
or `--m01-load FILE.json` to resume directly on startup.

To verify the route through the same movement and interaction code, pass
`--m01-inspect lease-desk,inventory-cabinet,archive-box,briefing-table`
with `--player-json /tmp/m01-arrival.json --player-seconds 60`. The JSON includes
each objective's status and the final chapter outcome.

For the return test, run these commands in a scratch directory. To test
the neutral greeting, omit `otto,otto-lamp,` from the first route.

```sh
shadow-game --game-dir /path/to/local/game --new-game on \
  --m01-inspect otto,otto-lamp,lease-desk,inventory-cabinet,archive-box,briefing-table \
  --player-seconds 85 --player-json arrival.json --m01-save reported.json
shadow-game --game-dir /path/to/local/game --new-game on \
  --m01-load reported.json --m01-revisit on --m01-inspect otto \
  --player-seconds 12 --player-json morning.json --m01-save returned.json
```

Use `--m01-revisit on` only with a completed arrival save. Loading
`returned.json` directly resumes the visit. Earlier saves without Otto's
quest state start with no recorded help.

The movement and direct-control conventions draw on the
[Faces of War manual](https://shared.fastly.steamstatic.com/store_item_assets/steam/apps/289300/manuals/manual%20ENG.pdf?t=1759490193).
The next controls stages cover direct aiming, fire and vehicle controls as
the corresponding M01 scenario content becomes ready.

Use `--scene-json /tmp/m01-scene.json` for map bounds and sample size, or
`--player-json /tmp/m01-walk.json --player-action walk --player-seconds 25`
for a movement trace. Use `--m01-order 1772,2380` to target the headquarters
interior in the bundled map or `--m01-order 272,880` on the 1 km grid. This diagnostic reports the
traces for both members when the test squad can spawn. The terrain preview uses
the spawn stored in the heightfield when no layout is supplied.
Use `--weather fog --time-of-day 5.75 --day-length 0` to inspect the location
in a fixed weather preview. The layout marks the fictional village approach and
headquarters. Locations are local east and north metres, with elevations
relative to the heightfield origin.

## Reproduce the art checks

Use this fixed view at Low quality for the shoreline comparison.

```sh
shadow-game --game-dir /path/to/local/game --new-game on \
  --camera-orbit 1771,6,-2386,2.49,0.50,55 --weather-time 0 \
  --weather-quality low --time-of-day 12 --weather clear \
  --screenshot noon.png --weather-json noon.json
```

Repeat with distinct output names for clear skies at 18.1 and 22 hours,
fog at 09, rain at 15 and thunderstorm at 15. Inspect the shoreline, road,
windows, approach and squad at each setting. Omit the orbit and hour and
use `--weather mission` to check the arrival in drizzle at 05:36. For
Waldbrück use `2120,43,-2228,1.18,0.70,174` and for the workshop use
`1900,25,-2390,2.58,0.58,52` as the camera orbit.
