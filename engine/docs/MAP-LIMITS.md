# Current map scale limits

The terrain reader currently accepts 2–2048 height samples per axis and at most
1,048,576 samples in total. A square grid can therefore reach 1024 × 1024; a
2048 × 512 grid also fits. These are input validation limits, not a performance
guarantee. Physical width is `sample_count × nominal_edge_size × 0.01` metres.

## Still Water

M01 keeps the full 1,000 × 1,000 elevation grid at 4 m spacing, the tint
field, tree placement, local obstacle buckets and gameplay state in memory.
Moving the camera does not unload collision or change the elevation queried
by orders, movement or saves. Static streets and buildings are still resident.

The renderer starts with 400 lightweight terrain sectors of 200 × 200 m.
Every distant sector uses 432 triangles and retains all survey samples on
its four edges. A worker pool builds the 5,000-triangle survey mesh when
the camera approaches within 510 m of a sector. Beyond 600 m it releases
that mesh and restores the horizon mesh. This overlap prevents oscillation
on sector boundaries. The approximation can still change distant silhouettes.
The horizon is always present. This is mesh generation from resident data,
without disk paging.

Each forest sector retains a batch of distant silhouettes. The camera
promotes individual trees within 82 m of the crown centre and releases
their detailed meshes beyond 101 m. Nearby trees share the same model
library. The remaining silhouettes in a mixed sector are batched together.
Grass uses 16 m patches and two overlapping density bands. The outer
fade reaches 40, 62 or 80 m depending on quality. At most eight patches
are built per frame. A rapid camera jump can briefly expose the base turf.

On a high-DPI window (scale factor above 1.2 at launch), standalone M01
uses one 3D pixel per logical point in Auto and Low. The HUD is composited
at the screen's physical resolution. Resizing swaps the world target and
presentation sprite together. Medium and High keep native 3D resolution.
High keeps multisampling. The other presets use FXAA. Fixed-size screenshot
captures render directly to the requested image, independently of screen DPI.

Original maps still use one terrain mesh.

Very large maps require streamed sectors, terrain and object levels of detail,
partitioned gameplay data and an explicit coordinate precision policy.
Simply raising the reader's bounds does not provide those features.

OpenSC Legacy retains the original terrain and object coordinates.
