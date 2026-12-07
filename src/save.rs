use std::{collections::HashMap, fs, path::PathBuf};
pub struct Save { pub lang: usize, pub music: i32, pub sfx: i32, pub full: bool, pub shake: bool, pub best: u32, pub reached: i32, pub day: u64, pub day_best: u32 }

fn path() -> PathBuf {
    let e = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty()).map(PathBuf::from);
    e("SNAP_USER_COMMON").or_else(|| e("XDG_DATA_HOME").map(|p| p.join("amberburrow")))
        .or_else(|| e("HOME").map(|p| p.join(".local/share/amberburrow"))).unwrap_or_else(|| ".".into()).join("save.txt")
}
impl Save {
    pub fn load() -> Save { Self::parse(&fs::read_to_string(path()).unwrap_or_default()) }
    fn parse(t: &str) -> Save {
        let m: HashMap<_, _> = t.lines().filter_map(|l| l.split_once('=')).collect();
        let g = |k: &str, d: u64| m.get(k).and_then(|v| v.trim().parse().ok()).unwrap_or(d);
        Save {
            lang: g("lang", crate::i18n::system() as u64).min(5) as usize, music: g("music", 6).min(10) as i32, sfx: g("sfx", 8).min(10) as i32,
            full: g("full", 1) == 1, shake: g("shake", 1) == 1, best: g("best", 0) as u32, reached: g("reached", 1).clamp(1, 999) as i32,
            day: g("day", 0), day_best: g("day_best", 0) as u32,
        }
    }
    fn text(&self) -> String {
        format!("lang={}\nmusic={}\nsfx={}\nfull={}\nshake={}\nbest={}\nreached={}\nday={}\nday_best={}\n", self.lang, self.music, self.sfx,
            self.full as u8, self.shake as u8, self.best, self.reached, self.day, self.day_best)
    }
    pub fn store(&self) {
        let p = path();
        if let Some(d) = p.parent() { let _ = fs::create_dir_all(d); }
        // Written aside and renamed, so a crash cannot leave half a file.
        let tmp = p.with_extension("tmp");
        if fs::write(&tmp, self.text()).and_then(|_| fs::rename(&tmp, &p)).is_err() { eprintln!("cannot save to {}", p.display()) }
    }
}
#[test]
fn round_trip() {
    let mut s = Save::parse("garbage\nbest=x");
    s.best = 777; s.lang = 3; s.full = false;
    let t = Save::parse(&s.text());
    assert!(t.best == 777 && t.lang == 3 && !t.full && t.reached == 1);
}
