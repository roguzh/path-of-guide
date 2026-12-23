package.path = "./?.lua;./?/init.lua;../runtime/lua/?.lua;../runtime/lua/?/init.lua"
package.preload["lua-utf8"] = function()
  local u = {}
  for k, v in pairs(string) do u[k] = v end
  u.next = function(_, i, n) return i + (n or 1) end
  return u
end
arg = {}
print = function() end
-- PoB files can start with "#@", which plain Lua cannot load.
function dofile(path)
  local f = assert(io.open(path, "rb"))
  local code = f:read("*a")
  f:close()
  if code:sub(1, 1) == "#" then code = "--" .. code end
  return assert(loadstring(code, "@" .. path))()
end
io.read = function() return "" end
dofile("HeadlessWrapper.lua")
if not build then error("startup failed: " .. tostring(__mainObject__.promptMsg):gsub("\n", " | ")) end
Inflate = hostInflate

local function num(v) return tonumber(v) or 0 end

-- Stats of the build as it is loaded right now.
-- Skill name to socket group, noted while reading, so later reads can skip the rest.
skillGroups = {}

-- `only`: socket group numbers to work out damage for (nil: all of them).
function snapshot(only)
  local selected = build.mainSocketGroup
  build.buildFlag = true
  runCallback("OnFrame")
  local out = build.calcsTab.mainOutput
  local spec = build.spec
  local class = spec.curAscendClassName
  if not class or class == "None" then class = spec.curClassName end
  local c = {
    class = class, level = num(build.characterLevel),
    life = num(out.Life), es = num(out.EnergyShield), mana = num(out.Mana),
    spirit = num(out.Spirit), spirit_free = num(out.SpiritUnreserved),
    fire = num(out.FireResist), fire_max = num(out.FireResistMax or 75),
    cold = num(out.ColdResist), cold_max = num(out.ColdResistMax or 75),
    lightning = num(out.LightningResist), lightning_max = num(out.LightningResistMax or 75),
    chaos = num(out.ChaosResist),
  }
  local skills, seen = {}, {}
  for i, group in ipairs(build.skillsTab.socketGroupList) do
    if group.enabled and (not only or only[i]) then
      build.mainSocketGroup = i
      build.buildFlag = true
      runCallback("OnFrame")
      local main = build.calcsTab.mainEnv.player.mainSkill
      local name = main and main.activeEffect.grantedEffect.name
      local dps = num(build.calcsTab.mainOutput.TotalDPS)
      if name and dps > 0 and not seen[name] then
        seen[name] = true
        skillGroups[name] = i
        skills[#skills + 1] = { name = name, dps = dps }
      end
    end
  end
  table.sort(skills, function(a, b) return a.dps > b.dps end)
  if #skills > 0 then c.skills = skills end
  build.mainSocketGroup = selected
  return c
end
