// First-run guide: load a character, pick an AI, try it. Reopened from Settings.
let step = 1;
let pick = ""; // "claude" or "gemini" once chosen

const guideSeen = () => { try { return localStorage.getItem("guided") === "1"; } catch { return false; } };
const markGuided = () => { try { localStorage.setItem("guided", "1"); } catch {} };

const copyRow = (text) => `<button class="btn" type="button" data-copy="${text}" style="flex:none;height:32px;font-size:12px">Copy ${text}</button>`;

async function openGuide(at = 1) {
  step = at;
  pick = "";
  await setOpen(true);
  drawGuide();
  await show("guide");
}

function drawGuide() {
  const titles = ["Load your character", "Pick your AI", "Try it"];
  let body = "";
  if (step === 1) {
    body =
      `<p>This lets the app compare items with what you wear.</p>` +
      `<p><b>From poe.ninja:</b> open your character there and copy its Path of Building code. Only public characters are listed.</p>` +
      copyRow("poe.ninja/poe2/builds") +
      `<p><b>Or from Path of Building 2:</b> Import/Export Build, import your character, then Generate and Copy.</p>` +
      `<p class="note">Once you copy the code, it loads by itself. You can also paste it here.</p>` +
      `<textarea id="g-code" aria-label="Build code" placeholder="Paste build code" spellcheck="false" style="min-height:70px"></textarea>` +
      `<div id="g-error" class="warn" hidden></div>` +
      (character ? `<div class="tip">Loaded: level ${level()} ${esc(character.class)}</div>` : "") +
      `<div class="buttons"><button class="btn" type="button" data-go="2">${character ? "Next" : "Skip for now"}</button>${character ? "" : `<button class="btn primary" type="button" id="g-load">Load</button>`}</div>`;
  } else if (step === 2) {
    body =
      `<p>Chat and "better than mine?" need an AI. Price checks work without one.</p>` +
      `<div class="buttons" style="flex:none"><button class="btn${pick === "claude" ? " primary" : ""}" type="button" data-pick="claude">Claude (paid)</button><button class="btn${pick === "gemini" ? " primary" : ""}" type="button" data-pick="gemini">Gemini (free)</button></div>`;
    if (pick === "claude")
      body +=
        `<p>Needs a paid Claude plan. The button installs Claude Code if needed, then opens sign-in in your browser. The app never sees your password.</p>` +
        `<div id="g-status" class="note" role="status">Checking Claude…</div>` +
        `<button class="btn primary" type="button" id="g-setup" style="flex:none" hidden>Set up Claude</button>`;
    if (pick === "gemini")
      body +=
        `<p>1. Open this address and sign in with Google.</p>` + copyRow("aistudio.google.com/apikey") +
        `<p>2. Press "Create API key" and copy it.</p><p>3. Paste it here.</p>` +
        `<input id="g-key" type="password" aria-label="Gemini API key" placeholder="Gemini API key" spellcheck="false">` +
        `<div id="g-status" class="note" role="status">It is saved on this PC. The free plan has daily limits, and Google may read your chats.</div>` +
        `<button class="btn primary" type="button" id="g-save" style="flex:none">Save key</button>`;
    body += `<div class="buttons"><button class="btn" type="button" data-go="1">Back</button><button class="btn" type="button" data-go="3">${pick ? "Next" : "Skip for now"}</button></div>`;
  } else {
    body =
      `<p>In game, point at an item and press <b>Ctrl+C</b>. Use <b>Ctrl+Alt+C</b> to include mod tiers.</p>` +
      `<p><b>Alt+G</b> shows or hides this window.</p>` +
      `<p>On an item card you can open the trade site and, with an AI set up, ask if it beats yours.</p>` +
      `<p class="note">You can open this guide again from Settings. The app never clicks or types in the game.</p>` +
      `<div class="buttons"><button class="btn" type="button" data-go="2">Back</button><button class="btn primary" type="button" id="g-done">Done</button></div>`;
  }
  $("guide").innerHTML = `<div class="label">Step ${step} of 3</div><div class="item-name">${titles[step - 1]}</div>${body}`;
}

async function guideClaude(command) {
  const status = $("g-status");
  const button = $("g-setup");
  button.hidden = true;
  status.textContent = command === "claude_setup" ? "Follow the window that opens, then your browser…" : "Checking Claude…";
  let ready = false;
  try {
    const s = await tauri.core.invoke(command);
    ready = s.signed_in;
    status.textContent = ready ? "Claude is ready." : s.installed ? "Claude Code is installed. Press the button to sign in." : "Not installed yet. Press the button.";
  } catch (e) {
    status.textContent = String(e);
  }
  button.hidden = ready;
}

async function saveAi(changes) {
  const { settings } = await tauri.core.invoke("get_settings");
  await tauri.core.invoke("save_settings", { settings: { ...settings, ...changes } });
  useProvider(changes.provider);
}

async function guideLoad(copied) {
  const code = typeof copied === "string" ? copied : $("g-code").value.trim();
  if (!code) return;
  $("g-load") && ($("g-load").textContent = "Reading…");
  try {
    character = await tauri.core.invoke("load_character", { code });
    comparison = null;
    step = 2;
    drawGuide();
  } catch (e) {
    drawGuide();
    $("g-error").textContent = String(e);
    $("g-error").hidden = false;
  }
}

$("guide").addEventListener("click", async (e) => {
  const button = e.target.closest("button");
  if (!button) return;
  const { go, copy, pick: chosen } = button.dataset;
  if (go) { step = Number(go); drawGuide(); if (step === 2 && pick === "claude") guideClaude("claude_status"); }
  if (copy) navigator.clipboard.writeText(copy).then(() => (button.textContent = "Copied"), () => (button.textContent = copy));
  if (chosen) {
    pick = chosen;
    drawGuide();
    if (chosen === "claude") {
      await saveAi({ provider: "" });
      guideClaude("claude_status");
    }
  }
  if (button.id === "g-load") guideLoad();
  if (button.id === "g-setup") guideClaude("claude_setup");
  if (button.id === "g-save") {
    const key = $("g-key").value.trim();
    if (!key) return void ($("g-status").textContent = "Paste your key first.");
    await saveAi({ provider: "gemini", gemini_key: key });
    $("g-status").textContent = "Saved. The first question will show if the key works.";
  }
  if (button.id === "g-done") { markGuided(); await show(character ? "character" : "setup"); }
});
