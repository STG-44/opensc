import bevy_pbr::render::{
    forward_io::{VertexOutput,FragmentOutput},
    pbr_fragment::pbr_input_from_standard_material,
    pbr_functions::{apply_pbr_lighting,main_pass_post_lighting_processing},
};
@group(constants::MATERIAL_BIND_GROUP) @binding(100) var<uniform> sun_day:vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(101) var<uniform> weather:vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(102) var<uniform> surface:vec4<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(103) var hills:texture_2d<f32>;
@group(constants::MATERIAL_BIND_GROUP) @binding(104) var filtered:sampler;

fn hash2(p:vec2<f32>)->vec2<f32> {
    var q=fract(p.xyx*vec3(0.1031,0.1030,0.0973));
    q+=vec3(dot(q,q.yzx+vec3(33.33)));
    return fract((q.xx+q.yz)*q.zy);
}

// Use screen derivatives to fade the beads before they become subpixel.
fn bead(p:vec2<f32>)->vec2<f32> {
    let cell_id=floor(p);
    // A falling streak traverses exactly sixteen rows per cycle.
    let cell=hash2(vec2(cell_id.x,cell_id.y-16.0*floor(cell_id.y/16.0)));
    let d=fract(p)-vec2(0.18)-cell*0.64;
    let r=0.07+cell.y*0.102;
    let weight=1.0-smoothstep(0.17,0.78,length(fwidth(p)));
    return d*(1.0-smoothstep(0.66*r,r,length(d)))*weight;
}

@fragment
fn fragment(mesh:VertexOutput,@builtin(front_facing) front:bool)->FragmentOutput {
    var pbr=pbr_input_from_standard_material(mesh,front);
    let pos=mesh.world_position.xyz;
    let normal=pbr.N;
    let horizontal=normalize(vec3(normal.z,0.0,-normal.x)+vec3(0.00001,0.0,0.0));
    let st=vec2(dot(pos.xz-vec2(1784.0,-2381.0),horizontal.xz),pos.y);
    let drops=bead(st*vec2(19.0,15.0))*surface.x+
        bead(st*vec2(13.0,4.0)+vec2(0.0,16.0*surface.z))*weather.w;
    let n=normalize(normal+horizontal*drops.x+vec3(0.0,drops.y,0.0));
    // Interior panes see the same terrain and trees through the window.
    // Reuse the exterior atlas without a second scene or reflection pass.
    let inside_hq=mesh.color.b>2.5 && surface.w<0.5;
    let ray=select(reflect(-pbr.V,n),normalize(-pbr.V+0.32*(n-normal)),inside_hq);
    let angle=atan2(ray.z,ray.x)*0.15915494+0.5;
    let height=0.5+asin(clamp(ray.y,-1.0,1.0))*0.31830989;
    let town=select(0.0,1.0,pos.x>1960.0);
    // Limit mip selection at the azimuth wrap. Both maps tile horizontally.
    let lod=clamp(log2(max(1.0,length(fwidth(ray))*153.0)),0.0,4.0);
    let bank=textureSampleLevel(hills,filtered,vec2(angle,(town+clamp(height,0.04,0.96))*0.5),lod);
    let horizon=pow(1.0-clamp(ray.y,0.0,1.0),3.0);
    let sunset=(1.0-smoothstep(0.08,0.42,abs(sun_day.y)))*sun_day.w;
    let clear=mix(vec3(0.085,0.27,0.54),vec3(0.60,0.74,0.85),horizon);
    let sky=mix(mix(clear,vec3(0.91,0.41,0.19),sunset*horizon*0.8),vec3(0.28,0.34,0.4),weather.x);
    let terrain=mix(bank.rgb*vec3(0.65,0.84,1.0),vec3(0.4,0.46,0.51),surface.y*0.55);
    let scene=mix(sky,terrain,bank.a)*(0.018+sun_day.w*(0.92-0.32*weather.x));
    let cosine=clamp(dot(n,pbr.V),0.0,1.0);
    let fresnel=0.155+surface.w*0.075+0.61*pow(1.0-cosine,4.0);
    let frost=surface.y*smoothstep(0.32,0.85,normal.y);
    pbr.material.perceptual_roughness=0.22-0.092*surface.x+frost*0.52;
    pbr.material.base_color=vec4(mix(pbr.material.base_color.rgb*0.48,vec3(0.78,0.84,0.87),frost),1.0);
    pbr.material.emissive*=mesh.color.a;
    var transmission=0.0;
    @if(VERTEX_UVS_A) {
        // The sheer fabric is set back from the exterior surface. Keep
        // its folds fixed to the window as the observer moves past.
        if mesh.uv.x>=0.0 {
            let slide=vec2(dot(pbr.V,horizontal),pbr.V.y)/max(0.36,cosine);
            let style=clamp(select(mesh.color.b,mesh.color.b-3.0,inside_hq),0.0,1.0);
            let room=mesh.uv-slide*(0.065+0.07*style);
            let pleat=0.68+0.16*cos(room.x*87.0+room.y*0.54)+0.08*sin(room.x*51.0);
            let gather=0.07+style*0.16+0.18*pow(clamp(room.y,0.0,1.0),2.0);
            let fabric=smoothstep(0.48-gather,0.51-gather,abs(room.x-0.5));
            let border=min(mesh.uv,vec2(1.0)-mesh.uv);
            let recess=smoothstep(0.0,0.065,min(border.x,border.y));
            let mullion=1.0-smoothstep(0.016,0.057,min(abs(room.x-0.5),abs(room.y-0.64)));
            let shade=(0.56+0.44*recess)*(1.0-0.34*mullion);
            let cloth=mix(vec3(0.17,0.19,0.16),vec3(0.27,0.205,0.135),style)*pleat;
            let interior=vec3(pbr.material.base_color.rg,0.026+0.076*mesh.uv.y);
            if inside_hq {
                let lace=cloth*vec3(1.22,1.26,1.38);
                pbr.material.base_color=vec4(mix(vec3(0.031,0.044,0.048),lace,fabric)*shade,1.0);
                pbr.material.emissive*=shade*(0.02+0.047*fabric*pleat);
                transmission=shade*(0.92-0.62*fabric)*(1.0-0.54*pow(1.0-cosine,4.0));
            } else if mesh.color.b>1.5 {
                // Shelves sit behind the reflected street. No domestic curtains.
                let shelf=room*vec2(15.0,4.0);
                let stock=hash2(floor(shelf));
                let unit=fract(shelf);
                let carton_mask=step(0.16,unit.x)*step(unit.x,0.90)*step(unit.y,0.36+0.47*stock.y);
                let product=mix(vec3(0.18,0.058,0.03),vec3(0.32,0.25,0.13),stock.x);
                let inside=interior*0.48+product*carton_mask;
                pbr.material.base_color=vec4(inside,1.0);
                pbr.material.emissive*=vec4(inside*1.27,1.0);
            } else {
                let inside=mix(interior,cloth,fabric);
                pbr.material.base_color=vec4(inside*shade,1.0);
                pbr.material.emissive*=shade*mix(1.0,pleat*0.83,fabric);
            }
        }
    }
    pbr.N=n;
    let lit=apply_pbr_lighting(pbr);
    let glint=pow(max(0.0,dot(ray,sun_day.xyz)),560.0)*sun_day.w*weather.y*(1.0-bank.a);
    let colour=mix(lit.rgb,scene,select(fresnel,transmission,inside_hq)*(1.0-frost))+vec3(0.79,0.66,0.47)*glint;
    var out:FragmentOutput;
    out.color=main_pass_post_lighting_processing(pbr,vec4(colour,1.0));
    return out;
}
