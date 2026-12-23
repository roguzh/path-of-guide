# Writes market/src/explicit-stats.tsv (stat text, trade site id) from Path of Building's copy.
import re, sys
s = open(sys.argv[1], encoding="utf-8").read()
seen = {}
for i, text in re.findall(r'\["id"\] = "(explicit\.[^"]+)",\s*\["text"\] = "([^"\\]*)"', s):
    seen.setdefault(text.lower().replace("+#", "#"), i)
open("market/src/explicit-stats.tsv", "w").write("".join(f"{t}\t{i}\n" for t, i in sorted(seen.items())))
print(len(seen), "stats")
