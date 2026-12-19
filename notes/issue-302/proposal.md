# #302: a physical plate speed limit — proposal

Requested by Sebastian (2026-12-19). Stacked on #300 (#297), which stops a run above a fixed
10 m/yr. The limit is an **abort threshold** ("this is a runaway"), never a clamp: nothing
slows plates down. Earth-like planet, not Earth; grid effects at ~110 km cells accepted (#64).
Sources marked *mem.* are cited from memory.

## Proposal

**Speed limit = the free-sinking speed of a slab in the asthenosphere at the step's mantle
temperature** (`lithosphere::free_sinking_speed`), applied every step to (a) the fastest cell
of each plate's rotation and (b) the fastest moving sample of each plate's deforming sheet
(rotation + deformation). Above it the run stops with an error that names the plate (index,
id, cells, share of the surface), its speed, what moves it (rotation or sheet), the step, the
time and T_p.

| T_p (°C) | 1350 (today) | 1450 | 1500 | 1550 | 1600 | 1650 |
|---|---|---|---|---|---|---|
| limit (cm/yr) | **106** | 414 | 774 | **1397** | 2446 | 4163 |
| substeps per 1 Myr step at the limit | 20 | 75 | 139 | 251 | 439 | 747 |

The parameter `speed_limit` is the value at 1350 °C (default 106.1 cm/yr, the derived value);
`--set speed_limit=X` picks another value (scaled with T_p the same way), 0 disables it.

## Derivation

Plates are driven fastest by slab pull, and a plate cannot outrun its sinking slab. The
fastest a slab can sink is when nothing but the asthenosphere resists it: no bending at the
trench, no basal drag, no anchoring in the stiffer mantle below 300 km. A slab of thickness
`h` sinking along its length, with the shear across ~`h` on both faces resisting its full
thermal excess weight, sinks at

    v = Δρ g h² / (2 η_a),   Δρ = ρ α (T_p − T_s)

with the model's own values: ρ = 3300 kg/m³, α = 3.1 × 10⁻⁵ /K (the mantle's at the
surface, `MantleParams::expansivity`), T_s = 10 °C, g = 9.81 m/s², h = 100 km (fully cooled
lithosphere of the plate model), and η_a = 2 × 10²⁰ Pa·s at 1350 °C: today's basal drag
coefficient (10¹⁵ Pa·s/m) times the asthenosphere's 200 km thickness (100–300 km in
`MantleParams::viscosity_layers`), within the 10¹⁹–10²¹ Pa·s of post-glacial rebound and geoid
models (*mem.*). That gives **v = 106 cm/yr at 1350 °C**. (The same slab's pull, Δρ/2 · g · h
· 660 km = 4.4 × 10¹³ N/m, is ~2× the model's effective `slab_pull` of 2 × 10¹³ N/m, which
already nets out the mantle's resistance.)

**Temperature scaling.** η_a follows Arrhenius with E = 300 kJ/mol (wet olivine,
`ASTHENOSPHERE_ACTIVATION`), exactly as the model's slab resistance already does
(`Coupling::viscosity`, on by default); Δρ grows ∝ T_p − T_s. Together ×3.9 at 1450 °C,
×13.2 at 1550 °C, ×39 at 1650 °C. The bound is about the slab, so it follows the
asthenosphere even where the model's basal drag does not (`drag_viscosity` off by default
stands in for a dry residue under the plates; Korenaga's slow hot-mantle plates come from
that stiff residue and thick lids, which only make real plates slower than the bound).

It is a physics bound, not a knob: every number is one the model already uses, and the
temperature dependence is the model's own.

## Comparison with Earth's record

- Fastest plates today: ~24 cm/yr convergence at the northern Tonga trench (Bevis et al.
  1995, *mem.*); fastest spreading ~15 cm/yr (full rate) at the southern East Pacific Rise.
- Cenozoic/Mesozoic: India ~15–20 cm/yr at ~65–50 Ma (Patriat & Achache 1984; van Hinsbergen
  et al. 2011; *mem.*), the fastest well-documented sustained motion of a large plate;
  continental plates rarely exceed ~10–20 cm/yr through the Phanerozoic (Zahirovic et al.
  2015, *mem.*).
- Early Earth: no reliable plate speeds. Classical scalings make plates in a ~1550–1650 °C
  mantle a few times faster than today; Korenaga (2006, 2013, *mem.*) argues they were
  slower (thicker, dehydrated lids). Either way well below the bound at those temperatures.

So the limit at today's mantle is ~5× Earth's fastest plates and grows to ~14 m/yr at the
default model's ~1550–1580 °C.

## What the model reaches (#300's runs with the fix switch on, per-step debug logs)

Script: [maxspeed.py](maxspeed.py) (per-step maxima), exceedances against the proposed limit
counted per step. 4 seeds × 300 Myr each unless noted, mantle temperature held constant.

| runs | rotation max (cm/yr) | sheet deformation max | limit there | steps over the limit |
|---|---|---|---|---|
| today's drag, 1350 °C | 58 | 219 | 106 | 2 of 1200 (sheet) |
| today's drag, 1450 °C | 59 | 139 | 414 | 0 |
| today's drag, 1550 °C (the default drag) | 53 | 185 | 1397 | 0 |
| derived drag, 1450 °C | 112 | 554 | 414 | 1 (sheet) |
| derived drag, 1550 °C | 115 | 1744 | 1397 | 3 (sheet) |
| derived drag, 1600 °C (8 + 8 seeds) | 505 | 6798 | 2446 | 13 of 4725 (sheet) |
| classical drag, 1550 °C | 266 | 2767 | 1397 | 5–6 (sheet) |

**Rotation never comes near the limit** in any stable run (≤ 0.4 of it). **The sheet's
single-sample deformation spikes do exceed it**, under weak drag and in 2 of 1200 steps at
today's mantle: a sample moving faster than a slab can sink is not physical (a grid/solver
artefact of the weak samples, #64), but it is a single-step spike, not a runaway. With the
sheet check these configurations stop (see decisions).

**The default model** (T_p 1550–1584 °C over 1000 Myr, today's drag, fix switch on;
8 seeds × 1000 Myr, 8000 steps): rotation ≤ 112 cm/yr, sheet material ≤ 334 cm/yr against a
limit of 1397–2046 cm/yr, so at most **18 % of the limit**; no seed stopped (with #301 merged:
≤ 17 %, 8 more seeds). Details:
[results.md](results.md).

## Decisions for Sebastian

1. **Accept the limit** (free-sinking speed, 106 cm/yr at 1350 °C scaled with T_p), or pick
   another value at 1350 °C (`speed_limit`), or a fixed value without the scaling (then
   say so and I'll drop the scaling).
2. **The sheet check.** As asked, the sheet's material speed is checked too. It never fires
   in the default model, but it stops some weak-drag runs (derived drag ≥ 1450 °C, classical
   1550 °C) and today's-mantle runs at 1350 °C on single-step, single-sample spikes, which
   are a grid/solver artefact rather than a runaway. Keep it (such runs stop and show the
   artefact), or check only the plates' rotations against the limit.
