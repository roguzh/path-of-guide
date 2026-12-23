//! check <pob folder> <code file> [item file]
use std::{path::Path, time::Instant};
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let code = std::fs::read_to_string(&a[2]).unwrap();
    let item = a.get(3).map(|p| std::fs::read_to_string(p).unwrap());
    let base = std::env::current_dir().unwrap();
    let t = Instant::now();
    let s = engine::Session::start(&base.join(&a[1])).unwrap();
    println!("start {:.1?}", t.elapsed());
    let t = Instant::now();
    let c = s.character(&code, &[]).unwrap();
    println!("character {:.1?} {:?}", t.elapsed(), c);
    println!("BUILD {}", format!("{:?}", c.build).chars().take(900).collect::<String>());
    if std::env::var_os("UPGRADES").is_some() {
        let t = Instant::now();
        let u = s.upgrades(&code, &[], &["Spark".to_string()]).unwrap();
        println!("upgrades {:.1?}", t.elapsed());
        for x in u.tests {
            let main = |c: &engine::Character| c.skills.iter().find(|k| k.name == "Spark").map_or(0.0, |k| k.dps);
            println!("  {}: spark {:+.1}% life {:+} es {:+}", x.name, (main(&x.after) / main(&u.now) - 1.0) * 100.0, x.after.life - u.now.life, x.after.es - u.now.es);
        }
    }
    if let Some(item) = item {
        let t = Instant::now();
        let r = s.compare(&code, &[], &item).unwrap();
        println!("compare {:.1?} {} lvl {}", t.elapsed(), r.name, r.required_level);
        println!("{:?}", r.rating);
        for ch in &r.choices {
            println!("  {} (worn {}): {:?}", ch.slot, ch.worn, ch.after);
        }
        let swap = vec![(r.choices[0].slot.clone(), item.clone())];
        let e = s.character(&code, &swap).unwrap();
        println!("equipped es {} life {} fire {}", e.es, e.life, e.fire);
    }
}
