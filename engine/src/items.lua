local SLOTS = { "Weapon 1", "Weapon 2", "Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1", "Ring 2", "Belt" }

-- Text copied with advanced descriptions shows roll ranges like 125(120-139). Keep the roll.
local function parseItem(text)
  text = text:gsub("\r", ""):gsub("(%d)%(%-?[%d%.]+%-%-?[%d%.]+%)", "%1")
  local item = new("Item"):Item(text)
  if not item.base then error("this item was not recognised", 0) end
  return item
end

local function equip(slot, item)
  build.itemsTab:AddItem(item, true)
  build.itemsTab.slots[slot]:SetSelItemId(item.id)
  build.itemsTab:PopulateSlots()
end

local function open(xml, swaps)
  loadBuildFromXML(xml, "guide")
  runCallback("OnFrame")
  for _, swap in ipairs(swaps) do equip(swap[1], parseItem(swap[2])) end
end

-- Rare item labels, from how high each mod's tier is (not from market prices).
local JUNK = { "Light Radius", "Stun", "Thorns", "Requirement", "Accuracy", "Regeneration", "reflect", "Charges gained" }

local function numbers(text)
  local list = {}
  for n in text:gmatch("%-?%d+%.?%d*") do list[#list + 1] = tonumber(n) end
  return list
end

local function shape(text)
  return (text:gsub("%([%d%.%-]+%)", "#"):gsub("%d+%.?%d*", "#"):gsub("%+#", "#"):lower())
end

-- Lowest and highest value of every number in a mod line like "+(10-19) to maximum Life".
local function ranges(text)
  local list = {}
  local rest = text:gsub("%((%-?[%d%.]+)%-(%-?[%d%.]+)%)", function(a, b)
    list[#list + 1] = { tonumber(a), tonumber(b) }
    return "@"
  end)
  local out, i = {}, 0
  for token in rest:gmatch("[@%d%.]+") do
    if token == "@" then i = i + 1; out[#out + 1] = list[i]
    elseif tonumber(token) then out[#out + 1] = { tonumber(token), tonumber(token) } end
  end
  return out
end

local function spawnable(item)
  local pool = {}
  for _, mod in pairs(item.affixes or {}) do
    if (mod.type == "Prefix" or mod.type == "Suffix") and item:GetModSpawnWeight(mod) > 0 then pool[#pool + 1] = mod end
  end
  return pool
end

-- Tier 1 is the strongest mod of its family on this kind of item.
local function tierOf(pool, found)
  local tier, of = 1, 0
  for _, mod in ipairs(pool) do
    if mod.group == found.group and mod.type == found.type and #mod == #found then
      of = of + 1
      if mod.level > found.level then tier = tier + 1 end
    end
  end
  return tier, of
end

-- Ctrl+Alt+C names every mod, so tiers are exact.
local function namedMods(pool, text)
  local mods, current = {}, nil
  for line in (text .. "\n"):gmatch("(.-)\n") do
    local name = line:match('^{.-Modifier "(.-)"')
    if name then
      current = { name = name, lines = {} }
      mods[#mods + 1] = current
    elseif line:match("^{") or line:match("^%-%-%-") then
      current = nil
    elseif current and line ~= "" then
      current.lines[#current.lines + 1] = line:gsub("%s*%([%a ]+%)$", "")
    end
  end
  local out = {}
  for _, m in ipairs(mods) do
    local first = m.lines[1]
    local entry = { line = table.concat(m.lines, ", "):gsub("(%d)%(%-?[%d%.]+%-%-?[%d%.]+%)", "%1"), tier = 0, of = 0 }
    if first then
      local want = shape((first:gsub("(%d)%(%-?[%d%.]+%-%-?[%d%.]+%)", "%1")))
      for _, mod in ipairs(pool) do
        if mod.affix == m.name and #mod == #m.lines and shape(mod[1]) == want then
          entry.tier, entry.of = tierOf(pool, mod)
          break
        end
      end
    end
    out[#out + 1] = entry
  end
  return out
end

-- Plain Ctrl+C adds mods of the same stat together. Match the single stat mods;
-- a total above the best tier counts as best.
local function plainMods(pool, item)
  local out = {}
  for _, modLine in ipairs(item.explicitModLines) do
    local line = modLine.line
    local want, value = shape(line), numbers(line)
    local best, top
    for _, mod in ipairs(pool) do
      if #mod == 1 and shape(mod[1]) == want then
        local r = ranges(mod[1])
        if not top or mod.level > top.level then top = mod end
        if r[1] and value[1] and value[1] >= r[1][1] and value[1] <= r[1][2] then
          if not best or mod.level > best.level then best = mod end
        end
      end
    end
    if not best and top then
      local r = ranges(top[1])
      if r[1] and value[1] and value[1] > r[1][2] then best = top end
    end
    local entry = { line = line, tier = 0, of = 0 }
    if best then entry.tier, entry.of = tierOf(pool, best) end
    out[#out + 1] = entry
  end
  return out
end

local function rate(item, text)
  local pool = spawnable(item)
  if #pool == 0 then return nil end
  local plain = not text:find('Modifier "', 1, true)
  local mods = plain and plainMods(pool, item) or namedMods(pool, text)
  local top, good = 0, 0
  for _, m in ipairs(mods) do
    local junk = false
    for _, word in ipairs(JUNK) do
      if m.line:find(word, 1, true) then junk = true end
    end
    m.useful = not junk
    if m.tier > 0 and m.useful then
      if m.tier <= 2 then
        top = top + (m.line:find("Level of all", 1, true) and 2 or 1)
      elseif (m.of - m.tier + 1) / m.of >= 0.6 then
        good = good + 1
      end
    end
  end
  local label = "Skip"
  if top >= 3 then label = "Jackpot"
  elseif top >= 2 or (top >= 1 and top + good >= 3) then label = "Maybe" end
  return { label = label, exact = not plain, mods = mods }
end

local function describe()
  local gear, notables = {}, {}
  for _, name in ipairs(SLOTS) do
    local slot = build.itemsTab.slots[name]
    local item = slot and slot.selItemId ~= 0 and build.itemsTab.items[slot.selItemId]
    if item then
      local lines = { (item.title or item.name or "") .. (item.title and (", " .. (item.baseName or "")) or "") }
      for _, list in ipairs({ item.runeModLines, item.implicitModLines, item.explicitModLines }) do
        for _, m in ipairs(list or {}) do
          -- "Bonded" rune lines only count for some classes, so leave them out.
          if not m.line:find("^Bonded") then
            lines[#lines + 1] = itemLib.applyRange(m.line, m.range or 0.5, m.valueScalar)
          end
        end
      end
      gear[#gear + 1] = { name, table.concat(lines, "; ") }
    end
  end
  for _, node in pairs(build.spec.allocNodes) do
    if (node.type == "Notable" or node.type == "Keystone") and node.dn then
      notables[#notables + 1] = node.ascendancyName and (node.dn .. " (ascendancy)") or node.dn
    end
  end
  table.sort(notables)
  local used, ascendancy, _, _, set1, set2, set3 = build.spec:CountAllocNodes()
  -- A node taken in several weapon sets is paid for once (same sum PoB shows).
  local spent = used - (set1 + set2 + set3 - math.max(set1, set2, set3))
  -- Points a character of this level has with every campaign reward done.
  local level, quest = tonumber(build.characterLevel) or 1, 0
  for _, act in ipairs(build.acts) do
    if level >= act.level then quest = act.questPoints end
  end
  local extra = build.calcsTab.mainOutput.ExtraPoints or 0
  return { gear = gear, notables = notables, points = spent, max_points = level - 1 + quest + extra,
    weapon_set_1 = set1, weapon_set_2 = set2, ascendancy_points = ascendancy }
end

function readCharacter(xml, swaps)
  open(xml, swaps)
  local result = snapshot()
  result.build = describe()
  return result
end

-- Staff, wand and sceptre are all caster weapons. Quarterstaves are not.
local CASTER = { Staff = true, Wand = true, Sceptre = true }
local function weaponKind(item)
  if item.type == "Staff" and item.base.subType == "Warstaff" then return "Quarterstaff" end
  return item.type
end

-- Why this character would not use the item, if so. Level and attributes are
-- not checked: the player can raise them.
local function blocker(item)
  local id = build.itemsTab.slots["Weapon 1"].selItemId
  local worn = id ~= 0 and build.itemsTab.items[id]
  if worn and (item.base.weapon or CASTER[weaponKind(item)]) then
    local mine, theirs = weaponKind(worn), weaponKind(item)
    if mine ~= theirs and not (CASTER[mine] and CASTER[theirs]) then return "You use a different kind of weapon." end
  end
end

function compareItem(xml, swaps, text)
  open(xml, swaps)
  local item = parseItem(text)
  local result = {
    name = item.title or item.baseName or item.name, base = item.baseName or "",
    rarity = item.rarity or "NORMAL",
    required_level = tonumber(item.requirements and item.requirements.level) or 0,
    now = snapshot(),
    blocked = blocker(item),
  }
  if item.rarity == "RARE" then
    if text:find("\nUnidentified", 1, true) then result.unidentified = true
    else result.rating = rate(item, (text:gsub("\r", ""))) end
  end
  local choices = {}
  for _, name in ipairs(SLOTS) do
    local slot = build.itemsTab.slots[name]
    if slot and build.itemsTab:IsItemValidForSlot(item, name) then
      local old = slot.selItemId
      local worn = old ~= 0 and build.itemsTab.items[old]
      equip(name, parseItem(text))
      choices[#choices + 1] = { slot = name, worn = worn and (worn.title or worn.baseName) or "Empty", after = snapshot() }
      slot:SetSelItemId(old)
      build.itemsTab:PopulateSlots()
    end
  end
  if #choices > 0 then result.choices = choices end
  return result
end

-- What a typical extra mod would add, for "what should I upgrade next".
local TESTS = {
  { "+1 to all spell skills", "+1 to Level of all Spell Skills" },
  { "+1 to all projectile skills", "+1 to Level of all Projectile Skills" },
  { "+1 to all melee skills", "+1 to Level of all Melee Skills" },
  { "40% spell damage", "40% increased Spell Damage" },
  { "Cast speed", "15% increased Cast Speed" },
  { "Attack speed", "10% increased Attack Speed" },
  { "Critical chance", "30% increased Critical Hit Chance" },
  { "Critical damage", "+25% to Critical Damage Bonus" },
  { "Maximum life", "+100 to maximum Life" },
  { "Energy shield", "+100 to maximum Energy Shield" },
}

function upgrades(xml, swaps, wanted)
  open(xml, swaps)
  skillGroups = {}
  local base = snapshot()
  -- Only the player's main skills (else the strongest one) are worked out again.
  local only, any = {}, false
  for _, name in ipairs(wanted or {}) do
    if skillGroups[name] then only[skillGroups[name]] = true; any = true end
  end
  if not any and base.skills then only[skillGroups[base.skills[1].name]] = true end
  local out = {}
  for _, test in ipairs(TESTS) do
    build.configTab.input.customMods = test[2]
    build.configTab:BuildModList()
    out[#out + 1] = { name = test[1], mod = test[2], after = snapshot(only) }
  end
  build.configTab.input.customMods = ""
  build.configTab:BuildModList()
  return { now = base, tests = out }
end
