//! Prices from poe.ninja's supported economy endpoints (https://poe.ninja/docs/api).
//! Answers are kept for an hour (poe.ninja updates about hourly) to stay polite.
use crate::item::Info;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const EXCHANGE: [&str; 15] = [
    "Currency", "Runes", "Essences", "UncutGems", "LineageSupportGems", "SoulCores", "Idols", "Ritual",
    "Fragments", "Abyss", "Expedition", "Delirium", "Breach", "Verisium", "Forgemarks",
];
const MAX_AGE: u64 = 3600;

#[derive(Serialize, Deserialize, Clone)]
struct Cached {
    at: u64,
    etag: Option<String>,
    body: Value,
}

#[derive(Serialize, Debug, Clone)]
pub struct Price {
    /// What one item is worth, ready to show: "2.4 div" or "35 ex".
    pub each: String,
    /// The whole stack, when there is more than one.
    pub total: Option<String>,
    pub divine: f64,
    pub week_change: Option<f64>,
    pub note: Option<String>,
    pub league: String,
}

pub struct Market {
    pub base: String,
    pub agent: String,
    /// Empty means the current challenge league.
    pub league: String,
    file: PathBuf,
    cache: HashMap<String, Cached>,
}

fn now() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

fn encode(text: &str) -> String {
    text.bytes()
        .map(|b| if b.is_ascii_alphanumeric() { (b as char).to_string() } else { format!("%{b:02X}") })
        .collect()
}

fn round(v: f64) -> String {
    let v = (v * 1000.0).round() / 1000.0; // hide tiny conversion errors
    if v >= 10.0 { format!("{v:.0}") } else if v >= 1.0 { format!("{v:.1}") } else { format!("{v:.2}") }
}

/// `value` is in the league's main currency; shows small values in exalted.
fn label(value: f64, core: &Value) -> (String, f64) {
    let primary = core["primary"].as_str().unwrap_or("divine");
    let rate = |id: &str| if id == primary { Some(1.0) } else { core["rates"][id].as_f64() };
    let divine = value * rate("divine").unwrap_or(1.0);
    match rate("exalted") {
        Some(ex) if divine < 1.0 => (format!("{} ex", round(value * ex)), divine),
        _ => (format!("{} div", round(divine)), divine),
    }
}

/// The exchange categories, most likely one first.
fn exchange_order(name: &str) -> Vec<&'static str> {
    let hint = [
        ("Essence", "Essences"), ("Rune", "Runes"), ("Uncut", "UncutGems"), ("Omen", "Ritual"),
        ("Soul Core", "SoulCores"), ("Catalyst", "Breach"), ("Liquid", "Delirium"), ("Idol", "Idols"),
    ]
    .iter()
    .find(|(word, _)| name.contains(word))
    .map(|(_, kind)| *kind);
    hint.into_iter().chain(EXCHANGE.into_iter().filter(move |k| Some(*k) != hint)).collect()
}

fn unique_kind(class: &str) -> &'static str {
    match class {
        "Amulets" | "Rings" | "Belts" => "UniqueAccessories",
        "Body Armours" | "Helmets" | "Gloves" | "Boots" | "Shields" | "Bucklers" | "Foci" | "Quivers" => "UniqueArmours",
        "Jewels" => "UniqueJewels",
        "Charms" => "UniqueCharms",
        c if c.contains("Flask") => "UniqueFlasks",
        c if c.contains("Tablet") => "UniqueTablets",
        c if c.contains("Relic") => "UniqueSanctumRelics",
        _ => "UniqueWeapons",
    }
}

fn exchange_price(body: &Value, info: &Info) -> Option<Price> {
    let items = body["items"].as_array()?;
    let id = items.iter().find(|i| i["name"].as_str() == Some(&info.name))?["id"].clone();
    let line = body["lines"].as_array()?.iter().find(|l| l["id"] == id)?;
    let value = line["primaryValue"].as_f64()?;
    let (each, divine) = label(value, &body["core"]);
    let total = (info.stack > 1).then(|| label(value * info.stack as f64, &body["core"]).0);
    Some(Price { each, total, divine, week_change: line["sparkline"]["totalChange"].as_f64(), note: None, league: String::new() })
}

fn unique_price(body: &Value, info: &Info) -> Option<Price> {
    let found: Vec<&Value> = body["lines"]
        .as_array()?
        .iter()
        .filter(|l| l["baseType"].as_str() == Some(&info.base) || (!info.identified && l["baseType"].as_str() == Some(&info.name)))
        .filter(|l| !info.identified || l["name"].as_str() == Some(&info.name))
        .collect();
    let value = |l: &&Value| l["primaryValue"].as_f64().unwrap_or(0.0);
    let low = found.iter().min_by(|a, b| value(a).total_cmp(&value(b)))?;
    let high = found.iter().max_by(|a, b| value(a).total_cmp(&value(b)))?;
    let (low_text, divine) = label(value(low), &body["core"]);
    let each = if value(high) > value(low) { format!("{low_text} – {}", label(value(high), &body["core"]).0) } else { low_text };
    let listings: u64 = found.iter().filter_map(|l| l["listingCount"].as_u64()).sum();
    let note = if !info.identified {
        Some("Unidentified: the range covers every unique on this base.".to_string())
    } else if listings < 10 {
        Some(format!("Only {listings} listed, so the price may be off."))
    } else if found.len() > 1 {
        Some("Several versions exist. Check which one you have.".to_string())
    } else {
        None
    };
    let week = (found.len() == 1).then(|| low["sparkLine"]["totalChange"].as_f64()).flatten();
    Some(Price { each, total: None, divine, week_change: week, note, league: String::new() })
}

impl Market {
    pub fn new(file: PathBuf) -> Self {
        let cache = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        Self { base: "https://poe.ninja".into(), agent: "PathOfGuide/0.4 (personal overlay app)".into(), league: String::new(), file, cache }
    }

    fn get(&mut self, path: &str) -> Result<Value, String> {
        let old = self.cache.get(path).cloned();
        if let Some(c) = old.as_ref().filter(|c| now().saturating_sub(c.at) < MAX_AGE) {
            return Ok(c.body.clone());
        }
        let mut request = ureq::get(&format!("{}{path}", self.base)).set("User-Agent", &self.agent).timeout(Duration::from_secs(10));
        if let Some(tag) = old.as_ref().and_then(|c| c.etag.as_deref()) {
            request = request.set("If-None-Match", tag);
        }
        let fresh = match request.call() {
            Ok(r) if r.status() == 304 => old.as_ref().map(|c| Cached { at: now(), ..c.clone() }),
            Ok(r) => {
                let etag = r.header("ETag").map(str::to_string);
                r.into_string().ok().and_then(|t| serde_json::from_str(&t).ok()).map(|body| Cached { at: now(), etag, body })
            }
            Err(_) => None,
        };
        match fresh {
            Some(c) => {
                let body = c.body.clone();
                self.cache.insert(path.to_string(), c);
                if let Ok(text) = serde_json::to_string(&self.cache) {
                    let _ = std::fs::write(&self.file, text);
                }
                Ok(body)
            }
            // Offline: an old price is better than none.
            None => old.map(|c| c.body).ok_or_else(|| "Could not reach poe.ninja.".to_string()),
        }
    }

    pub fn leagues(&mut self) -> Result<Vec<String>, String> {
        let body = self.get("/poe2/api/economy/leagues")?;
        Ok(body.as_array().into_iter().flatten().filter_map(|l| l["id"].as_str().map(str::to_string)).collect())
    }

    /// `Ok(None)` means poe.ninja has no price for this item.
    pub fn price(&mut self, info: &Info) -> Result<Option<Price>, String> {
        let unique = info.rarity == "Unique";
        if !unique && matches!(info.rarity.as_str(), "Magic" | "Rare") {
            return Ok(None);
        }
        let league = match self.league.is_empty() {
            false => self.league.clone(),
            true => self.leagues()?.first().cloned().ok_or("poe.ninja listed no league.")?,
        };
        let query = |kind: &str| format!("league={}&type={kind}", encode(&league));
        let found = if unique {
            let body = self.get(&format!("/poe2/api/economy/stash/current/item/overview?{}", query(unique_kind(&info.class))))?;
            unique_price(&body, info)
        } else {
            let mut found = None;
            for kind in exchange_order(&info.name) {
                let body = self.get(&format!("/poe2/api/economy/exchange/current/overview?{}", query(kind)))?;
                found = exchange_price(&body, info);
                if found.is_some() {
                    break;
                }
            }
            found
        };
        Ok(found.map(|p| Price { league, ..p }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::item::read;
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    /// A stand-in for poe.ninja that answers with the documented shapes.
    fn fake() -> (String, Arc<Mutex<Vec<String>>>) {
        let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", server.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for mut s in server.incoming().flatten() {
                let mut buf = [0; 2000];
                let n = s.read(&mut buf).unwrap_or(0);
                let path = String::from_utf8_lossy(&buf[..n]).split_whitespace().nth(1).unwrap_or("").to_string();
                log.lock().unwrap().push(path.clone());
                let core = r#""core":{"primary":"divine","rates":{"exalted":300,"chaos":27}}"#;
                let body = if path.ends_with("leagues") {
                    r#"[{"id":"Test League","name":"Test League"}]"#.to_string()
                } else if path.contains("type=Currency") {
                    format!(r#"{{{core},"items":[{{"id":"exalted","name":"Exalted Orb"}}],"lines":[{{"id":"exalted","primaryValue":0.0033333,"sparkline":{{"totalChange":-4}}}}]}}"#)
                } else if path.contains("UniqueAccessories") {
                    format!(r#"{{{core},"lines":[{{"name":"Headhunter","baseType":"Heavy Belt","primaryValue":348,"listingCount":238}}]}}"#)
                } else {
                    format!(r#"{{{core},"items":[],"lines":[]}}"#)
                };
                let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        (address, seen)
    }

    #[test]
    fn prices_currency_and_uniques_and_caches() {
        let (base, seen) = fake();
        let file = std::env::temp_dir().join(format!("prices-test-{}.json", std::process::id()));
        let _ = std::fs::remove_file(&file);
        let mut m = Market::new(file.clone());
        m.base = base;
        let orbs = read("Item Class: Stackable Currency\nRarity: Currency\nExalted Orb\n--------\nStack Size: 450/5000").unwrap();
        let p = m.price(&orbs).unwrap().unwrap();
        assert_eq!((p.each.as_str(), p.total.as_deref(), p.league.as_str()), ("1.0 ex", Some("1.5 div"), "Test League"));
        let belt = read("Item Class: Belts\nRarity: Unique\nHeadhunter\nHeavy Belt\n--------").unwrap();
        assert_eq!(m.price(&belt).unwrap().unwrap().each, "348 div");
        let count = seen.lock().unwrap().len();
        m.price(&orbs).unwrap();
        assert_eq!(seen.lock().unwrap().len(), count, "second look comes from the cache");
        let rare = read("Item Class: Belts\nRarity: Rare\nX\nHeavy Belt\n--------").unwrap();
        assert!(m.price(&rare).unwrap().is_none());
        let unknown = read("Item Class: Waystones\nRarity: Currency\nNope\n--------").unwrap();
        assert!(m.price(&unknown).unwrap().is_none());
        assert!(seen.lock().unwrap().iter().any(|p| p.contains("league=Test%20League")));
        let _ = std::fs::remove_file(file);
    }
}
