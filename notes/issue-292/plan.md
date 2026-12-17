# #292: collision fronts and sutures marked by the share of the cell the thrust belt covers

Follow-up of #291 (part of #230). Sebastian (2026-12-14): mark the lower-plate collision front
and the suture by the share of the cell that a thrust belt of physical width covers,
`min(1, W / spacing)`, W from the literature; check whether the collision band's whole rings
need it too; behind a switch, default on; off = main bit for bit.

## 1. The problem

After #291 the largest source of thermotectonic deficit (`Crust::orogenic`) is the lower plate's
collision front: `mark_lower_plate_fronts` (`src/tectonics/boundaries.rs`) sets the deficit to 1
(`Crust::mark_reworked`) on every continental cell of the lower plate next to a continental
collision contact, at every step the contact exists. That is one whole ring of cells, ~120 /
240 / 480 km wide at 6 / 5 / 4 subdivisions (cell spacing `R · mean_edge_angle`, measured in
§3). Sutures (`Simulation::mark_suture` in `events.rs`, used by plate sutures and terrane
accretion) do the same on both sides of the contact (`Crust::mark_orogeny`). The deforming
share of the continental crust at ≥ 10⁻¹⁶ s⁻¹ is 28 / 36 / 61 % at 6 / 5 / 4 subdivisions
(`notes/issue-230/results-fixes.md` §3), and the fronts supply 50–56 % of the applied deficit at
every resolution.


The plan was reviewed independently ([review-plan.md](review-plan.md)); this is the revised
version. The main change after the review: a second averaging rule (§2.2), because the share rule
as first proposed makes active front cells rigid at 4 and 5 subdivisions.

## 2. Change

New parameter `thrust_belt_width` (m, `--set thrust_belt_width=…`), default **W = 100 km**;
0 restores main (full marks). With `spacing = planet_radius · mesh.mean_edge_angle()` (the same
mean spacing `deformation::band_rings` and the rift rings use; per-cell spacing varies by
±10–20 % on the icosphere and is not worth a per-cell cost), the share of a front or suture cell
that the belt covers is

    f = min(1, W / spacing)      (f = 1 if W = 0)

Measured spacing (logged at the start): to be filled in from the runs (expected ~120 / 240 /
480 km, f ≈ 0.83 / 0.42 / 0.21). A ring of hexagons along a straight boundary is
(√3/2)·spacing wide, so f understates the covered share by ~13 %; that is within the
uncertainty of W and is not corrected.

- **Lower-plate fronts:** `orogenic ← max(orogenic, D(f, orogenic))` instead of 1. *(After the
  evaluation: D no longer depends on the cell's own deficit, D = D(f, 0); with the dependence the
  repeated mark ratcheted to 1, see evaluation.md.)*
- **Sutures** (both sides; plate sutures and terrane accretion, which uses the same
  `mark_suture`): the orogeny record (`Crust::orogeny = time`) stays; the deficit becomes
  `max(orogenic, D(f, orogenic))` instead of 1.
- **Collision band:** unchanged (§4).
- `D = 1` whenever f = 1, so W ≥ spacing and W = 0 both give main's rule bit for bit.

`max(…)` makes the mark idempotent: it repeats at every step while the cell is at the front, so
the same strip stays reworked instead of growing by f per step (a mixing update
`o + f(1 − o)` would ratchet to 1 within a few steps). A deficit the cell already has is taken
to lie in the strip first, so `max` is a lower bound where the rest already carries some.

### 2.1 Choice of W (literature, not tuned)

What the front mark stands for: the leading edge of the lower plate that is bent, decoupled and
sheared below the orogen, i.e. the part of the lower plate above and in front of the flat of the
basal décollement. In the Himalaya this is the Main Himalayan Thrust flat from the frontal thrust
(MFT) to the mid-crustal ramp below the front of the High Himalaya: ~100 km in Nepal (Cattin &
Avouac 2000, JGR 105; Avouac 2003, Adv. Geophys. 46), the same as the width of the locked fault
(~100 km, Ader et al. 2012, JGR 117), and about the map width of the Sub- and Lesser Himalaya
(10–25 + 60–80 km; Upreti 1999, J. Asian Earth Sci. 17; Hodges 2000, GSA Bull. 112). The High
and Tethyan Himalaya behind it are Indian crust too, but stacked above the décollement into the
orogen; in the model that stacking is the overriding plate's band, not the front.

Caveat: these belts are thin-skinned; the Indian mantle lithosphere below the Lesser Himalaya
underthrusts cold and largely intact (flexural yielding of the bent plate is the main weakening).
A full deficit (a hot mobile belt, `sheet.rs` `SHEET_OROGENIC_STRENGTH`) at the front is a proxy
that may overstate the lithospheric reworking there; this PR keeps the proxy and only fixes its
width. W = 100 km, range ~70–150 km; the issue's ~125 km was a placeholder. The code comment that
said 100–150 km is corrected.

For sutures, the same width is used on either side: the reworked lithosphere of a suture zone
(shear zones and mantle fabric along the old plate boundary, Vauchez, Tommasi & Barruol 1998,
Tectonophysics 296) is of the order of 100 km; I have no better-constrained number, so no
separate parameter. On the lower plate the suture mark mostly repeats the front's; its net
effect is the time stamp and the mark on the upper plate's contact ring.

### 2.2 How the reworked strip becomes the cell's deficit (two rules)

The deficit `orogenic` is a mass fraction of reworked lithosphere where samples mix. But in the
sheet, the viscosity is `η = B · (0.5 · s)⁶` with `s = 1 − 0.75·orogenic` (continental, normal
thickness, lid 1), rigid at ≥ 10²⁸ Pa·s·m (orogenic ≤ 0.58) and on the floor 10²⁷ at
orogenic ≥ 0.82. With the plain share f as the deficit:

| | s6 | s5 | s4 |
|---|---|---|---|
| f | 0.83 | 0.42 | 0.21 |
| η with the share rule (Pa·s·m) | 9·10²⁶ → floor | 3.2·10²⁸ **rigid** | 1.1·10²⁹ **rigid** |
| series (harmonic) mean of strip and rest, `η_strip / f` | ~floor | ~2–3·10²⁷ | ~5·10²⁷ |
| deficit with the same sheet viscosity (series rule) | 0.99 | 0.95 | 0.90 |

A weak strip and a strong rest in one cell, shortened across the belt or sheared along it,
strain in series: the cell's viscosity is the harmonic mean, which the weak strip dominates, and
a coarse cell holding a 100 km belt still deforms (at a few times the floor). The share rule
instead turns active front cells without other weakening **rigid** at 5 and 4 subdivisions:
that replaces one grid artefact by another. Main's full mark is much closer to the series
average (0.90–0.99).

So the code has two rules (`thrust_belt_series`):
- **series** (default): `D` is the deficit whose sheet strength gives the harmonic mean of the
  fresh strip and the rest of the cell (`deformation::ThrustBelt::deficit`; the floor is left
  out, so an upper bound). It changes the sheet little (0.90 at s4 is still on the floor for
  normal crust); it mostly shortens the time until the healed mark drops below the weak
  thresholds (0.90 → 0.59 in 85 Myr instead of 105 Myr) and lowers the elastic-thickness proxy
  of `weak_zones` slightly.
- **share** (`--set thrust_belt_series=0`): Sebastian's proposal, `D = f`.

Neither rule fixes what the review points out as the deeper problem: the measured quantity, the
area of cells at ≥ 10⁻¹⁶ s⁻¹, is itself grid-dependent (a cell that holds a 100 km belt strains
over its whole width at the cell-mean rate). A resolution-robust measure is added (§6): the
strain-rate-weighted area Σ A·ε̇ of the continental crust, which for a localised belt is about
the velocity jump times its length, independent of the cell size.

A scalar deficit cannot tell a localised strip from a dispersed mixture; treating that properly
(anisotropy or a sub-cell belt state) belongs to the strength law (#214), not here.

The default is the series rule, stated now: the share rule is run to show its effect, and I
expect it to lower the area metric mainly through rigid front cells (measured, §6). If the runs
showed that the share rule does not stiffen the fronts, the default would be revisited.

## 3. Implementation

- `TectonicParams::thrust_belt_width` (default 100e3) and `thrust_belt_series` (default on),
  with doc and citations; `--set` names alike.
- `deformation::thrust_belt_share(width, spacing)` and `deformation::ThrustBelt { share,
  series, exponent }` with `deficit(orogenic)` (powf through `math`, web-safe).
- `Crust::mark_reworked(deficit)` = `max`, 1 at a deficit ≥ 1; `Crust::mark_orogeny_share`;
  `mark_orogeny` unchanged (share 1, the legacy band rule).
- `mark_lower_plate_fronts` and `mark_suture` take the belt.
- The mesh spacing is logged at the start.
- Tests: the share; both rules (series value at f = 0.21 ≈ 0.901 and its viscosity is the
  harmonic mean; monotone; 1 at f = 1); the front marking (share, idempotent, larger deficit
  kept, full mark at f = 1, contact cell untouched); the suture (time stamp, share, and full
  marks without a width).
- Bit-for-bit: `thrust_belt_width=0` against main's binary (state hash at 100 Myr, s6 and s4).

## 4. The collision band

The band covers rings 0..=`band_rings` (ring 0 = the contact cell) with the taper
`1 − ring/(rings+1)`; `band_rings = round(500 km / spacing)` = 4 / 2 / 1 at s6 / s5 / s4. Its
taper-weighted depth is `(band_rings + 2)/2 · spacing` ≈ 360 / 480 / 720 km: the band's
**width** is grid-set by a factor 2 between s6 and s4, mostly through the whole contact ring
and the minimum of one ring. Its **deficit** is the thickening strain since #291, and
Σ area·Δh/h = stacked volume / h is nearly invariant by construction, so the deficit-area per
100 Myr cannot reveal the width effect. The band is not changed here; the analytic statement
above goes into the results, and the band's deficit per 100 Myr is still reported from the
diagnostic. Fixing the band's ring geometry (e.g. a fractional outer ring) would be a follow-up
issue if Sebastian wants it.

Related, opposite in sign and out of scope: the sheet adds deficit only at ≥ 10⁻¹⁵ s⁻¹ in the
cell average, so a sub-grid belt is diluted below the rate at coarse cells.

## 5. Runs

Barren default start, 1000 Myr, `--snapshot-interval 100 --cell-dump`, paired seeds:

| set | subdivisions | seeds | variants |
|---|---|---|---|
| A | 6 | 0–15 | off (`thrust_belt_width=0`), series (default), share |
| B | 5 | 0–7 | off, series, share |
| C | 4 | 0–7 | off, series, share |

No W sensitivity run: under the share rule W = 150 km gives f = 0.31 at s4 (still rigid) and
0.62 at s5 (just below the rigid threshold, 7·10²⁷), and under the series rule the deficit stays above
the floor threshold for any W ≥ ~40 km at s4; this is stated analytically.

All variants run from one commit carrying a diagnostic (log only, state unchanged; reverted
before the PR): the deficit added per source (#230's diagnostic, 9ad8afa, adapted to log the
actual increase of the deficit), plus per 100 Myr the front-ring samples marked and how many of
them are rigid in the sheet (viscosity ≥ `rigid_viscosity`) and deforming at ≥ 10⁻¹⁶ s⁻¹ at the
time of marking. "off" on that commit reproduces main (state hash checked against main's binary).

Analysis with `notes/issue-292/fixes.py` (#230's script extended), means over 200–1000 Myr per
seed, then over seeds; paired differences with a two-sided sign-flip permutation test (exact).

## 6. Pre-stated success criteria and limits

**Primaries** (Holm over the three, α = 0.05), each for the series rule (the default) against
off: the change in the continental crust deforming at ≥ 10⁻¹⁶ s⁻¹ at 6, 5 and 4 subdivisions.
Expected: no significant change at 6, small decreases at most at 5 and 4 (the sheet sees
nearly the same viscosities). The share rule is reported with the same tests as a secondary
family (its own Holm over three).

**Mechanism checks:**
- rigid share of the front-ring samples at the time of marking, share and series vs off
  (expected: jumps at s5/s4 under the share rule, ~unchanged under the series rule);
- the resolution-robust Σ A·ε̇ of the continental crust (m²/s), and the area metric, both per
  variant and resolution: if the share rule lowers the area metric but not Σ A·ε̇, or lowers both
  only where front cells turn rigid, that is the rigid-front artefact, not physics;
- deficit per source per 100 Myr (fronts, sutures, band, sheet);
- collision convergence partitioning (rigid vs taken up by the sheet, from the log), collision
  length, sutures and terranes per 100 Myr.

**Resolution spread** (Sebastian's goal): the s4 − s6 spread of the area metric for each variant,
with the change against off as the difference of the per-seed (on − off) means at s4 and s6 and a
bootstrap 95 % interval (seeds are not paired across resolutions). Descriptive; the answer to the
issue is how much each rule closes it and through what mechanism.

**Stability limits** (on − off, per resolution; a breach is reported as a side effect, and a
breach at two resolutions in the same direction counts as real):

| metric | limit |
|---|---|
| T_p | ± 10 °C |
| mean plate speed, RMS speed | ± 0.3 cm/yr |
| continental area | ± 2 points of the surface |
| crust > 50 km | + 5 points of the continental crust |
| flooded continental crust | ± 5 points |
| runaways | worst snapshot per seed (c16_max) not above off's worst + 10 points |
| exits | all runs exit 0 (any failure is investigated: #279/#280 signatures) |

Secondaries (no correction): surface ≥ 10⁻¹⁶; deforming continent with deficit ≥ 0.59 and the
continental crust with deficit ≥ 0.59 / ≥ 0.9 — under the share rule these fall **by
construction** at s5/s4 (the front mark cannot reach 0.59), and so do the split statistics'
"boundary on orogenic belts" counts at s4 (f < `WEAK_BELT_THRESHOLD` 0.25), a statistics effect.

## 7. Evaluation

An independent subagent re-derives the key numbers from the raw run outputs, checks the code
change and the tests for bugs, and writes `evaluation.md`; then `results.md`.
