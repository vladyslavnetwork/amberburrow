//! Every sound is synthesised at start-up; the game ships no recordings.
use crate::sim::Rng;
use macroquad::audio::*;
use std::f32::consts::TAU;
const SR: f32 = 22050.0;

fn wav(v: &[f32]) -> Vec<u8> {
    let n = v.len() as u32 * 2;
    let mut o = Vec::with_capacity(44 + n as usize);
    o.extend(b"RIFF"); o.extend((36 + n).to_le_bytes()); o.extend(b"WAVEfmt ");
    o.extend(16u32.to_le_bytes()); o.extend(1u16.to_le_bytes()); o.extend(1u16.to_le_bytes());
    o.extend((SR as u32).to_le_bytes()); o.extend((SR as u32 * 2).to_le_bytes());
    o.extend(2u16.to_le_bytes()); o.extend(16u16.to_le_bytes());
    o.extend(b"data"); o.extend(n.to_le_bytes());
    for s in v { o.extend(((s.tanh() * 32000.0) as i16).to_le_bytes()) }
    o
}
fn hz(midi: f32) -> f32 { 440.0 * 2f32.powf((midi - 69.0) / 12.0) }
/// Tone gliding from f0 to f1; `h` mixes in overtones.
fn tone(v: &mut Vec<f32>, at: f32, len: f32, f0: f32, f1: f32, amp: f32, h: f32, wrap: bool) {
    let (s, n) = ((at * SR) as usize, (len * SR) as usize);
    if !wrap && v.len() < s + n { v.resize(s + n, 0.0) }
    let (mut ph, total) = (0.0f32, v.len());
    for i in 0..n {
        let k = i as f32 / n as f32;
        ph = (ph + (f0 + (f1 - f0) * k) / SR).fract();
        let w = (ph * TAU).sin() + h * (ph * TAU * 2.0).sin() * 0.6 + h * (ph * TAU * 4.0).sin() * 0.3 * (1.0 - k);
        let env = (i as f32 / (0.004 * SR)).min(1.0) * (1.0 - k).powf(2.2);
        v[(s + i) % total] += w * env * amp;
    }
}
fn noise(v: &mut Vec<f32>, at: f32, len: f32, amp: f32, cut: f32, r: &mut Rng) {
    let (s, n) = ((at * SR) as usize, (len * SR) as usize);
    if v.len() < s + n { v.resize(s + n, 0.0) }
    let mut y = 0.0;
    for i in 0..n {
        let k = i as f32 / n as f32;
        y += (r.f() * 2.0 - 1.0 - y) * cut * (1.0 - 0.6 * k);
        v[s + i] += y * amp * (1.0 - k).powf(1.5) * (i as f32 / 60.0).min(1.0);
    }
}

fn music() -> Vec<f32> {
    // 16 bars at 96 bpm: a slow bass, a soft pad and a plucked line over D minor.
    let beat = 60.0 / 96.0;
    let mut v = vec![0.0; (64.0 * beat * SR) as usize];
    let chords: [[f32; 3]; 8] = [[50., 57., 65.], [46., 53., 62.], [53., 60., 69.], [48., 55., 64.],
        [50., 57., 65.], [43., 58., 62.], [46., 53., 62.], [45., 57., 64.]];
    let scale = [62., 65., 67., 69., 72., 74., 77.];
    let mut r = Rng(2027);
    let motif: Vec<i32> = (0..16).map(|_| if r.f() < 0.45 { -1 } else { r.int(0, 6) }).collect();
    for bar in 0..16 {
        let (c, t) = (chords[bar % 8], bar as f32 * 4.0 * beat);
        for n in c { tone(&mut v, t, 5.0 * beat, hz(n), hz(n), 0.05, 0.3, true) }
        for k in [0.0, 1.5, 3.0] { tone(&mut v, t + k * beat, 1.2 * beat, hz(c[0] - 12.0), hz(c[0] - 12.0), 0.16, 0.5, true) }
        for k in 0..8 {
            let m = motif[(k + bar * 8) % 16];
            if m < 0 || (bar % 4 == 3 && k > 5) { continue }
            let up = if bar >= 8 && k % 4 == 3 { 12.0 } else { 0.0 };
            let f = hz(scale[((m as usize) + bar / 4) % 7] + up);
            tone(&mut v, t + k as f32 * beat / 2.0, 0.9, f, f, 0.085, 0.8, true);
            tone(&mut v, t + (k as f32 + 1.5) * beat / 2.0, 0.7, f, f, 0.025, 0.4, true);
        }
    }
    v
}

pub struct Audio {
    pub music: Sound, pub amber: Vec<Sound>, pub dig: Sound, pub flash: Sound, pub no: Sound, pub glass: Sound, pub wobble: Sound,
    pub land: Sound, pub splash: Sound, pub hiss: Sound, pub die: Sound, pub lift: Sound, pub win: Sound, pub power: Sound, pub ui: Sound, pub spawn: Sound,
    pub sfx: f32,
}
async fn snd(f: impl FnOnce(&mut Vec<f32>, &mut Rng)) -> Sound {
    let mut v = vec![];
    f(&mut v, &mut Rng(9));
    load_sound_from_bytes(&wav(&v)).await.expect("sound")
}
impl Audio {
    pub async fn new() -> Audio {
        let mut amber = vec![];
        for n in [69., 72., 74., 76., 79., 81., 84., 88.] {
            amber.push(snd(|v, _| { tone(v, 0.0, 0.4, hz(n), hz(n), 0.3, 0.8, false); tone(v, 0.05, 0.35, hz(n + 12.), hz(n + 12.), 0.12, 0.3, false) }).await);
        }
        Audio {
            music: load_sound_from_bytes(&wav(&music())).await.expect("music"), amber,
            dig: snd(|v, r| noise(v, 0.0, 0.13, 0.5, 0.18, r)).await,
            flash: snd(|v, r| { tone(v, 0.0, 0.35, 1800., 500., 0.3, 0.4, false); noise(v, 0.0, 0.25, 0.25, 0.9, r) }).await,
            no: snd(|v, _| tone(v, 0.0, 0.1, 180., 150., 0.25, 0.9, false)).await,
            glass: snd(|v, r| { for n in [96., 99., 103., 91.] { let t = r.f() * 0.08; tone(v, t, 0.35, hz(n), hz(n), 0.16, 0.9, false) } noise(v, 0.0, 0.15, 0.3, 0.95, r) }).await,
            wobble: snd(|v, r| for k in 0..6 { noise(v, k as f32 * 0.1, 0.09, 0.8, 0.06, r) }).await,
            land: snd(|v, r| { tone(v, 0.0, 0.3, 95., 38., 0.8, 0.2, false); noise(v, 0.0, 0.25, 0.8, 0.12, r) }).await,
            splash: snd(|v, r| { noise(v, 0.0, 0.4, 0.28, 0.45, r); tone(v, 0.03, 0.12, 400., 900., 0.08, 0.0, false) }).await,
            hiss: snd(|v, r| noise(v, 0.0, 0.7, 0.35, 0.95, r)).await,
            die: snd(|v, r| { tone(v, 0.0, 0.9, 520., 70., 0.4, 0.7, false); noise(v, 0.0, 0.4, 0.4, 0.2, r) }).await,
            lift: snd(|v, _| for (i, n) in [62., 69., 74.].iter().enumerate() { tone(v, i as f32 * 0.13, 0.8, hz(*n), hz(*n), 0.28, 0.6, false) }).await,
            win: snd(|v, _| for (i, n) in [62., 65., 69., 72., 77., 81.].iter().enumerate() { tone(v, i as f32 * 0.1, 0.7, hz(*n), hz(*n), 0.25, 0.6, false) }).await,
            power: snd(|v, _| { tone(v, 0.0, 0.3, 400., 1200., 0.25, 0.5, false); tone(v, 0.12, 0.35, 600., 1600., 0.2, 0.3, false) }).await,
            ui: snd(|v, _| tone(v, 0.0, 0.08, 700., 620., 0.2, 0.3, false)).await,
            spawn: snd(|v, r| { tone(v, 0.0, 0.5, 90., 240., 0.25, 0.9, false); noise(v, 0.0, 0.4, 0.2, 0.3, r) }).await,
            sfx: 0.7,
        }
    }
    pub fn play(&self, s: &Sound) { if self.sfx > 0.0 { play_sound(s, PlaySoundParams { looped: false, volume: self.sfx }) } }
}
