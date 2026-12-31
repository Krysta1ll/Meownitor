//! Which places are looked at: for what fills the disk, for what a program leaves behind, for the ways in Finder. It is data: the list
//! that comes with the app, and over it a file of the person's own, of which every part replaces that of the first.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const BUILT_IN: &str = include_str!("../data/catalog.json");

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Kind {
    pub id: String,
    pub name: String,
    /// The group it is shown under.
    pub group: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Place {
    pub name: String,
    pub path: String,
    pub kind: String,
    /// Only to be looked at, not to be thrown out from here.
    pub look: bool,
    /// Whether what a program leaves here goes by its name too, not only by its identifier.
    pub by_name: bool,
    /// May go, but only when somebody says so: it has to be fetched again, or takes long to make.
    pub ask: bool,
    /// What it means when it is gone.
    pub after: String,
    /// The program that must not be running meanwhile.
    pub owner: String,
    /// Whether what stands here under the name of a program that is gone may be shown as left behind.
    pub orphans: bool,
}

/// What lies in a folder and has not been touched for `days`: everything, or the files that end like this. With a name it is one
/// thing; without, each stands for itself.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Old {
    pub name: String,
    pub path: String,
    pub kind: String,
    pub days: u32,
    pub ends: Vec<String>,
    pub ask: bool,
    pub after: String,
}

impl Place {
    /// Its name, or that of the folder where a pattern has found several.
    #[must_use]
    pub fn title(&self, path: &Path) -> String {
        if self.name.is_empty() { path.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()) } else { self.name.clone() }
    }
}

/// A folder that a build makes: `beside` one of these files; with `only`, not without them. `unless` names what no build puts there.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Build {
    pub folder: String,
    pub kind: String,
    pub beside: Vec<String>,
    pub only: bool,
    pub unless: Vec<String>,
    /// Left alone so long, it is proposed; before, somebody may be at work on it.
    pub days: u32,
    pub after: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Projects {
    pub roots: Vec<String>,
    pub deep: usize,
    pub skip: Vec<String>,
    /// Hidden folders that are entered all the same.
    pub enter: Vec<String>,
    pub builds: Vec<Build>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Catalog {
    pub kinds: Vec<Kind>,
    pub groups: Vec<Kind>,
    pub places: Vec<Place>,
    pub old: Vec<Old>,
    pub browsers: Vec<String>,
    /// Nothing whose name has one of these in it is ever found by itself: parts of the system, keys, the way to the net.
    pub never: Vec<String>,
    /// A cache with a folder of this name in it holds something of the person's.
    pub keeps: Vec<String>,
    pub projects: Projects,
    pub apps: Vec<String>,
    pub leftovers: Vec<Place>,
    pub marks: Vec<Place>,
    pub quiet_programs: Vec<String>,
}

/// The built-in catalog with the parts of the file at `own` in place of its own.
pub fn load(own: &Path) -> Result<Catalog, String> {
    let mut all: serde_json::Value = serde_json::from_str(BUILT_IN).map_err(|e| e.to_string())?;
    if own.exists() {
        let text = fs::read_to_string(own).map_err(|e| format!("讀不到 {}：{e}", own.display()))?;
        let more: serde_json::Map<String, serde_json::Value> = serde_json::from_str(&text).map_err(|e| format!("{} 寫錯了：{e}", own.display()))?;
        for (k, v) in more { all[k] = v; }
    }
    serde_json::from_value(all).map_err(|e| format!("{} 寫錯了：{e}", own.display()))
}

/// `~` is the home; a path that ends in `/*` stands for every folder in it that is not hidden. Only what exists.
#[must_use]
pub fn expand(home: &str, path: &str) -> Vec<PathBuf> {
    let full = match path.strip_prefix('~') { Some(rest) => format!("{home}{rest}"), None => path.to_string() };
    let Some(parent) = full.strip_suffix("/*") else { return Some(PathBuf::from(full)).into_iter().filter(|p| p.is_dir()).collect() };
    let mut all: Vec<PathBuf> = fs::read_dir(parent).into_iter().flatten().flatten()
        .filter(|e| !e.file_name().to_string_lossy().starts_with('.') && e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect();
    all.sort();
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::junk::find;

    #[test]
    fn a_list_of_ones_own_replaces_parts_and_finds_builds() {
        let home = std::env::temp_dir().join(format!("meownitor-catalog-{}", std::process::id()));
        let made = |p: &str, bytes: usize| { let p = home.join(p); fs::create_dir_all(p.parent().unwrap()).unwrap(); fs::write(p, vec![1_u8; bytes]).unwrap(); };
        made("work/shop/Cargo.toml", 1);
        made("work/shop/target/a", 90_000);
        made("work/other/target/b", 70_000);
        made("work/web/build/c", 50_000);
        made("things/d", 40_000);
        made("own.json", 0);
        fs::write(home.join("own.json"), r#"{"places":[{"name":"東西","path":"~/things","kind":"folder","look":true}],
            "projects":{"roots":["~/work"],"deep":3,"builds":[{"folder":"target","kind":"rust","beside":["Cargo.toml"]},{"folder":"build","kind":"android","beside":["build.gradle"],"only":true}]}}"#).unwrap();
        let catalog = load(&home.join("own.json")).unwrap();
        let mut found: Vec<_> = find(home.to_str().unwrap(), &catalog, &[]).into_iter().map(|i| (i.title, i.look)).collect();
        found.sort();
        fs::remove_dir_all(&home).unwrap();
        assert_eq!(found, [("other".into(), true), ("shop".into(), false), ("東西".into(), true)]);
        assert!(!catalog.leftovers.is_empty(), "what the file does not name stays");
    }
}
