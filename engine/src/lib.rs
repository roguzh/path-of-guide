//! Runs Path of Building (MIT) without its window to read a character and compare items.
mod code;
mod session;

pub use code::decode;
pub use session::Session;

use serde::{Deserialize, Serialize};

/// An item the player put on after the build code was made: (slot name, copied item text).
pub type Swap = (String, String);

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Skill {
    pub name: String,
    pub dps: f64,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Character {
    pub class: String,
    pub level: i64,
    pub life: f64,
    pub es: f64,
    pub mana: f64,
    pub spirit: f64,
    pub spirit_free: f64,
    pub fire: f64,
    pub fire_max: f64,
    pub cold: f64,
    pub cold_max: f64,
    pub lightning: f64,
    pub lightning_max: f64,
    pub chaos: f64,
    #[serde(default)]
    pub skills: Vec<Skill>,
    /// Worn items, passives and point counts. Filled for the saved character only.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub build: Option<Build>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Build {
    /// (slot, item text)
    #[serde(default)]
    pub gear: Vec<(String, String)>,
    #[serde(default)]
    pub notables: Vec<String>,
    pub points: i64,
    #[serde(default)]
    pub max_points: i64,
    #[serde(default)]
    pub weapon_set_1: i64,
    #[serde(default)]
    pub weapon_set_2: i64,
    pub ascendancy_points: i64,
}

/// The character with one extra mod.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Test {
    pub name: String,
    #[serde(rename = "mod")]
    pub line: String,
    pub after: Character,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Upgrades {
    pub now: Character,
    pub tests: Vec<Test>,
}

/// One possible slot for a copied item, with the character as it would be.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Choice {
    pub slot: String,
    pub worn: String,
    pub after: Character,
}

/// One mod on a rare item. Tier 1 is the strongest; 0 means not known.
#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Mod {
    pub line: String,
    pub tier: i64,
    pub of: i64,
    pub useful: bool,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Rating {
    /// "Jackpot", "Maybe" or "Skip", from mod tiers only.
    pub label: String,
    /// False when the text came from plain Ctrl+C and tiers are approximate.
    pub exact: bool,
    pub mods: Vec<Mod>,
}

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Comparison {
    #[serde(default)]
    pub rating: Option<Rating>,
    #[serde(default)]
    pub unidentified: bool,
    pub name: String,
    pub base: String,
    pub rarity: String,
    pub required_level: i64,
    #[serde(default)]
    pub blocked: Option<String>,
    pub now: Character,
    #[serde(default)]
    pub choices: Vec<Choice>,
}
