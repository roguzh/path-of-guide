//! Picks the guide files (the `knowledge` folder) that fit a question,
//! and looks up an item's tier in the loot filter notes.
use std::path::Path;

/// File name and the word starts (or phrases, if they hold a space) that call for it.
const TOPICS: &[(&str, &[&str])] = &[
    ("crafting", &["craft", "orb", "omen", "essence", "desecrat", "bone", "fractur", "reforg", "forgemark", "corrupt", "vaal", "quality", "roll", "regal", "exalt", "annul", "chaos orb"]),
    ("essences", &["essence", "craft"]),
    ("currency", &["currency", "sell", "money", "farm", "trade", "trading", "divine", "exalt", "gold", "orb", "price", "rich", "profit"]),
    ("loot", &["loot", "salvage", "disenchant", "keep", "drop", "worth", "throw", "vendor", "pick up", "do with"]),
    ("loot-tiers", &["filter", "tier list", "base"]),
    ("gearing", &["gear", "resist", "upgrade", "wear", "equip", "armour", "armor", "boot", "ring", "amulet", "belt", "helm", "glove", "defen", "die", "dying", "base", "shield"]),
    ("league", &["league", "conqueror", "commander", "castle", "stronghold", "varric", "troop", "army", "siege", "faction", "karui", "ezomyte", "maraketh", "forgemark", "bloodmark", "bloodvial", "sevira", "silas", "signet", "battle", "warlord"]),
    ("bosses", &["boss", "pinnacle", "arbiter", "xesht", "bodach", "olroth", "aberration", "tangmazu", "kulemak", "atziri", "zarokh", "trialmaster", "fragment", "citadel", "simulacrum", "sevira", "king in the mists", "raven"]),
    ("ascendancy", &["ascend", "trial", "sekhema", "chaos trial", "barya", "ultimatum", "class", "duelist", "shadow", "lab", "zarokh"]),
    ("basics", &["ascend", "trial", "quest", "spirit", "weapon set", "passive", "level", "campaign", "point", "missing", "beginner", "what next", "should i do", "lab"]),
    ("endgame", &["map", "waystone", "atlas", "tablet", "boss", "breach", "delirium", "ritual", "expedition", "abyss", "temple", "endgame", "citadel", "hilda", "hunt", "beast", "jado", "doryani", "master"]),
];
const MOST: usize = 4;

#[derive(serde::Serialize, Debug, Default)]
pub struct Guides {
    pub names: Vec<String>,
    pub text: String,
}

/// Guides for the question and the copied item's class, leaving out ones already sent.
pub fn pick(folder: &Path, question: &str, item_class: &str, sent: &[String]) -> Guides {
    let question = question.to_lowercase();
    let words: Vec<&str> = question.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).collect();
    let plain = words.join(" ");
    let hit = |key: &str| {
        if key.contains(' ') { plain.contains(key) } else { words.iter().any(|w| w.starts_with(key)) }
    };
    let mut scored: Vec<(usize, &str)> = TOPICS
        .iter()
        .map(|(name, keys)| (keys.iter().filter(|k| hit(k)).count(), *name))
        .filter(|(n, _)| *n > 0)
        .collect();
    scored.sort_by_key(|(n, _)| std::cmp::Reverse(*n)); // stable: ties keep the order above
    let mut names: Vec<&str> = scored.iter().map(|(_, n)| *n).collect();
    // "What about this?" with something copied: guide by the kind of item.
    if ["this", "it"].iter().any(|w| words.contains(w)) && !item_class.is_empty() {
        let fits: &[&str] = match item_class {
            "Stackable Currency" | "Augment" | "Omen" => &["currency", "crafting"],
            "Waystones" | "Tablet" => &["endgame"],
            _ => &["gearing", "crafting", "loot"],
        };
        names.extend(fits.iter().filter(|n| !names.contains(n)).copied().collect::<Vec<_>>());
    }
    let mut out = Guides::default();
    for name in names {
        if out.names.len() == MOST {
            break;
        }
        if sent.iter().any(|s| s == name) {
            continue;
        }
        if let Ok(text) = std::fs::read_to_string(folder.join(format!("{name}.md"))) {
            // Source links are for people, not worth Claude's time.
            let body = text.split("\n## Sources").next().unwrap_or("").trim();
            out.text.push_str(&format!("<guide name=\"{name}\">\n{body}\n</guide>\n"));
            out.names.push(name.to_string());
        }
    }
    out
}

/// Loot filter groups that list this item, e.g. ("currency", "a").
pub fn tiers(folder: &Path, name: &str) -> Vec<(String, String)> {
    let Ok(text) = std::fs::read_to_string(folder.join("loot-tiers.md")) else { return Vec::new() };
    text.lines()
        .filter_map(|line| {
            let (head, list) = line.split_once(": ")?;
            let (kind, tier) = head.rsplit_once(' ')?;
            list.split(", ").any(|n| n == name).then(|| (kind.to_string(), tier.to_string()))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn folder() -> std::path::PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR")).join("../knowledge")
    }

    #[test]
    fn covers_league_questions() {
        let f = folder();
        for (q, want) in [("how do commanders work", "league"), ("how to fight the arbiter", "bosses"), ("hilda hunting", "endgame"), ("third ascendancy trial", "ascendancy"), ("what is a forgemark", "league")] {
            assert!(pick(&f, q, "", &[]).names.contains(&want.to_string()), "{q}");
        }
    }

    #[test]
    fn picks_by_question_and_item() {
        let f = folder();
        assert!(pick(&f, "How do I craft better boots?", "", &[]).names.contains(&"crafting".to_string()));
        assert_eq!(pick(&f, "which waystone should I run", "", &[]).names, ["endgame"]);
        assert!(pick(&f, "what about this?", "Stackable Currency", &[]).names.contains(&"currency".to_string()));
        assert!(pick(&f, "which waystone should I run", "", &["endgame".into()]).names.is_empty());
        assert!(pick(&f, "hello there", "", &[]).names.is_empty());
        let many = pick(&f, "craft sell loot gear map ascend essence filter", "", &[]);
        assert_eq!(many.names.len(), MOST);
    }

    #[test]
    fn finds_filter_tiers() {
        let f = folder();
        assert!(tiers(&f, "Divine Orb").contains(&("currency".into(), "s".into())));
        assert!(tiers(&f, "No Such Thing").is_empty());
    }
}
