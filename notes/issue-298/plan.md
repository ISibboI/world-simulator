# #298: continental lower crust runs hot — plan

Frame: an Earth-like planet, not Earth; ~110 km cells (#64); barren planet; Korenaga's direction
for the mantle and plates; physics over tuning.

## 1. Re-measure on main f457382 (done)

Baseline: 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 100 --cell-dump`, registered
in `~/baselines/INDEX.tsv` (`/home/agent/baselines/runs/f457382-main-8x1000`). Tool:
`tools/moho298.py` (per-seed means over the dumps 500–1000 Myr, then mean ± SD over seeds; cells
weighted by area). Full table: `main-f457382.txt`. It also recomputes the *steady* Moho
temperature of `eclogite::moho_temperature` per cell from the dump; in stable cells, where the
lag does not matter, it matches the dumped Moho (658 against 659 °C), so the decomposition is right.

"Active" = orogenic ≥ 0.1, rifted ≥ 0.1, an orogeny in the last 200 Myr, or strength age
< 200 Myr; the rest is "stable".

| 500–1000 Myr (3.5–3.0 Ga) | all | stable (30%) | active (70%) | < 30 km (19%) | 30–40 (56%) | 40–50 (22%) | 50–60 (3.5%) |
|---|---|---|---|---|---|---|---|
| Moho, °C (dumped, lagged) | **830** | **659** | 898 | 569 | 798 | 1048 | 1196 |
| steady Moho, °C | 840 | 658 | 912 | 551 | 795 | 1082 | 1451 |
| basal term `scale·q_b·h/k`, K | 506 | 470 | 520 | 343 | 501 | 610 | 741 |
| half-space term of the strength age, K | 515 | 222 | 635 | 378 | 440 | 722 | 1027 |
| share where the half-space term wins | 45% | 0% | 63% | 46% | 33% | 64% | 87% |
| radiogenic term, K | 219 | 178 | 236 | 98 | 204 | 308 | 476 |
| Moho > 800 °C | 47% | 7% | 64% | 14% | 35% | 98% | 99% |
| lower crust (lowest 38.7%) above 650 / 800 °C | 48 / 26% | 17 / 1% | 61 / 36% | | | 86 / 56% | 98 / 82% |
| surface heat flow, mW/m² | 82 | 78 | 84 | | | | |
| crustal heat production: top / bottom layer / bulk, µW/m³ | 1.67 / 0.62 / 1.05 | | | | | | |

(The log's mass-weighted Moho is higher, ~870 °C, because thick columns weigh more.)

**Judgement.** Stable continental crust is plausible: 659 °C at 33 km, with heat production
~1.1 µW/m³ (2–3× today's, as it should be at 3.0–3.5 Ga) and 78 mW/m² surface heat flow. But
70% of the continental area counts as active, and there the Moho averages ~900 °C, ~1050 °C under
40–50 km crust and ~1200 °C (steady value: up to T_p) under > 50 km; a quarter of all lower
crust is above the fluid-absent solidus. That is not "hot only where crust is thick or active
as in real orogens": it is most of the continental area, and the steady state of thick crust
reaches the mantle temperature.

## 2. Cause

Not the heat production per layer (#281/#282): it is stratified as expected (top 1.67, bottom
0.62 µW/m³; the bottom is close to the mafic 0.2 × 3 µW/m³ of the epoch) and the radiogenic term
is only 180–310 K for normal thicknesses. Not conductivity or the lag (the lag *lowers* thick
crust's Moho, 1196 against a steady 1451 °C). The two causes are in the geotherm of
`moho_temperature`:

1. **The half-space term of the strength age.** `T_s + (T_p − T_s) erf(h / 2√(κt))` with `t` =
   `Crust::strength_age` is the geotherm of a column that was at T_p up to the surface `t` ago
   (a ridge). The strength age of continental crust is reset by plume heads (to 25 Myr),
   stretching (creep) and young `birth`, so for continents it stands for a thinned *mantle*
   lithosphere, not for crust that was at mantle temperature. For 37 km crust at 25 Myr it gives
   +1015 K before the radiogenic heat; 45% of continental cells take this branch. And the
   radiogenic heat is then added on top, although the half-space solution already fixes the
   temperature at depth.
2. **A fixed basal heat flow.** `q_b` = 30 mW/m² × `scale` enters the crust whatever the crust's
   own heat: thick, radiogenic crust then has a steady Moho of 1450–1570 °C (capped at T_p). On a
   real lithosphere the temperature at its base is fixed (the adiabat), so a hotter crust takes
   less heat from the mantle (q_m = k_m (T_L − T_Moho)/(L − h)) — the classic reason why
   cratons, whose crust is radiogenic, have Moho heat flows of only 12–18 mW/m² (Jaupart &
   Mareschal 2003, *mem.*). The model's continental mantle heat loss (`thermal.rs`, the same
   `scale · q_b`) and its Moho thereby also disagree: reheated crust has a ~1200 °C Moho but
   loses no more heat than stable crust.

## 3. Fix: a lithospheric geotherm for continental crust (switch `eclogite.lithospheric_geotherm`, default on)

For continental-origin crust (`Crust::is_continental_origin`; oceanic and transitional crust
keep main's geotherm, for which the half-space of the ridge age is right), the steady Moho comes
from a two-layer conductive lithosphere: crust `h` thick (k = 2.5, its radiogenic heat as now,
`R = ∫A z dz`) over a mantle lid down to the base of the lithosphere at the depth `L` and the
temperature `T_L`:

- `T_L = T_s + (1330 − T_s) · scale`: the base temperature of the plate model
  (`weak_zones::LITHOSPHERE_BASE_TEMPERATURE`, 1330 °C at the reference mantle), scaled with the
  mantle excess like the basal heat flow is now.
- `L = max(h, L_keel · √(min(t, 100 Myr) / 100 Myr))`: `L_keel` = the steady continental
  lithosphere of `weak_zones` (plate thickness 110 km, cratonic 250 km on a full keel, linear in
  `craton`; the orogenic deficit is *not* used, a choice: it is a proxy of reworking as much as
  of heat, and belts get their heat from their thickness), thinned while the strength age `t`
  is young by `weak_zones::thermal_strength`, the same law the plume and breakup code use for
  thinned lithosphere (review: an absolute 2.33√(κt) would thin a 250 km keel to 65 km after a
  plume and contradict the model's own definition). This keeps the reheating physics but puts
  it where it belongs, at the base of the lithosphere.
- `q_m = max(0, T_L − T_s − R/k) / (h/k + (L − h)/k_m)`, k_m = 3.0 W/(m K) (lithospheric mantle,
  *mem.*); Moho `T = T_s + q_m h/k + R/k`, at most T_p, then the lag as now.
- **Check, not a fit:** at the reference mantle (1350 °C), 35 km of crust with today's 0.9 µW/m³
  and fertile 110 km lithosphere this gives q_m ≈ 30.9 mW/m², the 30 mW/m² of
  `continental_basal_heat_flow` that main uses; a full keel gives ~14 mW/m² (cratons 12–18).
- **Energy consistency:** with the switch the mantle's heat loss through continental lithosphere
  (`thermal.rs`, `cell_heat_flow`'s continental term `(1 − weight) · scale · q_b`) uses the same
  q_m of the column, so the surface heat flow and the mantle budget agree with the Moho. One shared
  function in `eclogite.rs` computes q_m and the Moho for both.
- Off (`eclogite.lithospheric_geotherm=0`): main bit for bit (state hash at 0 and 100 Myr).

**Static prototype** (`tools/proto298.py` on main's dumps, no feedback; `proto-f457382.txt`,
revised thinning law): continental steady Moho 840 → 694 °C (stable 661 → 513, 40–50 km 1083 →
907, > 50 km 1453 → 1209 °C), cells with Moho > 800 °C 46% → 28%, continental mantle heat flow
35 → 33 mW/m² (the mantle's budget changes by ~−0.4 TW). With the first thinning law and k_m 2.5 /
3.5: 646 / 737 °C for all continents.

Thick (> 50 km) and active crust stays hot (~1100–1200 °C steady): with 2–3× today's heat
production that is the physics (Archean thick crust could not stay cool; England & Thompson
1984), and the lag and melting buffer it. Lower-crust flow is out of scope.

## 4. Tests

- `moho_temperature` with the switch: reference column → q_m ≈ 30.9 mW/m², keel → ~14; thicker
  crust → lower q_m; young strength age → hotter Moho, at most main's half-space value, and more mantle heat flow; never
  above T_p; R/k > T_L − T_s → q_m = 0; oceanic crust unchanged.
- Off switch: identical to main's function (unit) and state hash (run).
- Heat flow: continental surface heat flow uses the same q_m as the Moho.

## 5. Runs

- Switch-off hash check: seed 0, 100 Myr, local (`cores run 1`), against main.
- Arm **geo** (switch on): 8 seeds × 1000 Myr, same args as the baseline → 8 runs. Against the
  registered main baseline (8 runs, already done). 16 seeds only if a primary metric is
  inconclusive. No variants unless the conclusion depends on them. Total ≤ 16 + 1 check.
- Primary: continental Moho (log, mass-weighted) and the share of lower crust above 800 °C
  (dumps); Holm over the two. Secondary (descriptive): Moho by thickness and stability, surface
  and mantle heat flow, T_p, felsic melt, foundering, thickness, plates, flooding, sea level,
  lower-crust felsic. Tools: `tools/moho298.py`, `notes/issue-277/tools/metrics277.py`.

## 6. Review (`review-plan.md` summary) and changes

An independent review confirmed the diagnosis, the formula and the reference check (30.9, keel
14.1 mW/m²). Changes made:
- **must-fix, done:** the thinning law of L is `weak_zones::thermal_strength` of the strength
  age (above), not an absolute boundary-layer depth.
- **must-fix, done:** the off branch of `cell_heat_flow` keeps main's operation order
  `(1 − w) · scale · q_b` (bit for bit).
- **must-fix, kept:** `cell_heat_flow` uses `eclogite_heat_params()` (the step's heat), built once
  per call; a test checks that the Moho and the heat flow use the same q_m.
- Transitional columns: a continental-origin column uses q_m for its Moho and `(1 − w) q_m`
  plus the oceanic part for its heat flow (as main blends `q_b`); documented. Rare.
- `founder`'s delamination melting uses its own lid base (`melting.lithosphere_base`); not
  aligned with the geotherm's L: out of scope, noted.
- q_m clamped at 0 when the crust's heat exceeds the base temperature: documented, rare.
- Dump class `cls 0` is `is_continental_origin`, the population the switch treats.

**Guardrails (would reject or send back the change):** T_p at 1000 Myr shifted by more than
~±25 K; continental crust mass or area changed by more than ~10%; foundering or felsic melt
collapsing to < 1/3 of main's without a physical reason; any conservation or determinism test
failing. The two primary metrics are nearly the same test (the lower-crust share follows from
the Moho with a linear geotherm), so Holm is conservative here.
