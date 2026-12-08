struct GlobalUniform { projection:mat4x4<f32>, sun_direction_eye:vec4<f32>, viewport_exposure:vec4<f32>, sky_zenith_eye:vec4<f32>, eye_to_ecef_x:vec4<f32>, eye_to_ecef_y:vec4<f32>, eye_to_ecef_z:vec4<f32>, globe_limit_rect:vec4<f32>, globe_color_to_alpha:vec4<f32>, globe_base_color:vec4<f32>, globe_translucency:vec4<f32>, globe_translucency2:vec4<f32>, globe_imagery_adj:vec4<f32>, globe_imagery_adj2:vec4<f32>, shadow_matrix:mat4x4<f32>, shadow_params:vec4<f32>, clipping_params:vec4<f32>, clipping_edge_style:vec4<f32>, clipping_planes:array<vec4<f32>, 32>, drape_rect:vec4<f32>, sky_shift:vec4<f32> };
struct ObjectUniform { model_view_relative:mat4x4<f32>, normal_col0:vec4<f32>, normal_col1:vec4<f32>, normal_col2:vec4<f32>, feature_params:vec4<u32>, screen_params:vec4<f32> };
struct MaterialUniform {base_color:vec4<f32>,factors:vec4<f32>,emissive_normal:vec4<f32>,params:vec4<f32>,uv_sets:vec4<u32>,extras:vec4<u32>,secondary:vec4<f32>,pattern:vec4<f32>};
@group(0) @binding(0) var<uniform> global:GlobalUniform;
@group(0) @binding(1) var shadow_tex:texture_depth_2d;
@group(0) @binding(2) var shadow_sampler:sampler_comparison;
@group(0) @binding(3) var drape_texture:texture_2d<f32>;
@group(0) @binding(4) var drape_sampler:sampler;
@group(1) @binding(0) var<uniform> object:ObjectUniform;
@group(2) @binding(0) var<uniform> material:MaterialUniform;
@group(2) @binding(1) var base_color_texture:texture_2d<f32>;
@group(2) @binding(2) var color_sampler:sampler;
@group(2) @binding(3) var mr_texture:texture_2d<f32>;
@group(2) @binding(4) var mr_sampler:sampler;
@group(2) @binding(5) var normal_texture:texture_2d<f32>;
@group(2) @binding(6) var normal_sampler:sampler;
@group(2) @binding(7) var occlusion_texture:texture_2d<f32>;
@group(2) @binding(8) var occlusion_sampler:sampler;
@group(2) @binding(9) var emissive_texture:texture_2d<f32>;
@group(2) @binding(10) var emissive_sampler:sampler;
struct VertexInput {
 @location(0) position:vec3<f32>,@location(1) normal:vec3<f32>,@location(2) uv:vec2<f32>,@location(3) feature_id:u32,
 @location(4) uv1:vec2<f32>,@location(5) color:vec4<f32>,@location(6) tangent:vec4<f32>,
};
struct VertexOutput {
 @builtin(position) position:vec4<f32>,@location(0) normal:vec3<f32>,@location(1) eye_position:vec3<f32>,
 @location(2) @interpolate(flat) feature_id:u32,@location(3) uv:vec2<f32>,@location(4) uv1:vec2<f32>,@location(5) color:vec4<f32>,@location(6) tangent:vec4<f32>,@location(7) @interpolate(flat) line:vec4<f32>,
};
fn vertex_main(v:VertexInput)->VertexOutput {
 var out:VertexOutput;var eye=object.model_view_relative*vec4<f32>(v.position,1.0);
 if object.feature_params.w==2u {eye=object.model_view_relative*vec4<f32>(0.0,0.0,0.0,1.0);}
 let ve=global.globe_translucency2.z;
 if material.factors.w > 0.5 && material.factors.w < 1.5 && abs(ve-1.0)>0.0001 {
  let cam_ecef=vec3<f32>(global.eye_to_ecef_x.w,global.eye_to_ecef_y.w,global.eye_to_ecef_z.w);
  let world_ecef=cam_ecef+global.eye_to_ecef_x.xyz*eye.x+global.eye_to_ecef_y.xyz*eye.y+global.eye_to_ecef_z.xyz*eye.z;
  let inv_scale2=vec3<f32>(1.0,1.0,1.0067395);
  let p_norm=world_ecef/6378137.0;
  let k=1.0/sqrt(max(dot(p_norm*p_norm,inv_scale2),0.000001));
  let n_ecef=normalize(p_norm*inv_scale2);
  let h_ell=(1.0-k)*dot(world_ecef,n_ecef);
  let h=select(h_ell,v.uv1.x,abs(v.uv1.x)>0.001 || abs(v.uv1.y)>0.001);
  let dh=(h-global.globe_translucency2.w)*(ve-1.0);
  let delta_ecef=n_ecef*dh;
  let delta_eye=vec3<f32>(dot(global.eye_to_ecef_x.xyz,delta_ecef),dot(global.eye_to_ecef_y.xyz,delta_ecef),dot(global.eye_to_ecef_z.xyz,delta_ecef));
  eye=vec4<f32>(eye.xyz+delta_eye,eye.w);
 }
 out.position=global.projection*eye;
 if material.extras.w==0u && material.secondary.w>0.0 {
  let nm=mat3x3<f32>(object.normal_col0.xyz,object.normal_col1.xyz,object.normal_col2.xyz);
  let n_eye=nm*v.normal;
  let clip_n=(global.projection*vec4<f32>(n_eye,0.0)).xy;
  let len_n=length(clip_n);
  if len_n>1e-6 {
   let off=(clip_n/len_n)*(material.secondary.w*2.0/global.viewport_exposure.xy)*out.position.w;
   out.position.x+=off.x;
   out.position.y+=off.y;
  }
  out.position.z*=0.99;
 }
 if object.feature_params.w==2u {
  let local=(v.position.xy-object.screen_params.xy)*object.normal_col0.w;
  let rotated=vec2<f32>(local.x*object.screen_params.z-local.y*object.screen_params.w,local.x*object.screen_params.w+local.y*object.screen_params.z);
  out.position=vec4<f32>(out.position.xy+(rotated+object.screen_params.xy*object.normal_col2.w)*2.0/global.viewport_exposure.xy*out.position.w,out.position.zw);
 }
 // WebGPU disallows fixed depth bias for lines. A small relative Reverse-Z offset
 // stabilizes coplanar outlines while preserving normal scene occlusion.
 if object.feature_params.w==1u {out.position.z=min(out.position.z*1.002,out.position.w);}
 if object.feature_params.w==2u {out.position.z=min(out.position.z*1.02,out.position.w);}
 out.line=vec4<f32>(0.0);
 if object.feature_params.w==3u {
  let a=global.projection*object.model_view_relative*vec4<f32>(v.normal,1.0);
  let b=global.projection*object.model_view_relative*vec4<f32>(v.tangent.xyz,1.0);
  let center=out.position.xy/max(out.position.w,0.0001)*global.viewport_exposure.xy;
  let before=a.xy/max(a.w,0.0001)*global.viewport_exposure.xy;
  let after=b.xy/max(b.w,0.0001)*global.viewport_exposure.xy;
  let raw0=center-before;
  let raw1=after-center;
  let has0=length(raw0)>0.001;
  let has1=length(raw1)>0.001;
  let d0=select(select(vec2<f32>(1.0,0.0),normalize(raw1),has1),normalize(raw0),has0);
  let d1=select(d0,normalize(raw1),has1);
  let n0=vec2<f32>(-d0.y,d0.x);let n1=vec2<f32>(-d1.y,d1.x);
  let m=normalize(n0+n1+vec2<f32>(0.000001,0.0));
  let scale=min(4.0,1.0/max(abs(dot(m,n1)),0.25));
  out.position=vec4<f32>(out.position.xy+m*scale*v.uv1.x*v.uv1.y/global.viewport_exposure.xy*out.position.w,out.position.zw);
  let origin_eye=(object.model_view_relative*vec4<f32>(0.0,0.0,0.0,1.0)).xyz;
  let mpp_origin=2.0*max(-origin_eye.z,1.0)/(max(global.projection[1][1],0.001)*max(global.viewport_exposure.y,1.0));
  out.line=vec4<f32>(d1.x,d1.y,v.uv1.x,v.tangent.w/max(mpp_origin,0.001));
 }
 out.eye_position=eye.xyz;
 out.normal=mat3x3<f32>(object.normal_col0.xyz,object.normal_col1.xyz,object.normal_col2.xyz)*v.normal;
 let sign=select(-1.0,1.0,determinant(object.model_view_relative)>0.0);
 out.tangent=vec4<f32>((object.model_view_relative*vec4<f32>(v.tangent.xyz,0.0)).xyz,v.tangent.w*sign);
 out.uv=v.uv;out.uv1=v.uv1;out.color=v.color;
 if object.feature_params.w==2u {out.color.a*=object.normal_col1.w;}
 out.feature_id=v.feature_id;return out;
}
@vertex fn vs_main(v:VertexInput)->VertexOutput { return vertex_main(v); }
// WebGPU point-list primitives have fixed size; expand each point as an instanced quad.
@vertex fn vs_point(v:VertexInput,@builtin(vertex_index) index:u32)->VertexOutput {
 var out=vertex_main(v);
 // WebGL clips a point by its center before expanding its screen-space footprint.
 if out.position.w<=0.0 || abs(out.position.x)>out.position.w || abs(out.position.y)>out.position.w || out.position.z<0.0 || out.position.z>out.position.w {
  out.position=vec4<f32>(2.0,2.0,0.0,1.0);
  return out;
 }
 // Cesium keeps points with eye-space normal.z >= 0; without normals culling is disabled.
 if (u32(object.screen_params.w) & 2u)!=0u && (material.extras.y & 8u)!=0u && out.normal.z<0.0 {
  out.position=vec4<f32>(2.0,2.0,0.0,1.0);
  return out;
 }
 let corners=array<vec2<f32>,6>(vec2<f32>(-1.0,-1.0),vec2<f32>(1.0,-1.0),vec2<f32>(1.0,1.0),vec2<f32>(-1.0,-1.0),vec2<f32>(1.0,1.0),vec2<f32>(-1.0,1.0));
 if material.factors.z== -2.0 && v.uv1.y< -0.5 {
  let q=v.tangent;
  let x=q.x;let y=q.y;let z=q.z;let w=q.w;
  let r_local=mat3x3<f32>(
   vec3<f32>(1.0-2.0*(y*y+z*z),2.0*(x*y+w*z),2.0*(x*z-w*y)),
   vec3<f32>(2.0*(x*y-w*z),1.0-2.0*(x*x+z*z),2.0*(y*z+w*x)),
   vec3<f32>(2.0*(x*z+w*y),2.0*(y*z-w*x),1.0-2.0*(x*x+y*y))
  );
  let m3=mat3x3<f32>(object.model_view_relative[0].xyz,object.model_view_relative[1].xyz,object.model_view_relative[2].xyz);
  let rs=m3*mat3x3<f32>(r_local[0]*v.normal.x,r_local[1]*v.normal.y,r_local[2]*v.normal.z);
  let cov3=rs*transpose(rs);
  let t=out.eye_position;
  let z_pos=max(-t.z,0.001);
  let fx=0.5*global.projection[0][0]*global.viewport_exposure.x;
  let fy=0.5*global.projection[1][1]*global.viewport_exposure.y;
  let j0=vec3<f32>(fx/z_pos,0.0,fx*t.x/(z_pos*z_pos));
  let j1=vec3<f32>(0.0,fy/z_pos,fy*t.y/(z_pos*z_pos));
  let c0=cov3*j0;let c1=cov3*j1;
  let a=dot(j0,c0)+0.3;let b=dot(j0,c1);let c=dot(j1,c1)+0.3;
  let det=a*c-b*b;
  let mid=0.5*(a+c);
  let disc=sqrt(max(0.0,mid*mid-det));
  let l1=mid+disc;
  let l2=max(0.0,mid-disc);
  let v1=select(vec2<f32>(1.0,0.0),normalize(vec2<f32>(b,l1-a)),abs(b)>1e-6 || abs(l1-a)>1e-6);
  let v2=vec2<f32>(-v1.y,v1.x);
  let r1=clamp(3.0*sqrt(l1),1.5,256.0);
  let r2=clamp(3.0*sqrt(l2),1.5,256.0);
  let px_off=v1*(corners[index].x*r1)+v2*(corners[index].y*r2);
  out.position=vec4<f32>(out.position.xy+px_off*2.0/global.viewport_exposure.xy*out.position.w,out.position.zw);
  out.uv=corners[index];
  return out;
 }
 var size=object.screen_params.x;
 if material.factors.z== -2.0 && v.uv1.x>0.0 {
  let depth=max(-out.eye_position.z,0.000001);
  let multiplier=global.viewport_exposure.y*global.projection[1][1]*0.5;
  size=clamp(v.uv1.x*multiplier/depth,1.5,48.0);
 } else if object.screen_params.y>=0.0 {
  let depth=max(-out.eye_position.z,0.000001);
  let multiplier=global.viewport_exposure.y*global.projection[1][1]*0.5;
  size=clamp(object.screen_params.y*multiplier/depth,1.0,object.screen_params.z);
 }
 out.position=vec4<f32>(out.position.xy+corners[index]*size/global.viewport_exposure.xy*out.position.w,out.position.zw);
 if material.factors.z== -2.0 {out.uv=corners[index];}
 return out;
}
@vertex fn shadow_vs(v:VertexInput)->@builtin(position) vec4<f32> {
 return global.shadow_matrix*object.model_view_relative*vec4<f32>(v.position,1.0);
}
fn shadow_factor(eye_pos:vec3<f32>)->f32 {
 if global.shadow_params.x<0.5 {return 1.0;}
 let sc=global.shadow_matrix*vec4<f32>(eye_pos,1.0);
 let suv=sc.xy*vec2<f32>(0.5,-0.5)+vec2<f32>(0.5,0.5);
 if suv.x<0.0 || suv.x>1.0 || suv.y<0.0 || suv.y>1.0 || sc.z<0.0 || sc.z>1.0 {return 1.0;}
 var vis=0.0;
 let base_coord=vec2<i32>(suv*1024.0);
 for (var dx=-1;dx<=1;dx=dx+1) {
  for (var dy=-1;dy<=1;dy=dy+1) {
   let sd=textureLoad(shadow_tex,clamp(base_coord+vec2<i32>(dx,dy),vec2<i32>(0),vec2<i32>(1023)),0);
   vis+=select(0.0,1.0,sc.z-0.001<=sd);
  }
 }
 return mix(global.shadow_params.y,1.0,vis/9.0);
}
fn cloud_hash(p: vec3<f32>) -> f32 {
 let q = fract(p * vec3<f32>(0.1031, 0.1030, 0.0973));
 let r = q + vec3<f32>(dot(q, q.yxz + vec3<f32>(33.33)));
 return fract((r.x + r.y) * r.z);
}
fn cloud_noise(p: vec3<f32>) -> f32 {
 let i = floor(p);
 let f = fract(p);
 let u = f * f * (vec3<f32>(3.0) - 2.0 * f);
 let n000 = cloud_hash(i + vec3<f32>(0.0, 0.0, 0.0));
 let n100 = cloud_hash(i + vec3<f32>(1.0, 0.0, 0.0));
 let n010 = cloud_hash(i + vec3<f32>(0.0, 1.0, 0.0));
 let n110 = cloud_hash(i + vec3<f32>(1.0, 1.0, 0.0));
 let n001 = cloud_hash(i + vec3<f32>(0.0, 0.0, 1.0));
 let n101 = cloud_hash(i + vec3<f32>(1.0, 0.0, 1.0));
 let n011 = cloud_hash(i + vec3<f32>(0.0, 1.0, 1.0));
 let n111 = cloud_hash(i + vec3<f32>(1.0, 1.0, 1.0));
 let nx00 = mix(n000, n100, u.x);
 let nx10 = mix(n010, n110, u.x);
 let nx01 = mix(n001, n101, u.x);
 let nx11 = mix(n011, n111, u.x);
 let nxy0 = mix(nx00, nx10, u.y);
 let nxy1 = mix(nx01, nx11, u.y);
 return mix(nxy0, nxy1, u.z);
}
fn cloud_fbm(p_in: vec3<f32>) -> f32 {
 var p = p_in;
 var acc = 0.0;
 var amp = 0.5;
 for (var i = 0; i < 4; i++) {
  acc += amp * cloud_noise(p);
  p = p * 2.07 + vec3<f32>(1.7, 9.2, 4.3);
  amp *= 0.5;
 }
 return acc;
}
fn tex_uv(v:VertexOutput,index:u32)->vec2<f32> {return select(v.uv,v.uv1,index==1u);}
fn base_color(v:VertexOutput)->vec4<f32> {
 let sample_uv=tex_uv(v,material.uv_sets.x)*select(vec2<f32>(1.0),material.pattern.xy,material.extras.w==4u);
 var texel=textureSample(base_color_texture,color_sampler,sample_uv);
 if material.extras.w==4u && material.params.w<0.5 {texel.a=1.0;}
 let uv=v.uv;var color=material.base_color;
 if material.extras.w==1u {
  let coord=select(uv.y,uv.x,material.pattern.w>0.5);
  let phase=fract((coord-material.pattern.z)*material.pattern.x*0.5);
  color=select(material.base_color,material.secondary,phase>=0.5);
 } else if material.extras.w==2u {
  let tile=floor(vec2<f32>(uv.x,1.0-uv.y)*material.pattern.xy);let odd=(i32(tile.x+tile.y)&1)==1;
  color=select(material.base_color,material.secondary,odd);
 } else if material.extras.w==3u {
  let grid=uv*material.pattern.xy;let distance=min(fract(grid),1.0-fract(grid));
  let width=max(fwidth(grid),vec2<f32>(0.00001))*material.params.yz*0.5;
  let lines=(1.0-smoothstep(width,width+max(fwidth(grid),vec2<f32>(0.00001)),distance))*select(vec2<f32>(0.0),vec2<f32>(1.0),material.params.yz>vec2<f32>(0.0));
  color.a*=mix(material.params.w,1.0,max(lines.x,lines.y));
 }
 if material.extras.w==6u {
  let b=smoothstep(0.3,0.32,length(fract(uv*material.pattern.xy)-vec2<f32>(0.5)));
  color=mix(material.base_color,material.secondary,b);
 }
 if material.extras.w==5u {
  let radius=length((uv-vec2<f32>(0.5))*2.0);
  color=select(color,material.secondary,radius>material.pattern.x);
  if radius>1.0 {color.a=0.0;}
 }
 if material.extras.w==7u {
  var glow=material.pattern.x/max(abs(uv.y-0.5),0.00001)-material.pattern.x/0.5;
  if material.pattern.y<=0.99999 {glow*=min(1.0,material.pattern.y/max(0.5-uv.x*0.5,0.00001)-material.pattern.y/0.5);}
  color=vec4<f32>(max(vec3<f32>(glow-1.0)+color.rgb,color.rgb),clamp(glow,0.0,1.0)*color.a);
 } else if material.extras.w==8u {
  let base=1.0-abs(fwidth(uv.x))*10.0;
  let half=select(0.15,0.5*(1.0-uv.x)/max(1.0-base,0.00001),uv.x>=base);
  color.a*=1.0-smoothstep(half-max(fwidth(uv.y),0.0001),half+max(fwidth(uv.y),0.0001),abs(uv.y-0.5));
 } else if material.extras.w==9u {
  let half=0.5*(material.pattern.x-material.pattern.y)/material.pattern.x;
  let mixv=smoothstep(half-max(fwidth(uv.y),0.0001),half+max(fwidth(uv.y),0.0001),abs(uv.y-0.5));
  color=mix(color,material.secondary,mixv);
 } else if material.extras.w==10u {
  let frag_coord=vec2<f32>(v.position.x,global.viewport_exposure.y-v.position.y);
  let dir=normalize(v.line.xy+vec2<f32>(0.000001,0.0));
  let along=select(dot(frag_coord,dir),v.uv.x*v.line.w,v.line.w>0.0);
  let bit=u32(floor(fract(along/material.pattern.x)*16.0));
  color=select(material.secondary,color,(u32(material.pattern.y)&(1u<<bit))!=0u);
 } else if material.extras.w==11u {
  color=mix(color,material.secondary,clamp(uv.x,0.0,1.0));
 } else if material.extras.w==12u {
  let p2 = (uv - vec2<f32>(0.5)) * vec2<f32>(2.7, -2.7);
  let r2 = dot(p2, p2);
  if r2 >= 1.0 { discard; }
  let z_max = sqrt(max(1.0 - r2, 0.0));
  let slice_z = clamp((v.uv1.x - 0.5) * 2.0, -0.8, 0.8);
  let z_center = select(0.0, slice_z * 0.35, v.uv1.x >= 0.0);
  let step_count = 8;
  var trans = 1.0;
  var accum = vec3<f32>(0.0);
  let sun_dir = normalize(vec3<f32>(-0.7, 0.5, 0.4));
  let noise_freq = clamp(material.pattern.x * 0.28, 2.5, 6.0);
  for (var s = 0; s < step_count; s++) {
   let t = (f32(s) + 0.5) / f32(step_count);
   let z = mix(z_center - z_max * 0.85, z_center + z_max * 0.85, t);
   let p3 = vec3<f32>(p2.x, p2.y, z);
   let rad = length(p3);
   let n = cloud_fbm(p3 * noise_freq + vec3<f32>(2.3, 1.1, 4.7));
   let falloff = 1.0 - smoothstep(0.18, 0.95, rad);
   let d = clamp((n * 1.35 + falloff * 0.55 - 0.78) * 2.4, 0.0, 1.0) * falloff;
   if d > 0.01 {
    let n_sun = cloud_fbm((p3 + sun_dir * 0.22) * noise_freq + vec3<f32>(2.3, 1.1, 4.7));
    let sun_lit = clamp(1.0 - n_sun * 0.95 + dot(normalize(p3 + vec3<f32>(0.001)), sun_dir) * 0.4, 0.18, 1.0);
    let shade = mix(vec3<f32>(0.58, 0.56, 0.54), vec3<f32>(1.0, 0.99, 0.98), sun_lit);
    let step_alpha = 1.0 - exp(-d * 0.95);
    accum += trans * shade * step_alpha;
    trans *= (1.0 - step_alpha);
   }
  }
  let alpha = clamp((1.0 - trans) * 1.15, 0.0, 1.0);
  if alpha < 0.01 { discard; }
  return vec4<f32>(accum / max(alpha, 0.001) * material.base_color.rgb * v.uv1.y, alpha);
 }
 return texel*color*v.color;
}
fn surface_normal(v:VertexOutput,sample:vec3<f32>,flat_raw:vec3<f32>)->vec3<f32> {
 let n_len=length(v.normal);
 let flat_n=select(vec3<f32>(0.0,0.0,1.0),normalize(flat_raw),length(flat_raw)>0.000001);
 let n=select(v.normal/max(n_len,0.000001),flat_n,n_len<0.001);
 let uv=tex_uv(v,material.uv_sets.z);
 let p1=dpdx(v.eye_position);let p2=dpdy(v.eye_position);let u1=dpdx(uv);let u2=dpdy(uv);
 if (material.extras.y & 1u)==0u {return n;}
 var tangent=v.tangent.xyz;var handedness=v.tangent.w;
 if length(tangent)<0.000001 || material.uv_sets.z!=0u {
  let det=u1.x*u2.y-u1.y*u2.x;
  if abs(det)<0.00000001 {return n;}
  tangent=(p1*u2.y-p2*u1.y)/det;
  let bitangent=(p2*u1.x-p1*u2.x)/det;
  handedness=select(-1.0,1.0,dot(cross(n,tangent),bitangent)>=0.0);
 }
 tangent=tangent-n*dot(n,tangent);
 if length(tangent)<0.000001 {return n;}
 let t=normalize(tangent);let b=cross(n,t)*handedness;
 let mapped=vec3<f32>(sample.xy*material.emissive_normal.w,sample.z);
 if length(mapped)<0.000001 {return n;}
 return normalize(mat3x3<f32>(t,b,n)*mapped);
}
struct ClipResult {
 clipped: bool,
 edge_tint: bool,
};
fn evaluate_clipping(eye_pos: vec3<f32>, factors_w: f32) -> ClipResult {
 var res: ClipResult;
 res.clipped = false;
 res.edge_tint = false;
 let count = i32(global.clipping_params.x);
 if count <= 0 { return res; }
 let mode = global.clipping_params.w;
 let is_earth = factors_w > 0.5 && factors_w < 1.5;
 let is_unclipped = factors_w > 2.5;
 let applies = !is_unclipped && ((mode < 1.5) || (mode < 2.5 && is_earth) || (mode >= 2.5 && !is_earth));
 if !applies { return res; }
 let is_union = global.clipping_params.y > 0.5;
 let mpp = 2.0 * max(-eye_pos.z, 0.1) / (max(global.projection[1][1], 0.001) * max(global.viewport_exposure.y, 1.0));
 var min_dist_px = 1e10;
 var max_dist_px = -1e10;
 var all_outside = true;
 for (var i = 0; i < 32; i = i + 1) {
  if i >= count { break; }
  let plane = global.clipping_planes[i];
  let dist = dot(plane.xyz, eye_pos) + plane.w;
  let dist_px = dist / mpp;
  if is_union {
   min_dist_px = min(min_dist_px, dist_px);
   if dist <= 0.0 {
    res.clipped = true;
    return res;
   }
  } else {
   max_dist_px = max(max_dist_px, dist_px);
   all_outside = all_outside && (dist <= 0.0);
  }
 }
 if !is_union && all_outside {
  res.clipped = true;
  return res;
 }
 let edge_w = global.clipping_params.z;
 if edge_w > 0.0 {
  let clip_dist = select(max_dist_px, min_dist_px, is_union);
  if clip_dist > 0.0 && clip_dist < edge_w {
   res.edge_tint = true;
  }
 }
 return res;
}
fn shade_color(v:VertexOutput,front:bool)->vec4<f32> {
 let flat_raw = -cross(dpdx(v.eye_position), dpdy(v.eye_position));
 let clip_res = evaluate_clipping(v.eye_position, material.factors.w);
 if clip_res.clipped { discard; }
 var base=base_color(v);
 if (object.feature_params.w==2u || object.feature_params.w==3u) && base.a<0.0039215686 {discard;}
 if global.drape_rect.z > global.drape_rect.x && object.feature_params.w == 0u {
  let cam_ecef = vec3<f32>(global.eye_to_ecef_x.w, global.eye_to_ecef_y.w, global.eye_to_ecef_z.w);
  let world_ecef = cam_ecef + global.eye_to_ecef_x.xyz * v.eye_position.x + global.eye_to_ecef_y.xyz * v.eye_position.y + global.eye_to_ecef_z.xyz * v.eye_position.z;
  let lon = atan2(world_ecef.y, world_ecef.x);
  let lat = atan2(world_ecef.z * 1.0067395, length(world_ecef.xy));
  if lon >= global.drape_rect.x && lon <= global.drape_rect.z && lat >= global.drape_rect.y && lat <= global.drape_rect.w {
   let du = (lon - global.drape_rect.x) / (global.drape_rect.z - global.drape_rect.x);
   let dv = 1.0 - (lat - global.drape_rect.y) / (global.drape_rect.w - global.drape_rect.y);
   let d = textureSampleLevel(drape_texture, drape_sampler, vec2<f32>(du, dv), 0.0);
   base = vec4<f32>(mix(base.rgb, d.rgb, d.a), base.a);
  }
 }
 if (material.extras.z&1u)!=0u {
  if material.factors.z>=0.0 && base.a<material.factors.z {discard;}
  var color=base.rgb;
  if (material.extras.y & 8u)!=0u && (u32(object.screen_params.w) & 1u)!=0u {
   color*=0.65+0.35*max(dot(normalize(v.normal),normalize(global.sun_direction_eye.xyz)),0.0);
  }
  if object.feature_params.y==v.feature_id {color=mix(color,vec3<f32>(1.0,0.7,0.05),0.7);}
  if clip_res.edge_tint {color=global.clipping_edge_style.rgb;}
  if (material.extras.y & 16u)!=0u && material.factors.z== -2.0 {
   let r2=dot(v.uv,v.uv);
   if r2>1.0 {discard;}
   let k=select(2.5,4.5,v.uv1.y< -0.5);
   let g_a=exp(-r2*k);
   return vec4<f32>(color*global.viewport_exposure.z,base.a*g_a);
  }
  if object.feature_params.w==1u && (material.extras.y & 32u)!=0u && material.factors.z== -2.0 {
   let fade=(1.0-smoothstep(550.0,1650.0,length(v.eye_position)))*0.85;
   if fade<0.02 {discard;}
   return vec4<f32>(color*global.viewport_exposure.z,base.a*fade);
  }
  let blend_a = select(base.a, pow(clamp(base.a, 0.0, 1.0), 1.65), object.feature_params.w==0u && material.factors.z== -2.0 && material.factors.w>=1.5);
  return vec4<f32>(color*global.viewport_exposure.z,select(1.0,blend_a,material.factors.z>=0.0 || material.factors.z== -2.0));
 }
 let mr=textureSample(mr_texture,mr_sampler,tex_uv(v,material.uv_sets.y));
 let norm=textureSample(normal_texture,normal_sampler,tex_uv(v,material.uv_sets.z)).xyz*2.0-1.0;
 let occ=textureSample(occlusion_texture,occlusion_sampler,tex_uv(v,material.uv_sets.w)).r;
 let emissive=textureSample(emissive_texture,emissive_sampler,tex_uv(v,material.extras.x)).rgb*material.emissive_normal.rgb;
 let n=surface_normal(v,norm,flat_raw)*select(1.0,select(-1.0,1.0,front),(material.extras.y & 2u)!=0u);
 if (material.extras.y & 4u)!=0u {
  let diffuse=max(dot(n,normalize(global.sun_direction_eye.xyz)),0.0);
  var color=base.rgb*(0.65+0.35*diffuse)*shadow_factor(v.eye_position);
  if object.feature_params.y==v.feature_id {color=mix(color,vec3<f32>(1.0,0.7,0.05),0.7);}
  if clip_res.edge_tint {color=global.clipping_edge_style.rgb;}
  let blend_a = select(base.a, pow(clamp(base.a, 0.0, 1.0), 1.65), object.feature_params.w==0u && material.factors.z== -2.0 && material.factors.w>=1.5);
  return vec4<f32>(color*global.viewport_exposure.z,select(1.0,blend_a,material.factors.z== -2.0));
 }
 if material.factors.z>=0.0 && base.a<material.factors.z {discard;}
 let l=normalize(global.sun_direction_eye.xyz);let view=normalize(-v.eye_position);let h=normalize(l+view);
 let nl=max(dot(n,l),0.0);let nv=max(dot(n,view),0.001);let nh=max(dot(n,h),0.0);let vh=max(dot(view,h),0.0);
 let rough=clamp(material.factors.y*mr.g,0.045,1.0);let metal=clamp(material.factors.x*mr.b,0.0,1.0);
 let a2=rough*rough*rough*rough;let denom=nh*nh*(a2-1.0)+1.0;
 let distribution=a2/max(3.14159265*denom*denom,0.00001);let k=(rough+1.0)*(rough+1.0)/8.0;
 let visibility=(nl/(nl*(1.0-k)+k))*(nv/(nv*(1.0-k)+k));
 let f0=mix(vec3<f32>(0.04),base.rgb,vec3<f32>(metal));let fresnel=f0+(vec3<f32>(1.0)-f0)*pow(1.0-vh,5.0);
 let specular=distribution*visibility*fresnel/max(4.0*nl*nv,0.0001);
 let diffuse=(vec3<f32>(1.0)-fresnel)*(1.0-metal)*base.rgb/3.14159265;
 let ao=mix(1.0,occ,material.params.x);
 var color: vec3<f32>;
 var blend_a = select(base.a, pow(clamp(base.a, 0.0, 1.0), 1.65), object.feature_params.w==0u && material.factors.z== -2.0 && material.factors.w>=1.5);
 var out_alpha = select(1.0,blend_a,material.factors.z>=0.0 || material.factors.z== -2.0);
 if material.factors.w > 0.5 && material.factors.w < 1.5 {
  if global.globe_limit_rect.z > global.globe_limit_rect.x {
   let cam_ecef = vec3<f32>(global.eye_to_ecef_x.w, global.eye_to_ecef_y.w, global.eye_to_ecef_z.w);
   let world_ecef = cam_ecef + global.eye_to_ecef_x.xyz * v.eye_position.x + global.eye_to_ecef_y.xyz * v.eye_position.y + global.eye_to_ecef_z.xyz * v.eye_position.z;
   let lon = atan2(world_ecef.y, world_ecef.x);
   let lat = atan2(world_ecef.z * 1.0067395, length(world_ecef.xy));
   if lon < global.globe_limit_rect.x || lon > global.globe_limit_rect.z || lat < global.globe_limit_rect.y || lat > global.globe_limit_rect.w {
    discard;
   }
  }
  var globe_rgb = base.rgb;
  if global.globe_color_to_alpha.w > 0.0 {
   let srgb = pow(max(globe_rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
   let diff = abs(srgb - global.globe_color_to_alpha.rgb);
   let thresh = global.globe_color_to_alpha.w;
   if diff.r < thresh && diff.g < thresh && diff.b < thresh {
    if global.globe_base_color.a < 0.004 { discard; }
    globe_rgb = global.globe_base_color.rgb;
   }
  }
  let adj = global.globe_imagery_adj;
  let gamma_v = max(global.globe_imagery_adj2.x, 0.01);
  if abs(adj.x - 1.0) > 1e-4 || abs(adj.y - 1.0) > 1e-4 || abs(adj.z) > 1e-4 || abs(adj.w - 1.0) > 1e-4 || abs(gamma_v - 1.0) > 1e-4 {
   var srgb = pow(max(globe_rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
   srgb = srgb * adj.x;
   srgb = (srgb - vec3<f32>(0.5)) * adj.y + vec3<f32>(0.5);
   let luma = dot(srgb, vec3<f32>(0.2126, 0.7152, 0.0722));
   srgb = mix(vec3<f32>(luma), srgb, adj.w);
   if abs(adj.z) > 1e-4 {
    let k = vec3<f32>(0.57735027);
    let cos_a = cos(adj.z);
    srgb = srgb * cos_a + cross(k, srgb) * sin(adj.z) + k * dot(k, srgb) * (1.0 - cos_a);
   }
   srgb = pow(clamp(srgb, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(1.0 / gamma_v));
   globe_rgb = pow(clamp(srgb, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2));
  }
  if global.globe_imagery_adj2.z > 0.5 {
   if global.globe_imagery_adj2.z < 3.5 {
    let ecef_pos = global.eye_to_ecef_x.xyz * v.eye_position.x
      + global.eye_to_ecef_y.xyz * v.eye_position.y
      + global.eye_to_ecef_z.xyz * v.eye_position.z
      + vec3<f32>(global.eye_to_ecef_x.w, global.eye_to_ecef_y.w, global.eye_to_ecef_z.w);
    let p_ell = vec3<f32>(ecef_pos.x / 6378137.0, ecef_pos.y / 6378137.0, ecef_pos.z / 6356752.3);
    let h_m = (length(p_ell) - 1.0) * 6371000.0;
    var ramp = vec3<f32>(1.0);
    if global.globe_imagery_adj2.z < 1.5 {
     let t = clamp((h_m + 414.0) / 9191.0, 0.045, 1.0);
     if t < 0.045 {
      ramp = mix(vec3<f32>(0.0, 0.0, 0.0), vec3<f32>(0.153, 0.278, 0.878), t / 0.045);
     } else if t < 0.10 {
      ramp = mix(vec3<f32>(0.153, 0.278, 0.878), vec3<f32>(0.827, 0.231, 0.490), (t - 0.045) / 0.055);
     } else if t < 0.15 {
      ramp = mix(vec3<f32>(0.827, 0.231, 0.490), vec3<f32>(0.827, 0.188, 0.220), (t - 0.10) / 0.05);
     } else if t < 0.37 {
      ramp = mix(vec3<f32>(0.827, 0.188, 0.220), vec3<f32>(1.000, 0.592, 0.259), (t - 0.15) / 0.22);
     } else if t < 0.54 {
      ramp = mix(vec3<f32>(1.000, 0.592, 0.259), vec3<f32>(1.000, 0.843, 0.000), (t - 0.37) / 0.17);
     } else {
      ramp = mix(vec3<f32>(1.000, 0.843, 0.000), vec3<f32>(1.000, 1.000, 1.000), (t - 0.54) / 0.46);
     }
    } else if global.globe_imagery_adj2.z < 2.5 {
     let t = clamp((h_m + 10000.0) / 12000.0, 0.0, 1.0);
     if t < 0.1667 {
      ramp = mix(vec3<f32>(0.161, 0.110, 0.184), vec3<f32>(0.224, 0.176, 0.322), t / 0.1667);
     } else if t < 0.4167 {
      ramp = mix(vec3<f32>(0.224, 0.176, 0.322), vec3<f32>(0.259, 0.263, 0.502), (t - 0.1667) / 0.25);
     } else if t < 0.5000 {
      ramp = mix(vec3<f32>(0.259, 0.263, 0.502), vec3<f32>(0.243, 0.380, 0.580), (t - 0.4167) / 0.0833);
     } else if t < 0.6250 {
      ramp = mix(vec3<f32>(0.243, 0.380, 0.580), vec3<f32>(0.263, 0.490, 0.604), (t - 0.5000) / 0.125);
     } else if t < 0.7083 {
      ramp = mix(vec3<f32>(0.263, 0.490, 0.604), vec3<f32>(0.353, 0.718, 0.643), (t - 0.6250) / 0.0833);
     } else if t < 0.7917 {
      ramp = mix(vec3<f32>(0.353, 0.718, 0.643), vec3<f32>(0.741, 0.906, 0.678), (t - 0.7083) / 0.0834);
     } else if t < 0.8333 {
      ramp = mix(vec3<f32>(0.741, 0.906, 0.678), vec3<f32>(0.976, 0.988, 0.792), (t - 0.7917) / 0.0416);
     } else {
      ramp = mix(vec3<f32>(0.976, 0.988, 0.792), vec3<f32>(0.718, 0.620, 0.424), (t - 0.8333) / 0.1667);
     }
    } else {
     var gs = pow(max(globe_rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
     var bg = vec3<f32>(0.0, 0.0, 0.2);
     if h_m < 8000.0 {
      bg = mix(vec3<f32>(0.0, 0.0, 0.2), vec3<f32>(1.0, 1.0, 1.0), clamp((h_m - 4200.0) / 3800.0, 0.0, 1.0));
     } else {
      bg = mix(vec3<f32>(1.0, 1.0, 1.0), vec3<f32>(1.0, 0.0, 0.0), clamp((h_m - 8000.0) / 500.0, 0.0, 1.0));
     }
     gs = mix(gs, bg, 0.75);
     if h_m >= 4200.0 && h_m <= 8848.0 {
      let grid_sp = (8848.0 - 4200.0) / 49.0;
      let rem = (h_m - 4200.0) - floor((h_m - 4200.0) / grid_sp) * grid_sp;
      let ga = (1.0 - smoothstep(8.0, 12.0, rem)) * 0.25;
      gs = mix(gs, vec3<f32>(1.0), ga);
     }
     let b1 = (smoothstep(6940.0, 6950.0, h_m) - smoothstep(7050.0, 7060.0, h_m)) * 0.5;
     gs = mix(gs, vec3<f32>(0.0, 0.0, 1.0), b1);
     let b2 = (smoothstep(7440.0, 7450.0, h_m) - smoothstep(7550.0, 7560.0, h_m)) * 0.5;
     gs = mix(gs, vec3<f32>(0.0, 1.0, 0.0), b2);
     let b3 = (smoothstep(7940.0, 7950.0, h_m) - smoothstep(8050.0, 8060.0, h_m)) * 0.5;
     gs = mix(gs, vec3<f32>(1.0, 0.0, 0.0), b3);
     ramp = gs;
    }
    if global.globe_imagery_adj2.w > 0.0 {
     let sp = global.globe_imagery_adj2.w;
     let dist_to_line = abs(fract(h_m / sp + 0.5) - 0.5) * sp;
     let line_alpha = 1.0 - smoothstep(0.0, max(fwidth(h_m) * 1.5, 1.0), dist_to_line);
     ramp = mix(ramp, vec3<f32>(0.05), line_alpha * 0.6);
    }
    globe_rgb = pow(clamp(ramp, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2));
   } else if global.globe_imagery_adj2.z < 4.5 {
    let rel_h = global.globe_translucency2.w;
    let ve_val = global.globe_translucency2.z;
    let h_band = (v.uv1.x - rel_h) * ve_val + rel_h;
    let ve_a = clamp(ve_val * 0.25, 0.0, 1.0);
    let s0 = vec4<f32>(ve_a * 0.25, 0.0, 0.0, ve_a * 0.25);
    let s1 = vec4<f32>(ve_a * 0.5, ve_a * 0.5, ve_a * 0.5, ve_a * 0.5);
    let s2 = vec4<f32>(ve_a, ve_a, ve_a, ve_a);
    let s3 = vec4<f32>(ve_a * 0.5, ve_a * 0.5, ve_a * 0.5, ve_a * 0.5);
    let s4 = vec4<f32>(0.0, ve_a * 0.25, 0.0, ve_a * 0.25);
    var band = s4;
    if h_band <= rel_h - 100.0 {
     band = s0;
    } else if h_band < rel_h - 50.0 {
     let t = (h_band - (rel_h - 100.0)) / 50.0;
     band = mix(s0, s1, t);
    } else if h_band < rel_h {
     let t = (h_band - (rel_h - 50.0)) / 50.0;
     band = mix(s1, s2, t);
    } else if h_band < rel_h + 50.0 {
     let t = (h_band - rel_h) / 50.0;
     band = mix(s2, s3, t);
    } else if h_band < rel_h + 100.0 {
     let t = (h_band - (rel_h + 50.0)) / 50.0;
     band = mix(s3, s4, t);
    }
    let band_rgb = band.rgb / max(band.a, 0.0001);
    var gs = pow(max(globe_rgb, vec3<f32>(0.0)), vec3<f32>(1.0 / 2.2));
    gs = mix(gs, band_rgb, band.a);
    globe_rgb = pow(clamp(gs, vec3<f32>(0.0), vec3<f32>(1.0)), vec3<f32>(2.2));
   }
  }
  let globe_flags = u32(global.globe_imagery_adj2.y + 0.5);
  let enable_lighting = (globe_flags & 1u) != 0u;
  let show_ground_atmo = (globe_flags & 2u) != 0u;
  if enable_lighting {
   let sun_dot = max(dot(normalize(n), normalize(global.sun_direction_eye.xyz)), 0.0);
   let diffuse_intensity = clamp(sun_dot * 1.02 + 0.015, 0.0, 1.0);
   let light = diffuse_intensity;
   globe_rgb = globe_rgb * light;
   let is_water = (v.uv1.x < -27.0) && (base.b >= base.r * 0.95 || base.g >= base.r);
   if is_water {
    let view_dir = normalize(-v.eye_position);
    let l_dir = normalize(global.sun_direction_eye.xyz);
    let to_refl = reflect(-l_dir, normalize(n));
    let spec = pow(max(dot(to_refl, view_dir), 0.0), 10.0) * 0.14;
    let wave_highlight = vec3<f32>(0.065, 0.13, 0.19) * (diffuse_intensity * 0.7 + 0.3) * smoothstep(0.0, 0.25, sun_dot);
    globe_rgb = mix(globe_rgb, vec3<f32>(0.01, 0.02, 0.03), 0.6 * (1.0 - smoothstep(6000000.0, 16000000.0, length(v.eye_position)))) + wave_highlight + vec3<f32>(spec);
   }
  }
  if global.shadow_params.x > 0.5 {
   let sh = shadow_factor(v.eye_position);
   globe_rgb = globe_rgb * sh;
  }
  let fresnel=1.0-nv;
  let dist=length(v.eye_position);
  if enable_lighting && dist > 2000.0 && dist < 1000000.0 {
   let fog_t = (1.0 - exp(-pow((dist - 2000.0) * 0.00004, 1.2))) * (1.0 - smoothstep(200000.0, 1000000.0, dist));
   let fog_color = vec3<f32>(0.014, 0.014, 0.009);
   globe_rgb = mix(globe_rgb, fog_color, clamp(fog_t * 0.85, 0.0, 0.85));
  }
  let space_t=smoothstep(6000000.0,16000000.0,dist);
  if show_ground_atmo && front {
   let atmo_day=select(1.0,clamp(dot(normalize(n),normalize(global.sun_direction_eye.xyz))*1.4+0.04,0.005,1.0),enable_lighting);
   let atmo_col=select(vec3<f32>(0.010,0.028,0.068),vec3<f32>(0.014,0.042,0.098),enable_lighting);
   let base_atmo=atmo_col*space_t*atmo_day;
   let haze_gain=select(0.26,0.36,enable_lighting);
   let rim_gain=select(1.45,0.75,enable_lighting);
   let limb_haze=vec3<f32>(0.18,0.45,0.84)*pow(fresnel,2.8)*haze_gain*space_t*atmo_day;
   let horizon_rim=vec3<f32>(0.36,0.68,1.00)*pow(fresnel,12.0)*rim_gain*space_t*atmo_day;
   let local_t=smoothstep(4000.0,45000.0,dist)*(1.0-smoothstep(200000.0,1000000.0,dist));
   let local_haze=vec3<f32>(0.025,0.032,0.038)*local_t*pow(fresnel,2.2)*atmo_day;
   let atmo_raw=base_atmo+limb_haze+horizon_rim+local_haze;
   let atmo_tc=vec3<f32>(1.0)-exp(-atmo_raw);
   color=globe_rgb+atmo_tc+emissive;
  } else {
   color=globe_rgb+emissive;
  }
  if global.globe_translucency.x > 0.5 {
   let near_d = global.globe_translucency.y;
   let near_a = global.globe_translucency.z;
   let far_d = global.globe_translucency.w;
   let far_a = global.globe_translucency2.x;
   let t = clamp((dist - near_d) / max(far_d - near_d, 1.0), 0.0, 1.0);
   if front {
    out_alpha = mix(near_a, far_a, t) * global.globe_translucency2.y;
   } else {
    color = mix(color, global.globe_base_color.rgb, mix(near_a, far_a, t));
    out_alpha = 1.0;
   }
  }
 } else {
  let sh=shadow_factor(v.eye_position);
  let ibl=select(global.sun_direction_eye.w,1.0,global.sun_direction_eye.w<=0.0);
  let ibl_soft=mix(ibl,sqrt(ibl),0.5);
  let zenith=normalize(global.sky_zenith_eye.xyz);
  let refl=reflect(-view,n);
  let refl_up=dot(refl,zenith);
  let n_up=dot(n,zenith);
  let sky_zen=vec3<f32>(0.12,0.28,0.58);
  let sky_hor=vec3<f32>(0.32,0.52,0.78);
  let sky_col=mix(sky_hor,sky_zen,pow(clamp(refl_up,0.0,1.0),0.65));
  let ground_col=select(vec3<f32>(0.14,0.11,0.07),vec3<f32>(0.20,0.14,0.08),ibl>1.2);
  let band=0.04+rough*0.28;
  let env_spec_col=mix(ground_col,sky_col,smoothstep(-band,band,refl_up));
  let f_env=f0+(max(vec3<f32>(1.0-rough),f0)-f0)*pow(1.0-nv,5.0);
  let env_spec=env_spec_col*f_env*(1.0-rough*0.65)*0.80*ao*ibl_soft;
  let base_amb=mix(vec3<f32>(0.095,0.095,0.095),vec3<f32>(0.16,0.17,0.19),n_up*0.5+0.5);
  let warm_amb=mix(vec3<f32>(0.24,0.18,0.12),vec3<f32>(0.32,0.26,0.21),n_up*0.5+0.5);
  let hemi_amb=select(base_amb,warm_amb,ibl>1.2)*ibl_soft;
  let sun_scale=1.42*mix(1.0,ibl_soft,0.45);
  color=((diffuse+specular)*nl*sun_scale+base.rgb*(1.0-metal*0.85)*hemi_amb*ao)*sh+env_spec+emissive;
  if material.extras.w==0u && material.secondary.x>0.001 {
   let cc_factor=material.secondary.x;
   let cc_rough=clamp(material.secondary.y,0.045,1.0);
   let cc_fresnel=0.04+0.96*pow(1.0-vh,5.0);
   let cc_a2=cc_rough*cc_rough*cc_rough*cc_rough;
   let cc_denom=nh*nh*(cc_a2-1.0)+1.0;
   let cc_d=cc_a2/max(3.14159265*cc_denom*cc_denom,0.00001);
   let cc_k=(cc_rough+1.0)*(cc_rough+1.0)/8.0;
   let cc_v=(nl/(nl*(1.0-cc_k)+cc_k))*(nv/(nv*(1.0-cc_k)+cc_k));
   let cc_spec=cc_d*cc_v*cc_fresnel/max(4.0*nl*nv,0.0001);
   let cc_env_f=0.04+(max(1.0-cc_rough,0.04)-0.04)*pow(1.0-nv,5.0);
   let cc_env=mix(ground_col,sky_col,smoothstep(-(0.04+cc_rough*0.28),0.04+cc_rough*0.28,refl_up))*cc_env_f*(1.0-cc_rough*0.65)*0.45*ao*ibl_soft;
   color=color*(1.0-cc_factor*cc_env_f*0.5)+(cc_spec*nl*sun_scale*sh+cc_env)*cc_factor;
  }
 }
 if object.feature_params.y==v.feature_id {color=mix(color,vec3<f32>(1.0,0.7,0.05),0.7);}
 if material.extras.w==0u {
  let cb_mode=(material.extras.z>>1u)&3u;
  if cb_mode==1u {color=color*material.pattern.rgb;}
  else if cb_mode==2u {color=material.pattern.rgb;}
  else if cb_mode==3u {color=mix(color,material.pattern.rgb,material.secondary.z);}
 }
 if clip_res.edge_tint {color=global.clipping_edge_style.rgb;}
 return vec4<f32>(color*global.viewport_exposure.z,out_alpha);
}

struct ClassOut {
 @location(0) color: vec4<f32>,
 @location(1) count: vec4<f32>,
};

@fragment fn fs_color(v:VertexOutput,@builtin(front_facing) front:bool)->@location(0) vec4<f32> {
 return shade_color(v, front);
}

@fragment fn fs_class(v:VertexOutput,@builtin(front_facing) _front:bool)->ClassOut {
 let clip_res = evaluate_clipping(v.eye_position, material.factors.w);
 if clip_res.clipped { discard; }
 let c = base_color(v);
 if c.a <= 0.001 { discard; }
 return ClassOut(c, vec4<f32>(1.0, 0.0, 0.0, 1.0));
}
@fragment fn fs_pick(v:VertexOutput)->@location(0) u32 {
 let clip_res = evaluate_clipping(v.eye_position, material.factors.w);
 if clip_res.clipped { discard; }
 let base=base_color(v);if (object.feature_params.w==2u || object.feature_params.w==3u) && base.a<0.0039215686 {discard;}if material.factors.z== -2.0 && base.a<=0.0 {discard;}if material.factors.z>=0.0 && base.a<material.factors.z {discard;}
 if object.feature_params.z==0u {return 0u;}return object.feature_params.x+v.feature_id;
}
