#!/usr/bin/env python3
"""#230 Q3: does the sheet's strain integrate to net thickening/thinning? Samples tracked >= 100 Myr
with integrated strain (int eps dt) >= 0.02, by crust and zone; and the weak share of the
1e-17..1e-16 band. Usage: net.py RUNDIR (uses strain.py's loaders)."""
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(__file__))
import strain as S  # noqa: E402

T_MIN = S.T_MIN
for rundir in sys.argv[1:]:
    meshes = {}
    acc = {k: [] for k in ["cls", "zone", "d_time", "d_dil", "d_absdil", "d_strain", "strain",
                           "visc", "thick"]}
    for seed_dir, t, f, mesh_path in S.find_dumps(rundir):
        if t < T_MIN:
            continue
        if mesh_path not in meshes:
            meshes[mesh_path] = S.load_mesh(mesh_path)
        xyz, nb, spacing = meshes[mesh_path]
        d = S.load_cells(f)
        dist = S.boundary_distance(d["plate"], nb) * spacing
        acc["zone"].append(np.where(dist <= 300, 0, np.where(dist <= 600, 1, 2)))
        acc["cls"].append(S.crust_class(d))
        for k in ["d_time", "d_dil", "d_absdil", "d_strain", "strain", "visc", "thick"]:
            acc[k].append(d[k])
    P = {k: np.concatenate(v) for k, v in acc.items()}
    print(f"\n## {rundir}")
    band = (P["strain"] >= 1e-17) & (P["strain"] < 1e-16)
    print(f"1e-17..1e-16 band: {100*band.mean():.1f}% of surface, weak (visc<1e28) "
          f"{100*np.mean(P['visc'][band] < 1e28):.0f}%; >=1e-16 weak "
          f"{100*np.mean(P['visc'][P['strain'] >= 1e-16] < 1e28):.0f}%")
    tracked = P["d_time"] >= 100
    print("group: share of tracked samples with int eps >= 0.02; among them p50 of int eps, "
          "|net areal strain|, coherence |net|/gross, share thickened (net < 0), "
          "share with |net| >= 0.1")
    for name, m0 in [("continental all", P["cls"] == "continental"),
                     ("continental interior", (P["cls"] == "continental") & (P["zone"] == 2)),
                     ("continental boundary", (P["cls"] == "continental") & (P["zone"] == 0)),
                     ("oceanic", (P["cls"] == "young ocean") | (P["cls"] == "old ocean"))]:
        m = m0 & tracked
        st = m & (P["d_strain"] >= 0.02)
        if st.sum() == 0:
            print(f"  {name:22s} none")
            continue
        net = P["d_dil"][st]
        coh = np.abs(net) / np.maximum(P["d_absdil"][st], 1e-30)
        print(f"  {name:22s} {100*st.sum()/max(m.sum(),1):5.1f}%  int eps {np.median(P['d_strain'][st]):.3f}"
              f"  |net| {np.median(np.abs(net)):.3f}  coher {np.median(coh):.2f}"
              f"  thickened {100*np.mean(net < 0):.0f}%  |net|>=0.1 {100*np.mean(np.abs(net) >= 0.1):.0f}%"
              f"  (track p50 {np.median(P['d_time'][st]):.0f} Myr)")
