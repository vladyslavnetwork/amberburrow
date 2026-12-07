mod audio;
mod draw;
mod i18n;
mod save;
mod sim;

use audio::Audio;
use draw::*;
use i18n::*;
use macroquad::audio::*;
use macroquad::prelude::*;
use save::Save;
use sim::*;

const STEP: f32 = 1.0 / 120.0;

fn conf() -> Conf {
    let mut c = Conf { window_title: "Amberburrow".into(), window_width: 1280, window_height: 720, high_dpi: true, sample_count: 4, ..Default::default() };
    c.platform.linux_wm_class = "amberburrow";
    c.platform.linux_backend = miniquad::conf::LinuxBackend::X11WithWaylandFallback;
    c
}

#[derive(Clone, Copy, PartialEq)]
enum Scr { Title, How, Set, Game, Pause, Over }

struct App {
    scr: Scr, sel: usize, from: Scr, sim: Sim, v: View, a: Audio, sv: Save, keys: Vec<usize>, acc: f32, flash: bool,
    start: i32, daily: bool, banner: f32, lift_t: f32, newbest: bool, dig_t: f32, demo: bool, note: (f32, usize), quit: bool, mouse: Vec2,
}

fn today() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs() / 86400).unwrap_or(0) }

impl App {
    fn load(&mut self, s: Sim) {
        self.sim = s;
        self.v.reset(&self.sim);
        self.acc = 0.0;
        self.banner = 2.0;
        self.lift_t = 0.0;
    }
    fn attract(&mut self) { let d = rand::gen_range(1, 13); self.load(Sim::new(rand::gen_range(1, 9999), d)); self.sim.lives = 99 }
    fn go(&mut self, s: Scr) { self.scr = s; self.sel = 0; self.keys.clear(); }
    fn begin(&mut self, daily: bool) {
        self.daily = daily;
        let s = if daily { Sim::new(0xDA11 + today(), 1) } else { Sim::new(1, self.start) };
        self.load(s);
        self.go(Scr::Game);
    }
    fn title(&mut self) { self.attract(); self.go(Scr::Title) }

    fn finish(&mut self) {
        let n = self.sim.score;
        self.newbest = false;
        if self.daily {
            if self.sv.day != today() { self.sv.day = today(); self.sv.day_best = 0 }
            if n > self.sv.day_best { self.sv.day_best = n; self.newbest = true }
        } else if n > self.sv.best { self.sv.best = n; self.newbest = true }
        self.sv.store();
    }

    fn volume(&mut self) {
        set_sound_volume(&self.a.music, self.sv.music as f32 * 0.07);
        self.a.sfx = self.sv.sfx as f32 * 0.09;
    }

    /// Last pressed direction that is still held wins.
    fn direction(&mut self) -> Option<usize> {
        const K: [[KeyCode; 2]; 4] = [[KeyCode::Right, KeyCode::D], [KeyCode::Left, KeyCode::A], [KeyCode::Up, KeyCode::W], [KeyCode::Down, KeyCode::S]];
        for d in 0..4 {
            if K[d].iter().any(|k| is_key_pressed(*k)) { self.keys.retain(|x| *x != d); self.keys.push(d) }
        }
        self.keys.retain(|d| K[*d].iter().any(|k| is_key_down(*k)));
        self.keys.last().copied()
    }

    fn advance(&mut self, dt: f32, auto: bool) {
        let mut want = if auto { None } else { self.direction() };
        if !auto && is_key_pressed(KeyCode::Space) { self.flash = true }
        self.acc += dt;
        while self.acc >= STEP {
            self.acc -= STEP;
            let mut fl = std::mem::take(&mut self.flash);
            if auto { (want, fl) = self.sim.autopilot() }
            self.sim.step(STEP, want, fl);
        }
        self.events(auto);
        self.banner -= dt;
        self.lift_t -= dt;
        self.dig_t -= dt;
        self.note.0 -= dt;
        if let Phase::Won(t) = self.sim.phase {
            if t > 2.0 {
                self.sim.next_depth();
                self.v.reset(&self.sim);
                self.banner = 2.0;
                if !auto && !self.daily { self.sv.reached = self.sv.reached.max(self.sim.depth); self.sv.store() }
            }
        }
        if self.sim.phase == Phase::Over {
            if auto { self.attract() } else { self.finish(); self.go(Scr::Over) }
        }
    }

    fn events(&mut self, mute: bool) {
        let ev = std::mem::take(&mut self.sim.ev);
        let a = &self.a;
        let v = &mut self.v;
        let p = pal(self.sim.depth);
        let mut opened = false;
        let play = |s: &Sound| if !mute { a.play(s) };
        for e in ev {
            match e {
                Ev::Opened => opened = true,
                Ev::Dig(x, y) => {
                    v.burst(x, y, 7, rgb(p.b), 2.0, 6.0, false);
                    if self.dig_t <= 0.0 { play(&a.dig); self.dig_t = 0.12 }
                }
                Ev::Amber(x, y, pts, n) => {
                    v.burst(x, y, 10, rgb(0xffa830), 2.5, 2.0, true);
                    v.pop(x, y, if n > 1 { format!("{pts}  x{n}") } else { pts.to_string() }, rgb(0xffd060));
                    play(&a.amber[(n as usize - 1).min(7)]);
                }
                Ev::Flash => { v.hit = 0.5; play(&a.flash) }
                Ev::NoFlash => play(&a.no),
                Ev::Frozen(x, y) => v.burst(x, y, 14, rgb(0xa0e4ff), 2.5, 0.0, true),
                Ev::Killed(x, y, k, how, pts) => {
                    v.pop(x, y, pts.to_string(), rgb(0xffffff));
                    match how {
                        How::Shattered => { v.burst(x, y, 26, rgb(0xc8f2ff), 4.5, 7.0, false); play(&a.glass) }
                        How::Drowned => { v.burst(x, y, 22, rgb(0xd8e8f4), 1.6, -4.0, true); play(&a.hiss) }
                        How::Crushed => { v.burst(x, y, 22, rgb(if k == Kind::Wisp { 0xc0d0ff } else { 0xff7020 }), 4.0, 5.0, true); v.shake = v.shake.max(0.35) }
                    }
                }
                Ev::Wobble => play(&a.wobble),
                Ev::Land(x, y) => { v.burst(x, y + 0.35, 12, rgb(p.rim), 2.5, 3.0, false); v.shake = v.shake.max(0.3); play(&a.land) }
                Ev::Crumble(x, y) => { v.burst(x, y, 30, rgb(0x777287), 3.0, 7.0, false); play(&a.land) }
                Ev::Died(x, y) => { v.burst(x, y, 34, rgb(0xb3acd0), 4.0, 6.0, false); v.burst(x, y, 12, rgb(0xfff0b0), 3.0, 0.0, true); v.shake = 0.7; play(&a.die) }
                Ev::ShieldLost => { v.shake = 0.3; play(&a.glass) }
                Ev::Spawn(x, y) => { v.burst(x, y, 16, rgb(0xff6020), 2.0, -3.0, true); play(&a.spawn) }
                Ev::LiftOpen => { self.lift_t = 3.0; play(&a.lift) }
                Ev::Win => play(&a.win),
                Ev::GotPower(k) => { self.note = (2.0, k as usize); play(&a.power) }
                Ev::PowerUp => play(&a.ui),
                Ev::ExtraLife => { let (x, y) = self.sim.me.pos(); v.pop(x, y - 0.4, "+1".into(), rgb(0xff9ab0)); play(&a.power) }
                Ev::Splash(x, y) => if rand::gen_range(0, 4) == 0 { v.burst(x, y + 0.2, 4, rgb(0x80d8ff), 1.5, 5.0, false); play(&a.splash) },
            }
        }
        if opened { self.v.join(&self.sim) }
    }

    // ---- interface ---------------------------------------------------------
    fn hud(&self) {
        let (sw, sh, l, s) = (screen_width(), screen_height(), self.sv.lang, &self.sim);
        let h = sh * 0.075;
        let ui = rgb(pal(s.depth).ui);
        draw_rectangle(0.0, 0.0, sw, h, Color::new(0.02, 0.025, 0.06, 0.92));
        draw_rectangle(0.0, h - 2.0, sw * (1.0 - s.left as f32 / s.total.max(1) as f32), 3.0, rgb(0xffa830));
        let y = h * 0.66;
        let z = h * 0.4;
        let mut x = sw * 0.025;
        x += self.v.put(&format!("{:06}", s.score), x, y, z, true, 0.0, WHITE) + z;
        let best = if self.daily { if self.sv.day == today() { self.sv.day_best } else { 0 } } else { self.sv.best };
        self.v.put(&format!("{} {}", BEST[l], best.max(s.score)), x, y, z * 0.75, false, 0.0, al(WHITE, 0.6));
        let label = if self.daily { format!("{} · {} {}", DAILY[l], DEPTH[l], s.depth) } else { format!("{} {}", DEPTH[l], s.depth) };
        self.v.put(&label, sw * 0.5, y, z * 0.9, true, 0.5, ui);
        // Lives on the right, then the lamp charge.
        for k in 0..s.lives.min(6) {
            let x = sw * 0.975 - z * 0.5 - k as f32 * z * 1.15;
            draw_circle(x, h * 0.5, z * 0.45, rgb(0xb3acd0));
            draw_circle(x, h * 0.5 + z * 0.1, z * 0.17, rgb(0xff9ab0));
            draw_rectangle(x - z * 0.36, h * 0.5 - z * 0.34, z * 0.72, z * 0.2, rgb(0xb8e020));
        }
        let (bw, bx) = (sw * 0.09, sw * 0.7);
        self.v.put(LAMP[l], bx - z * 0.4, y, z * 0.75, false, 1.0, al(WHITE, 0.7));
        View::panel(bx, h * 0.38, bw, h * 0.24, h * 0.12, al(WHITE, 0.14));
        let c = if s.charge >= 1.0 { rgb(0xbfe8ff) } else { rgb(0x5a7a98) };
        View::panel(bx, h * 0.38, (bw * s.charge).max(h * 0.24), h * 0.24, h * 0.12, c);
    }

    fn big(&self, s: &str, y: f32, size: f32, c: Color) {
        let x = screen_width() / 2.0;
        let d = size * 0.06;
        self.v.put(s, x + d, y + d, size, true, 0.5, al(BLACK, c.a * 0.7));
        self.v.put(s, x, y, size, true, 0.5, c);
    }

    /// A list of choices. Returns (chosen row, left/right step).
    fn menu(&mut self, items: &[String], x: f32, y: f32, align: f32, z: f32) -> (Option<usize>, i32) {
        let n = items.len();
        let was = self.sel;
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) { self.sel = (self.sel + 1) % n }
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) { self.sel = (self.sel + n - 1) % n }
        self.sel = self.sel.min(n - 1);
        let m = Vec2::from(mouse_position());
        let moved = m != self.mouse;
        self.mouse = m;
        let mut click = None;
        let ui = rgb(pal(self.sim.depth).ui);
        for (i, s) in items.iter().enumerate() {
            let ty = y + i as f32 * z * 1.75;
            let w = measure_text(s, Some(&self.v.head), z as u16, 1.0).width;
            let r = Rect::new(x - w * align - z, ty - z * 1.15, w + 2.0 * z, z * 1.65);
            if r.contains(m) {
                if moved { self.sel = i }
                if is_mouse_button_pressed(MouseButton::Left) { self.sel = i; click = Some(i) }
            }
            if i == self.sel { View::panel(r.x, r.y, r.w, r.h, z * 0.3, ui) }
            self.v.put(s, x, ty, z, true, align, if i == self.sel { rgb(0x0a0d20) } else { WHITE });
        }
        if was != self.sel { self.a.play(&self.a.ui) }
        if is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter) || is_key_pressed(KeyCode::Space) { click = Some(self.sel) }
        let step = (is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D)) as i32 - (is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A)) as i32;
        if click.is_some() || step != 0 { self.a.play(&self.a.ui) }
        (click, step)
    }

    fn shade(&self, a: f32) { draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.015, 0.02, 0.06, a)) }

    fn ui(&mut self) {
        let (sw, sh, l) = (screen_width(), screen_height(), self.sv.lang);
        let z = sh * 0.034;
        match self.scr {
            Scr::Title => {
                // Dark on the left, the demo stays visible on the right.
                for k in 0..320 { draw_rectangle((sw * k as f32 / 320.0).floor(), 0.0, (sw * (k + 1) as f32 / 320.0).floor() - (sw * k as f32 / 320.0).floor(), sh, Color::new(0.015, 0.02, 0.06, 0.96 * (1.0 - (k as f32 / 320.0 - 0.28).max(0.0) * 1.6).clamp(0.12, 1.0))) }
                self.v.put("Amber", sw * 0.06, sh * 0.21, sh * 0.105, true, 0.0, rgb(0xffb030));
                self.v.put("burrow", sw * 0.06, sh * 0.32, sh * 0.105, true, 0.0, WHITE);
                let depths = self.sv.reached > 3;
                let play = if depths { format!("{}  < {} {} >", PLAY[l], DEPTH[l], self.start) } else { PLAY[l].into() };
                let items = [play, DAILY[l].into(), HOWTO[l].into(), SETTINGS[l].into(), QUIT[l].into()];
                let (c, st) = self.menu(&items, sw * 0.06 + z, sh * 0.47, 0.0, z);
                if st != 0 && self.sel == 0 && depths {
                    let top = 1 + (self.sv.reached - 1) / 3 * 3;
                    self.start = (self.start + 3 * st).clamp(1, top);
                }
                match c {
                    Some(0) => self.begin(false),
                    Some(1) => self.begin(true),
                    Some(2) => { self.from = Scr::Title; self.go(Scr::How) }
                    Some(3) => { self.from = Scr::Title; self.go(Scr::Set) }
                    Some(4) => self.quit = true,
                    _ => {}
                }
                let d = if self.sv.day == today() { self.sv.day_best } else { 0 };
                self.v.put(&format!("{} {}     {} {}", BEST[l], self.sv.best, DAILY[l], d), sw * 0.06, sh * 0.93, z * 0.8, false, 0.0, al(WHITE, 0.65));
            }
            Scr::How => {
                self.shade(0.9);
                self.big(HOWTO[l], sh * 0.16, sh * 0.06, WHITE);
                for (i, s) in [H1[l], H2[l], H3[l], H4[l], H5[l], H6[l]].iter().enumerate() {
                    let y = sh * (0.3 + 0.085 * i as f32);
                    draw_poly(sw * 0.14, y - z * 0.28, 6, z * 0.4, 30.0, rgb(0xffa830));
                    // Long lines shrink rather than run off the screen.
                    let w = measure_text(s, Some(&self.v.text), (z * 0.95) as u16, 1.0).width;
                    let k = (sw * 0.72 / w).min(1.0);
                    self.v.put(s, sw * 0.165, y, (z * 0.95 * k).floor(), false, 0.0, WHITE);
                }
                let (c, _) = self.menu(&[BACK[l].to_string()], sw / 2.0, sh * 0.9, 0.5, z);
                if c.is_some() || is_key_pressed(KeyCode::Escape) { let f = self.from; self.go(f) }
            }
            Scr::Set => {
                self.shade(0.88);
                self.big(SETTINGS[l], sh * 0.18, sh * 0.06, WHITE);
                let yn = |b: bool| if b { ON[l] } else { OFF[l] };
                let bar = |n: i32| "|".repeat(n as usize) + &".".repeat(10 - n as usize);
                let items = [
                    format!("{}:  < {} >", LANG[l], NAMES[l]), format!("{}:  < {} >", MUSIC[l], bar(self.sv.music)),
                    format!("{}:  < {} >", SOUND[l], bar(self.sv.sfx)), format!("{}:  {}", FULLSCR[l], yn(self.sv.full)),
                    format!("{}:  {}", SHAKE[l], yn(self.sv.shake)), BACK[l].to_string(),
                ];
                let (c, st) = self.menu(&items, sw / 2.0, sh * 0.33, 0.5, z);
                let st = if st == 0 && c.is_some() { 1 } else { st };
                if st != 0 {
                    match self.sel {
                        0 => self.sv.lang = (l as i32 + st).rem_euclid(6) as usize,
                        1 => self.sv.music = (self.sv.music + st).clamp(0, 10),
                        2 => self.sv.sfx = (self.sv.sfx + st).clamp(0, 10),
                        3 => { self.sv.full = !self.sv.full; set_fullscreen(self.sv.full) }
                        4 => self.sv.shake = !self.sv.shake,
                        _ => {}
                    }
                    self.volume();
                }
                if (c.is_some() && self.sel == 5) || is_key_pressed(KeyCode::Escape) { self.sv.store(); let f = self.from; self.go(f) }
            }
            Scr::Pause => {
                self.shade(0.72);
                self.big(PAUSE[l], sh * 0.28, sh * 0.08, WHITE);
                let esc = is_key_pressed(KeyCode::Escape);
                let (c, _) = self.menu(&[RESUME[l].into(), HOWTO[l].into(), SETTINGS[l].into(), TOMENU[l].into()], sw / 2.0, sh * 0.45, 0.5, z);
                match c {
                    Some(0) => self.go(Scr::Game),
                    Some(1) => { self.from = Scr::Pause; self.go(Scr::How) }
                    Some(2) => { self.from = Scr::Pause; self.go(Scr::Set) }
                    Some(3) => { self.finish(); self.title() }
                    _ => if esc { self.go(Scr::Game) }
                }
            }
            Scr::Over => {
                self.shade(0.78);
                self.big(OVER[l], sh * 0.28, sh * 0.075, WHITE);
                self.big(&self.sim.score.to_string(), sh * 0.43, sh * 0.11, rgb(0xffb030));
                if self.newbest { self.big(NEWBEST[l], sh * 0.51, sh * 0.035, rgb(0xb8e020)) }
                let (c, _) = self.menu(&[AGAIN[l].into(), TOMENU[l].into()], sw / 2.0, sh * 0.63, 0.5, z);
                match c { Some(0) => { let d = self.daily; self.begin(d) } Some(1) => self.title(), _ => {} }
            }
            Scr::Game => {
                if let Phase::Won(_) = self.sim.phase {
                    self.big(CLEAR[l], sh * 0.48, sh * 0.07, rgb(0xffc040));
                    self.big(&format!("+{}", 500 + 100 * self.sim.depth), sh * 0.57, sh * 0.05, WHITE);
                } else if self.banner > 0.0 {
                    self.big(&format!("{} {}", DEPTH[l], self.sim.depth), sh * 0.5, sh * 0.09, al(WHITE, self.banner.min(1.0)));
                } else if self.lift_t > 0.0 {
                    self.big(TOLIFT[l], sh * 0.5, sh * 0.06, al(rgb(0x80ffb0), self.lift_t.min(1.0)));
                }
                if self.note.0 > 0.0 { self.big([P1[l], P2[l], P3[l]][self.note.1], sh * 0.92, sh * 0.04, al(WHITE, self.note.0.min(1.0))) }
            }
        }
    }
}

#[macroquad::main(conf)]
async fn main() {
    // `--demo N` plays depth N by itself (used for screenshots).
    let args: Vec<String> = std::env::args().collect();
    let demo = args.iter().position(|a| a == "--demo").and_then(|i| args.get(i + 1)).and_then(|v| v.parse::<i32>().ok());
    rand::srand(miniquad::date::now() as u64);
    prevent_quit();
    let sv = Save::load();
    let mut app = App {
        scr: Scr::Title, sel: 0, from: Scr::Title, sim: Sim::new(1, 1), v: View::new(), a: Audio::new().await, sv, keys: vec![], acc: 0.0, flash: false,
        start: 1, daily: false, banner: 0.0, lift_t: 0.0, newbest: false, dig_t: 0.0, demo: false, note: (0.0, 0), quit: false, mouse: Vec2::ZERO,
    };
    play_sound(&app.a.music, PlaySoundParams { looped: true, volume: 0.0 });
    app.volume();
    if app.sv.full { set_fullscreen(true) }
    app.title();
    if let Some(d) = demo { app.demo = true; app.load(Sim::new(1, d)); app.go(Scr::Game) }

    loop {
        let dt = get_frame_time().min(0.05);
        app.v.dt = dt;
        if is_quit_requested() { app.quit = true }
        if is_key_pressed(KeyCode::F11) || (is_key_pressed(KeyCode::Enter) && is_key_down(KeyCode::LeftAlt)) {
            app.sv.full = !app.sv.full;
            set_fullscreen(app.sv.full);
            app.sv.store();
        }
        match app.scr {
            Scr::Title => app.advance(dt, true),
            Scr::How | Scr::Set if app.from == Scr::Title => app.advance(dt, true),
            Scr::Game => {
                let auto = app.demo;
                app.advance(dt, auto);
                if app.scr == Scr::Game && (is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::P)) { app.go(Scr::Pause); app.paint(false); next_frame().await; continue }
            }
            _ => app.v.dt = 0.0,
        }
        app.paint(true);
        if app.quit { break }
        next_frame().await;
    }
    app.sv.store();
    std::process::exit(0);
}

impl App {
    fn paint(&mut self, with_ui: bool) {
        clear_background(BLACK);
        let shake = self.sv.shake;
        self.v.scene(&self.sim, shake);
        if matches!(self.scr, Scr::Game | Scr::Pause | Scr::Over) { self.hud() }
        if with_ui { self.ui() }
    }
}
