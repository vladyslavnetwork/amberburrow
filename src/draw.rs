//! Everything on screen is drawn by code: a terrain shader plus vector shapes.
use crate::sim::*;
use macroquad::prelude::*;

pub const MS: i32 = 14; // tunnel-mask texels per cell
const MW: i32 = W * MS;
const MH: i32 = H * MS;
const NL: usize = 16;

const VERT: &str = r#"#version 100
attribute vec3 position; attribute vec2 texcoord; attribute vec4 color0;
varying highp vec2 uv; uniform mat4 Model; uniform mat4 Projection;
void main(){ gl_Position = Projection*Model*vec4(position,1.0); uv = texcoord; }"#;

const FRAG: &str = r#"#version 100
precision highp float;
varying highp vec2 uv; uniform sampler2D Texture; uniform sampler2D Water;
uniform vec4 View;            // origin.xy and span.xy of the screen, in cells
uniform vec4 SoilA; uniform vec4 SoilB; uniform vec4 Cave; uniform vec4 Rim;
uniform vec4 L[16]; uniform vec4 LC[16]; uniform float Time;
float h(vec2 p){ p=fract(p*vec2(123.34,345.45)); p+=dot(p,p+34.345); return fract(p.x*p.y); }
float n(vec2 p){ vec2 i=floor(p),f=fract(p); f=f*f*(3.0-2.0*f);
  return mix(mix(h(i),h(i+vec2(1,0)),f.x),mix(h(i+vec2(0,1)),h(i+vec2(1,1)),f.x),f.y); }
float fb(vec2 p){ return n(p)*0.5+n(p*2.03+7.0)*0.25+n(p*4.1+3.0)*0.15+n(p*8.3)*0.1; }
float mask(vec2 c){ vec2 m=c/vec2(17.0,11.0);
  if(m.x<0.0||m.y<0.0||m.x>1.0||m.y>1.0) return 0.0;
  return texture2D(Texture,m).r; }
void main(){
  vec2 c = View.xy + uv*View.zw;
  vec2 wob = vec2(n(c*5.0),n(c*5.0+31.0))-0.5;
  float m = mask(c+wob*0.12);
  float f = fb(c*1.6);
  // Tilted layers of clay, with pebbles.
  float strata = sin((c.y+f*1.4+c.x*0.08)*4.2);
  vec3 soil = mix(SoilA.rgb,SoilB.rgb,smoothstep(-0.7,0.7,strata+f*1.2-0.6));
  soil *= 0.74+0.5*fb(c*9.0);
  vec2 pc=floor(c*2.3), pf=fract(c*2.3)-0.5; float ph=h(pc+5.0);
  vec2 po=(vec2(h(pc),h(pc+9.0))-0.5)*0.6;
  float peb=smoothstep(0.17,0.13,length((pf-po)*vec2(1.0,1.4)))*step(0.72,ph);
  soil=mix(soil,soil*1.35+0.03*(po.y-pf.y),peb);
  bool outside = c.x<0.0||c.y<0.0||c.x>17.0||c.y>11.0;
  float edge = max(max(-c.x,c.x-17.0),max(-c.y,c.y-11.0));
  float open = smoothstep(0.44,0.56,m);
  // The wall above casts a shadow into the tunnel, the floor catches light.
  float up = mask(c+wob*0.12-vec2(0.0,0.16)), dn = mask(c+wob*0.12+vec2(0.0,0.10));
  vec3 cave = Cave.rgb*(0.75+0.5*fb(c*3.0+40.0));
  cave *= mix(0.45,1.0,smoothstep(0.3,0.8,up));
  cave += Rim.rgb*0.10*smoothstep(0.7,0.3,dn);
  float rim = smoothstep(0.12,0.40,m)*(1.0-open);
  soil = mix(soil, Rim.rgb*(0.7+0.5*f), rim*0.75*smoothstep(0.75,0.35,up));
  soil *= 1.0-0.35*rim*smoothstep(0.45,0.8,up);
  vec3 col = mix(soil,cave,open);
  // Water: one level per cell, blended sideways, clipped by the tunnel walls.
  if(c.x>0.0&&c.y>0.0&&c.x<17.0&&c.y<11.0){
    vec2 cc=(floor(c)+0.5); float fx=fract(c.x)-0.5;
    vec3 own=texture2D(Water,cc/vec2(17.0,11.0)).rgb;
    vec3 nb=texture2D(Water,(cc+vec2(fx<0.0?-1.0:1.0,0.0))/vec2(17.0,11.0)).rgb;
    float lv=own.r; if(nb.b>0.5) lv=mix(own.r,nb.r,abs(fx));
    float ab=texture2D(Water,vec2((floor(c.x)+0.5)/17.0,(floor(c.y)-0.5)/11.0)).g;
    float wave=(sin(c.x*5.0+Time*3.0)+sin(c.x*3.0-Time*2.0))*0.02;
    float top=ab>0.5&&c.y>1.0?0.0:1.0-lv*0.93+wave;
    float d=fract(c.y)-top;
    float w=step(0.04,lv)*smoothstep(0.0,0.02,d+(top>0.0?0.0:0.03))*open;
    float ca=pow(0.5+0.5*sin(c.x*7.0+n(c*3.0+Time*0.6)*6.0),4.0);
    vec3 wc=mix(vec3(0.16,0.66,0.95),vec3(0.05,0.28,0.62),clamp(d*1.1,0.0,1.0))+ca*0.10;
    if(top>0.0) wc=mix(vec3(0.8,0.97,1.0),wc,smoothstep(0.0,0.07,d));
    col=mix(col,wc,w*0.78);
  }
  vec3 lit = vec3(0.80,0.82,0.90);
  for(int i=0;i<16;i++){ float r=L[i].z; if(r>0.0){ float d=length(c-L[i].xy)/r; float a=max(0.0,1.0-d); lit+=LC[i].rgb*a*a*mix(0.55,1.5,open); } }
  col *= lit;
  if(outside) col *= mix(0.5,0.16,clamp(edge*0.5,0.0,1.0));
  vec2 q=uv-0.5; col*=1.0-0.45*dot(q,q)*1.6;
  gl_FragColor=vec4(col,1.0);
}"#;

/// Soil A, soil B, cave, rim, interface accent.
pub struct Pal { pub a: u32, pub b: u32, pub cave: u32, pub rim: u32, pub ui: u32 }
pub const PALS: [Pal; 5] = [
    Pal { a: 0x2f66a8, b: 0x4a90b8, cave: 0x1b2450, rim: 0x8fd0e0, ui: 0x7fe0f0 }, // blue clay
    Pal { a: 0x7a3f86, b: 0x56357f, cave: 0x0d2230, rim: 0xe08fd8, ui: 0xf0a0e6 }, // mycelium
    Pal { a: 0x9aa3c4, b: 0xc3c8dc, cave: 0x232447, rim: 0xf2f4ff, ui: 0xc8d0ff }, // chalk
    Pal { a: 0x146b52, b: 0x2b8f5d, cave: 0x0c1c2c, rim: 0x7fe8a8, ui: 0x80f0b0 }, // malachite
    Pal { a: 0x3a3542, b: 0x5a2f3c, cave: 0x160a14, rim: 0xff6a5a, ui: 0xff9080 }, // basalt
];
pub fn pal(depth: i32) -> &'static Pal { &PALS[((depth - 1) / 3) as usize % 5] }
pub fn rgb(h: u32) -> Color { Color::from_hex(h) }
pub fn al(c: Color, a: f32) -> Color { Color::new(c.r, c.g, c.b, a) }
fn v4(h: u32) -> Vec4 { let c = rgb(h); vec4(c.r, c.g, c.b, 1.0) }
fn mix(a: Color, b: Color, k: f32) -> Color { Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a + (b.a - a.a) * k) }

struct Bit { x: f32, y: f32, vx: f32, vy: f32, t: f32, life: f32, s: f32, c: Color, g: f32, glow: bool }
struct Pop { x: f32, y: f32, t: f32, s: String, c: Color }

/// Local frame of a sprite: position, size of a cell, turn and mirror.
struct Loc { x: f32, y: f32, s: f32, a: f32, fx: f32 }
impl Loc {
    fn p(&self, x: f32, y: f32) -> Vec2 {
        let (sn, cs) = self.a.sin_cos();
        let x = x * self.fx;
        vec2(self.x + (x * cs - y * sn) * self.s, self.y + (x * sn + y * cs) * self.s)
    }
    fn e(&self, x: f32, y: f32, w: f32, h: f32, rot: f32, c: Color) {
        let p = self.p(x, y);
        draw_ellipse(p.x, p.y, w * self.s, h * self.s, self.a.to_degrees() + rot * self.fx, c);
    }
    fn t(&self, a: (f32, f32), b: (f32, f32), c: (f32, f32), col: Color) { draw_triangle(self.p(a.0, a.1), self.p(b.0, b.1), self.p(c.0, c.1), col) }
    fn l(&self, a: (f32, f32), b: (f32, f32), w: f32, col: Color) { let (p, q) = (self.p(a.0, a.1), self.p(b.0, b.1)); draw_line(p.x, p.y, q.x, q.y, w * self.s, col) }
}

pub struct View {
    mat: Material, add: Material, mask: Image, tex: Texture2D, glow: Texture2D, pub head: Font, pub text: Font,
    bits: Vec<Bit>, pops: Vec<Pop>, pub shake: f32, pub hit: f32, ox: f32, oy: f32, pub c: f32, dirty: bool, pub dt: f32,
    wl: [f32; N], wimg: Image, wtex: Texture2D,
}

impl View {
    pub fn new() -> View {
        let u = |n: &str| UniformDesc::new(n, UniformType::Float4);
        let mat = load_material(ShaderSource::Glsl { vertex: VERT, fragment: FRAG }, MaterialParams {
            uniforms: vec![u("View"), u("SoilA"), u("SoilB"), u("Cave"), u("Rim"), u("L").array(NL), u("LC").array(NL), UniformDesc::new("Time", UniformType::Float1)],
            textures: vec!["Water".into()],
            ..Default::default()
        }).expect("terrain shader");
        use macroquad::miniquad::{BlendFactor, BlendState, BlendValue, Equation, PipelineParams};
        let add = load_material(ShaderSource::Glsl {
            vertex: "#version 100\nattribute vec3 position; attribute vec2 texcoord; attribute vec4 color0; varying lowp vec2 uv; varying lowp vec4 col; uniform mat4 Model; uniform mat4 Projection; void main(){ gl_Position=Projection*Model*vec4(position,1.0); uv=texcoord; col=color0/255.0; }",
            fragment: "#version 100\nvarying lowp vec2 uv; varying lowp vec4 col; uniform sampler2D Texture; void main(){ gl_FragColor=col*texture2D(Texture,uv); }",
        }, MaterialParams {
            pipeline_params: PipelineParams { color_blend: Some(BlendState::new(Equation::Add, BlendFactor::Value(BlendValue::SourceAlpha), BlendFactor::One)), ..Default::default() },
            ..Default::default()
        }).expect("glow shader");
        let mask = Image::gen_image_color(MW as u16, MH as u16, BLACK);
        let tex = Texture2D::from_image(&mask);
        tex.set_filter(FilterMode::Linear);
        let wimg = Image::gen_image_color(W as u16, H as u16, BLACK);
        let wtex = Texture2D::from_image(&wimg);
        wtex.set_filter(FilterMode::Linear);
        let mut g = Image::gen_image_color(64, 64, BLANK);
        for y in 0..64 { for x in 0..64 {
            let d = ((x as f32 - 31.5).hypot(y as f32 - 31.5) / 31.5).min(1.0);
            g.set_pixel(x, y, Color::new(1.0, 1.0, 1.0, (1.0 - d).powi(2)));
        } }
        let glow = Texture2D::from_image(&g);
        glow.set_filter(FilterMode::Linear);
        View {
            mat, add, mask, tex, glow,
            head: load_ttf_font_from_bytes(include_bytes!("../assets/head.ttf")).expect("font"),
            text: load_ttf_font_from_bytes(include_bytes!("../assets/text.ttf")).expect("font"),
            bits: vec![], pops: vec![], shake: 0.0, hit: 0.0, ox: 0.0, oy: 0.0, c: 10.0, dirty: true, dt: 0.0, wl: [0.0; N], wimg, wtex,
        }
    }

    // ---- tunnel mask -------------------------------------------------------
    fn stamp(&mut self, x: f32, y: f32, r: f32) {
        let m = MS as f32;
        let (cx, cy) = ((x + 0.5) * m, (y + 0.5) * m);
        let k = ((r + 0.15) * m).ceil();
        for py in ((cy - k) as i32).max(0)..((cy + k) as i32 + 1).min(MH) {
            for px in ((cx - k) as i32).max(0)..((cx + k) as i32 + 1).min(MW) {
                let d = (px as f32 + 0.5 - cx).hypot(py as f32 + 0.5 - cy) / m;
                let v = ((r - d) / 0.2 + 0.5).clamp(0.0, 1.0);
                if v > self.mask.get_pixel(px as u32, py as u32).r { self.mask.set_pixel(px as u32, py as u32, Color::new(v, v, v, 1.0)); self.dirty = true }
            }
        }
    }
    pub fn reset(&mut self, s: &Sim) {
        self.mask = Image::gen_image_color(MW as u16, MH as u16, BLACK);
        self.bits.clear();
        self.pops.clear();
        self.wl = [0.0; N];
        self.join(s);
        self.dirty = true;
    }
    /// Opens the passages between neighbouring open cells.
    pub fn join(&mut self, s: &Sim) {
        for y in 0..H { for x in 0..W {
            if !s.open(x, y) { continue }
            let (fx, fy) = (x as f32, y as f32);
            self.stamp(fx, fy, 0.44);
            for k in 1..4 {
                let q = k as f32 / 4.0;
                if s.open(x + 1, y) { self.stamp(fx + q, fy, 0.43) }
                if s.open(x, y + 1) { self.stamp(fx, fy + q, 0.43) }
            }
            if s.open(x + 1, y) && s.open(x, y + 1) && s.open(x + 1, y + 1) { self.stamp(fx + 0.5, fy + 0.5, 0.4) }
        } }
    }

    // ---- effects -----------------------------------------------------------
    pub fn burst(&mut self, x: f32, y: f32, n: usize, c: Color, v: f32, g: f32, glow: bool) {
        for _ in 0..n {
            let a: f32 = rand::gen_range(0.0, 6.283);
            let k = rand::gen_range(0.2, 1.0) * v;
            let l = rand::gen_range(0.3, 0.9);
            self.bits.push(Bit { x, y, vx: a.cos() * k, vy: a.sin() * k, t: l, life: l, s: rand::gen_range(0.03, 0.1), c, g, glow });
        }
    }
    pub fn pop(&mut self, x: f32, y: f32, s: String, c: Color) { self.pops.push(Pop { x, y: y - 0.65, t: 0.9, s, c }) }

    fn sx(&self, x: f32) -> f32 { self.ox + (x + 0.5) * self.c }
    fn sy(&self, y: f32) -> f32 { self.oy + (y + 0.5) * self.c }
    fn glow_at(&self, x: f32, y: f32, r: f32, c: Color) {
        let r = r * self.c;
        draw_texture_ex(&self.glow, self.sx(x) - r, self.sy(y) - r, c, DrawTextureParams { dest_size: Some(vec2(r * 2.0, r * 2.0)), ..Default::default() });
    }
    fn loc(&self, x: f32, y: f32) -> Loc { Loc { x: self.sx(x), y: self.sy(y), s: self.c, a: 0.0, fx: 1.0 } }

    // ---- text --------------------------------------------------------------
    pub fn put(&self, s: &str, x: f32, y: f32, size: f32, big: bool, align: f32, c: Color) -> f32 {
        let f = if big { &self.head } else { &self.text };
        let w = measure_text(s, Some(f), size as u16, 1.0).width;
        draw_text_ex(s, x - w * align, y, TextParams { font: Some(f), font_size: size as u16, color: c, ..Default::default() });
        w
    }
    pub fn panel(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
        draw_rectangle(x + r, y, w - 2.0 * r, h, c);
        draw_rectangle(x, y + r, r, h - 2.0 * r, c);
        draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
        // Quarter discs, so a translucent panel has no darker overlaps.
        for (cx, cy, a0) in [(x + r, y + r, 180.0f32), (x + w - r, y + r, 270.0), (x + w - r, y + h - r, 0.0), (x + r, y + h - r, 90.0)] {
            for k in 0..8 {
                let (a, b) = ((a0 + k as f32 * 11.25).to_radians(), (a0 + (k + 1) as f32 * 11.25).to_radians());
                draw_triangle(vec2(cx, cy), vec2(cx + a.cos() * r, cy + a.sin() * r), vec2(cx + b.cos() * r, cy + b.sin() * r), c);
            }
        }
    }

    // ---- scene -------------------------------------------------------------
    pub fn scene(&mut self, s: &Sim, shake_on: bool) {
        let (sw, sh, dt) = (screen_width(), screen_height(), self.dt);
        let t = s.t;
        let hud = sh * 0.075;
        self.c = (sw / (W as f32 + 0.8)).min((sh - hud) / (H as f32 + 0.5)).floor();
        self.ox = (sw - self.c * W as f32) / 2.0;
        self.oy = hud + (sh - hud - self.c * H as f32) / 2.0;
        self.shake = (self.shake - dt * 1.6).max(0.0);
        if shake_on && self.shake > 0.0 {
            let k = self.shake * self.c * 0.25;
            self.ox += rand::gen_range(-k, k);
            self.oy += rand::gen_range(-k, k);
        }
        let dead = matches!(s.phase, Phase::Dying(_) | Phase::Over);
        let (mx, my) = s.me.pos();
        if !dead && s.moving { let r = if s.me.p < 0.02 { 0.43 } else { 0.4 }; self.stamp(mx, my, r) }
        let holes: Vec<_> = s.enemies.iter().filter(|e| e.kind == Kind::Borer).map(|e| e.m.pos()).collect();
        for (x, y) in holes { self.stamp(x, y, 0.4) }
        if self.dirty { self.tex.update(&self.mask); self.dirty = false }

        self.water(s);
        // Lights
        let mut l: Vec<(Vec4, Vec4)> = vec![];
        let mut light = |x: f32, y: f32, r: f32, c: u32, k: f32| if l.len() < NL { l.push((vec4(x + 0.5, y + 0.5, r, 0.0), v4(c) * k)) };
        if !dead { light(mx, my, 5.2 + (t * 9.0).sin() * 0.06, 0xfff0c0, 1.15) }
        if s.beam > 0.0 { let (dx, dy) = DIRS[s.face]; for k in 1..=s.beam_len { light(mx + dx as f32 * k as f32, my + dy as f32 * k as f32, 2.5, 0xbfe8ff, s.beam * 5.0) } }
        for e in &s.enemies { let (x, y) = e.m.pos(); light(x, y, 2.3, if e.frozen > 0.0 { 0x80d8ff } else { match e.kind { Kind::Spark => 0xff7030, Kind::Borer => 0xff3030, Kind::Wisp => 0xc0d0ff } }, 1.1) }
        for v in &s.vents { light(v.0 as f32, v.1 as f32, 1.8, 0xff4818, 0.9 + 0.2 * (t * 5.0).sin()) }
        light(LIFT.0 as f32, LIFT.1 as f32, if s.left == 0 { 3.5 } else { 1.6 }, 0x80ffb0, if s.left == 0 { 1.4 } else { 0.5 });
        if let Some((x, y, _, _)) = s.power { light(x as f32, y as f32, 2.0, 0xffffff, 0.8) }
        l.resize(NL, (Vec4::ZERO, Vec4::ZERO));
        let (a, b): (Vec<Vec4>, Vec<Vec4>) = l.into_iter().unzip();
        let p = pal(s.depth);
        self.mat.set_uniform("View", vec4(-self.ox / self.c, -self.oy / self.c, sw / self.c, sh / self.c));
        self.mat.set_uniform("SoilA", v4(p.a));
        self.mat.set_uniform("SoilB", v4(p.b));
        self.mat.set_uniform("Cave", v4(p.cave));
        self.mat.set_uniform("Rim", v4(p.rim));
        self.mat.set_uniform("Time", t);
        self.mat.set_uniform_array("L", &a);
        self.mat.set_uniform_array("LC", &b);
        gl_use_material(&self.mat);
        draw_texture_ex(&self.tex, 0.0, 0.0, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), ..Default::default() });
        gl_use_default_material();

        let lit = |x: f32, y: f32| if dead { 0.45 } else { (1.15 - ((x - mx).hypot(y - my)) * 0.13).clamp(0.75, 1.0) };
        for y in 0..H { for x in 0..W { if s.cells[id(x, y)] == Cell::Rock { self.rock(x as f32, y as f32, lit(x as f32, y as f32), p) } } }
        self.lift(s);
        for v in &s.vents { self.vent(v.0 as f32, v.1 as f32, t) }
        for i in 0..N { if s.amber[i] { self.amber(i, t) } }
        if let Some((x, y, k, left)) = s.power { if left > 3.0 || (left * 6.0) as i32 % 2 == 0 { self.power(x as f32, y as f32 + (t * 3.0).sin() * 0.06, k) } }
        for b in &s.boulders {
            let w = if let Rest::Wobble(_) = b.st { (t * 45.0).sin() * 0.05 } else { 0.0 };
            let x = b.x as f32 + b.off;
            self.boulder(x + w, b.y, x * 2.3 + b.y, lit(x, b.y));
        }
        for e in &s.enemies { self.enemy(e, t, (mx, my)) }
        if !dead && (s.safe <= 0.0 || (t * 10.0) as i32 % 2 == 0 || s.phase != Phase::Play) && !matches!(s.phase, Phase::Won(k) if k > 1.0) { self.mole(s, t) }

        // Glow
        gl_use_material(&self.add);
        for i in 0..N { if s.amber[i] { self.glow_at((i as i32 % W) as f32, (i as i32 / W) as f32, 0.62, al(rgb(0xff9a20), 0.3 + 0.1 * (t * 2.0 + i as f32).sin())) } }
        for e in &s.enemies {
            let (x, y) = e.m.pos();
            let c = if e.frozen > 0.0 { 0x70d0ff } else { match e.kind { Kind::Spark => 0xff6a20, Kind::Borer => 0xff2a2a, Kind::Wisp => 0xa0b8ff } };
            self.glow_at(x, y, 0.95, al(rgb(c), 0.55));
        }
        for v in &s.vents { self.glow_at(v.0 as f32, v.1 as f32, 0.9 + 0.1 * (t * 6.0).sin(), al(rgb(0xff4010), 0.5)) }
        if !dead {
            let (dx, dy) = DIRS[s.face];
            self.glow_at(mx + dx as f32 * 1.0, my + dy as f32 * 1.0, 0.9, al(rgb(0xfff0b0), 0.16));
            if s.beam > 0.0 {
                for k in 0..=s.beam_len * 2 { self.glow_at(mx + dx as f32 * k as f32 * 0.5, my + dy as f32 * k as f32 * 0.5, 0.75, al(rgb(0xb0e4ff), s.beam * 2.0)) }
            }
        }
        if let Some((x, y, _, _)) = s.power { self.glow_at(x as f32, y as f32, 0.9, al(WHITE, 0.3)) }
        if s.left == 0 { self.glow_at(LIFT.0 as f32, LIFT.1 as f32, 1.3 + 0.2 * (t * 4.0).sin(), al(rgb(0x60ff9a), 0.7)) }
        for b in self.bits.iter().filter(|b| b.glow) { self.glow_at(b.x, b.y, b.s * 3.0, al(b.c, b.t / b.life)) }
        gl_use_default_material();

        for b in self.bits.iter_mut() { b.t -= dt; b.vy += b.g * dt; b.x += b.vx * dt; b.y += b.vy * dt }
        self.bits.retain(|b| b.t > 0.0);
        for b in self.bits.iter().filter(|b| !b.glow) { draw_poly(self.sx(b.x), self.sy(b.y), 5, b.s * self.c, b.x * 200.0, al(b.c, (b.t / b.life * 1.6).min(1.0))) }
        for q in self.pops.iter_mut() { q.t -= dt; q.y -= dt * 0.7 }
        self.pops.retain(|q| q.t > 0.0);
        for q in &self.pops {
            let (x, y, z) = (self.sx(q.x), self.sy(q.y), self.c * 0.32);
            self.put(&q.s, x + 2.0, y + 2.0, z, true, 0.5, al(BLACK, q.t.min(0.6)));
            self.put(&q.s, x, y, z, true, 0.5, al(q.c, q.t.min(1.0)));
        }
        self.hit = (self.hit - dt * 2.0).max(0.0);
        if self.hit > 0.0 { draw_rectangle(0.0, 0.0, sw, sh, al(WHITE, self.hit * 0.35)) }
    }

    fn amber(&self, i: usize, t: f32) {
        let (x, y) = ((i as i32 % W) as f32, (i as i32 / W) as f32);
        let mut q = self.loc(x, y);
        q.a = ((i * 37) % 60) as f32 / 60.0 - 0.5;
        // A drop of resin with facets and a seed caught inside.
        let pts = [(0.0, -0.33), (0.2, -0.16), (0.27, 0.08), (0.15, 0.28), (-0.1, 0.31), (-0.26, 0.12), (-0.2, -0.14)];
        for k in 0..7 {
            let (a, b) = (pts[k], pts[(k + 1) % 7]);
            let sh = 0.5 + 0.5 * ((k as f32) * 0.9 + 0.6).sin();
            q.t((a.0 * 1.14, a.1 * 1.14), (b.0 * 1.14, b.1 * 1.14), (0.0, 0.0), rgb(0x6a2a08));
            q.t(a, b, (0.02, 0.0), mix(rgb(0xd8620c), rgb(0xffc23c), sh));
        }
        q.e(0.02, 0.07, 0.06, 0.035, 40.0, rgb(0x8a3a08));
        q.l((0.0, 0.1), (-0.07, 0.17), 0.018, rgb(0x8a3a08));
        let k = ((t * 1.3 + i as f32 * 0.7).sin() * 0.5 + 0.5).powi(6);
        q.e(-0.07, -0.13, 0.045 + 0.03 * k, 0.08, 25.0, al(rgb(0xfff4cc), 0.6 + 0.4 * k));
    }
    fn rock(&self, x: f32, y: f32, l: f32, p: &Pal) {
        let q = self.loc(x, y);
        let base = mix(rgb(p.rim), rgb(0x404a60), 0.72);
        let c = |k: f32| Color::new(base.r * k * l, base.g * k * l, base.b * k * l, 1.0);
        let v = [(-0.46, -0.3), (-0.2, -0.47), (0.28, -0.45), (0.47, -0.15), (0.44, 0.34), (0.15, 0.47), (-0.33, 0.45), (-0.48, 0.15)];
        for k in 0..8 { q.t(v[k], v[(k + 1) % 8], (0.05, -0.03), c([1.5, 1.6, 1.3, 0.95, 0.7, 0.65, 0.85, 1.2][k])) }
    }
    fn boulder(&self, x: f32, y: f32, a: f32, l: f32) {
        let mut q = self.loc(x, y);
        q.e(0.0, 0.0, 0.45, 0.45, 0.0, rgb(0x14121c));
        let c = |h: u32| { let c = rgb(h); Color::new(c.r * l, c.g * l, c.b * l, 1.0) };
        q.e(0.0, 0.0, 0.41, 0.41, 0.0, c(0x585468));
        q.e(-0.05, -0.06, 0.34, 0.33, 0.0, c(0x777287));
        q.e(-0.1, -0.13, 0.22, 0.19, -30.0, c(0x98939f));
        q.a = a;
        q.l((-0.1, 0.28), (0.02, 0.1), 0.03, c(0x35313f));
        q.l((0.02, 0.1), (0.2, 0.12), 0.03, c(0x35313f));
        q.l((0.02, 0.1), (-0.04, -0.08), 0.025, c(0x35313f));
        for (dx, dy) in [(0.2, -0.1), (-0.22, 0.1), (0.1, -0.24)] { q.e(dx, dy, 0.04, 0.04, 0.0, c(0x4a4658)) }
    }
    fn vent(&self, x: f32, y: f32, t: f32) {
        let q = self.loc(x, y);
        q.e(0.0, 0.3, 0.42, 0.15, 0.0, rgb(0x20101a));
        q.e(0.0, 0.3, 0.33, 0.1, 0.0, rgb(0xc8300c));
        q.e(0.0, 0.3, 0.22, 0.06, 0.0, rgb(0xffb040));
        for k in 0..3 {
            let f = (t * 0.9 + k as f32 * 0.33).fract();
            q.e((k as f32 * 2.1 + t).sin() * 0.14, 0.26 - f * 0.5, 0.05 * (1.0 - f), 0.07 * (1.0 - f), 0.0, al(rgb(0xff8030), 1.0 - f));
        }
    }
    fn lift(&self, s: &Sim) {
        let q = self.loc(LIFT.0 as f32, LIFT.1 as f32);
        let c = if s.left == 0 { rgb(0x70ffa8) } else { rgb(0x9aa4b4) };
        let up = if let Phase::Won(t) = s.phase { (t - 0.7).max(0.0).powi(2) * 2.0 } else { 0.0 };
        let top = q.p(0.0, -0.5);
        draw_line(top.x, 0.0, top.x, top.y, self.c * 0.05, rgb(0x2a3040));
        for k in [-0.4, 0.4] { q.l((k, -0.44 - up), (k, 0.46 - up), 0.06, c) }
        for k in [-0.44, 0.46] { q.l((-0.43, k - up), (0.43, k - up), 0.08, c) }
        if s.left == 0 {
            let b = (s.t * 4.0).sin() * 0.06;
            q.t((-0.14, -0.1 + b), (0.14, -0.1 + b), (0.0, -0.3 + b), c);
        }
    }
    /// Per cell: red is the water level, green says wet, blue says open.
    fn water(&mut self, s: &Sim) {
        let k = 1.0 - (-self.dt * 12.0).exp();
        for i in 0..N { self.wl[i] += (s.water[i] as f32 / FULL as f32 - self.wl[i]) * k }
        for y in 0..H { for x in 0..W {
            let (open, v) = (s.open(x, y), self.wl[id(x, y)]);
            self.wimg.set_pixel(x as u32, y as u32, Color::new(if open { v } else { 0.0 }, (open && v > 0.1) as u8 as f32, open as u8 as f32, 1.0));
        } }
        self.wtex.update(&self.wimg);
        self.mat.set_texture("Water", self.wtex.clone());
    }
    fn power(&self, x: f32, y: f32, k: Power) {
        let q = self.loc(x, y);
        q.e(0.0, 0.0, 0.36, 0.36, 0.0, rgb(0x10182a));
        match k {
            Power::Swift => {
                q.e(0.0, 0.0, 0.32, 0.32, 0.0, rgb(0xc8f02c));
                for d in [-0.14, 0.04] { q.l((d, -0.15), (d + 0.13, 0.0), 0.07, rgb(0x2a3a08)); q.l((d + 0.13, 0.0), (d, 0.15), 0.07, rgb(0x2a3a08)) }
            }
            Power::Shield => {
                q.e(0.0, 0.0, 0.32, 0.32, 0.0, rgb(0xb48cff));
                q.t((-0.16, -0.16), (0.16, -0.16), (0.0, 0.2), rgb(0x2c1a5a));
            }
            Power::Rain => {
                q.e(0.0, 0.0, 0.32, 0.32, 0.0, rgb(0x54c8ff));
                q.e(0.0, 0.06, 0.12, 0.12, 0.0, rgb(0x0c3a6a));
                q.t((-0.11, 0.03), (0.11, 0.03), (0.0, -0.2), rgb(0x0c3a6a));
            }
        }
    }
    fn enemy(&self, e: &Enemy, t: f32, me: (f32, f32)) {
        let (x, y) = e.m.pos();
        let grow = (e.age / 0.9).min(1.0);
        let mut q = self.loc(x, y + (1.0 - grow) * 0.3);
        q.s *= grow.max(0.05);
        let ice = e.frozen > 0.0;
        if ice && e.frozen < 1.2 { q.x += (t * 60.0).sin() * 0.03 * self.c }
        let t = if ice { e.age - 4.5 + e.frozen } else { t };
        let c = |h: u32| if ice { mix(rgb(h), rgb(0x9fe4ff), 0.78) } else { rgb(h) };
        let look = vec2(me.0 - x, me.1 - y).normalize_or_zero() * 0.035;
        match e.kind {
            Kind::Spark => {
                // A walking tongue of flame on two stick legs.
                let step = (t * 14.0).sin() * 0.08;
                for k in [-1.0, 1.0] { q.l((k * 0.1, 0.2), (k * 0.13, 0.42 + step * k), 0.05, c(0x7a1c0a)) }
                for (s, h) in [(1.0, 0xd8320e), (0.78, 0xff7a18), (0.5, 0xffd050)] {
                    q.e(0.0, 0.1, 0.27 * s, 0.24 * s, 0.0, c(h));
                    for (k, dx) in [(0.0f32, 0.0f32), (1.0, -0.15), (2.0, 0.15)] {
                        let top = -0.42 * s + 0.1 * dx.abs() * 8.0 * s + (t * 11.0 + k * 2.0).sin() * 0.06;
                        q.t(((dx - 0.12) * s, 0.06), ((dx + 0.12) * s, 0.06), (dx * s + (t * 7.0 + k).sin() * 0.05, top), c(h));
                    }
                }
                q.e(look.x, 0.1 + look.y, 0.15, 0.11, 0.0, c(0x2a0a0a));
                for k in [-1.0, 1.0] { q.e(k * 0.07 + look.x, 0.09 + look.y, 0.035, 0.05, 0.0, WHITE) }
            }
            Kind::Borer => {
                // A coal beetle: cracked shell, hot seams, two mandibles.
                let d = e.m.d;
                if d == 1 { q.fx = -1.0 } else if d == 2 { q.a = -1.57 } else if d == 3 { q.a = 1.57 }
                for k in 0..3 { for sd in [-1.0, 1.0] {
                    let w = (t * 16.0 + k as f32 * 2.0 + sd).sin() * 0.05;
                    q.l((-0.18 + k as f32 * 0.15, sd * 0.15), (-0.22 + k as f32 * 0.17 + w, sd * 0.4), 0.045, c(0x1a141c));
                } }
                let j = (t * 18.0).sin().abs() * 0.07;
                for sd in [-1.0, 1.0] { q.t((0.24, sd * 0.06), (0.26, sd * 0.2), (0.48, sd * (0.05 + j)), c(0xd8d0d0)) }
                q.e(0.0, 0.0, 0.35, 0.28, 0.0, c(0xff4a20));
                q.e(-0.1, -0.14, 0.2, 0.12, -10.0, c(0x2c2430));
                q.e(-0.1, 0.14, 0.2, 0.12, 10.0, c(0x2c2430));
                q.e(0.2, 0.0, 0.13, 0.17, 0.0, c(0x3c303c));
                for sd in [-1.0, 1.0] { q.e(0.25, sd * 0.08, 0.04, 0.04, 0.0, c(0xffe060)) }
            }
            Kind::Wisp => {
                // A coil of steam with a hollow face.
                for k in (0..6).rev() {
                    let f = k as f32;
                    q.e((t * 4.0 - f * 0.8).sin() * 0.05 * f, -0.12 + f * 0.1, 0.27 - f * 0.035, 0.24 - f * 0.032, 0.0, al(mix(c(0xf0f4ff), c(0x7a8cd8), f / 6.0), 0.85));
                }
                for k in [-1.0, 1.0] { q.e(k * 0.1 + look.x, -0.14 + look.y, 0.05, 0.075, 0.0, rgb(0x20284a)) }
                q.e(look.x, 0.02 + look.y, 0.04, 0.05 + 0.02 * (t * 5.0).sin(), 0.0, rgb(0x20284a));
            }
        }
        if ice {
            q.a = 0.0;
            for k in 0..6 {
                let (a, b) = (k as f32 * 1.047, (k + 1) as f32 * 1.047);
                q.t((a.cos() * 0.46, a.sin() * 0.46), (b.cos() * 0.46, b.sin() * 0.46), (0.0, 0.0), al(rgb(0xc8f2ff), 0.14 + 0.05 * k as f32));
            }
            q.l((-0.25, -0.2), (-0.08, -0.37), 0.05, al(WHITE, 0.9));
        }
    }
    fn mole(&mut self, s: &Sim, t: f32) {
        let (x, y) = s.me.pos();
        let up = if let Phase::Won(k) = s.phase { (k - 0.7).max(0.0).powi(2) * 2.0 } else { 0.0 };
        let mut q = self.loc(x, y - up);
        q.s *= 1.18;
        match s.face { 1 => q.fx = -1.0, 2 => q.a = -1.45, 3 => q.a = 1.45, _ => {} }
        if s.moving { q.y += (t * 22.0).sin().abs() * -0.04 * self.c }
        let w = if s.moving { (t * 24.0).sin() } else { 0.0 };
        let (fur, dark, pink) = (rgb(0x7d74a6), rgb(0x191628), rgb(0xff9ab0));
        if s.shield { let p = q.p(0.0, 0.0); draw_circle_lines(p.x, p.y, self.c * (0.5 + 0.02 * (t * 6.0).sin()), 3.0, rgb(0xb48cff)) }
        if s.swift > 0.0 { for k in 0..3 { let f = k as f32 * 0.14; q.l((-0.45 - f * 0.4, -0.15 + f), (-0.62 - f * 0.4, -0.15 + f), 0.035, al(rgb(0xc8f02c), 0.8)) } }
        // Tail, back foot, body
        q.l((-0.32, 0.1), (-0.47, 0.02 + 0.04 * w), 0.06, pink);
        q.e(-0.2 - 0.06 * w, 0.3, 0.11, 0.06, 0.0, pink);
        q.e(0.16 + 0.06 * w, 0.3, 0.1, 0.06, 0.0, pink);
        q.e(-0.04, 0.04, 0.37, 0.29, 0.0, dark);
        q.e(-0.04, 0.03, 0.34, 0.26, 0.0, fur);
        q.e(0.0, 0.14, 0.22, 0.13, 0.0, rgb(0xb3acd0));
        // Striped neckerchief
        q.e(0.1, 0.1, 0.09, 0.22, 15.0, rgb(0x14b8a0));
        q.e(0.1, 0.1, 0.035, 0.21, 15.0, rgb(0xf4fffa));
        // Head and star-shaped pink snout
        q.e(0.2, 0.0, 0.22, 0.2, 0.0, fur);
        q.e(0.36, 0.05, 0.12, 0.09, 8.0, rgb(0xb3acd0));
        for k in 0..5 { let a = k as f32 * 1.257 + (t * 3.0).sin() * 0.15; q.e(0.46 + a.cos() * 0.04, 0.05 + a.sin() * 0.05, 0.035, 0.035, 0.0, pink) }
        q.e(0.46, 0.05, 0.03, 0.03, 0.0, rgb(0xd85878));
        let blink = (t * 0.9).fract() < 0.04;
        q.e(0.24, -0.02, 0.05, if blink { 0.01 } else { 0.055 }, 0.0, WHITE);
        if !blink { q.e(0.26, -0.015, 0.028, 0.034, 0.0, rgb(0x101018)) }
        // Digging paw
        let d = if s.moving { w * 0.12 } else { 0.0 };
        q.e(0.22 + d, 0.22, 0.12, 0.085, -20.0, pink);
        for k in 0..3 { let f = k as f32 * 0.055; q.t((0.28 + d, 0.15 + f), (0.28 + d, 0.2 + f), (0.4 + d, 0.17 + f), rgb(0xfff2e8)) }
        // Knitted lamp band: a lime ring with a lamp
        q.l((0.05, -0.17), (0.31, -0.15), 0.1, rgb(0xb8e020));
        q.l((0.05, -0.15), (0.31, -0.13), 0.03, rgb(0x6c8a10));
        q.e(0.3, -0.17, 0.075, 0.085, 0.0, rgb(0x2a3040));
        q.e(0.33, -0.17, 0.05, 0.065, 0.0, if s.charge >= 1.0 { rgb(0xfff8d0) } else { rgb(0xa08840) });
    }
}
