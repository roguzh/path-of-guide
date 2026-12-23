// The item card: what changes if you wear the item you copied.
const RARITY = { NORMAL: "#C8C8C8", MAGIC: "#8888FF", RARE: "#FFFF77", UNIQUE: "#D97B30" };
let comparison = null;
let itemText = "";
let request = 0;

// The values worth showing, with starred skills first in mind.
function changes(now, after) {
  const list = [
    ["es", "Energy Shield", now.es, after.es],
    ["life", "Life", now.life, after.life],
    ["mana", "Mana", now.mana, after.mana],
    ["spirit", "Spirit free", now.spirit_free, after.spirit_free],
    ["fire", "Fire resist", now.fire, after.fire],
    ["cold", "Cold resist", now.cold, after.cold],
    ["lightning", "Lightning resist", now.lightning, after.lightning],
    ["chaos", "Chaos resist", now.chaos, after.chaos],
  ];
  const main = starred();
  const names = new Set([...now.skills, ...after.skills].map((s) => s.name));
  for (const name of names) {
    if (main.length && !main.includes(name)) continue;
    const dps = (c) => c.skills.find((s) => s.name === name)?.dps || 0;
    list.push(["dmg", name, dps(now), dps(after)]);
  }
  return list.filter(([, , a, b]) => Math.round(a) !== Math.round(b));
}

function verdict(list) {
  const up = list.some(([, , a, b]) => b > a);
  const down = list.some(([, , a, b]) => b < a);
  if (up && !down) return ["▲ Better", "#33FF77", "Better than yours"];
  if (up && down) return ["◆ Mixed", "#FFFF77", "Mixed: check it"];
  if (down) return ["▼ Worse", "#FF5566", "Worse than yours"];
  return ["– No change", "#9C927D", "No change"];
}

const LABELS = { Jackpot: "#E8B84A", Maybe: "#FFFF77", Skip: "#9C927D" };
const waiting = (text) => `<div class="inline note" role="status"><div class="spinner"></div>${text}</div>`;
// The card being shown: price and comparison arrive separately.
let card = null;

function priceBlock() {
  if (noSetPrice()) return unpriced();
  if (!card.priced) return "";
  if (card.price === undefined) return waiting("Looking up the price…");
  if (card.priceError) return `<div class="warn">${esc(card.priceError)}</div>`;
  const p = card.price;
  if (!p) return unpriced();
  const week = p.week_change ? ` · ${p.week_change > 0 ? "▲" : "▼"} ${Math.abs(Math.round(p.week_change))}% this week` : "";
  return `<div class="price"><b>${esc(p.total || p.each)}</b>` +
    `<span class="note">${p.total ? `${card.info.stack} × ${esc(p.each)}` : "each"} · ${esc(p.league)}${week}</span>` +
    (p.note ? `<span class="note">${esc(p.note)}</span>` : "") + `</div>`;
}

const noSetPrice = () => isMap() || /Inscribed Ultimatum/.test(itemText);

const TRADE_BUTTONS = `<button id="trade" class="btn" style="flex:none">Open trade site</button>` +
  `<button id="trade-browser" class="btn" style="flex:none">Open in my browser</button>`;

// Some items have no set price because it depends on what is on them.
function unpriced() {
  if (card.info.rarity === "Rare" && card.info.gear) return `<div class="note">poe.ninja has no price for this item.</div>`;
  const tier = itemText.match(/Waystone \(Tier (\d+)\)/)?.[1];
  let text = "poe.ninja has no price for this item. Check the trade site.";
  if (isMap()) text = `No set price: it depends on the tier and mods. The trade site opens on Waystone (Tier ${tier || "?"}); compare ones with similar mods. Most are cheap, so it is often better to run it.`;
  if (/Inscribed Ultimatum/.test(itemText)) text = "No set price: it depends on the area level and number of trials. The trade site opens on ultimatums of your level or higher.";
  return `<div class="note">${esc(text)}</div>${card.info.gear ? "" : TRADE_BUTTONS}`;
}

// NeverSink's value groups; gear base groups are left for the AI to read.
function tierBlock() {
  const hit = (card.tiers || []).find(([kind, tier]) => /^(currency|sockets|gems|fragments)/.test(kind) && /^[sabcde]$/.test(tier));
  return hit ? `<div class="note">Loot filter tier: <b>${hit[1].toUpperCase()}</b> (S is best)</div>` : "";
}

function ratingBlock(c) {
  if (c.unidentified) return `<div class="warn">Identify it first to rate it.</div>`;
  const r = c.rating;
  if (!r) return "";
  const mods = r.mods.map((m) => `<div class="mod ${m.useful && m.tier && m.tier <= 2 ? "top" : ""}"><span>${esc(m.line)}</span><span class="num">${m.tier ? `T${m.tier} of ${m.of}` : "?"}</span></div>`).join("");
  return `<div><div class="rating" style="color:${LABELS[r.label]}">${r.label}</div>${mods}` +
    `<div class="note">Rated by mod tiers (T1 is best), not market price.${r.exact ? "" : " Copy with Ctrl+Alt+C for exact tiers."}</div></div>`;
}

function compareBlock() {
  if (!card.info.gear) return "";
  if (!character) return `<div class="note">Load your character to compare gear.</div>`;
  if (card.compareError) return `<div class="warn">${esc(card.compareError)}</div>`;
  const c = comparison;
  if (!c) return waiting("Comparing with your gear…");
  const late = c.required_level > level();
  const choices = (c.choices || []).map((choice, i) => {
    const list = changes(c.now, choice.after);
    const [word, color] = verdict(list);
    const rows = list.map(([ic, name, a, b], j) => `<div class="stat ${j % 2 ? "" : "alt"}">${icon(ic)}<span class="name">${esc(name)}</span><span class="num ${b > a ? "up" : "down"}">${fmt(b)} ${b > a ? "▲" : "▼"} ${fmt(Math.abs(b - a))}</span></div>`).join("");
    return `<div class="choice"><div class="verdict" style="color:${color}">${word}</div><div class="note">${esc(choice.slot)}, instead of ${esc(choice.worn)}</div>${rows}<button class="btn" style="flex:none" data-slot="${esc(choice.slot)}" data-index="${i}">I equipped this</button></div>`;
  });
  return (late ? `<div class="warn">Needs level ${c.required_level}. You are ${level()}.</div>` : "") +
    ratingBlock(c) + (choices.join("") || `<div class="note">No gear slot to compare for this item.</div>`);
}

function adviceBlock() {
  const line = advice(card.info, itemText, card.tiers || [], comparison?.rating);
  return line ? `<div class="tip">${esc(line)}</div>` : "";
}

// Only for gear you would use. Level and attributes can still be raised.
function compareAskBlock() {
  if (!card.info.gear || !comparison?.choices?.length) return "";
  const why = comparison.blocked;
  if (why) return `<div class="note">${esc(why)}</div>`;
  return `<button id="compare-ai" class="btn" style="flex:none">Ask ${aiName()}: better than mine?</button>`;
}

// All equipment can be looked up. Rares also get a list of what to search for.
function tradeBlock() {
  if (!card.info.gear) return "";
  // A magic item's name hides its base type; only the comparison knows it.
  if (card.info.rarity === "Magic" && card.info.identified && !comparison?.base) return `<div class="note">Load your character to search for this magic item.</div>`;
  if (card.info.rarity !== "Rare" || !comparison?.rating) return TRADE_BUTTONS;
  const good = comparison.rating.mods.filter((m) => m.useful && m.tier && m.tier <= 3);
  const lower = (line) => line.replace(/\d+/g, (n) => Math.floor(n * 0.9));
  return `<div class="note">To price it, search the trade site for ${esc(card.info.base)}${good.length ? " with at least:" : "."}</div>` +
    good.map((m) => `<div class="mod"><span>${esc(lower(m.line))}</span></div>`).join("") +
    TRADE_BUTTONS;
}

const isMap = () => card.info.class.includes("Waystone");
const canCraft = () => card.info.gear && card.info.rarity !== "Unique";

function drawItem() {
  const { info } = card;
  const color = RARITY[info.rarity.toUpperCase()] || (info.gear ? RARITY.NORMAL : "#AA9E82");
  $("item").innerHTML =
    `<div><div class="item-name" style="color:${color}">${esc(info.name)}</div><div class="note">${esc(info.base === info.name ? info.class : info.base)}</div></div>` +
    priceBlock() + tierBlock() + adviceBlock() + (isMap() ? mapBlock(itemText, character) : "") + compareBlock() + compareAskBlock() + tradeBlock() +
    (canCraft() ? `<button id="craft" class="btn" style="flex:none">Craft plan</button>` : "") +
    `<button id="about" class="btn" style="flex:none">Ask ${aiName()} about this</button>` +
    `<button id="done" class="btn" style="flex:none">Close item</button>`;
  drawPill();
}

function drawPill() {
  if (isMap() && character) {
    const { label } = mapCheck(itemText, character);
    return pillText(`Map: ${label}`, label === "Skip or reroll" ? "#FF5566" : label === "No known danger" ? "#33FF77" : "#FFFF77");
  }
  const parts = [];
  let color = "#C8C8C8";
  const p = card.price;
  if (p) parts.push(p.total || p.each);
  const c = comparison;
  if (c?.rating) {
    parts.push(c.rating.label);
    color = LABELS[c.rating.label];
  }
  const best = (c?.choices || []).map((ch) => verdict(changes(c.now, ch.after)));
  const pick = best.find((v) => v[0].startsWith("▲")) || best.find((v) => v[0].startsWith("◆")) || best[0];
  if (pick) {
    parts.push(parts.length ? pick[0] : pick[2]);
    if (!c.rating) color = pick[1];
  }
  const busy = (card.priced && p === undefined) || (card.info.gear && character && !c && !card.compareError);
  pillText(parts.join(" · ") || (busy ? "Checking item…" : noSetPrice() ? "Check trade site" : "No price or comparison"), color);
}

async function checkItem(text) {
  const mine = ++request;
  const info = await tauri.core.invoke("inspect_item", { item: text });
  if (!info || mine !== request) return;
  comparison = null;
  itemText = text;
  // Magic and rare items have no fixed price.
  card = { info, priced: false, price: undefined };
  card.priced = !noSetPrice() && !["Magic", "Rare"].includes(info.rarity) && !(info.rarity === "Normal" && info.gear);
  drawItem();
  // While chatting, stay in the chat; the item is checked in the background.
  if (page === "chat") looking();
  else await show("item"); // the pill stays closed until you open it
  const current = () => mine === request;
  readLog();
  const jobs = [];
  jobs.push(tauri.core.invoke("filter_tiers", { name: info.gear ? info.base : info.name }).then(
    (tiers) => { if (current()) { card.tiers = tiers; drawItem(); } },
    () => {}));
  if (card.priced) {
    jobs.push(tauri.core.invoke("price_item", { item: text }).then(
      (price) => { if (current()) { card.price = price; drawItem(); } },
      (e) => { if (current()) { card.price = null; card.priceError = String(e); drawItem(); } }));
  }
  if (info.gear && character) {
    jobs.push(tauri.core.invoke("check_item", { item: text }).then(
      (result) => { if (current()) { comparison = result; remember(result); drawItem(); } },
      (e) => { if (current()) { card.compareError = String(e); drawItem(); } }));
  }
  await Promise.all(jobs);
}

async function equipItem(button) {
  button.disabled = true;
  button.textContent = "Updating…";
  try {
    character = await tauri.core.invoke("equip_item", { slot: button.dataset.slot, item: itemText });
    forget(comparison?.name);
    comparison = null;
    await show("character");
  } catch (e) {
    button.disabled = false;
    button.textContent = String(e);
  }
}
