#!/usr/bin/env python3
"""Rebuilds essences.md and loot-tiers.md from game data and NeverSink's filter.
Usage: make-guides.py <PoB src folder> <NeverSink .filter file> <knowledge folder>"""
import re, sys, datetime
pob, filt, out = sys.argv[1:4]
today = datetime.date.today().isoformat()

mods = {}
for line in open(f"{pob}/Data/ModItem.lua", encoding="utf-8"):
    m = re.match(r'\s*\["(\w+)"\] = \{(.*)', line)
    if m:
        head = m[2].split("statOrder")[0]
        strings = [s for s in re.findall(r'"((?:[^"\\]|\\.)*)"', head) if s not in ("Prefix", "Suffix", "Corrupted")]
        mods[m[1]] = ", ".join(strings[1:])  # first is the affix name

rows = []
for line in open(f"{pob}/Data/Essence.lua", encoding="utf-8"):
    m = re.search(r'name = "([^"]+)".*?mods = \{(.*)\}', line)
    if not m:
        continue
    by_mod = {}
    for slot, mod in re.findall(r'\["([^"]+)"\] = "(\w+)"', m[2]):
        if mods.get(mod):
            by_mod.setdefault(mods[mod], []).append(slot)
    parts = [f"{', '.join(slots) if len(slots) < 6 else slots[0] + ' and others'}: {text}" for text, slots in by_mod.items()]
    if parts:
        rows.append(f"- {m[1]}: " + " | ".join(parts))
open(f"{out}/essences.md", "w", encoding="utf-8").write(
    f"# Essences: what each one adds, by item type\nFrom Path of Building's game data, built {today}.\n\n" + "\n".join(rows) + "\n")

WANT = r"currency|sockets->general|exoticbases|endgame->jewellery|chancing|gems->lineage|endgame->normalcraft->economy|fragments|splinter"
SKIP = r"supplylow|restex|exhide|leveling"
tiers, block = {}, None
for line in open(filt, encoding="utf-8"):
    head = re.match(r"^(Show|Hide)\b.*?\$type->(\S+)\s+\$tier->(\S+)", line)
    if head:
        block = None
        if head[1] == "Show" and re.search(WANT, head[2]) and not re.search(SKIP, head[2] + " " + head[3]):
            block = (head[2], head[3])
    elif not line.strip():
        block = None
    elif block and line.strip().startswith("BaseType"):
        names = tiers.setdefault(block, [])
        names += [n for n in re.findall(r'"([^"]+)"', line) if n not in names]
version = next(l.split(":", 1)[1].strip() for l in open(filt, encoding="utf-8") if l.startswith("# VERSION"))
lines = [f"{kind.replace('->', ' ')} {tier}: {', '.join(n)}" for (kind, tier), n in tiers.items() if n]
open(f"{out}/loot-tiers.md", "w", encoding="utf-8").write(
    f"# Loot filter tiers\nFrom NeverSink's PoE2 filter {version} (MIT, github.com/NeverSinkDev/NeverSink-Filter-for-PoE2), built {today}.\n"
    "S is best, then A, B, C. Other tier words are the filter's own group names.\n\n" + "\n".join(lines) + "\n")
print(f"{len(rows)} essences, {len(lines)} filter tiers, filter {version}")
