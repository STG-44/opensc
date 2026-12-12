# Zero Mandate — scalable raster graphics v0.1

2026-12-13. Owner approved the graphics direction with an explicit restriction: **no ray tracing for the current development scope**. The renderer must be raster-based at every quality level, including High. Do not implement, enable, expose a setting for, or require hardware/software ray-traced rendering, path tracing, RT cores, ray-traced shadows, reflections or GI. Revisit this restriction only with a new explicit owner decision. Conventional gameplay collision/perception line queries and screen-space/depth-buffer effects are not ray-traced rendering and may remain. No RT-dependent assets or shaders. This is a design specification, not an implementation or benchmark.

## Baseline and compatibility

Read engine/Cargo.toml, engine/docs/RENDERING.md, MAP-LIMITS.md, WEATHER-DESIGN.md, PERFORMANCE.md, VEHICLE-WEATHER.md and environment/surfaces.rs at the preceding main revision. The workspace pins Bevy 0.20.0. Existing code includes PBR weather material extensions, wetness/snow response, sky/weather effects, raster shadow maps, culling, forest detail transitions, vehicle lamps and wipers. Legacy model replacement geometry can use interaction proxies. The documented enhanced Hummer reflections are painted/static, not live reflections; vehicle cabin and live reflections are not implemented by that path. M01 terrain currently loads in full: 1000 x 1000 elevation samples at 4 m spacing, 400 render meshes of 200 x 200 m, forest detail sectors. This is culling/LOD groundwork, not terrain streaming. Earlier documentation may lag current code; audit and test the actual local build. Do not replace working systems or upgrade Bevy merely for this plan.

MasterPlan v0.9 B.1/B.2 and graphics quality table establish the reference targets and raster direction. Preserve legacy assets and workflows, attributed terrain, canonical M01 4 x 4 km, shared weather/time controller, peaceful CH01 and native independent content path.

## Visual goals and implementation direction

| Feature | Raster-based approach |
|---|---|
| Materials | Metallic/roughness PBR, base color, normal, roughness, metallic, occlusion and emissive textures as appropriate; shared material instances |
| Lighting | Dynamic sun/moon, ambient sky/environment lighting, practical interior and vehicle lights, authored emissive surfaces; limited local shadow budget |
| Shadows | Cascaded directional shadow maps, local shadow maps where justified, filtering and stable cascade transitions; no ray-traced shadows |
| Reflections | Prefiltered environment maps/IBL, localized reflection probes or baked cubemaps, optional screen-space reflections (SSR) and selective planar raster reflections for water; graceful fallback for missing off-screen data |
| Indirect lighting | Ambient sky, authored/baked lighting and probes where appropriate, optional screen-space ambient occlusion; no RT GI |
| Atmosphere | Existing sky/cloud system, distance/height fog and optional higher-quality volumetric fog using raster/compute approximations |
| Surfaces | Existing wetness/snow shader response, material-specific drying and snow accumulation, puddle/ripple decals, weather shelter; visible damage/repair state |
| Water | Normal maps, animated ripples, depth/color/shore transitions, optional raster reflection and refraction approximations; gameplay water is a separate system |
| Vegetation | Regional species, seasonal color and foliage, shader wind, masked leaves, instancing, LOD/impostors; coherent shadows |
| Tracks | Bounded terrain/mesh decals for footprints and vehicle marks, material/weather-dependent fading, persistent only when gameplay-relevant |
| Post-processing | Exposure, tone mapping, optional modest bloom, anti-aliasing and ambient occlusion, resolution scaling; motion blur/depth of field optional/off by default for tactical clarity |

Do not use flat metallic values everywhere or make wet surfaces universally mirror-like. Keep credible period architecture and vehicle materials, readable faces and silhouettes, night visibility, legible HUD and tactical clarity. Preserve natural weather transitions, daylight, seasonality and the atmosphere of inhabited Central Europe in 1990–91. Reflections and GI are approximations; SSR may omit off-screen objects and planar reflections add a render pass. No promise of fully accurate reflections on every material.

## Quality tiers

These are proposed settings consistent with MasterPlan, not measured feature coverage. Choose conservative defaults and allow independent options.

| Feature | Low / Classic | Medium | High |
|---|---|---|---|
| Materials | PBR, lower texture/mip budget | Higher texture/detail budget | Higher detail, optional parallax where supported |
| Lighting/shadows | One principal shadowed light, limited cascades and distance | More distance/cascades | Higher resolution, bounded local shadow lights |
| Atmosphere | Analytic sky, simple fog | More cloud layers, height fog | Optional measured volumetric fog and richer clouds |
| Reflections | Sky/environment cubemaps | Local probes, optional limited planar water | Optional SSR/planar water with probe fallback |
| Weather/snow | Shader roughness/color, limited particles | More surface detail and particles | More local effects, still bounded |
| Water | Normal maps and sky reflections | Ripples and shoreline detail | Optional more expensive raster reflections/refraction |
| Vegetation | Instancing, low detail/distance | Extended LOD distance | More density/detail within budget |
| Decals/tracks | Limited local decals | Increased budget | More visible detail |
| Resolution/post | Resolution scaling, inexpensive AA | Optional SSAO and improved AA | Higher quality AA/AO if supported |
| Ray tracing | Disabled/not implemented | Disabled/not implemented | Disabled/not implemented |

All tiers use the same authoritative world simulation, weather, visibility/interaction rules and campaign state. Graphics changes do not confer gameplay information or alter NPC awareness. Ensure fog/night effects on Low communicate comparable gameplay visibility; do not use cosmetic renderer settings to decide tactical perception.

## Platform and performance targets

Follow MasterPlan v0.9 reference configurations, not published minimum specifications:

- Lower-bound PC reference: i5-6500 or Ryzen 3 1200, four available logical CPUs, 8 GB RAM, RX 580 or GTX 1060 (4 GB VRAM reference where applicable), SSD.
- Initial benchmark goal: Low 1080p at 30 FPS; 60 FPS desirable, especially on recommended hardware. Test 720p/900p or resolution scaling if required. Targets are not measured results.
- Recommended reference: i5-12400/Ryzen 5 5600, 16–32 GB RAM, RX 6600/RTX 2060 class (8 GB VRAM preferred, not a claim that every RTX 2060 has 8 GB).
- Linux Vulkan; Windows DX12/Vulkan; macOS Metal on supported Intel and native ARM64 devices. Verify pinned Bevy/wgpu and drivers; no guarantee based solely on GPU API version. Test MacBook Pro 2018 Radeon Pro 555X and Apple M1 as additional reference devices, not certified minimums. No RT-capable GPU requirement.
- Preserve native architecture paths and existing CPU/SIMD requirements pending MasterPlan reconciliation. No new mandatory mesh shaders or vendor-specific rendering extension.

Use frustum culling, instancing, batched draws, shared materials, mesh/texture LOD, mipmaps, visibility zones, bounded particles/lights/decals, async asset IO and staged sector streaming with predictable memory budgets. Keep physics and navigation geometry independent of render LOD. Avoid blocking asset uploads and unnecessary per-frame full-world rebuilds. Reuse existing task-pool architecture and profile independent work; do not impose parallelism where slower. Streaming needs explicit stable IDs, loading/unloading boundaries, persistent delta reconciliation and collision/navigation availability. Do not claim that current culling is already streaming.

Measure release builds on representative populated M01, both tactical and direct-control views, day/night, clear/rain/snow/fog, indoor/outdoor transitions, dynamic vehicles and interactions. Record platform/device/driver, resolution, tier, NPC and object counts, average and percentile frame times, CPU/GPU workload, RAM/VRAM, load times and stutters. Software captures establish correctness, not hardware FPS. Compare equivalent scenes and settings. Test lower quality before introducing expensive effects; no raising minimum requirements without owner review.

## Integration and stages

1. Audit actual renderer/backends and baseline visual/performance tests. Confirm raster-only configuration, PBR and current weather/shadows, and establish repeatable M01 benchmark. Preserve legacy rendering and saves.
2. Improve scalable materials, raster lighting/shadows, quality presets, environment probes, water and season/weather effects in the first original vertical slice. Validate Low on real target hardware before expanding high-cost features.
3. Add bounded raster SSR/planar reflections, optional volumetric fog, decals/tracks and richer vegetation only where measured benefit and budgets justify them. Probe/analytic fallbacks remain available.
4. Implement sector streaming and broader asset LOD in cooperation with World Editor, world state and simulation tiers. Expand map content in stages; no unsupported infinite-world claim.

Acceptance: all quality modes function without RT support; no RT settings or dependencies introduced; consistent UI and gameplay visibility; materials/weather/lighting agree with world state; reflection fallback avoids missing content or invalid frames; no visible seams or lost persistent objects during streaming; settings and migration safe; native platform tests documented; measured representative scene budgets; legacy mode and peaceful CH01 preserved. Exact GPU features, shader choices, settings defaults, assets and performance remain subject to implementation and testing.
