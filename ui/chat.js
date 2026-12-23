// The chat. The AI only gets the text built here.
let provider = ""; // "" is Claude, "gemini" is Gemini
const aiName = () => (provider === "gemini" ? "Gemini" : "Claude");

function useProvider(next = "") {
  const changed = next !== provider;
  provider = next;
  $("ask").setAttribute("aria-label", `Ask ${aiName()}`);
  $("q").placeholder = `Ask ${aiName()}…`;
  // A chat cannot move from one AI to the other.
  if (changed) resetChat();
}
let session = "";
let chatId = 0;
let talking = null; // the reply being written
let lastData = "";
let craftPrices = null;
let sentGuides = []; // guide files Claude already has in this chat

function gameData() {
  const data = { note: "from Path of Guide" };
  if (character) {
    data.character = { ...character, level_now: level(), main_skills: starred() };
  }
  if (game.zone || game.area_level) data.where = { zone: game.zone, area_level: game.area_level };
  if (card) {
    data.last_copied_item = { text: itemText, price: card.price || undefined, loot_filter_tiers: card.tiers && card.tiers.length ? card.tiers : undefined };
    if (comparison) {
      data.last_copied_item.rating = comparison.rating;
      data.last_copied_item.if_worn = (comparison.choices || []).map((c) => ({ slot: c.slot, instead_of: c.worn, changes: changes(comparison.now, c.after).map(([, name, from, to]) => ({ name, from: Math.round(from), to: Math.round(to) })) }));
    }
  }
  if (craftPrices && Object.keys(craftPrices).length) data.currency_prices_today = craftPrices;
  return JSON.stringify(data);
}

function bubble(kind, text) {
  const el = document.createElement("div");
  el.className = `msg ${kind}`;
  el.textContent = text;
  $("log").appendChild(el);
  $("log").scrollTop = $("log").scrollHeight;
  return el;
}

function looking() {
  $("looking").textContent = card ? `${aiName()} can see: ${card.info.name}` : `Copy an item and ${aiName()} can see it.`;
}

async function openChat() {
  await setOpen(true);
  await show("chat");
  looking();
  if (!$("log").childElementCount) bubble("ai", "Ask about your build, an item you copied, or what to do next.");
  $("q").focus();
}

// "Ask Claude about this": show which item is meant and have a question ready.
async function askAboutItem(question) {
  await openChat();
  if (!card) return;
  const { name, base } = card.info;
  const label = base && base !== name ? `${name} (${base})` : name;
  bubble("ref", `About: ${label}${card.price ? ` · ${card.price.total || card.price.each}` : ""}`);
  $("q").value = question || `What should I do with this ${name}?`;
  $("q").focus();
  $("q").select();
}

async function askReady(question) {
  await openChat();
  $("q").value = question;
  $("q").focus();
}

// Sends the question straight away; the gear and numbers go with it.
async function askCompare(extra = "") {
  if (!card || !comparison?.choices?.length) return;
  const worn = comparison.choices.map((c) => `${c.slot}: ${c.worn}`).join(", ");
  await askAboutItem(`Compare this ${card.info.name} with what I have equipped (${worn}). Should I swap, and what do I gain and lose?${extra}`);
  send();
}

// A listing sent from the trade window: bring the app forward and ask.
async function askListing() {
  await setOpen(true);
  win?.setFocus().catch(() => {});
  // Without a comparison, or for a weapon you do not use, the item view says why.
  if (!comparison?.choices?.length || comparison.blocked) return show("item");
  if (talking) return askAboutItem(); // do not cut off a reply in progress
  const asking = itemText.match(/^Note: pog-ask (.+)$/m)?.[1];
  await askCompare(asking ? ` It is a trade listing asking ${asking}; is it worth that?` : "");
}

// A craft plan needs today's prices of the usual crafting currency.
async function askCraft() {
  if (!card) return;
  const { name } = card.info;
  await askAboutItem(`Give me a step by step craft plan for this ${name}, for my build, with rough costs.`);
  const prices = {};
  await Promise.all(["Exalted Orb", "Regal Orb", "Chaos Orb", "Orb of Annulment", "Divine Orb"].map(async (orb) => {
    try {
      const p = await tauri.core.invoke("price_item", { item: `Item Class: Stackable Currency\nRarity: Currency\n${orb}\n--------` });
      if (p) prices[orb] = p.each;
    } catch {}
  }));
  craftPrices = prices;
}

function resetChat() {
  if (talking) tauri.core.invoke("stop_claude");
  session = "";
  lastData = "";
  sentGuides = [];
  talking = null;
  $("send").textContent = "Send";
  $("log").innerHTML = "";
}

function newChat() {
  resetChat();
  openChat();
}

async function send() {
  if (talking) {
    tauri.core.invoke("stop_claude");
    // A Gemini request cannot be cut off, so its reply is just ignored.
    if (provider === "gemini") {
      talking.el.textContent = "Stopped.";
      talking = null;
      $("send").textContent = "Send";
    }
    return;
  }
  const question = $("q").value.trim();
  if (!question) return;
  $("q").value = "";
  bubble("me", question);
  const el = bubble("ai", "Thinking…");
  const mine = { id: ++chatId, el, text: "" };
  talking = mine;
  $("send").textContent = "Stop";
  try {
    // Older saves lack worn gear and passives.
    if (character && !character.build) character = await tauri.core.invoke("refresh_character");
    // Send the game data only when it changed, to save plan usage.
    await readLog();
    const data = gameData();
    const guides = await tauri.core.invoke("pick_guides", { question, itemClass: card ? card.info.class : "", sent: sentGuides });
    const known = data === lastData ? "" : `<game_data>${data}</game_data>\n\n`;
    const message = `${guides.text}${known}${question}`;
    const answer = await tauri.core.invoke("ask_claude", { id: mine.id, session, message });
    if (talking !== mine) return;
    session = answer.session;
    lastData = data;
    sentGuides.push(...guides.names);
    el.textContent = answer.text.replace(/\*\*/g, "");
    if (answer.api_key) bubble("bad", "Claude Code is using an API key, so this is billed per use.");
  } catch (e) {
    if (talking !== mine) return;
    el.textContent = mine.text ? `${mine.text}\n\n${e}` : String(e);
    el.className = "msg bad";
  }
  talking = null;
  $("send").textContent = "Send";
  $("log").scrollTop = $("log").scrollHeight;
}

function onClaudeText({ id, text }) {
  if (!talking || talking.id !== id) return;
  talking.text += text;
  talking.el.textContent = talking.text.replace(/\*\*/g, "");
  $("log").scrollTop = $("log").scrollHeight;
}

$("ask").addEventListener("click", openChat);
$("c-new").addEventListener("click", newChat);
$("say").addEventListener("submit", (e) => { e.preventDefault(); send(); });
$("q").addEventListener("keydown", (e) => {
  if (e.key === "Enter" && !e.shiftKey) {
    e.preventDefault();
    if (!talking) send();
  }
});

if (tauri) tauri.core.invoke("get_settings_only").then((s) => useProvider(s.provider));
