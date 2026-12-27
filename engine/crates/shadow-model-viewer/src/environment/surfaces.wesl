import bevy_pbr::render::{pbr_fragment::pbr_input_from_standard_material,pbr_functions::alpha_discard};
@if(PREPASS_PIPELINE)
import bevy_pbr::{prepass::io::{VertexOutput,FragmentOutput},deferred::functions::deferred_output};
@else
import bevy_pbr::render::{forward_io::{VertexOutput,FragmentOutput},pbr_functions::{apply_pbr_lighting,main_pass_post_lighting_processing}};
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> weather:vec4<f32>;
fn grain(p:vec3<f32>)->f32 {
    return fract(sin(dot(p,vec3(12.9898,78.233,43.157)))*43758.5453);
}
fn coverage_noise(p:vec3<f32>)->f32 {
    let cell = floor(p);
    let fraction = fract(p);
    let blend = fraction * fraction * (3.0 - 2.0 * fraction);
    let lower = mix(
        mix(grain(cell), grain(cell + vec3(1.0,0.0,0.0)), blend.x),
        mix(grain(cell + vec3(0.0,0.0,1.0)), grain(cell + vec3(1.0,0.0,1.0)), blend.x),
        blend.z,
    );
    let upper = mix(
        mix(grain(cell + vec3(0.0,1.0,0.0)), grain(cell + vec3(1.0,1.0,0.0)), blend.x),
        mix(grain(cell + vec3(0.0,1.0,1.0)), grain(cell + vec3(1.0,1.0,1.0)), blend.x),
        blend.z,
    );
    return mix(lower, upper, blend.y);
}
@fragment
fn fragment(mesh:VertexOutput,@builtin(front_facing) front:bool)->FragmentOutput {
    var pbr=pbr_input_from_standard_material(mesh,front);
    pbr.material.base_color=alpha_discard(pbr.material.flags,pbr.material.alpha_cutoff,pbr.material.base_color);
    let up=clamp(pbr.world_normal.y,0.0,1.0);
    // Dry ground and dry plants need no procedural snow or puddle noise.
    var large=0.0;
    if weather.y>0.0 || weather.w*weather.x>0.0 {
        large=coverage_noise(mesh.world_position.xyz*0.38);
    }
    var fine=0.0;
    if weather.y>0.0 { fine=grain(floor(mesh.world_position.xyz*130.0)); }
    // Vertical bark and the undersides of sprays retain moisture.
    let plant=weather.w<0.0;
    let wet=weather.x*max(select(0.0,0.72,plant),smoothstep(0.0,0.65,up));
    let snow=weather.y*smoothstep(0.34,0.85,up)*smoothstep(large*0.5,0.5+large*0.5,weather.y);
    let water_film=wet*max(0.0,weather.w);
    let puddle=water_film*smoothstep(0.4,0.85,large);
    pbr.material.base_color=vec4(mix(pbr.material.base_color.rgb*(1.0-wet*0.22),vec3(0.84,0.90,0.96)*(0.93+fine*0.07),snow),pbr.material.base_color.a);
    pbr.material.perceptual_roughness=mix(mix(pbr.material.perceptual_roughness,0.15,puddle),0.78+fine*0.16,snow);
    if plant {
        pbr.material.perceptual_roughness=mix(pbr.material.perceptual_roughness,0.46,wet*(1.0-snow));
    }
    pbr.material.metallic*=1.0-snow;
    pbr.material.clearcoat=max(pbr.material.clearcoat,water_film*0.4*(1.0-snow));
    var out:FragmentOutput;
    @if(PREPASS_PIPELINE) { out=deferred_output(mesh,pbr); }
    @else { out.color=apply_pbr_lighting(pbr);out.color=main_pass_post_lighting_processing(pbr,out.color); }
    return out;
}
