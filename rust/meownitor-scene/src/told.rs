//! What the host tells: the state of the machine and of each place, as JSON. A part that is told again replaces the last one.

use crate::unit::Taste;
use serde::Deserialize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Place {
    #[default]
    View,
    Field,
    Stall,
    Store,
    Pier,
    House,
    Station,
    Line,
    Tower,
    /// The small ones: under the menu bar, under it again, over Finder.
    Clock,
    Island,
    Sill,
    Plate,
    Post,
}

impl Place {
    /// What can be walked to, in the order of ⌘1 to ⌘9.
    pub const WALK: [(Self, &'static str, &'static str); 9] = [
        (Self::View, "view", "總覽"), (Self::Field, "field", "程式"), (Self::Stall, "stall", "帳單"), (Self::Store, "store", "清理"), (Self::Pier, "pier", "卸載"),
        (Self::House, "house", "Finder"), (Self::Station, "station", "Dock"), (Self::Line, "line", "選單列"), (Self::Tower, "tower", "提醒"),
    ];
}

macro_rules! told {
    ($(#[$m:meta])* $T:ident { $($(#[$n:meta])* $f:ident: $t:ty),* $(,)? }) => {
        $(#[$m])*
        #[derive(Clone, Debug, Default, PartialEq, Deserialize)]
        #[serde(default)]
        pub struct $T { $($(#[$n])* pub $f: $t),* }
    };
}

told!(
    /// A name, and how much; `said` where it is told in words.
    Fact { name: String, value: f32, said: String });
told!(
    /// A measurement as it stands on the board. `shape` is course, split, bars or columns, `unit` as in [`crate::unit::say`]; a
    /// scale without a top finds its own.
    Panel { id: String, name: String, unit: String, shape: String, ink: String, value: Option<f32>, note: String, alarm: bool, wide: i32, high: i32,
        /// Even steps up to now; nothing where nothing was measured.
        course: Vec<Option<f32>>, least: Option<f32>, most: Option<f32>, limits: Vec<f32>,
        parts: Vec<Fact>, whole: f32, facts: Vec<Fact>, values: Vec<f32>, groups: Vec<Fact>, rows: Vec<Fact>, opens: String,
        /// What there is to add, on a line of its own.
        more: String });
told!(Choice { id: String, name: String });
told!(Overview { about: String, panels: Vec<Panel>, spans: Vec<String>, span: usize, step: i32, taste: Taste, editing: bool, others: Vec<Choice> });
told!(
    /// How it goes, for whoever watches: `busy` 0 to 1.
    Mood { busy: f32, alarm: Option<Alarm>, alarms: usize });
told!(Disk { name: String, used: u64, total: u64, free: u64, low: bool });
told!(Alarm { title: String, message: String, at: String, grave: bool });
told!(Program { id: i32, name: String, path: String, cpu: f32, memory: u64 });
told!(Programs { rows: Vec<Program>, sort: usize, total: usize });

told!(Answer { id: String, word: String });
told!(
    /// Asked over the scene; the first answer is the one that does it.
    Question { title: String, lines: Vec<String>, answers: Vec<Answer> });
told!(
    /// Something that can be set, wherever it is shown. `kind` is text, pick (one of `words`), choose (the same, one at a time, for
    /// many), step, slide (`part` of its way, 0 to 1), switch (`at` 1), act (a button with `value` on it) or words, only to be read.
    Row { id: String, name: String, kind: String, words: Vec<String>, at: usize, part: f32, value: String, hint: String, off: bool });
told!(
    /// `instant`: what is changed holds at once. `drop` is what to strike to do away with the thing itself.
    Form { title: String, note: String, bad: bool, rows: Vec<Row>, instant: bool, drop: String });

told!(Line { id: String, name: String, value: String, note: String, red: bool });
told!(Day { day: String, value: String, credit: f32, paid: f32 });
told!(Share { name: String, value: String, note: String, part: f32 });
told!(Service { name: String, kind: String, value: String, note: String, part: f32, red: bool, items: Vec<Line> });
told!(Grant { id: String, name: String, status: String, warn: bool, fresh: bool, left: String, whole: String, note: String, until: String, before: f32, now: f32, rest: f32, mine: bool });
told!(Rule { id: String, name: String, note: String, on: bool });
told!(
    /// The ledger of the cloud, every sum already in words.
    Bill { ready: bool, month: String, earlier: bool, later: bool, account: String, source: String, synced: String, low: bool, runway: String,
        sums: Vec<Line>, alerts: Vec<Line>, days: Vec<Day>, day_most: String, projects: Vec<Share>, kinds: Vec<String>, kind: usize, services: Vec<Service>,
        fresh: Vec<Line>, fresh_sum: String, grants: Vec<Grant>, rules: Vec<Rule>,
        busy: String, found: String, tables: Vec<Line>, rows: Vec<Row>, options: Vec<Row>, changed: bool });
told!(
    /// `on`: it is ticked. `kept`: never to go. `after`: what it means when it is gone, or why it cannot go now.
    Sack { name: String, path: String, word: String, hue: usize, size: u64, locked: bool, on: bool, kept: bool, busy: String, after: String, age: String });
told!(Shelf { id: String, name: String, size: u64 });
told!(
    /// What can be cleaned away. `picked` is one of `items`, counted from 1; `chosen` is how much is ticked, `trashed` what lies in
    /// the trash from here, `freed` what has gone for good so far.
    Store { items: Vec<Sack>, scanning: bool, scanned: String, picked: usize, tabs: Vec<Shelf>, tab: String, chosen: u64, chosen_count: usize, working: String, trashed: u64, freed: u64 });
told!(App { id: String, name: String, version: String, size: u64 });
told!(Cargo { id: String, name: String, path: String, kind: String, size: u64, on: bool, main: bool });
told!(Pier { by_size: bool, apps: Vec<App>, loading: bool, blind: bool, picked: Option<App>, about: String, cargo: Vec<Cargo>, scanning: bool });
told!(Pane { id: i64, title: String, path: String, front: bool, twice: bool });
told!(House { panes: Vec<Pane>, options: Vec<Row> });
told!(Wagon { id: String, name: String, path: String, spacer: bool, broken: bool });
told!(Station { wagons: Vec<Wagon>, picked: String, options: Vec<Row>, presets: Vec<Choice>, saved: bool, changed: bool });
told!(Cloth { id: String, name: String, pinned: bool, quiet: bool });
told!(Washing { cloths: Vec<Cloth>, hidden: usize, preview: String, shown: Vec<Shown>, access: bool });
told!(
    /// A measurement and where it is shown.
    Shown { id: String, name: String, said: String, bar: bool, clock: bool, island: bool });
told!(
    /// The small house under the menu bar: one course, then what the person wants under it.
    Clock { course: Panel, facts: Vec<Panel>, taste: Taste, step: i32 });
told!(Tower { alarms: Vec<Alarm>, rules: Vec<Watch>, taste: Taste, keys: Vec<Row>, options: Vec<Row> });
told!(
    /// A rule: rings when `value` has been over (or under) `limit` for so many seconds.
    Watch { id: String, name: String, unit: String, value: Option<f32>, least: f32, most: f32, limit: f32, over: bool, seconds: i32, does: String, on: bool, ringing: bool });
told!(Way { name: String, path: String, folder: bool });
told!(
    /// The path bar over Finder: `rows` are what fits what is written, or where one has been.
    Path { path: String, copied: bool, rows: Vec<Way>, at: usize, been: bool, marks: Vec<Way>, wrong: String });
told!(Note { word: String, bad: bool, undo: bool });

told!(
    /// Everything that is known.
    Told { mood: Mood, overview: Overview, disks: Vec<Disk>, programs: Programs,
        /// What is left of the credit: in words, and how much of the whole, 0 to 1.
        balance: String, coins: f32, note: Note, ask: Question, form: Form, bill: Bill, store: Store, pier: Pier, house: House, station: Station, washing: Washing, tower: Tower, path: Path, clock: Clock, tags: Vec<Fact> });

macro_rules! parts {
    ($($f:ident),*) => {
        impl Told {
            /// Takes over the parts that are in `json`.
            pub fn hear(&mut self, json: &str) -> Result<(), serde_json::Error> {
                let serde_json::Value::Object(o) = serde_json::from_str(json)? else { return Ok(()) };
                for (k, v) in o {
                    match k.as_str() { $(stringify!($f) => self.$f = serde_json::from_value(v)?,)* _ => {} }
                }
                Ok(())
            }
        }
    };
}
parts!(mood, overview, disks, programs, balance, coins, note, ask, form, bill, store, pier, house, station, washing, tower, path, clock, tags);

impl Disk {
    #[must_use]
    pub fn part(&self) -> f32 {
        if self.total == 0 { 0.0 } else { self.used as f32 / self.total as f32 }
    }
}

#[must_use]
pub fn bytes(b: u64) -> String {
    let b = b as f64;
    for (unit, name) in [(1u64 << 40, "TB"), (1 << 30, "GB"), (1 << 20, "MB"), (1 << 10, "KB")] {
        let v = b / unit as f64;
        if v >= 1.0 {
            return if v >= 100.0 || name == "KB" { format!("{v:.0} {name}") } else if v >= 10.0 { format!("{v:.1} {name}") } else { format!("{v:.2} {name}") };
        }
    }
    format!("{b:.0} B")
}

#[must_use]
pub fn uptime(s: u64) -> String {
    let (d, h, m) = (s / 86400, s % 86400 / 3600, s % 3600 / 60);
    if d > 0 { format!("{d} 天 {h} 時") } else { format!("{h} 時 {m} 分") }
}
