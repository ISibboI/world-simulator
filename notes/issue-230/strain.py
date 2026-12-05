#!/usr/bin/env python3
"""#230: background strain rate of the deformable sheet inside plates.

Usage: strain.py RUNDIR [RUNDIR ...]   (each RUNDIR has seed-S/output/cells-*.csv + mesh.csv,
or seed-S/ with the CSVs directly). Prints tables per run directory (pooled over seeds and
snapshots at t >= T_MIN, env T_MIN, default 200 Myr).

Zones by great-circle distance to the nearest cell of another plate: boundary <= 300 km,
transition 300-600 km, interior > 600 km (in cells: 6 subdivisions 110 km, 5: 220, 4: 440).
Crust: continental (cls 0), transitional (1), young ocean (floor age < 40 Myr), old ocean.
"""
import csv
import glob
import os
import re
import sys
from collections import defaultdict

import numpy as np

T_MIN = float(os.environ.get("T_MIN", "200"))
R_KM = 6371.0
BINS = [0, 1e-18, 1e-17, 1e-16, 1e-15, np.inf]
BIN_NAMES = ["0", "<1e-18", "1e-18..17", "1e-17..16", "1e-16..15", ">1e-15"]


def load_mesh(path):
    xyz, nb = [], []
    with open(path) as f:
        for row in csv.DictReader(f):
            xyz.append((float(row["x"]), float(row["y"]), float(row["z"])))
            nb.append([int(v) for v in row["neighbors"].split(";") if v])
    xyz = np.array(xyz)
    # Mean edge length (km).
    a = xyz[[i for i, n in enumerate(nb) for _ in n]]
    b = xyz[[j for n in nb for j in n]]
    spacing = np.mean(np.arccos(np.clip((a * b).sum(1), -1, 1))) * R_KM
    return xyz, nb, spacing


def load_cells(path):
    with open(path) as f:
        reader = csv.reader(f)
        header = next(reader)
        rows = list(reader)
    idx = {h: i for i, h in enumerate(header)}

    def col(name, conv=float, default=np.nan):
        i = idx[name]
        out = []
        for r in rows:
            v = r[i]
            out.append(conv(v) if v != "" else default)
        return np.array(out)

    names = ["strain", "dil", "visc", "d_time", "d_dil", "d_absdil", "d_strain", "d_thick",
             "seis", "thick", "lat", "lon", "orogenic", "rifted", "strength_age"]
    data = {n: col(n) for n in names}
    data["cls"] = col("cls", int)
    data["plate"] = col("plate", int)
    data["seis_src"] = col("seis_src", int)
    data["floor_age"] = col("floor_age")
    return data


def boundary_distance(plate, nb):
    n = len(plate)
    dist = np.full(n, 10**6)
    frontier = [c for c in range(n) if any(plate[m] != plate[c] for m in nb[c])]
    for c in frontier:
        dist[c] = 0
    d = 0
    while frontier:
        d += 1
        nxt = []
        for c in frontier:
            for m in nb[c]:
                if dist[m] > d:
                    dist[m] = d
                    nxt.append(m)
        frontier = nxt
    return dist


def crust_class(data):
    cls = data["cls"]
    young = (cls == 2) & (data["floor_age"] < 40)
    out = np.where(cls == 0, "continental",
                   np.where(cls == 1, "transitional",
                            np.where(young, "young ocean", "old ocean")))
    return out


def find_dumps(rundir):
    dumps = []
    for seed_dir in sorted(glob.glob(os.path.join(rundir, "seed-*"))):
        files = glob.glob(os.path.join(seed_dir, "**", "cells_*.csv"), recursive=True)
        mesh = glob.glob(os.path.join(seed_dir, "**", "mesh.csv"), recursive=True)
        if not files or not mesh:
            continue
        for f in files:
            m = re.search(r"cells_0*(\d+(?:\.\d+)?)", os.path.basename(f))
            t = float(m.group(1)) if m else 0.0
            dumps.append((seed_dir, t, f, mesh[0]))
    return dumps


def pct(x):
    return f"{100 * x:5.1f}"


def analyse(rundir):
    dumps = find_dumps(rundir)
    meshes = {}
    pooled = defaultdict(list)  # key -> list of arrays
    per_snap = []
    for seed_dir, t, f, mesh_path in sorted(dumps, key=lambda d: (d[0], d[1])):
        if mesh_path not in meshes:
            meshes[mesh_path] = load_mesh(mesh_path)
        xyz, nb, spacing = meshes[mesh_path]
        data = load_cells(f)
        dist_km = boundary_distance(data["plate"], nb) * spacing
        zone = np.where(dist_km <= 300, "boundary", np.where(dist_km <= 600, "transition",
                                                             "interior"))
        crust = crust_class(data)
        s = data["strain"]
        per_snap.append((os.path.basename(seed_dir), t, np.mean(s >= 1e-16),
                         np.mean((s >= 1e-16) & (zone == "interior")),
                         np.mean(s[crust == "continental"] >= 1e-16),
                         np.mean(data["visc"] < 1e28)))
        if t < T_MIN:
            continue
        pooled["strain"].append(s)
        pooled["zone"].append(zone)
        pooled["crust"].append(crust)
        pooled["visc"].append(data["visc"])
        for k in ["d_time", "d_dil", "d_absdil", "d_strain", "d_thick", "seis", "seis_src",
                  "thick", "orogenic", "rifted", "strength_age", "dil"]:
            pooled[k].append(data[k])
    if not pooled:
        print(f"{rundir}: no dumps at t >= {T_MIN}")
        return
    P = {k: np.concatenate(v) for k, v in pooled.items()}
    spacing = list(meshes.values())[0][2]
    print(f"\n## {rundir}  (cell spacing {spacing:.0f} km; {len(pooled['strain'])} snapshots "
          f"at t >= {T_MIN:g} Myr)\n")

    print("Per snapshot: seed, t, area >=1e-16 (all / interior & >=1e-16 / share of "
          "continental crust), weak samples (visc < 1e28)")
    for row in per_snap:
        print(f"  {row[0]:8s} {row[1]:6.0f}  {pct(row[2])} {pct(row[3])} {pct(row[4])} "
              f"{pct(row[5])}")

    s, zone, crust = P["strain"], P["zone"], P["crust"]
    print("\nArea fraction (% of the surface) with strain rate >= 1e-16 /s: "
          f"{pct(np.mean(s >= 1e-16))}; >= 1e-15: {pct(np.mean(s >= 1e-15))}; "
          f">= 1e-17: {pct(np.mean(s >= 1e-17))}")
    print("\nStrain-rate distribution (% of the group's area) by crust and zone; group share "
          "of the surface; median and p90 of the non-zero values")
    print(f"  {'group':28s} {'area%':>6s} " + " ".join(f"{b:>9s}" for b in BIN_NAMES)
          + "   median_nz    p90_nz")
    groups = [("all", np.ones_like(s, bool))]
    for c in ["continental", "transitional", "young ocean", "old ocean"]:
        groups.append((c, crust == c))
    for z in ["boundary", "transition", "interior"]:
        groups.append((z, zone == z))
    for c in ["continental", "young ocean", "old ocean"]:
        groups.append((f"{c} / interior", (crust == c) & (zone == "interior")))
        groups.append((f"{c} / boundary", (crust == c) & (zone == "boundary")))
    for name, m in groups:
        if m.sum() == 0:
            continue
        v = s[m]
        hist = [np.mean(v == 0)] + [np.mean((v > lo) & (v <= hi)) if lo > 0 else
                                     np.mean((v > 0) & (v <= hi))
                                     for lo, hi in zip(BINS[1:-1], BINS[2:])]
        nz = v[v > 0]
        med = np.median(nz) if nz.size else 0
        p90 = np.percentile(nz, 90) if nz.size else 0
        print(f"  {name:28s} {pct(m.mean()):>6s} " + " ".join(f"{pct(h):>9s}" for h in hist)
              + f"   {med:9.2e} {p90:9.2e}")

    # Where is the >= 1e-16 area?
    hi = s >= 1e-16
    print("\nWhere the >= 1e-16 area is (% of it): by zone "
          + ", ".join(f"{z} {pct(np.mean(zone[hi] == z))}"
                      for z in ["boundary", "transition", "interior"])
          + "; by crust "
          + ", ".join(f"{c} {pct(np.mean(crust[hi] == c))}"
                      for c in ["continental", "transitional", "young ocean", "old ocean"]))
    weak = P["visc"] < 1e28
    print(f"Weak samples (visc < 1e28): {pct(weak.mean())} of the surface; of the >= 1e-16 "
          f"area {pct(np.mean(weak[hi]))} weak; of the weak {pct(np.mean(hi[weak]))} >= 1e-16")
    print("Viscosity p10/50/90 (Pa s m) at >= 1e-16: "
          + "/".join(f"{np.nanpercentile(P['visc'][hi], q):.2e}" for q in [10, 50, 90]))

    # Why continental lithosphere is weak: main's sheet_strength terms.
    cont = crust == "continental"
    thermal = np.minimum(np.sqrt(np.maximum(P["strength_age"], 0) / 100.0), 1.0)
    orog = 1 - 0.75 * P["orogenic"]
    fabric = 1 - 0.5 * P["rifted"]
    thick = np.minimum((35e3 / np.maximum(P["thick"], 1.0)) ** 2, 1.0)
    s_sheet = 0.5 * np.maximum(thermal * orog * fabric, 0.05) * thick
    print("\nContinental crust: sheet strength s (0.5 x thermal x orogenic x fabric x (35/h)^2) "
          "and its terms, p50 (and share < 0.75 for the terms), by strain-rate class")
    for name, m in [("all continental", cont), ("cont. strain >= 1e-16", cont & hi),
                    ("cont. 1e-17..1e-16", cont & (s >= 1e-17) & (s < 1e-16)),
                    ("cont. zero strain", cont & (s == 0)),
                    ("cont. interior >= 1e-16", cont & hi & (zone == "interior"))]:
        if m.sum() == 0:
            continue
        parts = []
        for tname, t in [("thermal", thermal), ("orogenic", orog), ("fabric", fabric),
                         ("thickness", thick)]:
            parts.append(f"{tname} {np.median(t[m]):.2f} ({pct(np.mean(t[m] < 0.75))}%)")
        print(f"  {name:26s} n={m.sum():7d} s p10/50/90 "
              + "/".join(f"{np.percentile(s_sheet[m], q):.2f}" for q in [10, 50, 90])
              + "  | " + ", ".join(parts))
    m = cont & hi
    if m.sum():
        sign = P["dil"][m]
        print(f"  cont. >= 1e-16: shortening (dil < -eps/2) {pct(np.mean(sign < -0.5 * s[m]))}%, "
              f"stretching {pct(np.mean(sign > 0.5 * s[m]))}%, shear otherwise")

    # Q3: does it move mass?  Per sample, integrals since its crust was placed.
    tracked = P["d_time"]
    print("\nIntegrals per sample since its crust was placed (samples tracked >= 100 Myr). "
          "<eps>, <|dil|>, |<dil>|: time means (1/s); coher = |int dil| / int |dil|; dh: thickness "
          "change by the sheet's transport (includes advection of thickness gradients by moving "
          "sub-blocks); net strain = int dil dt (areal strain, ~ -dh/h by strain alone)")
    print(f"  {'group':28s} {'n':>7s} {'track':>6s} {'<eps>':>9s} {'<|dil|>':>9s} "
          f"{'|<dil>|':>9s} {'coher':>6s} {'net dh/h':>9s} {'|dh|/h p50':>10s} {'p90':>8s} "
          f"{'dh rate m/Myr p50':>17s} {'|net strain| p50':>16s} {'p90':>6s} {'>0.1':>6s}")
    for name, m0 in groups:
        m = m0 & (tracked >= 100)
        if m.sum() < 10:
            continue
        T = tracked[m] * 3.156e13
        eps = P["d_strain"][m] / T
        absd = P["d_absdil"][m] / T
        netd = np.abs(P["d_dil"][m]) / T
        coher = np.median(np.abs(P["d_dil"][m]) / np.maximum(P["d_absdil"][m], 1e-30))
        h = np.maximum(P["thick"][m], 1.0)
        rel = P["d_thick"][m] / h
        rate = np.abs(P["d_thick"][m]) / tracked[m]
        print(f"  {name:28s} {m.sum():7d} {np.median(tracked[m]):6.0f} {np.median(eps):9.2e} "
              f"{np.median(absd):9.2e} {np.median(netd):9.2e} {coher:6.2f} "
              f"{np.mean(rel):+9.4f} {np.median(np.abs(rel)):10.4f} "
              f"{np.percentile(np.abs(rel), 90):8.4f} {np.median(rate):17.2f} "
              f"{np.median(np.abs(P['d_dil'][m])):16.4f} "
              f"{np.percentile(np.abs(P['d_dil'][m]), 90):6.3f} "
              f"{pct(np.mean(np.abs(P['d_dil'][m]) > 0.1)):>6s}")

    # Seismicity: share of the planet's moment rate from intraplate deformation (source 7).
    seis = P["seis"]
    src = P["seis_src"]
    total = seis.sum()
    deform = seis[src == 7].sum()
    print(f"\nSeismic moment rate: cells dominated by distributed deformation (source 7) carry "
          f"{pct(deform / max(total, 1e-30))} % of the total; such cells cover "
          f"{pct(np.mean(src == 7))} % of the surface; in interiors {pct(np.mean((src == 7) & (zone == 'interior')))} %, "
          f"on continental crust {pct(np.mean((src == 7) & (crust == 'continental')))} %")
    cont = crust == "continental"
    print(f"Continental crust with any seismicity: {pct(np.mean(seis[cont] > 0))} %; "
          f"source-7 dominated: {pct(np.mean(src[cont] == 7))} %")


if __name__ == "__main__":
    for d in sys.argv[1:]:
        analyse(d)
