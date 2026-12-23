// Restyles the listings in the trade window and compares them with your item.
// It only reads what is already on screen: it searches nothing and clicks nothing.
// "Ask" copies a listing to the clipboard, like Ctrl+C in game; the app picks it up.
// "Travel to Hideout" stays the site's own button.
// `POG` = { text, level, ask } is put in front of this file by the app.
(() => {
  if (location.hostname !== "www.pathofexile.com" || !location.pathname.startsWith("/trade2/search")) return;

  const CSS = `
  html.pog, html.pog body { background:#0E0C0A !important; }
  html.pog .pog-hide { display:none !important; }
  html.pog.pog-filters .pog-hide { display:revert !important; }
  html.pog .pog-list { display:flex !important; flex-direction:column; gap:10px; width:auto !important; max-width:none !important; }
  html.pog .row[data-id] { display:flex !important; flex-wrap:wrap; gap:12px; margin:0 !important; padding:12px !important; border:1px solid #4A3F2C; border-radius:10px; background:#14110E !important; }
  html.pog .row[data-id] > .left { width:auto !important; flex:none; padding:0 !important; }
  html.pog .row[data-id] > .left button, html.pog .row[data-id] .verifiedStatus { display:none !important; }
  html.pog .row[data-id] > .middle { flex:1; min-width:220px; width:auto !important; padding:0 !important; }
  html.pog .row[data-id] .item-popup { max-width:none !important; width:auto !important; margin:0 !important; background:none !important; }
  html.pog .row[data-id] .item-popup__content { display:none !important; }
  html.pog .row[data-id] > .right { width:190px !important; flex:none; padding:0 !important; background:none !important; color:#C8C8C8; text-align:right; }
  html.pog .row[data-id] .profile-link, html.pog .row[data-id] .character-name, html.pog .row[data-id] .ignore-btn { display:none !important; }
  html.pog .row[data-id] [data-field=fee] { display:block; }
  html.pog .row[data-id] .direct-btn { width:100%; height:44px; margin-top:6px; border:0 !important; border-radius:6px; background:#AA9E82 !important; color:#0E0C0A !important; font-weight:600; }
  .pog-cmp, #pog-bar { display:none; font:13px/1.45 Inter,"Segoe UI",system-ui,sans-serif; color:#C8C8C8; text-transform:none; font-variant:normal; }
  html.pog .pog-cmp { display:block; flex-basis:100%; border-top:1px solid #2A241C; padding-top:8px; }
  .pog-score { display:flex; align-items:center; gap:8px; font-weight:700; }
  .pog-score i { flex:1; height:6px; border-radius:3px; background:#2A241C; overflow:hidden; }
  .pog-score i b { display:block; height:6px; }
  .pog-line { display:grid; grid-template-columns:minmax(0,1fr) 64px 64px 100px; gap:8px; padding:2px 0; }
  .pog-line span:nth-child(2), .pog-line span:nth-child(3) { text-align:right; }
  .pog-tier { display:inline-block; width:28px; font-size:11px; }
  html:not(.pog-tiers) .pog-tier { display:none; }
  .pog-ask { height:36px; margin-top:8px; padding:0 12px; border-radius:6px; border:1px solid #AA9E82; background:transparent; color:#C8C8C8; font-weight:600; }
  .pog-muted { color:#9C927D; } .pog-warn { color:#FF5566; }
  #pog-bar { display:block; position:sticky; top:0; z-index:9999; padding:10px 12px; background:#1B1712; border-bottom:1px solid #4A3F2C; }
  #pog-bar div { display:flex; flex-wrap:wrap; gap:8px; align-items:center; }
  #pog-bar button { height:36px; padding:0 12px; border-radius:6px; border:1px solid #4A3F2C; background:transparent; color:#C8C8C8; font-weight:600; }
  #pog-bar button[aria-pressed=true] { background:#AA9E82; color:#0E0C0A; }
  html:not(.pog) #pog-bar [data-pog]:not([data-pog=classic]), html:not(.pog) #pog-bar .pog-summary { display:none; }
  `;

  // "+27(20-30) to maximum Life" and "+90 to maximum Mana" become a name and a number.
  const stat = (line) => {
    const clean = line.replace(/\((?:-?[\d.]+)(?:[-—][\d.]+)?\)/g, "").replace(/\s*\((?:crafted|fractured|desecrated)\)$/i, "").trim();
    const numbers = (clean.match(/\d+(?:\.\d+)?/g) || []).map(Number);
    if (!numbers.length) return null;
    return {
      key: clean.toLowerCase().replace(/[+-]?\d+(?:\.\d+)?/g, "#"),
      name: clean.replace(/[+-]?\d+(?:\.\d+)?%?/g, "").replace(/\s+/g, " ").trim().replace(/^to /i, ""),
      unit: clean.includes("%") ? "%" : "",
      value: numbers.reduce((a, b) => a + b) / numbers.length,
    };
  };

  function mine(text) {
    const lines = String(text).split(/\r?\n/);
    const from = lines.findIndex((l) => l.startsWith("Item Level:"));
    if (from < 0) return [];
    return lines.slice(from + 1)
      .filter((l) => !/^[-{]|^Note:|^Grants Skill|\((implicit|rune|enchant)\)$/i.test(l))
      .map(stat).filter(Boolean);
  }

  const yours = mine(POG.text);
  const el = (tag, cls, text) => {
    const node = document.createElement(tag);
    if (cls) node.className = cls;
    if (text !== undefined) node.textContent = text;
    return node;
  };

  function compare(row) {
    const theirs = [...row.querySelectorAll(".item-mod")]
      .filter((m) => !/item-mod--(implicit|rune|enchant)/.test(m.className))
      .map((m) => {
        const s = stat(m.querySelector(".s")?.textContent || "");
        return s && { ...s, tier: (m.querySelector(".lc.l")?.textContent.match(/^[PS]\d+/) || [""])[0] };
      })
      .filter(Boolean);
    const rows = theirs.map((t) => ({ name: t.name, tier: t.tier, unit: t.unit, theirs: t.value, yours: yours.find((y) => y.key === t.key)?.value }));
    for (const y of yours) if (!theirs.some((t) => t.key === y.key)) rows.push({ name: y.name, unit: y.unit, tier: "", yours: y.value });
    const points = rows.reduce((sum, r) => sum + (r.theirs && r.yours ? Math.min(r.theirs, r.yours) / Math.max(r.theirs, r.yours) : 0), 0);
    return { rows, score: rows.length ? Math.round((100 * points) / rows.length) : null };
  }

  // A listing written the way the game copies an item, so the app can read it.
  function itemText(row) {
    const popup = row.querySelector(".item-popup");
    const names = [...popup.querySelectorAll(".item-popup__header-line")].map((n) => n.textContent.trim()).filter(Boolean);
    const rarity = popup.className.match(/item-popup--(normal|magic|rare|unique)/i)?.[1] || "rare";
    const mods = (kind) => [...popup.querySelectorAll(`.item-mod--${kind}`)]
      .map((m) => m.querySelector(".s")?.textContent.trim())
      .filter(Boolean)
      .map((line) => (kind === "explicit" ? line : `${line} (${kind})`));
    const quality = [...popup.querySelectorAll(".item-property")].map((p) => p.textContent.trim()).find((t) => t.startsWith("Quality"));
    const number = (field) => popup.querySelector(`[data-field=${field}]`)?.textContent.match(/\d+/)?.[0];
    const cost = price(row);
    return [
      POG.text.match(/^Item Class:.*$/m)?.[0] || "Item Class: Unknown",
      `Rarity: ${rarity[0].toUpperCase()}${rarity.slice(1).toLowerCase()}`,
      ...names,
      "--------",
      ...(quality ? [quality, "--------"] : []),
      "Requirements:",
      `Level: ${number("lvl") || 0}`,
      "--------",
      `Item Level: ${number("ilvl") || 1}`,
      "--------",
      ...["enchant", "rune", "implicit"].flatMap((kind) => (mods(kind).length ? [...mods(kind), "--------"] : [])),
      ...mods("explicit"),
      ...(/\bCorrupted\b/.test(popup.textContent) ? ["--------", "Corrupted"] : []),
      "--------",
      `Note: pog-ask${cost ? ` ${cost.amount} ${cost.name}` : ""}`,
    ].join("\n");
  }

  async function copy(text) {
    try {
      await navigator.clipboard.writeText(text);
    } catch {
      const area = el("textarea");
      area.value = text;
      document.body.append(area);
      area.select();
      const done = document.execCommand("copy");
      area.remove();
      if (!done) throw new Error("copy failed");
    }
  }

  function askButton(row) {
    const label = `Ask ${POG.ask}: better than mine?`;
    const button = el("button", "pog-ask", label);
    button.type = "button";
    button.onclick = async () => {
      try {
        await copy(itemText(row));
        button.textContent = "Sent. See Path of Guide.";
      } catch {
        button.textContent = "Could not copy. Try again.";
      }
      setTimeout(() => (button.textContent = label), 3000);
    };
    return button;
  }

  function panel(row) {
    const { rows, score } = compare(row);
    const box = el("div", "pog-cmp");
    const color = score >= 70 ? "#33FF77" : score >= 40 ? "#FFFF77" : "#9C927D";
    if (score === null || !yours.length) box.append(el("div", "pog-muted", "No stats to compare."));
    else {
      const head = el("div", "pog-score");
      const bar = el("i");
      const fill = el("b");
      fill.style.width = `${score}%`;
      fill.style.background = color;
      bar.append(fill);
      const label = el("span", "", `${score}% like yours`);
      label.style.color = color;
      head.append(bar, label);
      box.append(head);
    }
    const needs = Number(row.querySelector("[data-field=lvl]")?.textContent.match(/\d+/)?.[0]);
    if (POG.level && needs > POG.level) box.append(el("div", "pog-warn", `Needs level ${needs}. You are ${POG.level}.`));
    if (/\bCorrupted\b/.test(row.querySelector(".item-popup__content")?.textContent || "")) box.append(el("div", "pog-warn", "Corrupted: it cannot be changed."));
    const title = el("div", "pog-line pog-muted");
    title.append(el("span", "", "Stat"), el("span", "", "This"), el("span", "", "Yours"), el("span"));
    box.append(title);
    for (const r of rows) {
      const line = el("div", "pog-line");
      const name = el("span");
      const tier = el("span", "pog-tier", r.tier);
      tier.style.color = r.tier[0] === "P" ? "#FF8A75" : "#7FB2FF";
      name.append(tier, r.name);
      const [note, shade] =
        r.theirs === undefined ? ["– it lacks it", "#9C927D"] :
        r.yours === undefined ? ["+ you lack it", "#FFFF77"] :
        r.theirs > r.yours ? ["▲ better", "#33FF77"] :
        r.theirs < r.yours ? ["▼ worse", "#FF5566"] : ["= same", "#C8C8C8"];
      const word = el("span", "", note);
      word.style.color = shade;
      const show = (v) => (v === undefined ? "–" : v + r.unit);
      line.append(name, el("span", "", show(r.theirs)), el("span", "pog-muted", show(r.yours)), word);
      box.append(line);
    }
    const name = row.querySelector(".item-popup__header")?.textContent || "";
    if (POG.ask && !/Waystone|Ultimatum|Tablet/.test(name)) box.append(askButton(row));
    return { box, score };
  }

  const price = (row) => {
    const parts = [...row.querySelectorAll("[data-field=price] > span")].map((s) => s.textContent.trim());
    const amount = Number(parts.find((p) => /^[\d.,]+$/.test(p))?.replace(/,/g, ""));
    const name = row.querySelector("[data-field=price] .currency-text")?.textContent.trim();
    return amount && name ? { amount, name } : null;
  };

  // What close matches ask, in the currency most of them use.
  function summary(rows) {
    const close = rows.filter((r) => r.dataset.pogScore >= 50).map(price).filter(Boolean);
    if (!close.length) return `No close match among the ${rows.length} listings loaded.`;
    const count = {};
    for (const p of close) count[p.name] = (count[p.name] || 0) + 1;
    const name = Object.keys(count).sort((a, b) => count[b] - count[a])[0];
    const amounts = close.filter((p) => p.name === name).map((p) => p.amount).sort((a, b) => a - b);
    const at = (q) => amounts[Math.round((amounts.length - 1) * q)];
    const usual = at(0.25) === at(0.75) ? at(0.25) : `${at(0.25)}–${at(0.75)}`;
    return `Close matches usually ask ${usual} × ${name} (${amounts.length} of ${rows.length} loaded). Asking prices, not sales.`;
  }

  let sortByMatch = true;
  let bar;

  function makeBar() {
    bar = el("div");
    bar.id = "pog-bar";
    const buttons = el("div");
    const add = (id, label, on, act) => {
      const b = el("button", "", label);
      b.type = "button";
      b.dataset.pog = id;
      b.setAttribute("aria-pressed", on);
      b.onclick = () => { b.setAttribute("aria-pressed", act()); update(); };
      buttons.append(b);
    };
    const root = document.documentElement;
    add("sort", "Most like yours first", true, () => (sortByMatch = !sortByMatch));
    add("tiers", "Tiers", true, () => root.classList.toggle("pog-tiers"));
    add("filters", "Search filters", false, () => root.classList.toggle("pog-filters"));
    add("classic", "Classic page", false, () => !root.classList.toggle("pog"));
    bar.append(buttons, el("div", "pog-summary pog-muted"));
    document.body.prepend(bar);
  }

  // Hide everything around the list without needing to know the site's layout.
  function declutter(list) {
    for (let node = list; node && node !== document.body; node = node.parentElement) {
      for (const other of node.parentElement.children) {
        if (other === node || other === bar || /^(SCRIPT|STYLE|LINK)$/.test(other.tagName)) continue;
        // Keep pop-ups, messages and anything that loads more results.
        if (/modal|toast|alert|popup|dialog|notif|load|pagin/i.test(other.className) || /load more/i.test(other.textContent.slice(0, 200))) continue;
        other.classList.add("pog-hide");
      }
    }
  }

  function update() {
    const rows = [...document.querySelectorAll(".row[data-id]")];
    if (!rows.length) return;
    if (!bar) makeBar();
    const list = rows[0].parentElement;
    list.classList.add("pog-list");
    declutter(list);
    for (const row of rows) {
      const stamp = row.dataset.id + (row.querySelector(".item-popup")?.textContent.length || 0);
      if (row.dataset.pogSeen !== stamp) {
        row.querySelector(":scope > .pog-cmp")?.remove();
        const { box, score } = panel(row);
        row.append(box);
        row.dataset.pogSeen = stamp;
        row.dataset.pogScore = score ?? 0;
      }
      // CSS order only: the site's own list is not rearranged.
      row.style.order = sortByMatch ? String(100 - row.dataset.pogScore) : "";
    }
    const text = summary(rows);
    const out = bar.querySelector(".pog-summary");
    if (out.textContent !== text) out.textContent = text;
  }

  function start() {
    const sheet = new CSSStyleSheet();
    sheet.replaceSync(CSS);
    document.adoptedStyleSheets = [...document.adoptedStyleSheets, sheet];
    document.documentElement.classList.add("pog", "pog-tiers");
    let waiting;
    new MutationObserver(() => {
      clearTimeout(waiting);
      waiting = setTimeout(update, 150);
    }).observe(document.body, { childList: true, subtree: true });
    update();
  }

  // The dark page only takes over once there are listings to show.
  const wait = () => {
    if (document.querySelector(".row[data-id]")) return start();
    setTimeout(wait, 300);
  };
  wait();
})();
