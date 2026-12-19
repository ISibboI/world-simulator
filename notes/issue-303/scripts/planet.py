# Paired comparison of two run arms (directories with seed-*/log.txt) from the snapshot
# summaries in the logs: land, flooding of continental crust, plate speed, plates, ocean age,
# T_p, heat flow, continental crust mass, captures, and runs that stopped (#302 abort).
# `python3 planet.py BASE ARM [--times 100,300,1000] [--from 100] [--seeds 0-15] [--per-seed]`
# Prints per quantity: base mean, arm mean, paired difference, its standard error and
# |difference|/SE, at each time and averaged over the snapshots from --from on.
import re, sys, math
from pathlib import Path

ANSI = re.compile(r"\x1b\[[0-9;]*m")
NUM = r"(-?[0-9.]+(?:e[-+]?[0-9]+)?)"
PATTERNS = {
    "land %": r"\| land\s+" + NUM + "%",
    "continental %": r"\| continental\s+" + NUM + "%",
    "ocean age Myr": r"mean ocean age\s+" + NUM + " Myr",
    "speed cm/yr": r"mean speed\s+" + NUM + " cm/yr",
    "plates": r"\| (\d+) plates \(",
    "flooded % of cont.": r"of the surface, (\d+)% flooded",
    "T_p °C": r"T_p " + NUM + " °C",
    "heat flow TW": r"surface heat flow " + NUM + " TW",
    "cont. crust 1e10 Gt": r"continental crust ([0-9.]+e\+?[0-9]+) Gt",
    "captures": r"captures (\d+) \(",
}


def parse(log):
    rows = {}
    time = None
    for line in open(log, errors="replace"):
        line = ANSI.sub("", line)
        m = re.search(r"t =\s+([0-9.]+) Myr \| continental", line)
        if m:
            time = round(float(m.group(1)))
            rows[time] = {}
        if time is None:
            continue
        for key, pattern in PATTERNS.items():
            if key in rows[time]:
                continue
            m = re.search(pattern, line)
            if m:
                value = float(m.group(1))
                if key == "cont. crust 1e10 Gt":
                    value /= 1e10
                rows[time][key] = value
        if "state hash" in line:
            time = None
    return rows


def seeds_of(arg):
    a, _, b = arg.partition("-")
    return list(range(int(a), int(b or a) + 1))


def main():
    args = sys.argv[1:]
    opts = {}
    pos = []
    i = 0
    while i < len(args):
        if args[i] in ("--times", "--from", "--seeds"):
            opts[args[i]] = args[i + 1]
            i += 2
        elif args[i] == "--per-seed":
            opts["--per-seed"] = True
            i += 1
        else:
            pos.append(args[i])
            i += 1
    base, arm = (Path(p) for p in pos)
    times = [int(t) for t in opts.get("--times", "100,300,500,1000").split(",")]
    start = int(opts.get("--from", "100"))
    seeds = seeds_of(opts.get("--seeds", "0-15"))
    data = {}
    for name, path in (("base", base), ("arm", arm)):
        for seed in seeds:
            # A base may be split over several directories (comma-free: try both).
            log = path / f"seed-{seed}" / "log.txt"
            if not log.exists():
                continue
            data[(name, seed)] = parse(log)
            exit_file = path / f"seed-{seed}" / "exit"
            if exit_file.exists() and exit_file.read_text().strip() not in ("0", ""):
                print(f"{name} seed {seed}: exit {exit_file.read_text().strip()}")
            if any("ran away" in l for l in open(log, errors="replace")):
                print(f"{name} seed {seed}: plate motion ran away (#302 abort)")
    paired = [s for s in seeds if ("base", s) in data and ("arm", s) in data]
    print(f"paired seeds: {len(paired)} ({paired[0]}..{paired[-1]})")
    header = "%-20s" % "quantity" + "".join(
        "| %6s: base    arm   diff    SE  |d|/SE " % t for t in times + ["mean"]
    )
    print(header)
    for key in PATTERNS:
        cells = []
        for t in times + ["mean"]:
            b, a = [], []
            for s in paired:
                rb, ra = data[("base", s)], data[("arm", s)]
                if t == "mean":
                    common = sorted(
                        x for x in rb if x >= start and x in ra and key in rb[x] and key in ra[x]
                    )
                    if not common:
                        continue
                    b.append(sum(rb[x][key] for x in common) / len(common))
                    a.append(sum(ra[x][key] for x in common) / len(common))
                elif t in rb and t in ra and key in rb[t] and key in ra[t]:
                    b.append(rb[t][key])
                    a.append(ra[t][key])
            if len(b) < 2:
                cells.append("| %6s  %6s %6s %6s %5s %5s " % ("", "-", "-", "-", "-", "-"))
                continue
            d = [y - x for x, y in zip(b, a)]
            mean_d = sum(d) / len(d)
            sd = math.sqrt(sum((x - mean_d) ** 2 for x in d) / (len(d) - 1))
            se = sd / math.sqrt(len(d))
            cells.append(
                "| %6s  %6.2f %6.2f %+6.2f %5.2f %5.1f "
                % ("", sum(b) / len(b), sum(a) / len(a), mean_d, se, abs(mean_d) / se if se else 0)
            )
        print("%-20s" % key + "".join(cells))
    if "--per-seed" in opts:
        for s in paired:
            for t in times:
                rb, ra = data[("base", s)].get(t, {}), data[("arm", s)].get(t, {})
                print(s, t, {k: (rb.get(k), ra.get(k)) for k in ("land %", "speed cm/yr", "captures")})


main()
