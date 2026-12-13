#import bevy_pbr::{forward_io::VertexOutput, mesh_view_bindings::{view, globals}}
@group(2) @binding(0) var<uniform> sun: vec4<f32>;

fn hash(p:vec2<f32>)->f32 {
    let q=fract(vec3<f32>(p.xyx)*vec3<f32>(0.1031,0.1030,0.0973));
    let r=q+dot(q,q.yzx+33.33);
    return fract((r.x+r.y)*r.z);
}
fn grain(p:vec2<f32>)->f32{
    let f=fract(p);
    let h=f*f*(3.-2.*f);
    let a=floor(p);
    return mix(mix(hash(a),hash(a+vec2<f32>(1.,0.)),h.x),
        mix(hash(a+vec2<f32>(0.,1.)),hash(a+1.),h.x),h.y);
}
fn fall(x:f32)->f32{return 1./(1.+x*x);}
fn sky(d:vec3<f32>)->vec3<f32>{
    let height=smoothstep(-0.09,0.54,d.y);
    let az=d.xy/max(0.4,-d.z);
    let light=distance(az,sun.xy);
    let rim=vec3<f32>(1.,0.62,0.37);
    let color=mix(rim,vec3<f32>(0.11,0.27,0.53),height);
    let u=az*vec2<f32>(5.,28.)+vec2<f32>(globals.time*0.012,0.);
    let clouds=smoothstep(0.52,0.93,grain(u)*0.69+grain(u*2.42)*0.31);
    return mix(color,vec3<f32>(1.,0.81,0.63),clouds*0.78)+
        vec3<f32>(1.,0.60,0.22)*fall(light*8.)+vec3<f32>(1.,0.98,0.72)*(1.-smoothstep(0.039,0.041,light));
}
fn pool(p:vec3<f32>)->vec3<f32>{
    let time=globals.time;
    let q=p.xz;
    let a=grain(q*vec2<f32>(1.7,11.)+vec2<f32>(time*0.56,0.));
    let b=grain(q*vec2<f32>(1.,18.)-vec2<f32>(0.42*time,0.35*time));
    let ripple=a*0.62+b*0.38;
    let edge=min(min(abs(q.y-3.),abs(q.y-10.)),abs(abs(q.x)-2.4));
    let c=mix(vec3<f32>(0.009,0.12,0.18),vec3<f32>(0.03,0.62,0.58),ripple);
    let streak=smoothstep(0.69,0.85,ripple)+0.4*(1.-smoothstep(0.,0.27,edge));
    let lantern=fall((abs(q.x)-2.2+(a-0.5)*1.3)*3.)*b;
    return c*(0.53+0.47*smoothstep(0.,1.65,edge))+streak*vec3<f32>(0.62,0.97,0.88)+
      lantern*vec3<f32>(1.,0.42,0.08);
}
@fragment
fn fragment(mesh:VertexOutput)->@location(0) vec4<f32>{
    let p=mesh.world_position.xyz;
    let offset=p-view.world_position;
    let d=normalize(offset);
    let dst=length(offset);
    
    let src=mesh.color.rgb;
    let normal=normalize(cross(dpdx(p),dpdy(p)));
    if p.z < -82. {return vec4<f32>(sky(d),1.);}
    let facing=select(-normal,normal,dot(normal,d)<0.);
    let sun_dir=normalize(vec3<f32>(-0.63,0.8,-0.34));
    let wash=max(0.,dot(facing,sun_dir));
    let shade=mix(vec3<f32>(0.7,0.69,0.85),vec3<f32>(1.35,1.08,0.91),wash);
    var rgb=src*shade;
    let uv=p.xz+p.y*vec2<f32>(0.42,0.75);
    let noise=grain(uv*4.7);
    if p.y> -0.25 && p.y< -0.19 && p.z>3. && p.z<10. && abs(p.x)>2.43 && src.g>src.r*1.45 {
        rgb=pool(p);
    } else if abs(p.y-0.005)<0.001 {
        // Diffuse light pools from peach canopies, cool shade beneath the rails.
        let displaced=vec2<f32>(abs(p.x-1.5),p.z);
        let grove=min(distance(displaced,vec2<f32>(6.4,14.5)),min(distance(displaced,vec2<f32>(8.8,-7.)),distance(displaced,vec2<f32>(10.,2.))));
        let shade_leaf=(1.-smoothstep(2.1,4.5,grove))*smoothstep(0.17,0.63,grain(uv*1.87));
        let bridge=step(3.,p.z)*step(p.z,10.);
        let rail=bridge*(1.-smoothstep(1.45,2.42,p.x+4.));
        let deck=vec2<f32>(1.2,1.);
        let cell=abs(fract(uv/deck)-0.5)*2.;
        let bevel=smoothstep(0.935,1.,max(cell.x,cell.y));
        rgb=rgb*(1.-0.20*bevel)*(0.90+0.16*noise+0.08*grain(uv*26.));
        rgb*=mix(vec3<f32>(1.),vec3<f32>(0.49,0.55,0.76),clamp(shade_leaf+rail*0.67,0.,1.));
        let lantern=vec2<f32>(abs(p.x)-2.4,min(abs(p.z-3.),abs(p.z-10.)));
        rgb+=vec3<f32>(0.22,0.079,0.013)*fall(length(lantern)*1.23);
    } else {
        rgb*=0.89+0.16*noise;
        if src.r>0.6 && src.g>0.15 && src.g<0.73 && src.b<0.17 && p.y>0.4 {
            rgb=rgb*1.28+vec3<f32>(0.46,0.16,0.024);
        }
        if src.b>0.52 && src.g>0.65 && src.r<0.3 {rgb=src*1.34;}
    }
    var mist=smoothstep(15.,65.,dst)*0.68;
    var haze=mix(vec3<f32>(0.43,0.63,0.74),vec3<f32>(1.,0.67,0.46),0.35);
    if p.z < -27. {
        let far=smoothstep(35.,64.,-p.z);
        let veil=1.-smoothstep(0.,17.,p.y+noise);
        rgb*=vec3<f32>(0.47,0.61,0.78);
        haze=mix(vec3<f32>(0.46,0.58,0.78),vec3<f32>(1.,0.65,0.42),veil);
        mist=0.38+0.25*far+0.27*veil;
    }
    rgb=mix(rgb,haze,mist);
    let glare=fall(length(d.xy/max(-d.z,0.25)-sun.xy)*7.4);
    rgb+=vec3<f32>(0.52,0.22,0.067)*glare*smoothstep(6.,31.,dst);
    return vec4<f32>(rgb,1.);
}
