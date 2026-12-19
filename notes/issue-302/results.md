# #302: runaway guards — results

Proposal and derivation of the limit: [proposal.md](proposal.md). Script: [maxspeed.py](maxspeed.py).
Earth-like planet, not Earth; grid effects at ~110 km cells accepted (#64).

## What changed

- `TectonicParams::speed_limit` is the limit at 1350 °C, default
  `lithosphere::free_sinking_speed(1350 °C)` = 106.1 cm/yr, scaled each step with the mantle
  temperature like the free-sinking speed (`Simulation::speed_limit`). 0 disables it.
- `Simulation::check_speeds` (every step, in `begin_step`, read-only): per plate the fastest
  cell of its rotation and the fastest moving sample of its sheet (rotation + deformation,
  relative to the mantle frame). Above the limit, or on any non-finite speed (even with the
  limit off), the run stops with e.g.

  > plate motion ran away in step 0 (t = 0.00 to 1.00 Myr): plate 0 (id 0, 893 cells, 34.86% of
  > the surface) moves at 4191.3 cm/yr by its rotation at one of its cells, above the speed
  > limit of 1397 cm/yr at T_p = 1550 °C (the free-sinking speed of a slab; `--set
  > speed_limit=…` sets it at 1350 °C, 0 disables it but not the check for non-finite speeds).
  > Fastest of all plates: rotation 4191.3 cm/yr, sheet 0.0 cm/yr (deformation alone 0.0
  > cm/yr); see #302

  (from the unit test, a forced 3× spin). As in #300 a stop is a panic, in the viewer
  and the web worker too.
- Nothing slows plates; below the limit the run is bit for bit unchanged (hashes below).

## Loops audited (no step that starts at normal speeds can loop forever)

Within a step the plates' rotations and the sheet's velocities are fixed in `begin_step`;
substeps only move crust with them. The loops whose count depends on speeds or state:

| loop | bound |
|---|---|
| substeps of a step (`begin_step`/`next_substep`, driven by `Planet::continue_step`) | count fixed at the start from the fastest rotation; asserted ≤ `ceil(limit·dt / (max_substep_movement · cell spacing))` (CFL; ~20 per Myr at 1350 °C, ~250 at 1550 °C); `next_substep` panics if called beyond the plan |
| sheet transport sub-cycles (`transport_crust`) | was a fixed 10 000; now ≤ `ceil(2 · max|u| · dt · perimeter/area)` with `max|u|` the fastest deformation velocity at the step's start (a sample passes at most `max|u| dt` × its perimeter/area of its column): any growth within the step stops the run |
| sheet solve (CG) | `max_iterations` (200) |
| crustal flow cycles, sediment diffusion substeps | explicit-diffusion CFL from parameters and dt only |
| vacated-sample chain in the sheet's front update | acyclic (receivers hold crust, vacated samples lose it) |
| weak-zone max flow (Dinic), matching chains, BFS/flood fills | bounded by the mesh |
| climate Newton damping, carbon bracket, sediment-cone bracket | ≤ 5 halvings, ≤ 60 expansions, step < 10⁶ then bisection |

Tests (`src/tectonics/mod.rs`): the limit's values and scaling; a rotation runaway and a sheet
runaway stop the run naming the plate (index, id, cells, speed); non-finite speeds stop it
with the limit off; plausible speeds and the disabled limit pass; a step plans the substeps
the limit allows and cannot take more; a sheet that runs away *within* a step (velocity raised
after `begin_step`) stops at the transport cap.

## Runs

All 6 subdivisions, `--duration 1000 --snapshot-interval 50`, 8 seeds.

| runs | commit | what |
|---|---|---|
| `limit-default` | a067189 (this branch on #300's final state) | default, debug log of every step |
| `base-default` | 4496263 (#300's final state) | default, for the hashes |
| `limit-main` | 6d018c7 (this branch merged with main after #300/#301) | default, debug log |

**Bit identity:** all 21 state hashes (0–1000 Myr) of each of the 8 seeds are identical between
`limit-default` and `base-default`.

**Margins (default model):**

| runs | T_p (°C) | rotation max (cm/yr) | sheet material max | limit | largest share of the limit | substeps max | transport cycles max |
|---|---|---|---|---|---|---|---|
| `limit-default` | 1550–1584 | 111.7 (on a 1-cell plate) | 334.2 | 1397–2046 | 0.179 | 19 | 8 |
| `limit-main` (with #301) | 1550–1593 | 79.3 (on a 1-cell plate) | 269.8 | 1397–2258 | 0.167 | 14 | 7 |

No seed stopped. (#300's limit of 10 m/yr was reached at ≤ 11 % in the same runs.)

#300's weak-drag runs against the proposed limit: see the table in [proposal.md](proposal.md)
(rotation never over it; the sheet's single-step spikes over it in a few steps).

## The 5000 Myr main run (f457382, seed 0)

`~/baselines/runs/f457382-s0-5000myr` ran normally to 4933 Myr. In the step to 4934 Myr the
hydrology reported lakes holding 3.7 × 10³⁵ m³ of the planet's 1.6 × 10¹⁸ m³ of water (logged as
an ERROR, the run went on). Then the deep ocean went to 1.5 × 10¹⁰ °C and the climate's mean to
−6 × 10¹⁴ °C. In the next step (4935 Myr) the sheet's transport stopped on #297's fixed cap
(9.6 × 10⁴ sub-cycles).

With this branch the stop is in the same step, but at its start: the sheet's velocities are fixed
in `begin_step`, so such a deformation is over the limit there. The error then names the plate,
its cells and its speed instead of the transport's cycle count. It does **not** come earlier in
time. The guards here only check plate and sheet speeds, not the climate or hydrology state, which
went absurd one step before (all temperatures still finite; only a deep-water formation value was
NaN). The climate blow-up is not fixed here. A stop on the hydrology's impossible lake volume (now
only an ERROR line) or on absurd climate temperatures would catch it one step earlier and closer
to its cause: a separate issue.
