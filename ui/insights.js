// Tips shown without asking. All worked out here from the build, the log and copied items.
const ASCENDANCY = [[75, 8], [60, 6], [40, 4], [22, 2]]; // by this level, this many points

function waitingItems() {
  try { return JSON.parse(localStorage.getItem("waiting-items")) || []; } catch { return []; }
}
function setWaiting(list) {
  try { localStorage.setItem("waiting-items", JSON.stringify(list.slice(-3))); } catch {}
}
// An upgrade you cannot wear yet is remembered until you can.
function remember(c) {
  if (!c?.choices?.length || c.required_level <= level()) return;
  if (!c.choices.some((ch) => !verdict(changes(c.now, ch.after))[0].startsWith("▼"))) return;
  setWaiting([...waitingItems().filter((w) => w.name !== c.name), { name: c.name, level: c.required_level }]);
}
const forget = (name) => setWaiting(waitingItems().filter((w) => w.name !== name));

// Returns [text, important] pairs, most important first.
function tips(c, now, game) {
  const out = [];
  if (!c) return out;
  for (const w of waitingItems()) if (now >= w.level) out.push([`You can now wear ${w.name}. Compare it again.`, true]);
  const low = [["Fire", c.fire, c.fire_max], ["Cold", c.cold, c.cold_max], ["Lightning", c.lightning, c.lightning_max]]
    .filter(([, v, max]) => v < max).map(([n, v, max]) => `${n.toLowerCase()} ${fmt(max - v)} short`);
  if (low.length) out.push([`Cap your resists: ${low.join(", ")}. Rings, amulet and belt are the easy slots.`, true]);
  const want = ASCENDANCY.find(([lv]) => now >= lv);
  const have = c.build?.ascendancy_points;
  if (want && have !== undefined && have < want[1]) out.push([`Ascendancy: you use ${have} of 8 points. Run a Trial of the Sekhemas or of Chaos.`, true]);
  const unspent = c.build?.max_points ? c.build.max_points - c.build.points : 0;
  if (unspent > 0) out.push([`${unspent} passive point${unspent > 1 ? "s" : ""} not used. Spend ${unspent > 1 ? "them" : "it"} in the passive tree, or check Rewards for a missed one.`, true]);
  const [one, two] = [c.build?.weapon_set_1 || 0, c.build?.weapon_set_2 || 0];
  if (one !== two) out.push([`Weapon set ${one < two ? "I" : "II"} has ${Math.abs(one - two)} free points.`, false]);
  if (c.build?.gear.length) {
    const worn = Object.fromEntries(c.build.gear);
    const empty = ["Helmet", "Body Armour", "Gloves", "Boots", "Amulet", "Ring 1", "Ring 2", "Belt"].filter((s) => !worn[s]);
    if (empty.length) out.push([`Nothing worn: ${empty.join(", ")}. Even a cheap rare helps.`, true]);
    const speed = Number(worn.Boots?.match(/(\d+)% increased Movement Speed/)?.[1] || 0);
    if (worn.Boots && now >= 30 && speed < 20) out.push([speed ? `Your boots give only ${speed}% movement speed. Buy or craft boots with 25% or more.` : "Your boots have no movement speed. Buy or craft boots with it first.", false]);
  }
  if (c.spirit_free >= 30) out.push([`${fmt(c.spirit_free)} Spirit is unused. Add a Spirit gem, like a herald or aura.`, false]);
  if (c.chaos < 0) out.push([`Chaos resist is ${fmt(c.chaos)}. After the other resists, look for chaos resist on rings, amulet or belt.`, false]);
  if (game.area_level && game.area_level < 65 && game.area_level > now + 3) out.push([`This area is level ${game.area_level}, above yours. Take care.`, false]);
  if (now - c.level >= 3) out.push([`These tips use your level ${c.level} build. Copy a new code from poe.ninja: it loads by itself.`, false]);
  return out;
}

const tipList = (list) => list.map(([text, important]) => `<div class="tip ${important ? "important" : ""}">${esc(text)}</div>`).join("");

// What to do with the copied item, in one line.
const CURRENCY = {
  "Orb of Transmutation": "Makes a normal item magic. Use freely.",
  "Orb of Augmentation": "Adds a second mod to a magic item. Use freely.",
  "Regal Orb": "Turns a magic item rare. Good for your own crafting.",
  "Orb of Alchemy": "Turns a normal or magic item into a 4 mod rare.",
  "Exalted Orb": "Adds a mod to a rare. Also the main trade money: save it.",
  "Chaos Orb": "Swaps one mod on a rare. Valuable: save or trade.",
  "Orb of Annulment": "Removes a random mod. Valuable: save or trade.",
  "Divine Orb": "Rerolls mod values. Very valuable: save it.",
  "Vaal Orb": "Corrupts an item. Use it last, and only if you can lose it.",
  "Artificer's Orb": "Adds a rune socket to gear.",
  "Gemcutter's Prism": "Raises gem quality. Sells well.",
  "Scroll of Wisdom": "Identifies an item.",
};

function advice(info, text, tiers, rating) {
  if (info.class === "Stackable Currency") return CURRENCY[info.name] || "";
  if (info.class.includes("Essence")) return "Adds a chosen mod when crafting. Ask in the chat which item it suits.";
  if (!info.gear) return "";
  if (info.rarity === "Unique") return "Check the price before you break it down.";
  const spare = /\nSockets: /.test(text) || /\nQuality: \+/.test(text);
  if (info.rarity === "Rare") {
    if (rating?.label !== "Skip") return "";
    return spare ? "Weak mods. Salvage it: it has sockets or quality." : "Weak mods. Disenchant or sell it.";
  }
  const ilvl = Number(text.match(/Item Level: (\d+)/)?.[1] || 0);
  const goodBase = ilvl >= 79 && tiers.some(([kind, tier]) => /^endgame->(jewellery|normalcraft->economy)|^endgame (jewellery|normalcraft economy)/.test(kind) && /t1|t2|^jt[12]/.test(tier));
  if (goodBase) return `Good crafting base (item level ${ilvl}). Keep it.`;
  return spare ? "Salvage it: it has sockets or quality." : "";
}
