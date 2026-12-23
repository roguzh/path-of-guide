//! Turning a build code into the XML Path of Building reads.
use base64::{engine::general_purpose::URL_SAFE_NO_PAD, Engine};
use flate2::read::ZlibDecoder;
use std::io::Read;

pub fn decode(code: &str) -> Result<String, String> {
    let bad = "That is not a complete build code. Copy it again.";
    let clean: String = code.chars().filter(|c| !c.is_whitespace() && *c != '=').collect();
    let clean = clean.replace('+', "-").replace('/', "_");
    let bytes = URL_SAFE_NO_PAD.decode(clean).map_err(|_| bad)?;
    let mut xml = String::new();
    ZlibDecoder::new(&bytes[..]).take(20_000_000).read_to_string(&mut xml).map_err(|_| bad)?;
    if !xml.contains("<PathOfBuilding2") {
        return Err("This code is not from Path of Building for PoE2.".into());
    }
    Ok(without_combat_assumptions(&xml))
}

/// Sites like poe.ninja add "enemy is ignited, chilled..." settings that inflate damage.
/// Dropping them keeps numbers comparable whichever place the code came from.
fn without_combat_assumptions(xml: &str) -> String {
    xml.split_inclusive('\n')
        .filter(|line| {
            let line = line.trim_start();
            !(line.starts_with("<Input ")
                && ["name=\"condition", "name=\"multiplier", "name=\"flameWallAddedDamage\""]
                    .iter()
                    .any(|n| line.contains(n)))
        })
        .collect()
}
