//! A link to the official trade site with the search filled in. The app never
//! searches: the player's browser opens the page. Same format as Path of Building.
use crate::item::Info;
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use flate2::{write::GzEncoder, Compression};
use serde_json::{json, Value};
use std::io::Write;

const STATS: &str = include_str!("explicit-stats.tsv");

fn stat_id(text: &str) -> Option<&'static str> {
    STATS.lines().filter_map(|l| l.split_once('\t')).find(|(t, _)| *t == text).map(|(_, id)| id)
}

/// "+90(69-108) to maximum Mana" becomes ("# to maximum mana", 90).
fn stat(line: &str) -> Option<(String, f64)> {
    // Drop notes such as "— Unscalable Value" and the roll ranges in brackets.
    let mut clean = String::new();
    let mut rest = line.split(" \u{2014} ").next()?;
    while let Some((before, after)) = rest.split_once('(') {
        let (inside, tail) = after.split_once(')')?;
        clean.push_str(before);
        if !inside.chars().all(|c| c.is_ascii_digit() || "-.\u{2014}".contains(c)) {
            clean.push_str(&format!("({inside})"));
        }
        rest = tail;
    }
    clean.push_str(rest);
    let (mut words, mut numbers, mut number) = (String::new(), Vec::new(), String::new());
    for c in clean.chars().chain(['\n']) {
        if c.is_ascii_digit() || (c == '.' && !number.is_empty()) {
            number.push(c);
            continue;
        }
        if !number.is_empty() {
            numbers.push(number.parse::<f64>().ok()?);
            number.clear();
            if words.ends_with('+') {
                words.pop();
            }
            words.push('#');
        }
        if c != '\n' {
            words.extend(c.to_lowercase());
        }
    }
    let count = numbers.len() as f64;
    (count > 0.0).then(|| (words.trim().to_string(), numbers.iter().sum::<f64>() / count))
}

/// The item's own mods as trade filters, asking for at least 80% of each roll.
fn mod_filters(info: &Info, text: &str) -> Vec<Value> {
    // Weapons and armour have their own "(Local)" versions of some stats.
    let local = info.gear && !["Rings", "Amulets", "Belts", "Jewels", "Charms"].contains(&info.class.as_str());
    text.lines()
        .skip_while(|l| !l.starts_with("Item Level:"))
        .skip(1)
        .filter(|l| !l.starts_with(['-', '{']) && !l.starts_with("Note:") && !l.starts_with("Grants Skill"))
        .filter(|l| !["(implicit)", "(rune)", "(enchant)"].iter().any(|end| l.ends_with(end)))
        .filter_map(stat)
        .filter_map(|(words, value)| {
            let id = local.then(|| stat_id(&format!("{words} (local)"))).flatten().or_else(|| stat_id(&words))?;
            Some(json!({ "id": id, "value": { "min": (value * 0.8).floor() } }))
        })
        .collect()
}

/// What to search for: the waystone tier, the ultimatum, the unique or the base.
pub fn query(info: &Info, text: &str) -> Value {
    let waystone = text.find("Waystone (Tier ").and_then(|at| {
        let rest = &text[at..];
        rest.find(')').map(|end| &rest[..=end])
    });
    let mut q = json!({ "status": { "option": "securable" }, "stats": [{ "type": "and", "filters": [] }] });
    q["type"] = json!(match waystone {
        Some(base) if info.class.contains("Waystone") => base,
        _ if text.contains("Inscribed Ultimatum") => "Inscribed Ultimatum",
        _ => info.base.trim_start_matches("Superior "),
    });
    // Similar items share at least half of the mods; asking for all finds nothing.
    if matches!(info.rarity.as_str(), "Rare" | "Magic") {
        let filters = mod_filters(info, text);
        if !filters.is_empty() {
            q["stats"] = json!([{ "type": "count", "value": { "min": filters.len().div_ceil(2) }, "filters": filters }]);
        }
    }
    // An ultimatum's worth follows its level.
    let level = text.lines().find_map(|l| l.strip_prefix("Item Level:")?.trim().parse::<u32>().ok());
    if let Some(level) = level.filter(|_| q["type"] == "Inscribed Ultimatum") {
        q["filters"] = json!({ "misc_filters": { "filters": { "ilvl": { "min": level } } } });
    }
    if info.rarity == "Unique" && info.identified {
        q["name"] = json!(info.name);
    }
    q
}

pub fn link(league: &str, query: Option<&Value>) -> String {
    let league: String = league
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || *c == ' ')
        .collect::<String>()
        .replace(' ', "%20");
    let base = format!("https://www.pathofexile.com/trade2/search/poe2/{league}");
    let Some(q) = query else { return base };
    let mut zip = GzEncoder::new(Vec::new(), Compression::default());
    match zip.write_all(q.to_string().as_bytes()).and_then(|_| zip.finish()) {
        Ok(bytes) => format!("{base}/{}", URL_SAFE_NO_PAD.encode(bytes)),
        Err(_) => base,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::read;
    use std::io::Read;

    #[test]
    fn filters_by_the_items_mods() {
        let text = "Item Class: Staves\r\nRarity: Rare\r\nStorm Branch\r\nRoaring Staff\r\n--------\r\nItem Level: 60\r\n--------\r\n{ Prefix Modifier (Tier: 8) }\r\n+90(69-108) to maximum Mana\r\n+3 to Level of all Spell Skills\r\n33(30-36)% increased Critical Spell Damage Bonus\r\nAdds 1 to 41 nonsense";
        let q = query(&read(text).unwrap(), text);
        assert_eq!(q["type"], "Roaring Staff");
        let group = &q["stats"][0];
        assert_eq!((group["type"].as_str(), group["value"]["min"].as_u64()), (Some("count"), Some(2)));
        assert_eq!(group["filters"][0], json!({ "id": "explicit.stat_1050105434", "value": { "min": 72.0 } }));
        assert_eq!(group["filters"][1]["id"], "explicit.stat_124131830");
        assert_eq!(group["filters"].as_array().unwrap().len(), 3);
    }

    #[test]
    fn filters_any_item_with_mods() {
        for (class, name, base) in [("Rings", "Doom Loop\nRuby Ring", "Ruby Ring"), ("Body Armours", "Dread Shell\nSacred Regalia", "Sacred Regalia"), ("Waystones", "Dire Path\nWaystone (Tier 11)", "Waystone (Tier 11)"), ("Jewels", "Grim Spark\nRuby", "Ruby")] {
            let text = format!("Item Class: {class}\nRarity: Rare\n{name}\n--------\nItem Level: 70\n--------\n+40 to maximum Life\n20% increased Rarity of Items found");
            let q = query(&read(&text).unwrap(), &text);
            assert_eq!(q["type"], base);
            assert_eq!(q["stats"][0]["type"], "count", "{class}");
        }
    }

    #[test]
    fn matches_ultimatum_level() {
        let text = "Item Class: Inscribed Ultimatum\r\nRarity: Currency\r\nInscribed Ultimatum\r\n--------\r\nArea Level: 77\r\n--------\r\nItem Level: 77\r\n";
        let q = query(&read(text).unwrap(), text);
        assert_eq!(q["type"], "Inscribed Ultimatum");
        assert_eq!(q["filters"]["misc_filters"]["filters"]["ilvl"]["min"], 77);
    }

    #[test]
    fn fills_in_the_search() {
        let text = "Item Class: Waystones\nRarity: Magic\nHot Waystone (Tier 11) of Ruin\n--------";
        let q = query(&read(text).unwrap(), text);
        assert_eq!(q["type"], "Waystone (Tier 11)");
        let url = link("Conquerors of Wraeclast", Some(&q));
        let (start, code) = url.rsplit_once('/').unwrap();
        assert!(start.ends_with("/Conquerors%20of%20Wraeclast"));
        let mut back = String::new();
        flate2::read::GzDecoder::new(&URL_SAFE_NO_PAD.decode(code).unwrap()[..]).read_to_string(&mut back).unwrap();
        assert_eq!(serde_json::from_str::<Value>(&back).unwrap(), q);
    }
}
