//! One running copy of Path of Building. It uses a few hundred MB, so drop it when idle.
use crate::{Character, Comparison, Swap, Upgrades};
use flate2::read::{DeflateDecoder, ZlibDecoder};
use mlua::{Lua, LuaSerdeExt};
use std::{io::Read, path::Path};

pub struct Session {
    lua: Lua,
}

fn inflate(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    if ZlibDecoder::new(data).read_to_end(&mut out).is_err() {
        out.clear();
        let _ = DeflateDecoder::new(data).read_to_end(&mut out);
    }
    out
}

fn friendly(e: mlua::Error) -> String {
    let text = e.to_string();
    let first = text.lines().next().unwrap_or("").trim_start_matches("runtime error: ");
    format!("Path of Building: {first}")
}

impl Session {
    /// `pob` is the folder holding `src` and `runtime`. Changes the process working directory.
    pub fn start(pob: &Path) -> Result<Self, String> {
        std::env::set_current_dir(pob.join("src"))
            .map_err(|_| "The pob folder is missing. Keep it next to the app.".to_string())?;
        // PoB needs the ffi/debug libraries. The only code loaded is the bundled PoB.
        let lua = unsafe { Lua::unsafe_new() };
        let setup = || -> mlua::Result<()> {
            let host = lua.create_function(|lua, data: mlua::String| lua.create_string(inflate(&data.as_bytes())))?;
            lua.globals().set("hostInflate", host)?;
            lua.load(include_str!("harness.lua")).set_name("harness").exec()?;
            lua.load(include_str!("items.lua")).set_name("items").exec()
        };
        setup().map_err(friendly)?;
        Ok(Self { lua })
    }

    pub fn character(&self, code: &str, swaps: &[Swap]) -> Result<Character, String> {
        let xml = crate::decode(code)?;
        let call = || -> mlua::Result<Character> {
            let read: mlua::Function = self.lua.globals().get("readCharacter")?;
            let value: mlua::Value = read.call((xml, self.lua.to_value(swaps)?))?;
            self.lua.from_value(value)
        };
        call().map_err(friendly)
    }

    pub fn compare(&self, code: &str, swaps: &[Swap], item: &str) -> Result<Comparison, String> {
        let xml = crate::decode(code)?;
        let call = || -> mlua::Result<Comparison> {
            let compare: mlua::Function = self.lua.globals().get("compareItem")?;
            let value: mlua::Value = compare.call((xml, self.lua.to_value(swaps)?, item))?;
            self.lua.from_value(value)
        };
        call().map_err(friendly)
    }

    pub fn upgrades(&self, code: &str, swaps: &[Swap], skills: &[String]) -> Result<Upgrades, String> {
        let xml = crate::decode(code)?;
        let call = || -> mlua::Result<Upgrades> {
            let test: mlua::Function = self.lua.globals().get("upgrades")?;
            let value: mlua::Value = test.call((xml, self.lua.to_value(swaps)?, self.lua.to_value(skills)?))?;
            self.lua.from_value(value)
        };
        call().map_err(friendly)
    }
}
