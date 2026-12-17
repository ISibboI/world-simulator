# #280: the hydrology takes the whole ocean for a lake — plan

## Reproduction

`abc-nolidc` seed 5 of #275 (commit e68fb66, `--set lithosphere.lid_continents=0`) re-run
locally to 137 Myr with debug logging of the erosion's sea solve (`agent-scratch/repro-s5*`).
Same state hashes as the original run; the failure appears in the step ending at 137 Myr:
"Sea poured over a sill deficit=1.583e18 m³ level=59.5 basin=35410", the whole ocean.

## Cause

The ocean is the water below sea level connected to the ocean's *seed*, the deepest cell of the
largest body of water. The planet picks the seed once per step (#58) on the **per-cell** surface
at the start of the step. The erosion uses it on **other surfaces**: its sample surface (cells
showing one crust sample at their mean, #112 b), the seabed after the deposition, and at the end
of the step the sample means of that seabed.

In the failing step the seed is a trench cell (−7260 m on the erosion's surface at the start). The
step's sediment filled it and its neighbour by 2–3.4 km, and on the end surface, where the cells
showing one sample take their mean, its last outlet below sea level (−50 m per cell) rose to
+82 m. The seed then lay in a pocket of 3 cells closed by land 59 m (dry) above sea level.
`spill_sea` floods from the seed: the pocket fills to its rim at +59 m, behind which "a basin"
— the real ocean — would hold far more than the water there is. The sea level is put on the rim,
the deficit is the whole ocean volume, the basin contains ocean cells, so the "sill just below sea
level" branch removes them from the ocean, and the next pass pours the 1.58e9 km³ into the
"lakes" of that basin. The planet moves the lake water out of the ocean (6e5 km³ left), and the
carbon cycle (ocean mass ≈ 0) and the climate fail.

## Fix (at the cause)

`sea::carry_seeds`: the seeds of one surface carried onto a changed one. The first seed must lie
in the largest body of water below sea level of the surface it is used on (the rule by which it
was chosen); if it does not, it is replaced by that body's deepest cell. Otherwise (the rule) the
seeds are returned unchanged (borrowed), so every step that never hits the case gives bit for bit
the same results. Cost: one BFS over the cells (plus one more body labelling only when the seed's
body has less than half of the cells), a few times per erosion step; negligible.

Applied wherever the erosion uses the seeds on a surface other than the one they came from: at
the start of `erode` (its sample surface; all later uses on that surface take the carried seeds),
the seabed sea-level solves (fluvial, coastal), the ocean before diffusion, the wave erosion, and
the end-of-step ocean and `spill_sea`.

## Guards on top

- Planet: an `error!` log if the lakes hold more than half of the planet's water.
- Carbon: `assert!` that the greenhouse forcing of the carbon step is finite (a clear panic
  instead of a silent NaN spreading into the climate).

## Tests

- `sea::seeds_cut_off_from_the_largest_body_move_to_it` (unit; the shortcut for an ocean of more
  than half of the cells and the full check for a smaller one).
- `erosion::a_strait_closed_by_the_sample_means_at_the_end_does_not_make_the_ocean_a_lake`: #280
  as it happened. The seed (the deepest cell, at the end of a strait below sea level) is valid at
  the start of the step; at the end, a strait cell showing one sample with a land cell takes their
  mean, rises above sea level and cuts the seed off. Before the fix the lakes take 2.206e18 of
  2.208e18 m³.
- `erosion::an_ocean_seed_cut_off_from_the_open_sea_does_not_make_the_ocean_a_lake`: the seed
  already cut off on the surface the erosion gets (the carry at the start). Before the fix the
  lakes take 2.205e18 of 2.206e18 m³.

## Review (independent agent, of the diff)

Fix correct and at the cause; no use of uncarried seeds on a changed surface left; the claim of
unchanged results holds (seeds returned as they are unless the first one's body is not the
largest; also moved, legitimately, if the seed cell itself rose above sea level or its body ties
with an earlier one). Taken in: the first regression test only exercised the carry at the start,
so the strait test above was added for the end of the step; the unit test now also covers the
full check. Noted, not changed: when the first seed moves, its old body loses its seed (right for
a pocket; if a step really split the ocean in two large parts, the smaller becomes a lake for the
rest of the step, as the model treats closed bodies anyway without the size rule); seeds of
further seas (size rule, off by default) are not carried. The lake `error!` can also fire on a
planet that lost most of its water to space (worded as a question); the forcing `assert!` ends a
run with a clear panic instead of spreading NaN.

## Verification

- The failing seed (abc-nolidc seed 5 at e68fb66) with the fix cherry-picked: no pour, climate
  normal past 137 Myr.
- Main vs fix, a few seeds: state hashes identical (the fix is a no-op unless the seed is cut off).
  The fix runs every step, but returns the seeds unchanged unless the case occurs, so identical
  hashes on 8 seeds × 1000 Myr show it changes nothing else.
