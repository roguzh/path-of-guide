<p align="center"><img src="docs/images/banner.png" alt="Point at an item, press Ctrl+C, see what it is worth" width="100%"></p>

<p align="center">
  <a href="https://github.com/roguzh/path-of-guide/releases/latest"><img alt="Latest release" src="https://img.shields.io/github/v/release/roguzh/path-of-guide?color=AA9E82&labelColor=14110E"></a>
  <img alt="Windows" src="https://img.shields.io/badge/Windows-10%20%7C%2011-AA9E82?labelColor=14110E">
  <a href="LICENSE"><img alt="MIT license" src="https://img.shields.io/badge/license-MIT-AA9E82?labelColor=14110E"></a>
</p>

<h3 align="center">Instant price checks for Path of Exile 2, without leaving the game.</h3>

<p align="center"><a href="https://github.com/roguzh/path-of-guide/releases/latest"><b>⬇ Download for Windows</b></a></p>

Path of Guide is a small bar that sits on top of the game. Point at an item, press <kbd>Ctrl</kbd>+<kbd>C</kbd>, and the bar shows its price. No account, no build and no AI needed for that.

<p align="center"><a href="#features">Features</a> · <a href="#requirements">Requirements</a> · <a href="#get-started">Get started</a> · <a href="#set-up-the-ai-chat-optional">AI setup</a> · <a href="#what-it-touches">Privacy</a></p>

## Features

| | What you get | Needs |
|---|---|---|
| 💰 **Instant prices** | Press <kbd>Ctrl</kbd>+<kbd>C</kbd> on currency, runes, essences, gems, uniques and more | No key, no account |
| 🔎 **Similar items for sale** | The official trade site opens with the search filled in, and listings are compared with your item | Path of Exile login |
| ⭐ **Rare gear rating** | Jackpot, Maybe or Skip, based on mod tiers | Your build code |
| ⚖️ **Better than mine?** | What you gain and lose compared with the gear you wear | Your build code |
| 🗺️ **Map check** | Warns about waystone mods that are dangerous for your build | Your build code |
| 📈 **Character tips** | What to upgrade, campaign rewards you missed, why you died | Your build code |
| 💬 **Ask an AI** | Questions about an item, a craft or your build | Paid Claude plan **or** free Gemini API key |

## Requirements

### Keys and accounts

| For | You need | Cost |
|---|---|---|
| **Instant prices** | Nothing. Prices come from [poe.ninja](https://poe.ninja), which needs no key | Free |
| **AI chat**, pick one | **Claude:** a paid Claude plan ([setup](#claude-paid-plan)) | Paid |
| | **Gemini:** a Gemini API key ([how to get it](#gemini-free)) | Free, with daily limits |
| **Gear rating, comparison, map check, tips** | A build code from poe.ninja or Path of Building 2 ([how to get it](#load-your-character-and-compare-items)) | Free |
| **Trade site** | A Path of Exile account. You log in on the site itself | Free |

You only need the AI row if you want to use the chat. The app works without it.

### Your PC

- Windows 10 or 11 (64-bit)
- Path of Exile 2 on PC, with the game language set to **English**
- The game in **Windowed Fullscreen** or **Windowed** mode, so the bar can sit on top
- An internet connection

## The bar

It stays out of the way and changes when you copy something.

| You copy | The bar shows |
|---|---|
| **Currency, runes, essences, gems, uniques…**<br>Today's price for the whole stack | <img src="docs/images/bar-price.png" width="300" alt="Bar showing 1.5 div"> |
| **Rare gear**<br>How good its mods are, and if it beats what you wear | <img src="docs/images/bar-gear.png" width="300" alt="Bar showing Jackpot, Mixed"> |
| **A waystone**<br>If the map is dangerous for your build | <img src="docs/images/bar-map.png" width="300" alt="Bar showing Map: Skip or reroll"> |
| **Nothing yet**<br>Your level, class and open tips | <img src="docs/images/bar-idle.png" width="300" alt="Bar showing level, class and tips"> |

Press <b>▾</b> on the bar to open the full view.

<table>
  <tr>
    <th>Price</th>
    <th>Compare with your gear</th>
    <th>Your character</th>
  </tr>
  <tr>
    <td valign="top"><img src="docs/images/price.png" width="260" alt="Price of a stack of Exalted Orbs"></td>
    <td valign="top"><img src="docs/images/gear.png" width="260" alt="A rare body armour compared with the one worn"></td>
    <td valign="top"><img src="docs/images/character.png" width="260" alt="Character screen with tips"></td>
  </tr>
</table>

## Get started

1. Download **Path-of-Guide-Setup** from the [latest release](https://github.com/roguzh/path-of-guide/releases/latest) and run it.
2. If Windows says it protected your PC, press **More info**, then **Run anyway**. The installer is not signed.
3. In game, point at an item and press <kbd>Ctrl</kbd>+<kbd>C</kbd>.

That is all you need for prices. A short setup guide opens the first time and helps with the optional parts.

| Keys | What they do |
|---|---|
| <kbd>Ctrl</kbd>+<kbd>C</kbd> | Check the item under your mouse |
| <kbd>Ctrl</kbd>+<kbd>Alt</kbd>+<kbd>C</kbd> | Check it with exact mod tiers |
| <kbd>Alt</kbd>+<kbd>G</kbd> | Show or hide Path of Guide |

## Load your character and compare items

**Load your character** in one of two ways. Once you copy the code, it loads by itself.

- **poe.ninja:** open your character on [poe.ninja/poe2/builds](https://poe.ninja/poe2/builds) and copy its Path of Building code. Your character has to be public.
- **Path of Building 2:** open Import/Export Build, import your character, then generate and copy the code.

Copy a new code after big gear or level changes.

**Look for similar items.** One click opens the official trade site with the search already filled in. Listings are lined up against your item, stat by stat.

<p align="center"><img src="docs/images/trade.png" width="720" alt="Trade listings compared with your item"></p>

<sub>Pictures use sample data.</sub>

## Set up the AI chat (optional)

Pick one. Everything else works without it.

### Gemini (free)

1. Open [aistudio.google.com/apikey](https://aistudio.google.com/apikey) and sign in with Google.
2. Create an API key and copy it.
3. In Path of Guide, open **⚙ Settings**, set **Chat uses** to **Gemini (free key)**, paste the key and press **Save**.

The free plan has daily limits, and Google may read your chats. The key is saved on your PC. Keep it private.

### Claude (paid plan)

1. In Path of Guide, open **⚙ Settings** and press **Set up Claude**.
2. A window installs Claude Code if you don't have it, then your browser opens to sign in.
3. When Settings says **Claude is ready**, you can ask questions.

The app never sees your password.

## Good to know

- **Prices come from [poe.ninja](https://poe.ninja)** and are refreshed about once an hour. The first check of a category takes a moment.
- **Rare and magic items have no set price.** You get a rating and a ready trade search instead. Waystones and Inscribed Ultimatums have no set price either.
- **It is an early version.** If something looks wrong, please [open an issue](https://github.com/roguzh/path-of-guide/issues).

## What it touches

Path of Guide only advises. It never clicks, types or plays for you.

- It reads your clipboard and the game's log file. It does not read the game's memory or network traffic.
- Price lists come from poe.ninja. Nothing about your character is sent there. If you add your email in Settings (optional), poe.ninja gets it with each request.
- Your build and the copied item go to an AI only when you ask a question, and only to the one you picked.

## Build it yourself

You need Rust, mingw-w64, NSIS, curl and zip on Linux or WSL.

```sh
rustup target add x86_64-pc-windows-gnu
./scripts/package.sh
```

The installer lands in `dist/`. The first build also downloads Path of Building.

| Folder | What is in it |
|---|---|
| `ui` | The screens |
| `src-tauri` | The Windows app |
| `market` | Prices, item reading and trade links |
| `engine` | Runs Path of Building to compare gear |
| `companion` | The AI chat |
| `knowledge` | Short game guides the chat uses. Easy to edit |

## Thanks

- [Path of Building for PoE2](https://github.com/PathOfBuildingCommunity/PathOfBuilding-PoE2) (MIT) does the build maths
- [poe.ninja](https://poe.ninja) provides the prices
- [NeverSink's loot filter](https://github.com/NeverSinkDev/NeverSink-Filter-for-PoE2) (MIT) provides the loot tiers

[MIT license](LICENSE). This is a fan project. It isn't affiliated with or endorsed by Grinding Gear Games.
