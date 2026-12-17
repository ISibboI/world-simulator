"""Flooding of continental crust and the sea-level budget from cell dumps (#299).

For every seed and snapshot: the flooded share of crust of continental origin (dump class 0) by
crust type, margin distance and depth; and offline counterfactual sea levels: the dry elevations
of the cells (Airy, see src/isostasy.rs) are changed for one cause at a time and the sea level
is solved again for the same ocean volume (or a changed one), giving the flooded share the
planet would have with that cause removed. No feedbacks (erosion, tectonics) are included: these
are static isostatic budgets.

Usage: budget.py RUN_DIR [snapshots, e.g. 100,500,1000]
"""
import glob, os, re, sys
import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import dumpio  # noqa: E402

RHO_M, RHO_W = 3300.0, 1030.0
WL = RHO_M / (RHO_M - RHO_W)
EXCESS_RHO = 3000.0
R = 6.371e6
OLD_OCEAN_DEPTH = 5651.0
SED_POR = 1.0 - 2050.0 / 2700.0
PHI0, LAM = 0.6, 2000.0
EARLY_OCEAN = 1.25


def to_dry(e):
    return np.where(e < 0, e / WL, e)


def oceanic_depth(age):
    age = np.maximum(age, 0.0)
    return np.where(age < 20, -(2600 + 365 * np.sqrt(age)), -(OLD_OCEAN_DEPTH - 2473 * np.exp(-0.0278 * age)))


def thermal_uplift(age):
    return (oceanic_depth(age) + OLD_OCEAN_DEPTH) / WL


def sediment_bulk(sed):
    grains = np.maximum(sed, 0) * (1 - SED_POR)
    bulk = grains + PHI0 * LAM
    for _ in range(60):
        g = bulk - PHI0 * LAM * (1 - np.exp(-bulk / LAM))
        bulk = bulk - (g - grains) / (1 - PHI0 * np.exp(-bulk / LAM))
    return np.where(grains > 0, bulk, 0.0), grains


def sediment_pores(sed):
    """sediment_pores (src/isostasy.rs): pore water per area (m) of a sediment column."""
    bulk, grains = sediment_bulk(sed)
    return bulk - grains


def sediment_dry(sed):
    """sediment_dry_elevation (src/isostasy.rs): rock-equivalent m -> dry elevation m."""
    grains = np.maximum(sed, 0) * (1 - SED_POR)
    bulk = grains + PHI0 * LAM
    for _ in range(60):
        g = bulk - PHI0 * LAM * (1 - np.exp(-bulk / LAM))
        bulk = bulk - (g - grains) / (1 - PHI0 * np.exp(-bulk / LAM))
    bulk = np.where(grains > 0, bulk, 0.0)
    gr = bulk - PHI0 * LAM * (1 - np.exp(-bulk / LAM))
    return bulk - (gr * 2700 + (bulk - gr) * RHO_W) / RHO_M


def water(D, S, area, pores=None):
    """Water below sea level S: the ocean plus the pore water of submerged sediment."""
    w = np.sum(np.maximum(S - D, 0) * WL)
    if pores is not None:
        w += np.sum(np.where(D < S, pores, 0.0))
    return w * area


def solve(D, V, area, pores=None, lo=-6000, hi=8000):
    for _ in range(80):
        mid = 0.5 * (lo + hi)
        if water(D, mid, area, pores) > V:
            hi = mid
        else:
            lo = mid
    return 0.5 * (lo + hi)


def sea_levels(log):
    out = {}
    t = None
    for line in open(log):
        m = re.search(r"t = +([0-9.]+) Myr \|", line)
        if m:
            t = int(round(float(m[1])))
        m = re.search(r"sea level ([+-]?[0-9]+) m \(dry offset.*ocean volume ([0-9.e]+) km³", line)
        if m and t is not None:
            out[t] = float(m[1])
    return out


def rings(nb, inside):
    """Distance in cells from the nearest cell outside `inside` (1 = margin cell)."""
    n = len(nb)
    dist = np.full(n, 99)
    front = [i for i in range(n) if inside[i] and any(not inside[j] for j in nb[i])]
    for i in front:
        dist[i] = 1
    k = 1
    while front:
        nxt = []
        for i in front:
            for j in nb[i]:
                if inside[j] and dist[j] == 99:
                    dist[j] = k + 1
                    nxt.append(j)
        front, k = nxt, k + 1
    return dist


def analyse(seed_dir, t, S0, nb):
    d = dumpio.load(os.path.join(seed_dir, f"cells_{t:05d}.csv"))
    n = len(d["elev"])
    area = 4 * np.pi * R * R / n
    cls, elev = d["cls"], d["elev"]
    cont = cls == 0
    D = to_dry(elev) + S0
    P = sediment_pores(d["sed"])
    # The planet's water: the ocean and the pores of submerged sediment (the model's solve).
    V = water(D, S0, area, P)
    S = solve(D, V, area, P)
    res = {"S0": S0, "S_check": S, "ocean_mask_flooded": np.mean(d["ocean"][cont] > 0),
           "flooded": np.mean(D[cont] < S)}

    def flooded(Dx, Vx=V, Px=P):
        Sx = solve(Dx, Vx, area, Px)
        return Sx - S, np.mean(Dx[cont] < Sx)

    # Extra melt of the hot mantle in non-continental crust (thick hot ridge crust), and in all crust.
    m_e = d["excess_melt"] * d["thick"] * d["dens"] * (1 - d["felsic"])
    d_excess = -(m_e / EXCESS_RHO) + m_e / RHO_M  # change of the dry buoyancy (< 0)
    res["no_excess_ocean"] = flooded(D + np.where(cont, 0, d_excess))
    res["no_excess_all"] = flooded(D + d_excess)
    v_today = V - (EARLY_OCEAN - 1) / EARLY_OCEAN * 1.669e18
    res["ocean_1x"] = flooded(D, v_today)
    res["no_excess_ocean_1x"] = flooded(D + np.where(cont, 0, d_excess), v_today)
    # Removed sediment hands its pore water back to the ocean.
    res["no_sediment"] = flooded(D - sediment_dry(d["sed"]), V, np.zeros_like(P))
    res["no_sediment_ocean"] = flooded(D - np.where(cont, 0, sediment_dry(d["sed"])), V, np.where(cont, P, 0.0))
    res["no_dyn"] = flooded(D - d["dyn"])
    # Sea-floor ages mapped by quantile onto Earth's (area-age falling linearly to 0 at 180 Myr,
    # mean 60 Myr) for oceanic crust (class 2, full thermal weight).
    oc = cls == 2
    ages = d["age"][oc]
    q = (np.argsort(np.argsort(ages)) + 0.5) / len(ages)
    earth_age = 180 * (1 - np.sqrt(1 - q))
    De = D.copy()
    De[oc] += thermal_uplift(earth_age) - thermal_uplift(ages)
    res["earth_ages"] = flooded(De)
    res["mean_ocean_age"] = float(np.mean(ages))
    # Continental crust thicker by dh km (Airy at its own density, below 50 km).
    for dh in (2, 4, 6):
        res[f"thicker_{dh}km"] = flooded(D + np.where(cont, dh * 1000 * (RHO_M - d["dens"]) / RHO_M, 0))
    res["dens_2800_lift"] = float(np.mean(np.minimum(d["thick"], 50e3)[cont] * (d["dens"][cont] - 2800) / RHO_M))
    res["dens_2800"] = flooded(D + np.where(cont, np.minimum(d["thick"], 50e3) * (d["dens"] - 2800) / RHO_M, 0))
    # Sea level sensitivity: flooded share for sea level shifted by dS (dry m).
    for dS in (-600, -300, 300):
        res[f"sea_{dS:+d}"] = (dS, np.mean(D[cont] < S + dS))
    # Descriptive breakdown (flooded = below the solved sea level, like the ocean mask but
    # without the closed-depression exception).
    fl = D < S
    depth = np.where(fl, (S - D) * WL, 0)
    dist = rings(nb, cont)
    res["by_ring"] = {r: (np.mean(fl[cont & (np.minimum(dist, 4) == r)]), np.mean(cont & (np.minimum(dist, 4) == r)) / np.mean(cont)) for r in (1, 2, 3, 4)}
    cr = d["craton"] > 0.5
    old = d["age"] > 500
    res["craton"] = (np.mean(fl[cont & cr]), np.mean(cont & cr) / np.mean(cont))
    res["non_craton"] = np.mean(fl[cont & ~cr])
    res["old500"] = (np.mean(fl[cont & old]), np.mean(cont & old) / np.mean(cont))
    res["young500"] = np.mean(fl[cont & ~old])
    bins = [0, 200, 500, 1000, 2000, 1e9]
    res["depth_bins"] = [np.mean(cont & fl & (depth >= a) & (depth < b)) / np.mean(cont) for a, b in zip(bins[:-1], bins[1:])]
    hb = [-1e9, -2000, -1000, -500, -200, -50, 0, 50, 200, 500, 1000, 1e9]
    res["hyps"] = [np.mean(cont & (elev >= a) & (elev < b)) / np.mean(cont) for a, b in zip(hb[:-1], hb[1:])]
    th = d["thick"]
    res["thick_flooded_dry"] = (np.median(th[cont & fl]) / 1e3, np.median(th[cont & ~fl]) / 1e3)
    tb = [0, 25e3, 30e3, 35e3, 40e3, 45e3, 1e9]
    res["by_thick"] = [(np.mean(cont & (th >= a) & (th < b)) / np.mean(cont), np.mean(fl[cont & (th >= a) & (th < b)]) if np.any(cont & (th >= a) & (th < b)) else np.nan) for a, b in zip(tb[:-1], tb[1:])]
    res["cont_median_thick"] = np.median(th[cont]) / 1e3
    res["cont_mean_dens"] = np.mean(d["dens"][cont])
    res["cont_excess"] = float(np.mean(d["excess_melt"][cont]))
    res["ocean_thick"] = np.median(th[oc]) / 1e3
    res["ocean_dens"] = np.median(d["dens"][oc])
    res["dyn_cont_ocean"] = (np.mean(d["dyn"][cont]), np.mean(d["dyn"][oc]))
    # Dry elevation of a column (sea level 0 reference): freeboard of 35 km 2800 crust.
    return res


def main():
    run = sys.argv[1]
    snaps = [int(x) for x in (sys.argv[2] if len(sys.argv) > 2 else "100,300,500,700,1000").split(",")]
    seeds = sorted(glob.glob(os.path.join(run, "seed-*")))
    nb = dumpio.neighbors(os.path.join(seeds[0], "mesh.csv"))
    allres = {}
    for t in snaps:
        rs = []
        for sd in seeds:
            S0 = sea_levels(os.path.join(sd, "log.txt"))[t]
            rs.append(analyse(sd, t, S0, nb))
        allres[t] = rs
        print(f"\n## t = {t} Myr ({len(rs)} seeds; mean, [min..max] of seeds)")
        def show(key, f=lambda r, k: r[k]):
            v = np.array([f(r, key) for r in rs], dtype=float)
            return f"{np.mean(v):.3f} [{v.min():.3f}..{v.max():.3f}]"
        print("sea level S0 (log) / re-solved:", show("S0"), "/", show("S_check"))
        print("flooded (ocean mask) / (D<S):", show("ocean_mask_flooded"), "/", show("flooded"))
        for k in ["no_excess_ocean", "no_excess_all", "ocean_1x", "no_excess_ocean_1x", "no_sediment", "no_sediment_ocean", "no_dyn", "earth_ages", "thicker_2km", "thicker_4km", "thicker_6km", "dens_2800", "sea_-600", "sea_-300", "sea_+300"]:
            print(f"  {k:20s} dS {show(k, lambda r, k: r[k][0])}  flooded {show(k, lambda r, k: r[k][1])}")
        print("mean ocean (class 2) age:", show("mean_ocean_age"), "| dens_2800 lift of continents (dry m):", show("dens_2800_lift"))
        for ring in (1, 2, 3, 4):
            print(f"  ring {ring}{'+' if ring == 4 else ''}: flooded {show(ring, lambda r, k: r['by_ring'][k][0])} share {show(ring, lambda r, k: r['by_ring'][k][1])}")
        print("  craton>0.5: flooded", show("craton", lambda r, k: r[k][0]), "share", show("craton", lambda r, k: r[k][1]), "| other", show("non_craton"))
        print("  age>500: flooded", show("old500", lambda r, k: r[k][0]), "share", show("old500", lambda r, k: r[k][1]), "| younger", show("young500"))
        names = ["0-200", "200-500", "500-1000", "1000-2000", ">2000"]
        print("  flooded share of continental crust by water depth (m):", ", ".join(f"{nm} {show(i, lambda r, k: r['depth_bins'][k])}" for i, nm in enumerate(names)))
        hn = ["<-2000", "-2000..-1000", "-1000..-500", "-500..-200", "-200..-50", "-50..0", "0..50", "50..200", "200..500", "500..1000", ">1000"]
        print("  hypsometry of continental crust (surface elevation m, share): " + ", ".join(f"{nm} {np.mean([r['hyps'][i] for r in rs]):.3f}" for i, nm in enumerate(hn)))
        print("  median thickness flooded / dry (km):", show(0, lambda r, k: r['thick_flooded_dry'][0]), "/", show(0, lambda r, k: r['thick_flooded_dry'][1]))
        tn = ["<25", "25-30", "30-35", "35-40", "40-45", ">45"]
        print("  by thickness (km): " + ", ".join(f"{nm}: share {show(i, lambda r, k: r['by_thick'][k][0])} flooded {np.nanmean([r['by_thick'][i][1] for r in rs]):.2f}" for i, nm in enumerate(tn)))
        print("  continental median thickness", show("cont_median_thick"), "mean density", show("cont_mean_dens"), "excess melt", show("cont_excess"))
        print("  oceanic median thickness", show("ocean_thick"), "density", show("ocean_dens"))
        print("  dynamic topography mean continental / oceanic:", show(0, lambda r, k: r['dyn_cont_ocean'][0]), "/", show(0, lambda r, k: r['dyn_cont_ocean'][1]))


if __name__ == "__main__":
    main()
