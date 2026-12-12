# Current map scale limits

The terrain reader currently accepts 2–2048 height samples per axis and at most
1,048,576 samples in total. A square grid can therefore reach 1024 × 1024; a
2048 × 512 grid also fits. These are input validation limits, not a performance
guarantee. Physical width is `sample_count × nominal_edge_size × 0.01` metres.

The renderer loads the entire terrain at startup. M01 uses 1,000 × 1,000
samples at 4 m spacing and splits its two million triangles into 400 meshes
of 200 × 200 m for visibility culling. Neighbouring meshes share edge
positions, UVs and normals. Forest sectors switch between distant silhouettes
and nearby detailed geometry as the camera moves. Movement checks query
local obstacle buckets. The elevation grid and gameplay state stay resident.
Original maps still use one terrain mesh.

Very large maps require streamed sectors, terrain and object levels of detail,
partitioned gameplay data and an explicit coordinate precision policy.
Simply raising the reader's bounds does not provide those features.

Original maps keep their original terrain and object coordinates. No sector
streaming or unlimited-world claim is made by the current engine.
