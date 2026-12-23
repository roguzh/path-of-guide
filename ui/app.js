const tauri = window.__TAURI__;
const win = tauri?.window.getCurrentWindow();
const $ = (id) => document.getElementById(id);
let character = null;
let open = false;
let game = {};
let page = "setup";

// The level from the game log wins when it is newer than the build code.
const level = () => Math.max(character?.level || 0, game.level || 0);

function idle() {
  if (!character) return "Path of Guide";
  const n = tips(character, level(), game).filter(([, important]) => important).length;
  return `Lv ${level()} ${character.class}${n ? ` · ${n} tip${n > 1 ? "s" : ""}` : ""}`;
}

// The game log is read only after something you did (a click or a copy).
async function readLog() {
  if (!tauri) return;
  game = await tauri.core.invoke("read_log");
}

async function resize() {
  if (!win) return;
  const { LogicalSize } = tauri.dpi;
  const size = !open ? [300, 56] : page === "setup" ? [380, 430] : [380, 710];
  await win.setSize(new LogicalSize(...size));
}

function show(next) {
  page = next;
  for (const id of ["guide", "setup", "character", "item", "more", "chat", "settings"]) $(id).hidden = id !== page;
  $("back").hidden = !character;
  if (page === "character") drawCharacter($("character"), character, level(), game);
  $("title").textContent =
    page === "guide" ? "Setup guide" : page === "character" ? `${character.class} · ${level()}` : page === "item" ? "Item check" : page === "settings" ? "Settings" : page === "more" ? ({ upgrade: "What to upgrade", rewards: "Campaign rewards", death: "Why did I die?" })[moreView] : page === "chat" ? aiName() : "Path of Guide";
  if (page !== "item" && !(page === "chat" && card)) pillText(idle());
  return resize();
}

async function showSettings() {
  await setOpen(true);
  await show("settings");
  const view = await tauri.core.invoke("get_settings");
  const s = view.settings;
  const leagues = [...new Set([s.league, ...view.leagues].filter(Boolean))];
  $("s-league").innerHTML = `<option value="">Current league</option>` + leagues.map((l) => `<option>${esc(l)}</option>`).join("");
  $("s-league").value = s.league;
  $("s-name").value = s.character_name;
  $("s-log").value = s.log_path;
  $("s-log").placeholder = view.found_log ? "Found automatically" : "…\\Path of Exile 2\\logs\\Client.txt";
  $("s-found").textContent = view.found_log || "Log not found. Paste the full path of Client.txt.";
  $("s-contact").value = s.contact;
  $("s-model").value = s.model;
  $("s-claude").value = s.claude_path;
  $("s-provider").value = s.provider;
  $("s-key").value = s.gemini_key;
  $("s-gmodel").value = s.gemini_model;
  showProvider();
}

function showProvider() {
  const gemini = $("s-provider").value === "gemini";
  $("s-claude-box").hidden = gemini;
  $("s-gemini-box").hidden = !gemini;
  if (!gemini) claudeStatus("claude_status");
}

async function claudeStatus(command) {
  $("s-setup").disabled = true;
  $("s-status").textContent = command === "claude_setup" ? "Follow the window that opens, then your browser…" : "Checking Claude…";
  try {
    const s = await tauri.core.invoke(command);
    $("s-status").textContent = s.signed_in ? "Claude is ready." : s.installed ? "Claude Code is installed. Press the button to sign in." : "Not installed. The button runs Anthropic's installer, then opens sign-in.";
    $("s-setup").hidden = s.signed_in;
  } catch (e) {
    $("s-status").textContent = String(e);
    $("s-setup").hidden = false;
  }
  $("s-setup").disabled = false;
}

async function saveSettings() {
  const settings = { league: $("s-league").value, character_name: $("s-name").value, log_path: $("s-log").value, contact: $("s-contact").value, model: $("s-model").value, claude_path: $("s-claude").value, provider: $("s-provider").value, gemini_key: $("s-key").value.trim(), gemini_model: $("s-gmodel").value };
  await tauri.core.invoke("save_settings", { settings });
  useProvider(settings.provider);
  await show(character ? "character" : "setup");
}

function pillText(text, color = "") {
  $("pill-text").textContent = text;
  $("pill-text").style.color = color;
}

function setOpen(value) {
  open = value;
  $("pill").hidden = open;
  $("panel").hidden = !open;
  return resize();
}

async function load(copied) {
  const code = typeof copied === "string" ? copied : $("code").value.trim();
  $("error").hidden = true;
  if (!code) return;
  $("load").disabled = true;
  $("load").textContent = "Reading… a few seconds";
  try {
    character = await tauri.core.invoke("load_character", { code });
    $("code").value = "";
    comparison = null;
    await show("character");
  } catch (e) {
    $("error").textContent = String(e);
    $("error").hidden = false;
  }
  $("load").disabled = false;
  $("load").textContent = "Load character";
}

$("open").addEventListener("click", async () => {
  await setOpen(true);
  await readLog();
  if (page === "character") await show("character");
});
$("close").addEventListener("click", () => setOpen(false));
$("load").addEventListener("click", load);
$("gear").addEventListener("click", showSettings);
$("s-back").addEventListener("click", () => show(character ? "character" : "setup"));
$("s-save").addEventListener("click", saveSettings);
$("s-provider").addEventListener("change", showProvider);
$("s-guide").addEventListener("click", () => openGuide());
$("s-setup").addEventListener("click", () => claudeStatus("claude_setup"));
$("c-back").addEventListener("click", () => show(character ? "character" : "setup"));
$("back").addEventListener("click", () => show("character"));
$("more").addEventListener("click", onMoreClick);
$("more").addEventListener("change", onTick);
$("item").addEventListener("click", (e) => {
  const equip = e.target.closest("[data-slot]");
  if (equip) equipItem(equip);
  if (e.target.closest("#about")) askAboutItem();
  if (e.target.closest("#craft")) askCraft();
  if (e.target.closest("#compare-ai")) askCompare();
  const trade = e.target.closest("#trade, #trade-browser");
  if (trade) tauri.core.invoke("open_trade", { item: itemText, base: comparison?.base || null, level: character ? level() : null, ask: card.info.gear && comparison?.choices?.length && !comparison.blocked ? aiName() : null, browser: trade.id === "trade-browser" }).catch((err) => { trade.textContent = String(err); });
  if (e.target.closest("#done")) show(character ? "character" : "setup");
});
if (tauri) {
  tauri.event.listen("claude-text", (e) => onClaudeText(e.payload));
  tauri.event.listen("copied-item", async (e) => {
    await checkItem(e.payload);
    // "Ask" on a trade listing copies it with this mark.
    if (/^Note: pog-ask/m.test(e.payload) && itemText === e.payload) await askListing();
  });
  tauri.event.listen("copied-code", async (e) => {
    if (page === "guide" && step === 1) return guideLoad(e.payload);
    pillText("Loading your build…");
    await show("setup");
    await load(e.payload);
    if (!$("error").hidden) pillText("Build code problem", "#FF9922");
  });
}
$("character").addEventListener("click", (e) => {
  const star = e.target.closest(".star");
  if (star) {
    toggleStar(star.dataset.skill);
    drawCharacter($("character"), character, level(), game);
  }
  if (e.target.closest("#update")) show("setup");
  const more = e.target.closest("[data-more]");
  if (more) openMore(more.dataset.more);
});
document.addEventListener("mousedown", (e) => {
  if (win && e.button === 0 && e.target.closest(".drag") && !e.target.closest("button")) win.startDragging();
});
document.addEventListener("contextmenu", (e) => {
  if (!e.target.closest("textarea")) e.preventDefault();
});

(async () => {
  character = tauri ? await tauri.core.invoke("saved_character") : null;
  await readLog();
  await show(character ? "character" : "setup");
  // First run. The guide lives in a later script, so wait until all are loaded.
  if (document.readyState !== "complete") await new Promise((done) => window.addEventListener("load", done, { once: true }));
  if (tauri && !character && !guideSeen()) await openGuide();
  // Saves from older versions lack the point counts.
  if (tauri && character && !character.build?.max_points) {
    try {
      character = await tauri.core.invoke("refresh_character");
      if (page === "character") await show("character");
    } catch {}
  }
})();
