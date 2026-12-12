# #267: partial melting of felsic crust — plan (Sebastian, 2026-12-11, option a)

Problem (`results.md` §9): in `k4d` the crust moves 12.7 Gt/yr of felsic melt into the top
layer, 90% of it from layers whose middle is hotter than 800 °C, where `melt_felsic` takes **all**
fertile felsic material at once (`m = 1`). Thick crust stays hot, mixing brings fertile material
back into the hot layers, and the same material cycles again and again: numerical churn, not
crustal growth. Depletion only acts where `m < 1`.

Decision: replace the all-at-once rule with a **temperature-dependent melt fraction of fertile
felsic crust**, ~20% at 800 °C rising to ~50% at 950 °C, combined with the existing depletion
state. Project goal: an Earth-like planet, not Earth; physics, not tuning to a target.

## The curve and its sources

Fluid-absent (dehydration) melting of crustal rocks:

- **Metapelites.** Vielzeuf & Holloway (1988, CMP 98) at 1 GPa: little melt from muscovite
  breakdown, then ~40% S-type melt within a narrow interval, 850–875 °C, when biotite breaks
  down; Patiño Douce & Johnston (1991, CMP 107) on a plagioclase-poor pelite: a very progressive
  rise, biotite surviving with melt to 975 °C; melt fraction at 850–900 °C is controlled mainly
  by the bulk composition (mica, plagioclase), pressure matters less (7–13 kbar).
- **Metagreywackes.** Vielzeuf & Montel (1994, CMP 117): extensive melting at 950 ± 30 °C
  (pelites 850 ± 20 °C) at 1 GPa; the 20% and 70% isotects are 150 K apart at 0.8 GPa.
  Greywackes give more melt than pelites at high T (more Na, plagioclase).
- **Tonalites/biotite gneisses.** Rutter & Wyllie (1988, Nature 331): ~20% melt from biotite
  melting at 825–900 °C, ~35% by 1000 °C after hornblende; Patiño Douce & Beard (1995):
  biotite gneiss ~10–25% at 850–900 °C, more by 950 °C.
- **Syntheses.** Clemens & Vielzeuf (1987, EPSL 86): muscovite dehydration yields little melt,
  biotite (and hornblende) dehydration at ≳850 °C gives the bulk of granitic magma, 20–50%
  of fertile rock by ~900–950 °C.

**Shape: linear from 20% at 800 °C to 50% at 950 °C, constant above, 0 below 800 °C.** Each
lithology melts in steps at its own reactions (muscovite-out, biotite-out), but the steps sit
at different temperatures for different rocks (pelite ~850–875, greywacke ~950, tonalite
spread over 825–1000 °C) and pressures. A layer here is the mean of a ~110 km cell and of
several kilometres of mixed lithologies, so the sum of the staggered steps is a ramp; a stepped
curve would assert one lithology. Linear is the simplest curve consistent with that, and the
two end points are the ones Sebastian set. The 20% at 800 °C is at the upper end of the
literature (at 800 °C pelites have only the muscovite melt, typically ≤10–15%; greywackes and
tonalites less); the jump from 0 to 20% at the solidus stands for the muscovite step plus the
low-temperature part of the spread. This is noted as a caveat, not changed: the literature does
not clearly contradict it for mica-rich crust, and Sebastian set the end points. Above 950 °C
the curve stays at 50% (hornblende melting would add slowly, ~35–60% by 1000 °C; the mafic
part has its own melting in foundering).

Parameters (`--set eclogite.…`):
- `felsic_solidus` = 800 °C (was 700): below it no felsic melting.
- `felsic_melting_range` = 150 K (was 100): from the solidus to the largest melt fraction.
- **new** `felsic_melt_onset` = 0.2: melt fraction at the solidus.
- **new** `felsic_melt_fraction` = 0.5: largest melt fraction (mirrors `mafic_melt_fraction`).

## What the melt fraction is a fraction of

The two end-member scale (felsic = upper-crust composition, mafic = basalt) cannot represent a
residue chemically: extracting felsic material from pure felsic rock leaves felsic rock. So a
layer of felsic fraction `f` is read as a mixture of **fertile source** (the felsic end member,
upper-crust-like rock: greywacke, pelite, granitoid) and the refractory granulite of the floor
`f_res` = 0.2 (`residual_felsic`). Per unit mass the fertile source is

`P = max(f − f_res, 0) / (1 − f_res)`.

Moving `x` of pure felsic melt up lowers `P × mass` by exactly `x` (the old `φ = f − f_res`
fell by `(1 − f_res) x`, the inconsistency noted in §9). So with `e` the melt already extracted,
`S = e + P` (per unit mass, extensive in the profile) is **the fertile source the layer had before
melting**; it is conserved by extraction and mixes additively.

- **Degree of melting already extracted** (redefines the depletion): `D = e / (e + P)`, 0 to 1,
  on the same scale as F. Basalt or granulite mixed in change neither `e` nor `P` (D unchanged);
  fresh felsic material adds to `P` and dilutes D.
- **Melt extracted** at the layer's middle temperature T: target `max(0, F(T) S − e)`, reached
  with the segregation time: `x = max(0, F(T) S − e) (1 − e^{−dt/t_seg})`, added to `e`.
  At constant T the layer converges to `e = F S` and gives nothing more; only heating (larger F)
  or new fertile material (larger S) makes it melt again. Cooling never lowers `e`.
- The melt arrives at the top layer as fertile felsic material (`e` = 0): granite can melt again
  only if it is carried back into hot crust (and heated past its own state).
- `eclogite.depletion=0` keeps no memory: `x = F(T) P (1 − e^{−dt/t_seg})` every step (drains, as
  before but limited per step by F).
- `eclogite.basal_melting=0` switches felsic and mafic basal melting off, as before.

Known limit (named, not changed): the residue of a felsic layer keeps its felsic fraction on
this scale (it only loses mass and gains `e`), so its density and radiogenic heat production
are those of felsic crust, while a real granulite residue is denser and has lost its K, U, Th.
Before, the all-at-once rule drove the residue to the floor composition. The bottom layer will
therefore stay more felsic.

## Code

- `eclogite.rs`: `EclogiteParams` (two new fields, new defaults, `set`), `felsic_melt_fraction_at`,
  `melt_felsic` rewritten as above. The second return value becomes the melt from layers at the
  largest melt fraction (T ≥ 950 °C; the diagnostic that was "fully mobile").
- `layers.rs`: `depletion_of` uses `P` (fertile source), not `φ`; `fertile_source_of` helper.
- Log: "felsic melt up X Gt/yr (Y at the largest melt fraction)"; "> 50 km: none" instead of
  0 °C when there is no such crust (and the cell count otherwise); `analyse.py` follows.
- Tests: the curve (0 below 800, 0.2 at onset, 0.35 at 875, 0.5 at ≥ 950, monotone); a hot layer
  at constant T gives up exactly F·S over many steps and then nothing; heating gives
  (F₂ − F₁) S more; cooling and re-heating to the same T gives nothing; mass and felsic mass of
  the column conserved (mafic mass too) in all of these; the switches.

## Runs

`pm`: 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 100 --cell-dump` (as `k4d`).
Compare against `k4d` and `main` with `tools/analyse.py`, `tools/metric_tests.py`,
`tools/volume_tests.py` (exact two-sided Mann–Whitney U and Wilcoxon signed-rank paired by seed,
per-seed means over 500–1000 Myr): felsic melt flux (total; k4d split into its all-at-once and
partial parts), continental volume, felsic balance, thickness statistics (> 50 km, > 60/75/80 km,
thickest column, plateau runaway), highest land and sea level, Moho temperatures, runtime.
