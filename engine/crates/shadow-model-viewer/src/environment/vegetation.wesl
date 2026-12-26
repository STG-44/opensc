import bevy_pbr::render::{mesh_functions,mesh_view_bindings::view,view_transformations::position_world_to_clip};
@if(PREPASS_PIPELINE)
import bevy_pbr::prepass::io::{Vertex,VertexOutput,decompress_vertex};
@else
import bevy_pbr::render::forward_io::{Vertex,VertexOutput,decompress_vertex};

@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> gust:vec4<f32>;

// UV1 carries stem compliance and free leaf length. Shared world-space
// waves keep neighbouring branches together without synchronizing a grove.
fn bend(p:vec3<f32>,weight:vec2<f32>)->vec3<f32> {
    let slow=sin(dot(p.xz,vec2(0.095,0.062))-gust.z*7.0);
    let second=sin(dot(p.xz,vec2(-0.044,0.154))-gust.z*11.0);
    let flutter=sin(dot(p,vec3(1.56,2.21,1.37))-gust.z*44.0)*weight.y;
    let offset=gust.xy*(weight.x*(0.52+0.34*slow+0.22*second)+flutter)
        +vec2(-gust.y,gust.x)*weight.x*second*0.13;
    return vec3(offset.x,flutter*gust.w*0.54,offset.y);
}

@vertex
fn vertex(raw:Vertex)->VertexOutput {
    let v=decompress_vertex(raw,raw.instance_index);
    let model=mesh_functions::get_world_from_local(raw.instance_index);
    let p=mesh_functions::mesh_position_local_to_world(model,vec4(v.position,1.0));
    var out:VertexOutput;
    var weights=v.uv_b*length(model[1].xyz);
    var at=p.xyz;
    // Meadow UV1 stores height and a negative fade distance in metres.
    // Lower the tips into the turf before a streaming tile retires.
    if weights.y<0.0 {
        let end=-weights.y;
        let fade=smoothstep(end*0.55,end,distance(view.world_position.xyz,at));
        at.y-=fade*weights.x;
        weights=vec2(weights.x*0.38,weights.x*0.045)*(1.0-fade);
    }
    out.world_position=vec4(at+bend(at,weights),1.0);
    out.position=position_world_to_clip(out.world_position.xyz);
    out.uv=v.uv;
    out.uv_b=v.uv_b;
    out.color=v.color;
    @if(!PREPASS_PIPELINE || NORMAL_PREPASS_OR_DEFERRED_PREPASS)
    out.world_normal=mesh_functions::mesh_normal_local_to_world(v.normal,raw.instance_index);
    @if(VERTEX_OUTPUT_INSTANCE_INDEX)
    out.instance_index=raw.instance_index;
    @if(UNCLIPPED_DEPTH_ORTHO_EMULATION) {
        out.unclipped_depth=out.position.z;
        out.position.z=min(out.position.z,1.0);
    }
    @if(PREPASS_PIPELINE && MOTION_VECTOR_PREPASS)
    out.previous_world_position=out.world_position;
    return out;
}
