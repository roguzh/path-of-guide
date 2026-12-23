//! blocked <pob folder> <code file> <item files...>
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let code = std::fs::read_to_string(&a[2]).unwrap();
    let s = engine::Session::start(&std::env::current_dir().unwrap().join(&a[1])).unwrap();
    for file in &a[3..] {
        let r = s.compare(&code, &[], &std::fs::read_to_string(file).unwrap()).unwrap();
        println!("{}: lvl {} blocked {:?} slots {:?}", r.name, r.required_level, r.blocked, r.choices.iter().map(|c| &c.slot).collect::<Vec<_>>());
    }
}
