import bevy_pbr::render::{
    forward_io::{VertexOutput,FragmentOutput},
    mesh_view_bindings::view,
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting,main_pass_post_lighting_processing},
};

@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sun_day:vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> weather:vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<uniform> waves:vec4<f32>;

@group(constants::MATERIAL_BIND_GROUP) @binding(103) var slopes:texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var filtered:sampler;

@group(constants::MATERIAL_BIND_GROUP) @binding(105) var bank:texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(106) var mirror_sampler:sampler;

@group(constants::MATERIAL_BIND_GROUP) @binding(107) var shingle:texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(108) var<uniform> bed:vec4<f32>;

fn sample_slope(uv:vec2<f32>)->vec2<f32> {
    return textureSample(slopes,filtered,uv).rg*2.0-vec2(1.0);
}

fn sky_radiance(ray:vec3<f32>)->vec3<f32> {
    let horizon=pow(1.0-clamp(ray.y,0.0,1.0),3.0);
    let sunset=(1.0-smoothstep(0.08,0.42,abs(sun_day.y)))*sun_day.w;
    let blue=mix(vec3(0.045,0.23,0.53),vec3(0.60,0.74,0.85),horizon);
    let clear=mix(blue,vec3(0.9,0.38,0.12),sunset*horizon*0.7);
    let haze=mix(clear,vec3(0.34,0.22,0.10),weather.z*0.8);
    let clouds=mix(haze,vec3(0.27,0.32,0.38),weather.x);
    return clouds*(0.015+sun_day.w*0.985);
}

@fragment
fn fragment(mesh:VertexOutput,@builtin(front_facing) front:bool)->FragmentOutput {
    var pbr=pbr_input_from_standard_material(mesh,front);
    let p=mesh.world_position.xz;
    let depth=mesh.uv.x;
    let speed=length(waves.xy);
    let dir=waves.xy/max(speed,0.001);
    let t=waves.z;
    let swell=sample_slope(p/41.7-vec2(t,0.0));
    let crosswind=sample_slope(p/17.2-vec2(0.0,t));
    let chop_mid=sample_slope(p/9.6+crosswind*0.008-vec2(2.0*t,t));
    let fine=sample_slope(p/3.73+swell*0.012-vec2(t,3.0*t));
    let rain=sample_slope(p/1.38+vec2(5.0*t,-7.0*t));
    let strength=0.049+min(speed,18.0)*0.011;
    let chop=swell*0.43+crosswind*0.58+chop_mid+fine*0.72;
    let wave_depth=smoothstep(0.0,0.38,depth);
    let tilt=(chop+dir*dot(chop,dir)*0.55)*strength*(0.31+0.69*wave_depth)+weather.w*rain*0.21;
    let n=normalize(vec3(tilt.x,1.0,tilt.y));
    pbr.N=n;
    pbr.world_normal=n;
    let shallows=1.0-smoothstep(0.04,0.69,depth);
    // Keep the lake bed fixed in world space. Refraction vanishes at the
    // waterline and the gravel gradually disappears below the surface.
    let ground_uv=p*bed.w;
    let dx=dpdx(ground_uv);
    let dy=dpdy(ground_uv);
    var sediment=mix(vec3(0.004,0.027,0.029),vec3(0.054,0.086,0.053),shallows);
    if depth<0.64 {
        let offset=tilt*clamp(depth,0.0,0.45)*bed.w;
        let stones=textureSampleGrad(shingle,filtered,ground_uv+offset,dx,dy).rgb*bed.rgb;
        let column=max(0.0,depth-0.012)*(1.0+0.65*(1.0-clamp(pbr.V.y,0.0,1.0)));
        let clarity=(1.0-smoothstep(0.015,0.61,column))*(1.0-0.28*weather.w*wave_depth);
        sediment=mix(sediment,stones*exp(-column*vec3(2.3,1.2,0.67)),clarity);
    }
    pbr.material.base_color=vec4(sediment,1.0);
    pbr.material.perceptual_roughness=mix(0.48,0.23,wave_depth)+min(speed,18.0)*0.008+weather.w*0.085;
    let lit=apply_pbr_lighting(pbr);
    let reflected=reflect(-pbr.V,n);
    let facing=clamp(dot(pbr.V,n),0.0,1.0);
    let fresnel=0.045+0.80*pow(1.0-facing,5.0);
    let sun=pow(max(0.0,dot(reflected,sun_day.xyz)),420.0)*sun_day.w*weather.y;
    let moon=pow(max(0.0,dot(reflected,-sun_day.xyz)),270.0)*(1.0-sun_day.w)*(1.0-weather.x);
    // The mirror has a wider, 60 degree vertical field of view.
    // Remap to that projection before adding refraction-scale ripples.
    let screen=(mesh.position.xy-view.viewport.xy)/view.viewport.zw;
    let size=vec2<f32>(textureDimensions(bank));
    let aspect=view.viewport.z*size.y/(view.viewport.w*size.x);
    let scale=sqrt(3.0)/view.clip_from_view[1][1];
    let offset=(screen-vec2(0.5))*vec2(aspect,-1.0)*scale;
    let uv=vec2(0.5)+offset+tilt*vec2(0.12,0.23)*smoothstep(0.0,0.32,depth);
    let margin=min(uv,vec2(1.0)-uv);
    let coverage=waves.w*smoothstep(0.0,0.042,min(margin.x,margin.y));
    let local=textureSample(bank,mirror_sampler,uv);
    let mask=local.a*coverage;
    let shore=local.rgb*(0.012+sun_day.w*(0.64-0.31*weather.x));
    let reflected_light=mix(sky_radiance(reflected),shore,mask);
    let colour=mix(lit.rgb,reflected_light,fresnel+mask*0.13)
              +vec3(1.0,0.81,0.53)*sun*0.46*(1.0-mask)+vec3(0.13,0.17,0.21)*moon*(1.0-mask);
    var out:FragmentOutput;
    out.color=main_pass_post_lighting_processing(pbr,vec4(colour,1.0));
    return out;
}
