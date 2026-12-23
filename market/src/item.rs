//! The few things we need from copied item text without starting Path of Building.
use serde::Serialize;

#[derive(Serialize, Debug, Clone, PartialEq)]
pub struct Info {
    pub class: String,
    pub rarity: String,
    pub name: String,
    pub base: String,
    pub stack: u64,
    pub identified: bool,
    /// Something Path of Building can read (gear and jewels).
    pub gear: bool,
}

pub fn read(text: &str) -> Option<Info> {
    let lines: Vec<&str> = text.lines().map(str::trim).collect();
    let field = |key: &str| lines.iter().find_map(|l| l.strip_prefix(key)).map(str::trim);
    let class = field("Item Class:")?.to_string();
    let rarity = field("Rarity:").unwrap_or("Normal").to_string();
    let start = lines.iter().position(|l| l.starts_with("Rarity:")).map_or(1, |i| i + 1);
    let names: Vec<&str> = lines[start.min(lines.len())..]
        .iter()
        .take_while(|l| !l.starts_with("---"))
        .filter(|l| !l.is_empty() && !l.starts_with("You cannot"))
        .copied()
        .collect();
    let mut name = names.first()?.to_string();
    let base = names.get(1).map(|s| s.to_string()).unwrap_or_else(|| name.clone());
    // Uncut gems are priced per level.
    if name.starts_with("Uncut ") && !name.contains("(Level") {
        if let Some(level) = field("Level:").or_else(|| field("Item Level:")) {
            name = format!("{name} (Level {})", level.split_whitespace().next().unwrap_or(level));
        }
    }
    let stack = field("Stack Size:")
        .and_then(|s| s.split('/').next())
        .map(|s| s.chars().filter(char::is_ascii_digit).collect::<String>())
        .and_then(|s| s.parse().ok())
        .unwrap_or(1);
    let gear = matches!(rarity.as_str(), "Normal" | "Magic" | "Rare" | "Unique")
        && !["Currency", "Waystone", "Gem", "Tablet", "Relic", "Fragment", "Key"].iter().any(|k| class.contains(k));
    let identified = !lines.contains(&"Unidentified");
    Some(Info { class, rarity, name, base, stack, identified, gear })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_stacks_uniques_and_gems() {
        let c = read("Item Class: Stackable Currency\r\nRarity: Currency\r\nExalted Orb\r\n--------\r\nStack Size: 1,234/5000\r\n").unwrap();
        assert_eq!((c.name.as_str(), c.stack, c.gear), ("Exalted Orb", 1234, false));
        let u = read("Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------\nItem Level: 80").unwrap();
        assert_eq!((u.name.as_str(), u.base.as_str(), u.gear, u.identified), ("Headhunter", "Heavy Belt", true, true));
        let g = read("Item Class: Uncut Skill Gems\nRarity: Currency\nUncut Skill Gem\n--------\nLevel: 19\n").unwrap();
        assert_eq!(g.name, "Uncut Skill Gem (Level 19)");
        assert!(read("hello").is_none());
    }
}
