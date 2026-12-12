# #216: results

**Runs.** Barren default start, 8 seeds × 1000 Myr, `--snapshot-interval 100 --cell-dump`,
`RUST_LOG=info,split_boundary=debug,world_simulator::tectonics::breakup=debug`, GitHub runners,
commit ec896ea (the later commit only fixes a test's size assertion and docs).

| label | what |
|---|---|
| **off** | `--set pervasive_melt_strength=1` = #214 as shipped. **Bit-identical to #214's `runs-b`** (state hashes of all 8 seeds, every snapshot). |
| **216** | the new default: pervasive head melt, 0.3 at full pervasion, τ = 3 Myr |
| **bound** | `pervasive_melt_strength=0.05`, `head_melt_time=10`: an upper bound (strongest olivine weakening, 3× longer pulse), not a candidate |
| main | #214's `runs-main2` (main + #144 diagnostic), for orientation |

Scripts: [splits.py](splits.py) (now reads `melt=b/p`), [cells.py](cells.py) (counts melt-weakened
cells), [logs.py](logs.py). Means over seeds; 200–1k = mean of the 200/300/500/700/1000 Myr snapshots.

## The mechanism in numbers

- **Melt-weakened area:** 0.46 % of the planet at a random snapshot (0.11 % weakened by more than
  0.1 of strength); bound 0.66 % (0.44 %). As estimated in the plan: ~0.5 heads are in their
  pulse at any time, each ~3 × 10⁶ km² with a taper.
- **Effect on the plates: almost none.** Compared with **off**, **6 of 8 seeds are bit-identical
  for the whole 1000 Myr** — the melt never changed a breakup, split or initiation there. Seed 1
  diverges at 13 Myr, because a subduction-initiation split's minimum cut took a different path
  through a melt-weakened head (27 boundary cells inside the melt zone); seed 6 at 521 Myr, where
  an initiation split's cut moved by ~2 cells next to a head whose melt weakened the cells by
  less than 5 % (the diagnostic logs `melt=0/0`) — a tie broken by the melt, i.e. chaos. No stress breakup (opening, sliding or closing) was ever decided by the
  melt in a seed before it had diverged for another reason.
- **bound:** diverges in 6 of 8 seeds (at 13–850 Myr), always first through an initiation split;
  its seed 1 is bit-identical to 216's seed 1; 13 of its 233 initiation splits after 200 Myr cross melt (216: 3 of 239), but no stress breakup.

Why so little: the melt pulse lasts ~6 Myr per head, one head is born every 15 Myr, and a
breakup needs a whole plate-wide section to be overloaded at that moment; a 2000 km weak patch
lowers such a section's strength by ~10–30 % at most, and the plates that are close to breaking
are broken by their own weakest sections (ridge flanks, belts) anyway. The splits that "cross
melt" in the seeds that stayed identical (216: 9 of its 16) are coincidences: they happen
identically without melt.

## Where new plate boundaries form (splits.py)

| | splits 0–100 / 200–1000 Myr | opening breakups 200–1000 | other breakups | initiation | plume rifts (0–1000, 8 seeds) | splits crossing melt (any cause) |
|---|---|---|---|---|---|---|
| off (=#214) | 79 / 401 | 96 | 40 | 235 | 5 | – |
| 216 | 80 / 440 | 124 | 45 | 239 | 6 | 16 (causal: 1; 9 in identical seeds) |
| bound | 80 / 475 | 150 | 44 | 233 | 5 | 30 |

The higher breakup counts of 216 and bound come entirely from the diverged seeds (216: seeds 1
and 6), whose trajectories differ chaotically after the first changed split; the extra breakups
do not cross melt zones (opening breakups through melt after 200 Myr: 1 and 0). Plume rifts stay
at ~0.07 per 100 Myr per seed. Share of the new boundary (all causes, 200–1000 Myr) on sea floor
younger than 100 Myr / on continental belts (`c_orog` + `c_thick`): off 35 % / 22 %, 216 34 % /
25 %, bound 33 % / 32 % — the belt share of bound comes from its diverged, collision-rich seeds.

## Plates, continents, planet (logs.py), 200–1000 Myr

| | main | off (=#214) | 216 | bound |
|---|---|---|---|---|
| plates | 19.0 | 20.8 | 21.7 | 22.0 |
| largest plate, mean; max | 30.1 %; 49 % | 27.5 %; 56 % | 26.3 %; 56 % | 24.1 %; 45 % |
| largest continental mass (dispersal) | 94 % | 90 % | 90 % | 90 % |
| continental crust masses | 24.8 | 24.9 | 24.6 | 24.0 |
| collisions | 27 400 km | 33 100 km | 38 800 km | 43 500 km |
| collision stacking | 25 Gt/yr | 28 Gt/yr | 38 Gt/yr | 41 Gt/yr |
| crust > 50 km | 3.4 % | 3.9 % | 6.3 % | 7.0 % |
| land | 20.5 % | 22.0 % | 22.4 % | 22.3 % |
| sea level | 879 m | 863 m | 844 m | 844 m |
| felsic mass | 1.735e10 Gt | 1.746e10 | 1.744e10 | 1.748e10 |
| temperature | 18.7 °C | 18.0 °C | 17.8 °C | 18.0 °C |
| pCO₂ | 0.55 bar | 0.53 bar | 0.54 bar | 0.55 bar |
| carbon closure residual | 5.5e-14 | 4.8e-14 | 5.0e-14 | 5.2e-14 |
| runtime per seed (GitHub) | 1133 s | 1342 s | 1162 s | 1369 s |

- **Every difference between off and 216 is two seeds.** Seeds 0, 2, 3, 4, 5, 7 are identical. In
  216 seed 1 a plateau grows from 700 Myr on (crust > 50 km 25 %, mean land 2.3–3.0 km at
  800–1000 Myr, collisions 71 000 km) and seed 6 keeps its 600 Myr plateau longer (18 %). That
  makes the 216 means of collisions, stacking and thick crust higher; it is one changed
  trajectory each (a different initiation split early on), not a direct melt effect.
- **216 seed 1 is not plausible for an Earth-like planet:** by 800–1000 Myr 50–67 % of its
  continental crust is thicker than 50 km, still growing, with ~2.8 km mean land elevation —
  a plateau runaway like the rejected unified-sheet variant of #214 (not a grid effect). It
  starts long after the only melt-caused change (13 Myr) and comes from the trajectory.
- **The base (#214) itself has such plateau episodes:** off seed 0 reaches a mean land of 2.4 km
  at 300 Myr and seed 6 1.9 km at 400 Myr (main: ≤ 1.5 km); they collapse over ~400 Myr. The
  diverged seeds of 216 and bound land in the same regime more often (bound seeds 3, 4: crust
  > 50 km 9 % vs 0.4–1 %). In bound's 6 diverged seeds, collisions and thick crust rise in 4 (paired t ≈ 2):
  borderline, not clearly chance; it points at
  a sensitivity of the #214 base to perturbations (thick crust and collisions), worth a look on
  #214 rather than here.
- Largest plate and dispersal: no significant change (26.3 vs 27.5 %, per-seed s.e. ~2.4; the
  largest continental mass stays at 90 %). **Supercontinent dispersal is not improved.**
- Climate, sea level, felsic balance, carbon closure: unchanged within the spread.
- Runtime: the simulation does the same work (identical seeds); the differences are GitHub runner
  speed (off and #214's `runs-b` are bit-identical but took 1342 vs 1159 s). The melt term costs
  one dot product per plume head per cell in the breakup analysis.

## Weak-zone composition (cells.py)

Unchanged against #214 within rounding (identical seeds dominate): young ocean ~53–55 % of the
weak lithosphere, continental belts ~30 %, plume-reset cells 5–20 %. The melt term adds 0.5 %
of the planet, mostly old ocean and fertile continent inside a head.

## Conclusion

Melt weakening of sliding and closing is now in the model, with the physics of the issue:
interconnected melt (~7 %) cuts the strength in every mode (factor 0.3, Rosenberg & Handy
2005), opening still gains the dyking factor (0.1), only plume heads pervade the lithosphere,
for a ~6 Myr pulse around their arrival, and not below keels thicker than the melting depth.
**Its effect on the planet is negligible**: 6 of 8 seeds are bit-identical over 1000 Myr, and
even the upper bound (0.05, 10 Myr) does not change the largest plate, dispersal or plume
rifting beyond noise. Pervasive melt is too short-lived and too local to decide where plates
break. Plume rifts and supercontinent dispersal need something else (#215, the stresses that
load the plates, or lasting weakening such as metasomatism; the thermal reset is already there).

## Grid effects

- A head (~1000 km radius) spans ~9 cells in radius, so its taper is resolved; a pulse of 6 Myr
  is 6 steps.
- Melt bodies freezing within ~1 Myr while the plate moves < ½ cell is why no carried melt
  state is needed: at 110 km and 1 Myr a carried state would differ by at most one cell.
- Minimum cuts can reroute through a melt zone by one or two cells; that is how the two causal
  changes happened, and why they are initiation splits (cell-wise minimum cuts) rather than
  breakups (plate-wide sections).

Independent evaluation: [review-results.md](review-results.md) (confirms the identity checks,
the code and the conclusion; its corrections — seed 6's divergence at 521 Myr, the split counts,
the plateau in 216 seed 1 — are applied above).
