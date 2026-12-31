//! junk [<id>=<name>...]: what would be found on this Mac, how large it is and who is at it. Removes nothing.
use meownitor_core::{catalog, junk};
fn main() {
    let home = std::env::var("HOME").unwrap();
    let c = catalog::load(std::path::Path::new("")).unwrap();
    let apps: Vec<_> = std::env::args().skip(1).filter_map(|a| a.split_once('=').map(|(i, n)| junk::Installed { id: i.into(), name: n.into(), also: vec![] })).collect();
    let t = std::time::Instant::now();
    let all = junk::find(&home, &c, &apps);
    println!("{} found in {:?}", all.len(), t.elapsed());
    let t = std::time::Instant::now();
    let paths: Vec<String> = all.iter().flat_map(|f| f.paths.clone()).collect();
    let held = junk::holders(&paths);
    println!("asked who is at {} paths in {:?}", paths.len(), t.elapsed());
    let mut at = 0;
    for f in &all {
        let who = held[at..at + f.paths.len()].iter().flatten().next(); at += f.paths.len();
        let no = f.paths.iter().find_map(|p| junk::may_not_go(&home, &c, p));
        let big = if f.kind == "folder" || f.path.contains("sccache") { 0 } else { junk::measure(&f.paths, &[]).bytes >> 20 };
        println!("{:<8} {:>7} MB {:<34} x{:<3} {}{} {} {}", f.kind, big, f.title, f.paths.len(), if f.look { "look " } else { "" }, if f.ask { "ask" } else { "" }, who.map_or(String::new(), |w| format!("<{w}>")), no.unwrap_or_default());
    }
}
