// Is this waystone safe for my build? Matches the wording of dangerous map mods loosely.
// Each rule: [pattern, function(character) -> [weight, reason]]; weight 2 is a real danger.
const extra = (type) => (c) => {
  const short = c[`${type}_max`] - c[type];
  return short > 0 ? [2, `Extra ${type} damage and your ${type} resist is ${fmt(short)} short.`] : [1, `Extra ${type} damage. Your resist is capped.`];
};
const MAP_RULES = [
  [/as extra fire|extra .*fire damage/i, extra("fire")],
  [/as extra cold|extra .*cold damage/i, extra("cold")],
  [/as extra lightning|extra .*lightning damage/i, extra("lightning")],
  [/as extra chaos|extra .*chaos damage/i, (c) => [c.chaos <= 0 ? 2 : 1, `Extra chaos damage. Your chaos resist is ${fmt(c.chaos)}.`]],
  [/maximum (elemental |player )?resistances?/i, () => [2, "Lowers your resist cap."]],
  [/recovery|recharge/i, (c) => [c.es > c.life ? 2 : 1, c.es > c.life ? "Slower recovery. Your energy shield depends on it." : "Slower recovery."]],
  [/elemental weakness/i, (c) => [c.fire < c.fire_max || c.cold < c.cold_max || c.lightning < c.lightning_max ? 2 : 1, "Curse that lowers your resists."]],
  [/temporal chains/i, () => [1, "Curse that slows you."]],
  [/enfeeble/i, () => [1, "Curse that lowers your damage."]],
  [/penetrat/i, () => [1, "Monsters go through part of your resists."]],
  [/critical (hit|strike|damage)/i, () => [1, "Monsters crit: big sudden hits."]],
  [/monster damage|monsters deal \(?\d+.*increased damage|increased monster damage/i, () => [1, "Monsters hit harder."]],
  [/additional projectiles?/i, () => [1, "Monsters shoot more projectiles."]],
  [/area of effect/i, () => [1, "Monster attacks cover more ground."]],
  [/(attack|cast|movement).*speed/i, () => [1, "Faster monsters."]],
  [/(ignited|chilled|shocked) ground/i, () => [1, "Dangerous ground patches."]],
  [/flask|charm/i, () => [1, "Fewer flask or charm charges."]],
];
// Lines that only add reward, or make monsters tougher without hurting you.
const HARMLESS = /rarity|quantity|waystone|pack size|rare monsters|magic monsters|monster effectiveness|more monsters|maximum life|toughness|armou?r|evasi|energy shield|threshold|monsters (have|are)?.*resist/i;

function mapCheck(text, c) {
  const lines = text.split("\n").map((l) => l.trim()).filter((l) => /\d%|cursed|ground|projectile/i.test(l) && !/^(Item|Rarity|Waystone Tier|Revives|\{|\()/i.test(l) && !/^[A-Za-z ]+: /.test(l));
  const found = [], unknown = [];
  for (const line of lines) {
    const rule = MAP_RULES.find(([pattern]) => pattern.test(line));
    if (rule) {
      const [weight, reason] = rule[1](c);
      found.push({ weight, reason, line });
    } else if (!HARMLESS.test(line)) unknown.push(line);
  }
  found.sort((a, b) => b.weight - a.weight);
  const label = found.some((f) => f.weight === 2) ? "Skip or reroll" : found.length ? "Careful" : unknown.length ? "Check the other lines" : "No known danger";
  return { label, found, unknown };
}

function mapBlock(text, c) {
  if (!c) return `<div class="note">Load your character to check this map.</div>`;
  const m = mapCheck(text, c);
  const color = { "Skip or reroll": "#FF5566", Careful: "#FFFF77", "No known danger": "#33FF77" }[m.label] || "#FFFF77";
  return `<div class="rating" style="color:${color}">${m.label}</div>` +
    m.found.map((f) => `<div class="tip ${f.weight === 2 ? "important" : ""}">${esc(f.reason)}<div class="note">${esc(f.line)}</div></div>`).join("") +
    (m.unknown.length ? `<div class="note">Not judged: ${m.unknown.map(esc).join(" · ")}</div>` : "") +
    `<div class="note">A guide only. It does not know every map mod.</div>`;
}
