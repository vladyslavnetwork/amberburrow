//! Game rules. No graphics, no sound: the whole module runs headless in tests.
use std::collections::VecDeque;

pub const W: i32 = 17;
pub const H: i32 = 11;
pub const N: usize = (W * H) as usize;
pub const LIFT: (i32, i32) = (8, 0);
pub const DIRS: [(i32, i32); 4] = [(1, 0), (-1, 0), (0, -1), (0, 1)];
/// A cell holds up to this many units of water.
pub const FULL: u8 = 8;
/// From this level on water puts out fire creatures and slows the mole.
pub const DEEP: u8 = 4;

pub struct Rng(pub u64);
impl Rng {
    pub fn next(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E3779B97F4A7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58476D1CE4E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D049BB133111EB);
        z ^ (z >> 31)
    }
    /// Inclusive range.
    pub fn int(&mut self, a: i32, b: i32) -> i32 { a + (self.next() % (b - a + 1) as u64) as i32 }
    pub fn f(&mut self) -> f32 { (self.next() >> 40) as f32 / (1u64 << 24) as f32 }
}

pub fn inside(x: i32, y: i32) -> bool { x >= 0 && y >= 0 && x < W && y < H }
pub fn id(x: i32, y: i32) -> usize { (y * W + x) as usize }
fn rev(d: usize) -> usize { d ^ 1 }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cell { Soil, Open, Rock }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind { Spark, Borer, Wisp }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Power { Swift, Shield, Rain }

/// Something that walks from cell to cell. `p` is progress towards the next cell.
#[derive(Clone, Copy)]
pub struct Mover { pub x: i32, pub y: i32, pub d: usize, pub p: f32 }
impl Mover {
    fn at(x: i32, y: i32) -> Self { Mover { x, y, d: 0, p: 0.0 } }
    pub fn pos(&self) -> (f32, f32) {
        let (dx, dy) = DIRS[self.d];
        (self.x as f32 + dx as f32 * self.p, self.y as f32 + dy as f32 * self.p)
    }
    fn target(&self) -> (i32, i32) { (self.x + DIRS[self.d].0, self.y + DIRS[self.d].1) }
    pub fn cell(&self) -> (i32, i32) { if self.p > 0.5 { self.target() } else { (self.x, self.y) } }
}

pub struct Enemy { pub m: Mover, pub kind: Kind, pub frozen: f32, pub age: f32, alive: bool }

#[derive(Clone, Copy, PartialEq)]
pub enum Rest { Still, Wobble(f32), Fall }
pub struct Boulder { pub x: i32, pub y: f32, pub off: f32, pub st: Rest }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Phase { Ready(f32), Play, Dying(f32), Over, Won(f32) }

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum How { Crushed, Drowned, Shattered }

pub enum Ev {
    Opened, Dig(f32, f32), Amber(f32, f32, u32, u32), Flash, NoFlash, Frozen(f32, f32),
    Killed(f32, f32, Kind, How, u32), Wobble, Land(f32, f32), Died(f32, f32), ShieldLost,
    Spawn(f32, f32), LiftOpen, Win, GotPower(Power), PowerUp, ExtraLife, Splash(f32, f32), Crumble(f32, f32),
}

pub struct Sim {
    pub cells: [Cell; N], pub amber: [bool; N], pub water: [u8; N],
    pub boulders: Vec<Boulder>, pub enemies: Vec<Enemy>, pub vents: Vec<(i32, i32)>,
    pub me: Mover, pub face: usize, pub moving: bool, pub pushing: bool,
    pub phase: Phase, pub score: u32, pub lives: i32, pub depth: i32, pub seed: u64,
    pub left: u32, pub total: u32, pub charge: f32, pub combo: u32, pub combo_t: f32,
    pub beam: f32, pub beam_len: i32, pub safe: f32, pub shield: bool, pub swift: f32,
    pub power: Option<(i32, i32, Power, f32)>, pub t: f32, pub ev: Vec<Ev>,
    power_t: f32, spawn_t: f32, water_t: f32, dry_t: f32, next_life: u32,
    dist_open: [i32; N], dist_dig: [i32; N], dist_t: f32, block_t: f32, rng: Rng,
}

impl Sim {
    pub fn new(seed: u64, depth: i32) -> Sim {
        let mut s = Sim {
            cells: [Cell::Soil; N], amber: [false; N], water: [0; N], boulders: vec![], enemies: vec![], vents: vec![],
            me: Mover::at(LIFT.0, LIFT.1), face: 3, moving: false, pushing: false,
            phase: Phase::Ready(1.6), score: 0, lives: 3, depth, seed,
            left: 0, total: 0, charge: 1.0, combo: 0, combo_t: 0.0, beam: 0.0, beam_len: 0, safe: 0.0,
            shield: false, swift: 0.0, power: None, t: 0.0, ev: vec![], power_t: 14.0, spawn_t: 2.5,
            water_t: 0.0, dry_t: 0.0, next_life: 10_000, dist_open: [-1; N], dist_dig: [-1; N], dist_t: 0.0, block_t: 0.0, rng: Rng(0),
        };
        s.build();
        s
    }

    pub fn next_depth(&mut self) {
        self.depth += 1;
        self.build();
    }

    fn carve(&mut self, a: (i32, i32), b: (i32, i32)) {
        let (mut x, mut y) = a;
        self.cells[id(x, y)] = Cell::Open;
        while (x, y) != b {
            if x != b.0 { x += (b.0 - x).signum() } else { y += (b.1 - y).signum() }
            self.cells[id(x, y)] = Cell::Open;
        }
    }

    fn free(&self, x: i32, y: i32) -> bool {
        inside(x, y) && self.cells[id(x, y)] == Cell::Soil && !self.amber[id(x, y)] && self.boulder_at(x, y).is_none()
    }

    /// Builds the level for `seed` and `depth`; the same pair always gives the same level.
    fn build(&mut self) {
        self.rng = Rng(self.seed.wrapping_mul(7919) ^ (self.depth as u64).wrapping_mul(0xA5A5_1357));
        let dp = self.depth;
        self.cells = [Cell::Soil; N];
        self.amber = [false; N];
        self.water = [0; N];
        self.boulders.clear();
        self.vents.clear();
        self.power = None;
        // Tunnels: from the lift down to one or two fire vents.
        let side = if self.rng.f() < 0.5 { 1 } else { -1 };
        for b in 0..(if dp >= 3 { 2 } else { 1 }) {
            let k = if b == 0 { side } else { -side };
            let y1 = self.rng.int(2, 4);
            let xa = 8 + k * self.rng.int(2, 6);
            let y2 = self.rng.int(5, 7);
            let xb = 8 + k * self.rng.int(1, 7);
            let y3 = self.rng.int(9, 10);
            let path = [LIFT, (8, y1), (xa, y1), (xa, y2), (xb, y2), (xb, y3)];
            for w in path.windows(2) { self.carve(w[0], w[1]) }
            self.vents.push((xb, y3));
        }
        // Underground lakes, in the upper half and sealed off by soil.
        let mut lakes = 1 + (dp.min(6) + 1) / 3;
        for _ in 0..300 {
            if lakes == 0 { break }
            let (x, y, n) = (self.rng.int(1, W - 4), self.rng.int(1, 6), self.rng.int(2, 3));
            let clear = (x - 1..=x + n).all(|i| (y - 1..=y + 1).all(|j| self.free(i, j) && self.water[id(i, j)] == 0));
            if clear {
                for i in x..x + n { self.cells[id(i, y)] = Cell::Open; self.water[id(i, y)] = FULL }
                lakes -= 1;
            }
        }
        // Bedrock, only ever as single blocks, so it can never wall anything in.
        let mut rocks = (dp - 1).clamp(0, 9);
        for _ in 0..300 {
            if rocks == 0 { break }
            let (x, y) = (self.rng.int(1, W - 2), self.rng.int(2, H - 2));
            let alone = (-1..=1).all(|i| (-1..=1).all(|j| self.cells[id(x + i, y + j)] != Cell::Rock));
            if alone && self.free(x, y) { self.cells[id(x, y)] = Cell::Rock; rocks -= 1 }
        }
        // Boulders, resting on soil and away from the lift.
        let mut n = 4 + dp.min(8) / 2;
        for _ in 0..300 {
            if n == 0 { break }
            let (x, y) = (self.rng.int(1, W - 2), self.rng.int(1, 7));
            if (x - LIFT.0).abs() > 1 && self.free(x, y) && self.free(x, y + 1) && self.boulder_at(x, y - 1).is_none() {
                self.boulders.push(Boulder { x, y: y as f32, off: 0.0, st: Rest::Still });
                n -= 1;
            }
        }
        // Amber veins.
        const VEINS: [&[(i32, i32)]; 6] = [
            &[(0, 0), (1, 0), (2, 0), (3, 0)], &[(0, 0), (1, 1), (2, 2), (3, 3)],
            &[(0, 0), (0, 1), (0, 2), (1, 2)], &[(1, 0), (0, 1), (2, 1), (1, 2)],
            &[(0, 0), (1, 0), (1, 1), (2, 1), (2, 2)], &[(0, 1), (1, 0), (2, 1), (3, 0), (4, 1)],
        ];
        let mut veins = 6 + dp.min(8) / 2;
        for _ in 0..600 {
            if veins == 0 { break }
            let v = VEINS[self.rng.int(0, 5) as usize];
            let flip = self.rng.f() < 0.5;
            let (x, y) = (self.rng.int(0, W - 1), self.rng.int(1, H - 2));
            let c: Vec<_> = v.iter().map(|&(a, b)| (x + if flip { -a } else { a }, y + b)).collect();
            if c.iter().all(|&(a, b)| self.free(a, b)) {
                for (a, b) in c { self.amber[id(a, b)] = true }
                veins -= 1;
            }
        }
        let d = self.distances(LIFT, true);
        for i in 0..N { if d[i] < 0 { self.amber[i] = false } }
        self.left = self.amber.iter().filter(|a| **a).count() as u32;
        self.total = self.left;
        self.charge = 1.0;
        self.power_t = 12.0;
        self.place();
        self.ev.push(Ev::Opened);
    }

    /// Puts the mole back into the lift and clears the creatures.
    fn place(&mut self) {
        self.me = Mover::at(LIFT.0, LIFT.1);
        self.face = 3;
        self.enemies.clear();
        self.spawn_t = 2.0;
        self.combo = 0;
        self.swift = 0.0;
        self.shield = false;
        self.safe = 2.5;
        self.dist_t = 0.0;
        self.phase = Phase::Ready(1.6);
    }

    pub fn open(&self, x: i32, y: i32) -> bool { inside(x, y) && self.cells[id(x, y)] == Cell::Open }
    fn boulder_at(&self, x: i32, y: i32) -> Option<usize> {
        self.boulders.iter().position(|b| b.x == x && (b.y.floor() as i32 == y || b.y.ceil() as i32 == y))
    }
    pub fn deep(&self, c: (i32, i32)) -> bool { inside(c.0, c.1) && self.water[id(c.0, c.1)] >= DEEP }

    fn dig(&mut self, x: i32, y: i32) {
        if inside(x, y) && self.cells[id(x, y)] == Cell::Soil {
            self.cells[id(x, y)] = Cell::Open;
            self.ev.push(Ev::Opened);
            self.ev.push(Ev::Dig(x as f32, y as f32));
        }
    }

    fn add(&mut self, n: u32) {
        self.score += n;
        if self.score >= self.next_life {
            self.next_life += 15_000;
            self.lives += 1;
            self.ev.push(Ev::ExtraLife);
        }
    }

    pub fn step(&mut self, dt: f32, want: Option<usize>, flash: bool) {
        self.t += dt;
        match self.phase {
            Phase::Ready(t) => self.phase = if t > dt { Phase::Ready(t - dt) } else { Phase::Play },
            Phase::Won(t) => self.phase = Phase::Won(t + dt),
            Phase::Over => {}
            Phase::Dying(t) => {
                self.fall(dt);
                if t > dt { self.phase = Phase::Dying(t - dt) } else {
                    self.lives -= 1;
                    if self.lives <= 0 { self.phase = Phase::Over } else { self.place() }
                }
            }
            Phase::Play => {
                self.safe = (self.safe - dt).max(0.0);
                self.swift = (self.swift - dt).max(0.0);
                self.beam = (self.beam - dt).max(0.0);
                self.charge = (self.charge + dt / 6.0).min(1.0);
                self.combo_t -= dt;
                if self.combo_t <= 0.0 { self.combo = 0 }
                self.walk(dt, want);
                if flash { self.flash() }
                self.collect();
                self.fall(dt);
                self.unblock(dt);
                self.flow(dt);
                self.powers(dt);
                self.spawn(dt);
                self.hunt(dt);
                self.contact();
                if self.phase == Phase::Play && self.left == 0 && self.me.cell() == LIFT && self.me.p < 0.15 {
                    let bonus = 500 + 100 * self.depth as u32;
                    self.add(bonus);
                    self.phase = Phase::Won(0.0);
                    self.ev.push(Ev::Win);
                }
            }
        }
    }

    fn try_start(&mut self, d: usize) -> bool {
        let (x, y) = (self.me.x + DIRS[d].0, self.me.y + DIRS[d].1);
        self.face = d;
        if !inside(x, y) || self.cells[id(x, y)] == Cell::Rock { return false }
        self.pushing = false;
        if let Some(b) = self.boulder_at(x, y) {
            let bx = x + DIRS[d].0;
            if d > 1 || self.boulders[b].st == Rest::Fall || !self.open(bx, y) || self.boulder_at(bx, y).is_some() { return false }
            if self.enemies.iter().any(|e| e.m.cell() == (bx, y)) { return false }
            self.boulders[b].x = bx;
            self.boulders[b].off = -(DIRS[d].0 as f32);
            self.boulders[b].st = Rest::Still;
            self.pushing = true;
        }
        self.me.d = d;
        true
    }

    fn walk(&mut self, dt: f32, want: Option<usize>) {
        let was = self.me.pos();
        if self.me.p > 0.0 && want == Some(rev(self.me.d)) {
            let t = self.me.target();
            self.me = Mover { x: t.0, y: t.1, d: rev(self.me.d), p: 1.0 - self.me.p };
            self.face = self.me.d;
            self.pushing = false;
        }
        if self.me.p == 0.0 {
            self.pushing = false;
            match want { Some(d) if self.try_start(d) => {} _ => { self.moving = false; return } }
        }
        let t = self.me.target();
        let mut v = if self.open(t.0, t.1) { 4.2 } else { 3.1 };
        if self.swift > 0.0 { v *= 1.5 }
        if self.pushing { v *= 0.6 }
        if self.deep(self.me.cell()) { v *= 0.6 }
        self.me.p += v * dt;
        if self.me.p >= 0.7 { self.dig(t.0, t.1) }
        if self.me.p >= 1.0 {
            let carry = self.me.p - 1.0;
            self.me = Mover { x: t.0, y: t.1, d: self.me.d, p: 0.0 };
            if let Some(d) = want { if self.try_start(d) { self.me.p = carry.max(0.001) } }
        }
        self.moving = self.me.pos() != was;
    }

    fn flash(&mut self) {
        if self.charge < 1.0 { self.ev.push(Ev::NoFlash); return }
        self.charge = 0.0;
        self.beam = 0.35;
        self.ev.push(Ev::Flash);
        let (mx, my) = self.me.cell();
        let (dx, dy) = DIRS[self.face];
        let mut n = 0;
        while n < 6 && self.open(mx + dx * (n + 1), my + dy * (n + 1)) && self.boulder_at(mx + dx * (n + 1), my + dy * (n + 1)).is_none() { n += 1 }
        self.beam_len = n;
        for e in self.enemies.iter_mut() {
            let (ex, ey) = e.m.pos();
            let hit = (0..=n).any(|k| (ex - (mx + dx * k) as f32).abs() < 0.75 && (ey - (my + dy * k) as f32).abs() < 0.75);
            if hit { e.frozen = 4.5; self.ev.push(Ev::Frozen(ex, ey)) }
        }
    }

    fn collect(&mut self) {
        let (x, y) = self.me.pos();
        let c = (x.round() as i32, y.round() as i32);
        if inside(c.0, c.1) && self.amber[id(c.0, c.1)] {
            self.amber[id(c.0, c.1)] = false;
            self.left -= 1;
            self.combo = (self.combo + 1).min(8);
            self.combo_t = 1.5;
            self.charge = (self.charge + 0.06).min(1.0);
            let pts = 20 * self.combo;
            self.add(pts);
            self.ev.push(Ev::Amber(c.0 as f32, c.1 as f32, pts, self.combo));
            if self.left == 0 { self.ev.push(Ev::LiftOpen) }
        }
    }

    fn fall(&mut self, dt: f32) {
        for i in 0..self.boulders.len() {
            let b = &self.boulders[i];
            let (x, c) = (b.x, b.y.floor() as i32);
            let under = self.open(x, c + 1) && self.boulder_at(x, c + 1).map_or(true, |k| k == i);
            match self.boulders[i].st {
                Rest::Still => if under { self.boulders[i].st = Rest::Wobble(0.75); self.ev.push(Ev::Wobble) },
                Rest::Wobble(t) => {
                    self.boulders[i].st = if !under { Rest::Still } else if t > dt { Rest::Wobble(t - dt) } else { Rest::Fall }
                }
                Rest::Fall => {
                    let ny = self.boulders[i].y + 7.5 * dt;
                    if ny >= (c + 1) as f32 || !under {
                        // Arrived in the next cell: either go on or come to rest there.
                        let at = if under { c + 1 } else { c };
                        let more = self.open(x, at + 1) && self.boulder_at(x, at + 1).map_or(true, |k| k == i);
                        if more { self.boulders[i].y = ny } else {
                            self.boulders[i].y = at as f32;
                            self.boulders[i].st = Rest::Still;
                            self.ev.push(Ev::Land(x as f32, at as f32));
                        }
                    } else { self.boulders[i].y = ny }
                    let (bx, by) = (x as f32, self.boulders[i].y);
                    let under_it = |p: (f32, f32)| (p.0 - bx).abs() < 0.6 && p.1 - by > -0.2 && p.1 - by < 0.8;
                    for k in 0..self.enemies.len() {
                        if self.enemies[k].alive && under_it(self.enemies[k].m.pos()) { self.kill(k, How::Crushed) }
                    }
                    if self.phase == Phase::Play && under_it(self.me.pos()) && self.safe <= 0.0 { self.die() }
                }
            }
            let o = self.boulders[i].off;
            self.boulders[i].off = if o.abs() <= 2.6 * dt { 0.0 } else { o - o.signum() * 2.6 * dt };
        }
        self.enemies.retain(|e| e.alive);
    }

    /// Fallen boulders can wall in amber, the lift or the mole. The boulder in the way then crumbles.
    fn unblock(&mut self, dt: f32) {
        self.block_t -= dt;
        if self.block_t > 0.0 { return }
        self.block_t = 1.0;
        let d = self.distances(self.me.cell(), true);
        if d[id(LIFT.0, LIFT.1)] >= 0 && (0..N).all(|i| !self.amber[i] || d[i] >= 0) { return }
        let hit = self.boulders.iter().position(|b| {
            if b.st != Rest::Still { return false }
            let y = b.y as i32;
            if self.amber[id(b.x, y)] { return true }
            let near = |reached: bool| DIRS.iter().any(|&(dx, dy)| {
                let (x, y) = (b.x + dx, y + dy);
                inside(x, y) && self.cells[id(x, y)] != Cell::Rock && self.boulder_at(x, y).is_none() && (d[id(x, y)] >= 0) == reached
            });
            near(true) && near(false)
        }).or_else(|| self.boulders.iter().position(|b| b.st == Rest::Still && d.iter().enumerate().any(|(i, &v)| {
            v >= 0 && (i as i32 % W - b.x).abs() + (i as i32 / W - b.y as i32).abs() == 1
        })));
        if let Some(i) = hit {
            let b = self.boulders.remove(i);
            self.ev.push(Ev::Crumble(b.x as f32, b.y));
        }
    }

    fn flow(&mut self, dt: f32) {
        self.water_t += dt;
        self.dry_t += dt;
        while self.water_t > 0.09 { self.water_t -= 0.09; self.flow_once() }
        // Once water has run out of its lake it slowly soaks into the ground.
        if self.dry_t > 2.0 {
            self.dry_t = 0.0;
            for i in 0..N {
                let (x, y) = (i as i32 % W, i as i32 / W);
                let sealed_full = self.water[i] == FULL && !(self.open(x, y + 1) && self.water[i + W as usize] < FULL);
                if self.water[i] > 0 && !sealed_full && self.rng.f() < 0.4 { self.water[i] -= 1 }
            }
        }
    }

    pub fn flow_once(&mut self) {
        for y in (0..H).rev() {
            for x in 0..W {
                let i = id(x, y);
                if self.water[i] == 0 { continue }
                if self.open(x, y + 1) {
                    let j = id(x, y + 1);
                    let n = self.water[i].min(FULL - self.water[j]).min(3);
                    if n > 0 && self.water[j] == 0 { self.ev.push(Ev::Splash(x as f32, y as f32 + 1.0)) }
                    self.water[i] -= n;
                    self.water[j] += n;
                }
                let first = if self.rng.next() & 1 == 0 { 1 } else { -1 };
                for dx in [first, -first] {
                    if self.open(x + dx, y) {
                        let j = id(x + dx, y);
                        if self.water[i] > self.water[j] + 1 { self.water[i] -= 1; self.water[j] += 1 }
                    }
                }
            }
        }
    }

    fn powers(&mut self, dt: f32) {
        if let Some((x, y, k, t)) = self.power {
            let (px, py) = self.me.pos();
            if (px - x as f32).abs() + (py - y as f32).abs() < 0.6 {
                self.power = None;
                self.power_t = 18.0;
                self.add(100);
                match k {
                    Power::Swift => self.swift = 8.0,
                    Power::Shield => self.shield = true,
                    Power::Rain => for (dx, dy) in [(0, 0), (1, 0), (-1, 0), (0, 1), (0, -1)] {
                        if self.open(x + dx, y + dy) { self.water[id(x + dx, y + dy)] = FULL }
                    },
                }
                self.ev.push(Ev::GotPower(k));
            } else {
                self.power = if t > dt { Some((x, y, k, t - dt)) } else { self.power_t = 14.0; None };
            }
        } else {
            self.power_t -= dt;
            if self.power_t <= 0.0 {
                let spots: Vec<i32> = (0..N as i32).filter(|&i| {
                    let (x, y) = (i % W, i / W);
                    self.cells[i as usize] == Cell::Open && self.dist_open[i as usize] > 3 && self.boulder_at(x, y).is_none()
                }).collect();
                if !spots.is_empty() {
                    let i = spots[self.rng.int(0, spots.len() as i32 - 1) as usize];
                    let k = [Power::Swift, Power::Shield, Power::Rain][self.rng.int(0, 2) as usize];
                    self.power = Some((i % W, i / W, k, 10.0));
                    self.ev.push(Ev::PowerUp);
                }
            }
        }
    }

    fn spawn(&mut self, dt: f32) {
        self.spawn_t -= dt;
        let cap = (2 + self.depth / 2).min(6) as usize;
        if self.spawn_t > 0.0 || self.enemies.len() >= cap { return }
        self.spawn_t = (8.0 - 0.4 * self.depth as f32).max(3.5);
        let v = self.vents[self.rng.int(0, self.vents.len() as i32 - 1) as usize];
        let me = self.me.cell();
        // A vent that is flooded, blocked or right next to the mole stays quiet.
        if self.deep(v) || self.boulder_at(v.0, v.1).is_some() || (me.0 - v.0).abs() + (me.1 - v.1).abs() < 3 { return }
        let r = self.rng.f();
        let kind = if self.depth >= 2 && r < 0.28 { Kind::Borer } else if self.depth >= 4 && r > 0.75 { Kind::Wisp } else { Kind::Spark };
        self.enemies.push(Enemy { m: Mover::at(v.0, v.1), kind, frozen: 0.0, age: 0.0, alive: true });
        self.ev.push(Ev::Spawn(v.0 as f32, v.1 as f32));
    }

    pub fn distances(&self, from: (i32, i32), through_soil: bool) -> [i32; N] {
        let mut d = [-1; N];
        let mut q = VecDeque::from([from]);
        d[id(from.0, from.1)] = 0;
        while let Some((x, y)) = q.pop_front() {
            for (dx, dy) in DIRS {
                let (a, b) = (x + dx, y + dy);
                if !inside(a, b) || d[id(a, b)] >= 0 { continue }
                let c = self.cells[id(a, b)];
                if c == Cell::Rock || (c == Cell::Soil && !through_soil) || self.boulder_at(a, b).is_some() { continue }
                d[id(a, b)] = d[id(x, y)] + 1;
                q.push_back((a, b));
            }
        }
        d
    }

    fn hunt(&mut self, dt: f32) {
        self.dist_t -= dt;
        if self.dist_t <= 0.0 {
            self.dist_t = 0.2;
            self.dist_open = self.distances(self.me.cell(), false);
            self.dist_dig = self.distances(self.me.cell(), true);
        }
        let base = (1.9 + 0.1 * self.depth as f32).min(3.2);
        for k in 0..self.enemies.len() {
            let e = &mut self.enemies[k];
            e.age += dt;
            if e.frozen > 0.0 { e.frozen -= dt; continue }
            if e.age < 0.9 { continue }
            let (kind, mut m) = (e.kind, e.m);
            if m.p == 0.0 {
                let d = if kind == Kind::Borer { &self.dist_dig } else { &self.dist_open };
                let mut opts: Vec<(i32, usize)> = vec![];
                for dir in 0..4 {
                    let (x, y) = (m.x + DIRS[dir].0, m.y + DIRS[dir].1);
                    if !inside(x, y) || self.boulder_at(x, y).is_some() { continue }
                    let c = self.cells[id(x, y)];
                    if c == Cell::Open || (c == Cell::Soil && kind == Kind::Borer) {
                        let v = d[id(x, y)];
                        opts.push((if v < 0 { 999 } else { v }, dir));
                    }
                }
                if opts.is_empty() { continue }
                let smart = match kind { Kind::Spark => 0.72, Kind::Borer => 0.8, Kind::Wisp => 0.92 };
                m.d = if self.rng.f() < smart && opts.iter().any(|o| o.0 < 999) {
                    opts.iter().min().unwrap().1
                } else {
                    if opts.len() > 1 { opts.retain(|o| o.1 != rev(m.d)) }
                    opts[self.rng.int(0, opts.len() as i32 - 1) as usize].1
                };
            }
            let t = m.target();
            // A boulder may have come down in front of it.
            if self.boulder_at(t.0, t.1).is_some() && m.p < 0.5 {
                m.p = 0.0;
                self.enemies[k].m = m;
                continue;
            }
            let v = match kind { Kind::Spark => base, Kind::Wisp => base * 1.15, Kind::Borer => if self.open(t.0, t.1) { base * 0.85 } else { 1.2 } };
            m.p += v * dt;
            if kind == Kind::Borer && m.p >= 0.7 { self.dig(t.0, t.1) }
            if m.p >= 1.0 { m = Mover { x: t.0, y: t.1, d: m.d, p: 0.0 } }
            self.enemies[k].m = m;
        }
    }


    fn kill(&mut self, k: usize, how: How) {
        if !self.enemies[k].alive { return }
        self.enemies[k].alive = false;
        let (x, y) = self.enemies[k].m.pos();
        let pts = match how { How::Crushed => 300, How::Drowned => 200, How::Shattered => 150 };
        self.add(pts);
        self.ev.push(Ev::Killed(x, y, self.enemies[k].kind, how, pts));
    }

    fn die(&mut self) {
        let (x, y) = self.me.pos();
        self.phase = Phase::Dying(1.5);
        self.ev.push(Ev::Died(x, y));
    }

    fn contact(&mut self) {
        let (x, y) = self.me.pos();
        for k in 0..self.enemies.len() {
            let e = &self.enemies[k];
            if !e.alive { continue }
            if e.kind != Kind::Wisp && self.deep(e.m.cell()) { self.kill(k, How::Drowned); continue }
            let (ex, ey) = e.m.pos();
            if (ex - x).abs() + (ey - y).abs() > 0.62 { continue }
            if e.frozen > 0.0 { self.kill(k, How::Shattered); continue }
            if self.phase != Phase::Play || self.safe > 0.0 { continue }
            if self.shield { self.shield = false; self.safe = 1.5; self.ev.push(Ev::ShieldLost); continue }
            self.die();
        }
        self.enemies.retain(|e| e.alive);
    }

    /// Autopilot: used on the title screen and by the tests.
    pub fn autopilot(&self) -> (Option<usize>, bool) {
        let me = self.me.cell();
        let threat = |x: i32, y: i32| self.enemies.iter().any(|e| {
            let c = e.m.cell();
            e.frozen <= 0.0 && (c.0 - x).abs() + (c.1 - y).abs() <= 1
        }) || self.boulders.iter().any(|b| b.st != Rest::Still && b.x == x && (b.y as i32) < y && y - (b.y as i32) < 5);
        let d = self.distances(me, true);
        let goal = if self.left == 0 { Some(id(LIFT.0, LIFT.1)) } else { (0..N).filter(|&i| self.amber[i] && d[i] >= 0).min_by_key(|&i| d[i]) };
        let mut want = None;
        if let Some(g) = goal {
            let back = self.distances((g as i32 % W, g as i32 / W), true);
            want = (0..4).filter_map(|k| {
                let (x, y) = (me.0 + DIRS[k].0, me.1 + DIRS[k].1);
                if !inside(x, y) || back[id(x, y)] < 0 { return None }
                Some((back[id(x, y)] + if threat(x, y) { 40 } else { 0 }, k))
            }).min().map(|o| o.1);
        }
        let (dx, dy) = DIRS[self.face];
        let shot = self.charge >= 1.0 && self.enemies.iter().any(|e| {
            let c = e.m.cell();
            (1..4).any(|n| c == (me.0 + dx * n, me.1 + dy * n)) && e.frozen <= 0.0
        });
        (want, shot)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_amber_is_reachable() {
        for seed in 0..60 { for depth in 1..=20 {
            let s = Sim::new(seed, depth);
            assert!(s.left >= 16, "too little amber: {seed}/{depth} {}", s.left);
            let d = s.distances(LIFT, true);
            for i in 0..N { assert!(!s.amber[i] || d[i] >= 0, "{seed}/{depth} cell {i}") }
            let o = s.distances(LIFT, false);
            for v in &s.vents { assert!(o[id(v.0, v.1)] > 0) }
        } }
    }

    #[test]
    fn same_seed_same_level() {
        let (a, b) = (Sim::new(42, 7), Sim::new(42, 7));
        assert!(a.cells == b.cells && a.amber == b.amber && a.water == b.water);
    }

    #[test]
    fn water_is_conserved_and_stays_in_the_open() {
        let mut s = Sim::new(5, 6);
        let sum = |s: &Sim| s.water.iter().map(|w| *w as u32).sum::<u32>();
        let before = sum(&s);
        for y in 1..10 { for x in 2..15 { if s.cells[id(x, y)] == Cell::Soil { s.cells[id(x, y)] = Cell::Open } } }
        for _ in 0..500 {
            s.flow_once();
            assert_eq!(sum(&s), before);
            for i in 0..N { assert!(s.water[i] <= FULL && (s.water[i] == 0 || s.cells[i] == Cell::Open)) }
        }
    }

    #[test]
    fn boulders_never_share_a_cell_or_sink_into_soil() {
        for seed in 0..40 {
            let mut s = Sim::new(seed, 6);
            s.lives = 99;
            for _ in 0..60 * 90 {
                let (w, f) = s.autopilot();
                s.step(1.0 / 60.0, w, f);
                for (i, b) in s.boulders.iter().enumerate() {
                    assert!(b.y >= 0.0 && b.y <= (H - 1) as f32);
                    for c in &s.boulders[i + 1..] { assert!(b.x != c.x || (b.y - c.y).abs() > 0.8, "seed {seed}") }
                }
            }
        }
    }

    #[test]
    fn levels_can_be_won() {
        let (mut won, mut n, mut deaths, mut kills, mut time) = (0, 0, 0, [0; 3], 0.0);
        for seed in 0..30 { for depth in [1, 3, 6, 10, 15] {
            let mut s = Sim::new(seed, depth);
            s.lives = 200;
            n += 1;
            for _ in 0..60 * 400 {
                let (w, f) = s.autopilot();
                s.step(1.0 / 60.0, w, f);
                for e in s.ev.drain(..) { if let Ev::Killed(_, _, _, h, _) = e { kills[h as usize] += 1 } }
                if matches!(s.phase, Phase::Won(_)) { won += 1; time += s.t; break }
            }
            if !matches!(s.phase, Phase::Won(_)) { eprintln!("not won: seed {seed} depth {depth} left {} me {:?}", s.left, s.me.cell()) }
            deaths += 200 - s.lives;
        } }
        eprintln!("won {won}/{n}, deaths {deaths}, kills crush/drown/shatter {kills:?}, avg {:.0}s", time / won as f32);
        assert_eq!(won, n);
    }
}
