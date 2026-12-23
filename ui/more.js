// The extra pages: what to upgrade, campaign rewards, and "why did I die?".
const WHERE = {
  "+1 to all spell skills": [["Weapon 1", "Amulet"], /level of all/i],
  "+1 to all projectile skills": [["Weapon 1", "Amulet"], /level of all/i],
  "+1 to all melee skills": [["Weapon 1", "Amulet"], /level of all/i],
  "40% spell damage": [["Weapon 1", "Weapon 2", "Amulet"], /increased spell damage/i],
  "Cast speed": [["Weapon 1", "Amulet", "Ring 1", "Ring 2"], /cast speed/i],
  "Attack speed": [["Weapon 1", "Gloves", "Ring 1", "Ring 2"], /attack speed/i],
  "Critical chance": [["Weapon 1", "Amulet"], /critical hit chance/i],
  "Critical damage": [["Weapon 1", "Amulet"], /critical damage/i],
  "Maximum life": [["Body Armour", "Helmet", "Gloves", "Boots", "Belt", "Ring 1", "Ring 2", "Amulet"], /maximum life/i],
  "Energy shield": [["Body Armour", "Helmet", "Weapon 2", "Amulet"], /energy shield/i],
};
// [id, act, what, where]
const REWARDS = [
  ["spirit1", "Act 1", "+30 Spirit", "King in the Mists, Freythorn"], ["cold", "Act 1", "+10% cold resist", "Beira of the Rotten Pack"],
  ["life20", "Act 1", "+20 life", "Candlemass"], ["ws1a", "Act 1", "2 weapon set points", "Crowbell"], ["ws1b", "Act 1", "2 weapon set points", "Una's Lute"],
  ["light", "Act 2", "+10% lightning resist and a charm slot", "Optional bosses and side areas"], ["ws2a", "Act 2", "2 weapon set points", "Kabala"], ["ws2b", "Act 2", "2 weapon set points", "The Final Letter"],
  ["spirit2", "Act 3", "+30 Spirit", "Ignagduk, Azak Bog"], ["fire", "Act 3", "+10% fire resist", "Optional bosses and side areas"], ["ws3a", "Act 3", "2 weapon set points", "Mighty Silverfist"], ["ws3b", "Act 3", "2 weapon set points", "Blood Sacrifice"],
  ["mana", "Act 4", "5% mana", "Silent Hall"], ["tattoo", "Act 4", "Tattoo choices", "The islands"],
  ["spirit3", "Act 5", "+40 Spirit", "Gemcrust Skull, Blighted Crypt"], ["life5", "Act 5", "5% life", "Restoring the Supply"], ["ws5", "Act 5", "4 weapon set points", "Side areas"],
  ["ws6", "Act 6", "4 weapon set points", "Act 6 quests"], ["doryani", "Endgame", "2 weapon set points", "Doryani, Ziggurat Refuge"],
];
let upgradeResult = null;
let moreView = "";
let deathType = "";

const ticked = () => { try { return JSON.parse(localStorage.getItem("rewards")) || []; } catch { return []; } };
const back = `<button class="btn" style="flex:none" data-back>Back</button>`;

function moreButtons() {
  return `<div class="buttons small"><button class="btn" data-more="upgrade">What to upgrade</button><button class="btn" data-more="rewards">Rewards</button><button class="btn" data-more="death">Why did I die?</button></div>`;
}

function upgradePage() {
  if (!upgradeResult) return waiting("Testing upgrades on your character…") + back;
  if (upgradeResult.error) return `<div class="warn">${esc(upgradeResult.error)}</div>` + back;
  const { now, tests } = upgradeResult;
  const skills = now.skills || [];
  const main = skills.find((s) => starred().includes(s.name)) || skills[0];
  const worn = Object.fromEntries(character.build?.gear || []);
  const where = (name) => {
    const [slots, has] = WHERE[name];
    const lacking = slots.filter((s) => !has.test(worn[s] || ""));
    return lacking.length ? `Look at: ${lacking.slice(0, 3).join(", ")} (none there now)` : `Look for a higher roll on: ${slots.slice(0, 3).join(", ")}`;
  };
  const pool = (c) => c.life + c.es;
  const damage = tests.map((t) => ({ t, gain: main ? (((t.after.skills || []).find((s) => s.name === main.name)?.dps || main.dps) / main.dps - 1) * 100 : 0 }));
  const defence = tests.map((t) => ({ t, gain: (pool(t.after) / pool(now) - 1) * 100 }));
  const list = (rows) => rows.filter((r) => r.gain > 0.5).sort((a, b) => b.gain - a.gain).slice(0, 4)
    .map((r, i) => `<div class="tip ${i ? "" : "important"}"><b>${esc(r.t.name)}: +${r.gain.toFixed(1)}%</b><div class="note">${esc(r.t.mod)}<br>${esc(where(r.t.name))}</div></div>`).join("") || `<div class="note">Nothing tested helps here.</div>`;
  const low = ["fire", "cold", "lightning"].filter((k) => now[k] < now[`${k}_max`]);
  return (low.length ? `<div class="warn">Cap your ${low.join(" and ")} resist first.</div>` : "") +
    (main ? `<div class="label">More damage (${esc(main.name)})</div>${list(damage)}` : "") +
    `<div class="label">Tougher (life + energy shield)</div>${list(defence)}` +
    `<div class="note">Each is one test amount. Some are harder or costlier to get than others. Star a skill to test that one.</div>` + back;
}

function rewardsPage() {
  const done = ticked();
  return `<div class="note">Tick what you have. ${REWARDS.length - done.length} left.</div>` +
    REWARDS.map(([id, act, what, place]) => `<label class="tick ${done.includes(id) ? "done" : ""}"><input type="checkbox" data-reward="${id}" ${done.includes(id) ? "checked" : ""}><span>${esc(what)}<span class="note">${act} · ${esc(place)}</span></span></label>`).join("") + back;
}

function deathFixes(c, type) {
  const out = [];
  if (["fire", "cold", "lightning"].includes(type)) {
    const short = c[`${type}_max`] - c[type];
    out.push(short > 0 ? `Your ${type} resist is ${fmt(short)} short. Fix that first.` : `Your ${type} resist is capped. You need more life or energy shield, or to dodge that attack.`);
  }
  if (type === "chaos") out.push(`Your chaos resist is ${fmt(c.chaos)}.${c.es > 0 ? " Chaos takes energy shield twice as fast." : ""} Add chaos resist.`);
  if (type === "physical") out.push("Resists do not help against physical hits. Dodge slams; more life, energy shield or armour helps.");
  out.push(...tips(c, level(), game).filter(([text]) => /resist|passive|Ascendancy|Nothing worn|area is level|movement/i.test(text) && !(["fire", "cold", "lightning"].includes(type) && text.startsWith("Cap your resists"))).map(([text]) => text));
  out.push("Check that your flasks are upgraded and your charm slots are filled.");
  if (!c.es && c.life < 1000 && level() >= 50) out.push("Your life is low for your level. Look for life on gear.");
  return [...new Set(out)];
}

function deathPage() {
  const types = ["fire", "cold", "lightning", "chaos", "physical", "not sure"];
  return `<div class="note">What hit you? The game's death screen shows it.</div><div class="chips">` +
    types.map((t) => `<button class="btn ${deathType === t ? "primary" : ""}" data-death="${t}">${t}</button>`).join("") + `</div>` +
    (deathType ? deathFixes(character, deathType).map((t, i) => `<div class="tip ${i ? "" : "important"}">${esc(t)}</div>`).join("") + `<button class="btn" style="flex:none" data-ask-death>Ask ${aiName()}</button>` : "") + back;
}

function drawMore() {
  $("more").innerHTML = moreView === "upgrade" ? upgradePage() : moreView === "rewards" ? rewardsPage() : deathPage();
}

async function openMore(view) {
  moreView = view;
  deathType = "";
  if (view === "upgrade") upgradeResult = null;
  await show("more");
  drawMore();
  if (view !== "upgrade") return;
  try { upgradeResult = await tauri.core.invoke("find_upgrades", { skills: starred() }); } catch (e) { upgradeResult = { error: String(e) }; }
  if (moreView === "upgrade") drawMore();
}

function onMoreClick(e) {
  if (e.target.closest("[data-back]")) return show("character");
  const type = e.target.closest("[data-death]");
  if (type) { deathType = type.dataset.death; drawMore(); }
  if (e.target.closest("[data-ask-death]")) askReady(`I keep dying to ${deathType === "not sure" ? "something" : `${deathType} damage`}. What should I fix first?`);
}

function onTick(e) {
  const id = e.target.dataset.reward;
  if (!id) return;
  const list = ticked().filter((x) => x !== id);
  if (e.target.checked) list.push(id);
  try { localStorage.setItem("rewards", JSON.stringify(list)); } catch {}
  drawMore();
}
