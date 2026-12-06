# #208 plan: an epoch-dependent planet

> **Decision (Sebastian on #239, 2026-12-01): the continental crust starts at ~40% at every
> epoch (Korenaga), not on Dhuime's ramp (8% at epoch 0).** Reason: Korenaga's net crust volume
> (>80% of today's by the early Archean, near-steady after) fits the model, whose crust volume
> stays near-steady; zircon-based growth curves are biased by preservation. The larger early
> ocean (1.5× at epoch 0) stays: Korenaga et al. pair the full crust with it, and it leaves the
> young continents largely submerged. **Throughput** (crust production and recycling rates
> scaling with mantle temperature) and **composition** (TTG, more mafic early crust) come later,
> in phase 3. §1 below is the first version's reasoning, kept as a record; results of both
> versions: [results.md](results.md) (current), [results-v1-dhuime.md](results-v1-dhuime.md).

Issue: <https://github.com/ISibboI/world-simulator/issues/208> (`complexity: high`). Sebastian
said "enqueue". Stacked on #238 (`agent/issue-232`: φ = 1, no ramp-up), itself on #237 → #236.

Project goal: an Earth-like planet, not Earth. Physical plausibility, conservation and plausible
ranges; Earth's history only orients the values. Coarse-grid artefacts (~110 km cells) are
accepted (#64). Focus: the barren default (epoch 0, 4.0 Ga). Modern at epoch 4 is a regression
check.

## The split (#209, Sebastian 2026-11-27)

| kind | quantity | in this issue |
|---|---|---|
| time-dependent **input** | Sun (done, #149/#150) | — |
| time-dependent **input** | day length (tidal braking) | phase 2 |
| time-dependent **input** | radiogenic heat production | phase 3 |
| **simulated state**, epoch sets only the start | continental crust | phase 1 (start) |
| **simulated state**, epoch sets only the start | carbon reservoirs (exogenic CO₂, altered crust, cover carbonate) | phase 1 (start) |
| **simulated state**, epoch sets only the start | ocean volume | phase 1 (start); its evolution is #235 |
| **simulated state**, epoch sets only the start | mantle temperature | phase 3 (state and start) |

## Phases

| phase | content | effort | risk | depends on |
|---|---|---|---|---|
| **1 (this PR)** | initial state by epoch: ocean volume (continental crust 40% at every epoch, decided); CO₂, altered crust and cover carbonate documented (unchanged) | small–medium | medium: an 8%-continent planet is a different planet; the generator and #213's steady start were set up at 40% | — |
| 2 | day length as an input (tidal braking), and its entry into the climate (heat-transport diffusivity, Hadley/ITCZ width, wind belts) | medium | medium: retunes the climate's meridional transport; needs a scaling law, not a GCM | — (independent of 1 and 3) |
| 3 | radiogenic heat (input, U/Th/K decay) + mantle temperature (state, parameterised thermal evolution with a Urey ratio). Mantle T drives ridge melt (oceanic crust thickness, ridge depth → freeboard), plate speed/viscosity, arc crust production, lithosphere strength, degassing per melt. Per Sebastian (#239): crust **throughput** (production and recycling rates scaling with mantle temperature, fast early recycling at a near-steady volume) and **composition** (TTG, more mafic early crust). Revisit the 1.5× start ocean with the hotter mantle's ridge depth and continental buoyancy | large | high (`complexity: high`): touches the tectonics' calibrated rates; the model's own steady state moves | 1 (initial values); couples to #235 (mantle carbon/water) and #229 (plume CO₂ from magma flux) |
| 3 status | **core done** (PR from `agent/issue-208-phase3`): radiogenic heat, T_p (1550 °C start), hot ridge crust, relative classification, eclogite and degassing feeds; [phase3/plan.md](phase3/plan.md), [phase3/results.md](phase3/results.md). Step 2 (plate speed, viscosity, strength, throughput) and composition (on #263) are follow-ups | | | |
| 4 | ocean volume over time (regassing/outgassing) | — | — | **#235** (mantle water), with phase 3's mantle temperature. Not duplicated here: phase 1 gives only its start value |

Phase 2 before 3: it is independent, medium-sized, and gives a visible change; phase 3 is the
big one and benefits from #235's mantle reservoirs being designed at the same time.

Other follow-ups found while planning (not in phase 1):
- **Initial cover by epoch** (thickness and carbonate share). The barren cover's 3% carbonate
  stays at every epoch (#200's decision; the model builds its own ~17% within ~300 Myr).
- **Initial cover thickness by epoch.** The abiotic cover is 3 km on 60% of the continents
  (Phanerozoic platforms, Ronov 1982). A 4.0 Ga planet had little time to build platforms. A
  thinner start cover would be consistent, but it is a separate change with its own runs.
- **Net continental growth in the model.** The baseline loses ~0–15% of its continental area
  in 1000 Myr (40% → 25–39%), while Earth's growth curves need net growth of ~3 km³/yr before
  3 Ga. Whether arcs make enough new continental crust is a tectonics question; phase 3's hotter
  mantle (more melt) is the physical lever. Phase 1 only measures it.

## Phase 1: initial state by epoch

All values below are functions of the epoch `e` (Gyr after 4.0 Ga). Each is a plain
piecewise-linear function (no transcendental math, so `--web-math` is unaffected). At `e = 4`
(today) every value equals today's default exactly, so `--epoch 4` runs (modern regression) keep
their state hashes bit for bit. Values for future epochs (`e > 4`) stay at today's.

### 1. Continental fraction (first version, superseded by the decision above)

Growth curves give the fraction of today's continental volume at time t. The literature spans
~0% (Hurley & Rand 1969; Veizer & Jansen 1979) to ~100% at 4 Ga (Armstrong 1981; Korenaga
2018; Guo & Korenaga 2020). The zircon/Hf-based middle: **Dhuime et al. (2012, Science 335)**:
~65% of today's volume at 3.0 Ga, net growth 2.9–3.4 km³/yr over 4–3 Ga and 0.6–0.9 km³/yr
after 3 Ga. With today's ~7.2×10⁹ km³ (Cogley 1984), 3.15 km³/yr × 1 Gyr = 44% → ~21% at 4.0
Ga; 0.75 km³/yr × 3 Gyr = 31% → 65 + 31 ≈ 96–100% today. So:

`V(e) = 0.20 + 0.45 e` for `e ≤ 1`, `0.65 + 0.35 (e − 1)/3` for `1 < e ≤ 4`, `1` after.

The model's continental fraction is an area; with the same thickness profile the area scales
with the volume: **`continental_fraction = 0.4 V(e)`**: 8% at epoch 0, 17% at 0.5, 26% at 1,
31% at 2, 40% at 4. (Archean continents may have been thinner or thicker; same thickness is the
neutral choice.) `--continental-fraction` still overrides it. The CLI option becomes optional
(no default; empty = the epoch's).

### 2. Ocean volume (start value only)

With today's 1.335×10¹⁸ m³ and 8% continents, the generator's planet has its continents
entirely above water (0% flooded, freeboard 1460 m, mean land 1460 m; measured, `--duration 0`).
The same water spreads over 92% of the surface instead of 60%, so the sea stands ~1 km lower
against the continents. That contradicts the evidence for largely submerged Archean continents
(Flament et al. 2008; Bindeman et al. 2018), and the physics says why: the young ocean was
probably larger.

- A hotter mantle stores less water: nominally anhydrous minerals hold less H₂O at higher
  potential temperature (**Dong et al. 2021**, AGU Adv. 2: storage capacity 2.3 ocean masses
  today vs 0.7 for a mantle 300 K hotter; a larger early ocean if today's mantle holds more than
  0.3–0.8 ocean masses).
- **Korenaga et al. (2017**, Phil. Trans. A 375) infer net regassing of 3–4.5×10¹⁴ g/yr since
  the early Proterozoic from freeboard; Kurokawa et al. (2018) get initial oceans 2–3× today's
  in some scenarios.

The literature gives a range, ~1–2× today's at 4.0 Ga, not one value. Within it, **1.5× today's
ocean at epoch 0** is chosen, falling linearly to 1× at epoch 4: a constant net
regassing of 0.5 ocean masses over 4 Gyr, 1.7×10¹⁴ g/yr: half of Korenaga's rate, the
conservative end (their rate would give ~2×). `ocean_volume = 1.335e18 (1 + 0.5 (1 − e/4))`
for `e ≤ 4`. Measured at `--duration 0`: with 8% continents 5.1% land, 37% of the continental
crust flooded, freeboard 503 m (today's start: 31% land, 22% flooded, 768 m).

*Said plainly (after the review):* 1.5× is picked within that range, and the freeboard is part of
the reason: at 1× an 8%-continent planet stands entirely dry, which contradicts the Archean
evidence. Korenaga's rate holds since the early Proterozoic; on its own it gives 1.55–1.8× at
2.5 Ga, more than this ramp's 1.31×, so the linear ramp is the conservative reading.
Phase 3's hotter mantle (thicker oceanic crust, shallower ridges) floods continents too, so it
must revisit this start value, or the effect is counted twice. Sensitivity at `--duration 0`
(seed 0, 8% continents) in results.md.
The ocean volume stays the run's state as before (it changes only by escape, #210); its
evolution by regassing is #235. `--set ocean_volume=` still overrides it.

### 3. Carbon reservoirs at the start

- **Exogenic CO₂**: unchanged. It follows from the epoch's greenhouse forcing (0.49–0.54 bar at
  epoch 0). Documented as "post-drawdown" (the #227 research comment): the tens of bar after the
  magma ocean went into the sea floor within ~10–100 Myr (Sleep & Zahnle 2001; Zahnle et al.
  2010). 0.1–1 bar at 4.0 Ga matches Kasting (1993) and Krissansen-Totton et al. (2018). Docs
  only (`presets::Epoch`, CLI help).
- **Altered oceanic crust**: unchanged. #236 seeds the start's sea floor with the seafloor law's
  uptake at the start's CO₂ and bottom water over its age, so it already depends on the epoch
  through the CO₂: at epoch 0 3.4×10²⁰ mol, about twice the exogenic carbon, the main reservoir,
  as the Archean greenstones suggest (Nakamura & Kato 2004; Shibuya et al. 2013). Docs only.
- **Cover carbonate**: unchanged (3% barren at every epoch, #200; 20% with life). *Changed
  after the review:* the first draft ramped the barren cover from 3% at epoch 0 to 20% at epoch
  1.5; that broke the barren epoch-4 parameters and reversed #200's decision, for a share the
  model rebuilds itself within ~300 Myr. It moves to the cover follow-up.
- **Mantle carbon / degassing per kg**: phase 3 with #235.

### 4. The switch

`--present-day-start` (a flag): every epoch starts with today's continental fraction (40%),
ocean volume, as before #208. With it, all runs reproduce #238's state hashes. Without it, epoch 4 also reproduces
them (the values equal the defaults there). It is a flag of the parameter panel (inputs only
there), shown as a checkbox like the other flags.

### 5. Code

- `presets.rs`: `Epoch::continental_volume()` (V), `Epoch::continental_fraction()`,
  `Epoch::ocean_volume_factor()`; `Start` (`Epoch` | `PresentDay`) and
  `Epoch::apply_start(&self, &mut TectonicParams)`, which returns early from epoch 4 on (bit
  identity by construction), called from `Parameters::with_start`; `Parameters::new` = the
  epoch's start. Module docs:
  remove "not covered: … the hotter mantle", replace with the phase list.
- `main.rs`: `continental_fraction: Option<f64>` (help: the default follows the epoch),
  `--present-day-start`, help texts of `--epoch` (what the epoch sets now), the presets log
  line gains `continental_fraction` and `ocean_volume`.
- `viewer/global.rs`: tooltip of "Continental crust" says that the epoch sets the start
  (#208). No new rows, no layout change (one UI for desktop and web; touch targets and fonts
  unchanged).
- `query.rs`/web: check that an absent `continental-fraction` is fine (URL parameter left out
  means the epoch's default).
- README paragraph on the epoch.
- Tests: the piecewise functions (values at 0, 1, 1.5, 4, > 4; continuity; monotone),
  `Parameters::new` at epoch 4 equals the defaults (also with the start on), the switch gives
  the old values, a CLI test that `--continental-fraction` overrides the epoch's value, a
  generator smoke test at 8% (the plates and continents exist, the continental fraction is
  exact), conservation: ledger/closure tests already parametrise over the start; one planet
  closure test at epoch 0 with the new start.

### 6. Evaluation

Commit, then (all via `runs`; no `--cell-dump`, so placement `any`):

- **Barren default**, 8 seeds × 1000 Myr, `--duration 1000 --snapshot-interval 20`, against
  #238's runs (`~/tasks/issue-232/runs/barren`, same args).
- **`--epoch 2`**, barren, 4 seeds × 1000 Myr (a mid epoch: 31% continents, 1.25× ocean), and
  the same with `--present-day-start` as its baseline (added after the review).
- **Attribution** (added after the review): barren epoch 0 with `--set ocean_volume=1.335e18`
  (8% continents, today's ocean), 4 seeds × 500 Myr.
- **`--biosphere modern --epoch 4`**, 4 seeds × 1000 Myr: expect identical state hashes to
  #238 (checked first locally with a short run; if identical, the long runs are only a
  formality and can be dropped in favour of a short hash check).
- **Hash check of the switch**: `--present-day-start` vs #238's head, barren default, 2 seeds ×
  20 Myr locally (`--web-math` too).

Before the long runs, at `--duration 0` (review): continent bodies, sizes and specks at 8%, for
dispersed and supercontinent starts; ocean-volume sensitivity 1.0/1.25/1.5/2.0×.

Failure criteria, stated beforehand: a snowball or a runaway (> 50 °C mean); continental crust
vanishing (< 2%) within 1000 Myr; any budget not closing. Net continental growth is not
expected (the baseline has none); it is measured with the felsic budget terms.

Measures (`analyse.py` over the logs): continental fraction and land over time, freeboard and
flooded share, sea level; pCO₂, T, ice (per Myr 0–200, per 100 Myr to 1000); sources and sinks
(land vs sea floor); altered crust, sediment carbonate, cover carbonate share; plate count,
speed, plumes; closure residuals; runtime. Expectations to check, not to tune: much less land
weathering, so higher CO₂ and a warmer planet; a darker planet (more ocean) also warmer; the
seafloor sink dominates even more. A hot runaway or a snowball would be reported with its
mechanism.

Independent evaluation by a separate agent on the results; `results.md` with the numbers.

## Review

[review-plan.md](review-plan.md) (independent agent). Taken: drop the cover-carbonate ramp; early
return from epoch 4; plain wording on the ocean volume, its sensitivity and phase 3's double
count; attribution run and epoch-2 baseline; generator checks at 8%; failure criteria;
`present-day-start` next to `epoch` in the panel; hash checks natively and with `--web-math`;
the switch is the place for later phases' state starts. Not taken: hint text with the epoch's
value in the empty continental-fraction field (the help text gives the values; a per-epoch hint
would need the panel to recompute it on every epoch edit, for little gain).
