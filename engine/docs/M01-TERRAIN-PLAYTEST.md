# M01 Still Water terrain playtest

The first area uses a 1,000 × 1,000 m cut inside the planned 4 × 4 km map.
The playtest renders its heightfield and uses that same surface for ground
orders, walking, running and camera clearance. The test squad uses two temporary
characters from the local game installation when there is room at the spawn.

## Prepare the terrain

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

The launcher's **New game** channel starts the bundled first mission.
The direct equivalent is `shadow-game --game-dir /path/to/local/game --new-game on`.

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
for a movement trace. Add `--m01-order 272,880` to target the headquarters
interior from the default blockout arrival point. This diagnostic reports the
traces for both members when the test squad can spawn. The terrain preview uses
the spawn stored in the heightfield when no layout is supplied.
Use `--weather fog --time-of-day 5.75 --day-length 0` to inspect the location
in a fixed weather preview. The layout marks the fictional village approach and
headquarters. Locations are local east and north metres, with elevations
relative to the heightfield origin. The current building and road are
prototypes for testing the CH01 arrival route.
