#!/usr/bin/env python3
"""#230: maps of the sheet's strain rate and of #222's seismicity from cell dumps.

Usage: maps.py OUT.png LABEL=cells.csv [LABEL=cells.csv ...]
One row per dump: log10 strain rate (grey: zero) with continental crust outlined by its cells'
colour, and log10 seismic moment rate (N m / yr / km^2) with distributed deformation (source 7)
marked.
"""
import csv
import sys

import matplotlib

matplotlib.use("Agg")
import matplotlib.pyplot as plt  # noqa: E402
import numpy as np  # noqa: E402


def load(path):
    with open(path) as f:
        r = csv.DictReader(f)
        rows = list(r)
    g = lambda k: np.array([float(x[k]) if x[k] != "" else np.nan for x in rows])  # noqa: E731
    return {k: g(k) for k in ["lat", "lon", "strain", "seis", "seis_src", "cls"]}


def main():
    out = sys.argv[1]
    items = [a.split("=", 1) for a in sys.argv[2:]]
    fig, axes = plt.subplots(len(items), 2, figsize=(14, 3.6 * len(items)), squeeze=False)
    for row, (label, path) in enumerate(items):
        d = load(path)
        n = len(d["lat"])
        size = 4e5 / n
        ax = axes[row][0]
        s = d["strain"]
        zero = s <= 0
        ax.scatter(d["lon"][zero], d["lat"][zero], s=size, c="#dddddd", marker="s", lw=0)
        cont = (d["cls"] == 0) & zero
        ax.scatter(d["lon"][cont], d["lat"][cont], s=size, c="#b9a98a", marker="s", lw=0)
        sc = ax.scatter(d["lon"][~zero], d["lat"][~zero], s=size, c=np.log10(s[~zero]),
                        cmap="magma_r", vmin=-19, vmax=-14.5, marker="s", lw=0)
        fig.colorbar(sc, ax=ax, label="log10 strain rate (1/s)")
        ax.set_title(f"{label}: sheet strain rate (tan/grey: zero)", fontsize=9)
        ax = axes[row][1]
        q = d["seis"]
        ax.scatter(d["lon"], d["lat"], s=size, c=np.where(d["cls"] == 0, "#b9a98a", "#dddddd"),
                   marker="s", lw=0)
        m = q > 0
        sc = ax.scatter(d["lon"][m], d["lat"][m], s=size, c=np.log10(q[m]), cmap="viridis_r",
                        vmin=8, vmax=14, marker="s", lw=0)
        fig.colorbar(sc, ax=ax, label="log10 moment rate (N m / yr / km²)")
        m7 = d["seis_src"] == 7
        ax.set_title(f"{label}: seismicity (#222); intraplate-dominated "
                     f"{100 * m7.mean():.1f} %", fontsize=9)
        for a in axes[row]:
            a.set_xlim(-180, 180)
            a.set_ylim(-90, 90)
            a.set_aspect("equal")
    fig.tight_layout()
    fig.savefig(out, dpi=80)


if __name__ == "__main__":
    main()
