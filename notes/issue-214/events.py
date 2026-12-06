"""Plate-breakup investigation (#214): totals of plate births and deaths at the end of each run.
usage: python3 events.py LABEL=RUNDIR ..."""
import re, sys
for a in sys.argv[1:]:
    label, root = a.split("=", 1)
    tot = {}
    n = 0
    for seed in range(8):
        try: text = open(f"{root}/seed-{seed}/log.txt", errors="replace").read()
        except FileNotFoundError: continue
        n += 1
        tail = text[text.rfind("t = 1000"):]
        for key, pat in [("initiation splits", r"initiations (\d+)"), ("sutures (plate merges)", r"sutures (\d+)"),
                         ("captures of tiny plates", r"captures (\d+)"), ("terranes accreted", r"terranes (\d+)"),
                         ("plates consumed", r"consumed (\d+)"), ("plume rift", r"plume rift (\d+)"),
                         ("stress opening", r"stress opening (\d+)"), ("stress other", r"stress other (\d+)"),
                         ("sheet splits", r"\| sheet (\d+)"), ("born", r"\((\d+) born"), ("gone", r"born, (\d+) gone")]:
            m = re.search(pat, tail)
            if m: tot[key] = tot.get(key, 0) + int(m.group(1))
    print(f"{label} ({n} seeds, totals over 0-1000 Myr; per seed per 100 Myr in brackets): " +
          ", ".join(f"{k} {v} ({v/n/10:.2f})" for k, v in tot.items()))
