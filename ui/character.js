// Draws the Character screen.
const ICONS = {
  life: ["#FF5566", '<path d="M8 14S1.5 10 1.5 5.5A3.3 3.3 0 0 1 8 4a3.3 3.3 0 0 1 6.5 1.5C14.5 10 8 14 8 14z"/>'],
  es: ["#8FD8E8", '<path d="M8 1l6 2v5c0 3.5-2.5 6-6 7-3.5-1-6-3.500-6-7V3z"/>'],
  mana: ["#8888FF", '<path d="M8 1s5 6 5 9.5a5 5 0 0 1-10 0C3 7 8 1 8 1z"/>'],
  spirit: ["#C8BD9F", '<circle cx="8" cy="8" r="3"/><circle cx="8" cy="8" r="6.3" fill="none" stroke="currentColor" stroke-width="1.3"/>'],
  fire: ["#D98A3A", '<path d="M8.5 1c.5 3 4.5 4.5 4.5 8.5a5 5 0 0 1-10 0c0-2 1-3.2 2-4 0 1.4.6 2.2 1.5 2.4C6 5.5 7 3 8.5 1z"/>'],
  cold: ["#7BA3E8", '<path d="M8 1v14M2 4.5l12 7M14 4.5l-12 7" fill="none" stroke="currentColor" stroke-width="1.4"/>'],
  lightning: ["#D6D35C", '<path d="M9.5 1L3 9h4l-1 6 7-8.5H9z"/>'],
  chaos: ["#E055AA", '<path d="M8 1l2 4 5 3-5 3-2 4-2-4-5-3 5-3z"/>'],
  dmg: ["#E07030", '<path d="M14 2l-1 4-6 6-3-3 6-6zM3 10l3 3-2 2-3-3z"/>'],
};
const icon = (n) => `<svg width="16" height="16" viewBox="0 0 16 16" fill="currentColor" style="color:${ICONS[n][0]}" aria-hidden="true">${ICONS[n][1]}</svg>`;
const esc = (t) => String(t).replace(/[&<>"]/g, (c) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;" })[c]);
const fmt = (v) => Math.round(v).toLocaleString("en-US");

// Skills the player starred as their main ones are listed first.
function starred() {
  try { return JSON.parse(localStorage.getItem("main-skills")) || []; } catch { return []; }
}
function toggleStar(name) {
  const list = starred();
  const next = list.includes(name) ? list.filter((n) => n !== name) : [...list, name];
  try { localStorage.setItem("main-skills", JSON.stringify(next)); } catch {}
}

function drawCharacter(el, c, level, game) {
  const row = (ic, name, value, i) => `<div class="stat ${i % 2 ? "" : "alt"}">${icon(ic)}<span class="name">${name}</span><span class="num">${value}</span></div>`;
  const resist = (ic, name, v, max) => `<div class="stat">${icon(ic)}<span class="res" style="color:${ICONS[ic][0]}">${name}</span><div class="bar"><div style="width:${Math.max(0, Math.min(100, (v / max) * 100))}%;background:${ICONS[ic][0]}"></div></div><span class="num val">${fmt(v)}/${fmt(max)}</span></div>`;
  const main = starred();
  const skills = [...c.skills].sort((a, b) => main.includes(b.name) - main.includes(a.name) || b.dps - a.dps);
  el.innerHTML =
    (game.zone || game.area_level ? `<div class="note">${esc(game.zone || "In an area")}${game.area_level ? ` · area level ${game.area_level}` : ""}</div>` : "") +
    (level > c.level ? `<div class="note">You are level ${level} now. Stats are from level ${c.level}.</div>` : "") +
    moreButtons() + `<div class="hint">In game, point at an item and press <b>Ctrl+C</b> to check it.</div>` + tipList(tips(c, level, game)) +
    `<div class="label">Defence</div><div>` +
    row("life", "Life", fmt(c.life), 0) + row("es", "Energy Shield", fmt(c.es), 1) +
    row("mana", "Mana", fmt(c.mana), 2) + row("spirit", "Spirit free", `${fmt(c.spirit_free)} / ${fmt(c.spirit)}`, 3) +
    `</div><div class="label">Resists</div><div>` +
    resist("fire", "Fire", c.fire, c.fire_max) + resist("cold", "Cold", c.cold, c.cold_max) +
    resist("lightning", "Lightning", c.lightning, c.lightning_max) +
    `<div class="stat">${icon("chaos")}<span class="name" style="color:${ICONS.chaos[0]}">Chaos</span><span class="num">${fmt(c.chaos)}</span></div>` +
    `</div><div class="label">Damage (estimate, for comparing only). Star your main skills.</div><div>` +
    skills.map((s, i) => `<div class="stat ${i % 2 ? "" : "alt"}">${icon("dmg")}<span class="name">${esc(s.name)}</span><span class="num">${fmt(s.dps)}</span><button class="star ${main.includes(s.name) ? "on" : ""}" data-skill="${esc(s.name)}" aria-label="Main skill ${esc(s.name)}" aria-pressed="${main.includes(s.name)}">★</button></div>`).join("") +
    `</div><div class="note">Ctrl+Alt+C copies an item with exact mod tiers.</div><button id="update" class="btn" style="flex:none">Paste a new build code</button>`;
}
