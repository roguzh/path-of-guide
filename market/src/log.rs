//! Reads level-ups and area changes from the game's Client.txt. Read-only.
use serde::Serialize;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

#[derive(Debug, PartialEq)]
pub enum Event {
    Level { name: String, class: String, level: u32 },
    Area(u32),
    Zone(String),
}

/// Chat is written to the same file, so only lines the game itself wrote are matched:
/// the message must start right after the "[... Client N] " tag.
pub fn parse(line: &str) -> Option<Event> {
    let tag = line.find(" Client ")?;
    let message = &line[tag + line[tag..].find("] ")? + 2..];
    if let Some(rest) = message.strip_prefix("Generating level ") {
        return rest.split_whitespace().next()?.parse().ok().map(Event::Area);
    }
    if let Some(rest) = message.strip_prefix("[SCENE] Set Source [") {
        let zone = rest.trim_end().strip_suffix(']')?;
        return (zone != "(null)").then(|| Event::Zone(zone.to_string()));
    }
    let (who, level) = message.strip_prefix(": ")?.trim_end().split_once(") is now level ")?;
    let (name, class) = who.split_once(" (")?;
    Some(Event::Level { name: name.into(), class: class.into(), level: level.parse().ok()? })
}

#[derive(Serialize, Default, Clone, Debug, PartialEq)]
pub struct State {
    pub level: Option<u32>,
    pub name: Option<String>,
    pub zone: Option<String>,
    pub area_level: Option<u32>,
    pub found: bool,
}

/// Which character the level-ups must belong to (party members are logged too).
#[derive(Default, Clone)]
pub struct Who {
    pub name: String,
    pub class: String,
    pub level: u32,
}

impl State {
    pub fn apply(&mut self, event: Event, who: &Who) {
        match event {
            Event::Area(level) => self.area_level = Some(level),
            Event::Zone(zone) => self.zone = Some(zone),
            Event::Level { name, class, level } => {
                let mine = if who.name.is_empty() {
                    class == who.class && level >= who.level
                } else {
                    name.eq_ignore_ascii_case(&who.name)
                };
                if mine {
                    self.level = Some(level);
                    self.name = Some(name);
                }
            }
        }
    }
}

/// Follows one log file, returning only whole new lines.
pub struct Tail {
    pub path: PathBuf,
    offset: Option<u64>,
}

impl Tail {
    pub fn new(path: PathBuf) -> Self {
        Self { path, offset: None }
    }

    pub fn read(&mut self) -> Vec<String> {
        const FIRST: u64 = 4 * 1024 * 1024; // how far back to look on start
        let Ok(mut file) = std::fs::File::open(&self.path) else { return Vec::new() };
        let Ok(size) = file.metadata().map(|m| m.len()) else { return Vec::new() };
        let start = match self.offset {
            Some(o) if o <= size => o,
            Some(_) => 0, // the file was cleared
            None => size.saturating_sub(FIRST),
        };
        let mut bytes = Vec::new();
        if file.seek(SeekFrom::Start(start)).is_err() || file.take(FIRST).read_to_end(&mut bytes).is_err() {
            return Vec::new();
        }
        let end = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |i| i + 1);
        self.offset = Some(start + end as u64);
        String::from_utf8_lossy(&bytes[..end]).lines().map(str::to_string).collect()
    }
}

/// The usual install places of the game's log.
pub fn find() -> Option<PathBuf> {
    let mut roots = vec![
        "C:\\Program Files (x86)\\Grinding Gear Games".to_string(),
        "C:\\Program Files (x86)\\Steam\\steamapps\\common".to_string(),
        "C:\\Program Files\\Epic Games".to_string(),
    ];
    for drive in ['C', 'D', 'E', 'F', 'G'] {
        for folder in ["SteamLibrary", "Steam", "Games\\SteamLibrary", "Games\\Steam"] {
            roots.push(format!("{drive}:\\{folder}\\steamapps\\common"));
        }
    }
    roots
        .iter()
        .flat_map(|r| ["Path of Exile 2", "PathOfExile2"].map(|g| Path::new(r).join(g).join("logs").join("Client.txt")))
        .filter(|p| p.is_file())
        .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok())
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: &str = "2026/06/04 10:51:25 77406656 3ef23347 [INFO Client 29396] : Kael (Stormweaver) is now level 77";

    #[test]
    fn reads_game_lines_and_ignores_chat() {
        assert_eq!(parse(UP), Some(Event::Level { name: "Kael".into(), class: "Stormweaver".into(), level: 77 }));
        assert_eq!(parse(r#"1 2 [DEBUG Client 1] Generating level 65 area "MapX" with seed 1"#), Some(Event::Area(65)));
        assert_eq!(parse("1 2 [INFO Client 1] [SCENE] Set Source [Hunting Grounds]"), Some(Event::Zone("Hunting Grounds".into())));
        assert_eq!(parse("1 2 [INFO Client 1] [SCENE] Set Source [(null)]"), None);
        assert_eq!(parse("1 2 [INFO Client 1] @From Bob: : Kael (Stormweaver) is now level 99"), None);
        assert_eq!(parse(r#"1 2 [INFO Client 1] #Bob: Generating level 1 area "x""#), None);
    }

    #[test]
    fn only_my_level_and_only_new_lines() {
        let who = Who { name: String::new(), class: "Stormweaver".into(), level: 76 };
        let mut s = State::default();
        s.apply(parse(&UP.replace("Stormweaver", "Titan")).unwrap(), &who);
        assert_eq!(s.level, None);
        let path = std::env::temp_dir().join(format!("client-test-{}.txt", std::process::id()));
        std::fs::write(&path, format!("{UP}\nhalf a li")).unwrap();
        let mut tail = Tail::new(path.clone());
        for line in tail.read() {
            if let Some(e) = parse(&line) {
                s.apply(e, &who);
            }
        }
        assert_eq!(s.level, Some(77));
        assert!(tail.read().is_empty());
        std::fs::write(&path, format!("{UP}\nhalf a line done\n")).unwrap();
        assert_eq!(tail.read(), vec!["half a line done".to_string()]);
        let _ = std::fs::remove_file(path);
    }
}
