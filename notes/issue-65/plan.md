# #65 option 1: tropical band coupling — plan (2026-12-10)

Goal: tropical lowland should no longer be far colder than the sea of its latitude. The
2026-11-27 check ([check-2026-11-27.md](check-2026-11-27.md)) found the cause: bright land
(planetary albedo 0.37 barren) against the tropical sea (0.22), and no mechanism that carries
heat from the tropical atmosphere into the land. Every coarse cell has to balance its own albedo
deficit with its own outgoing radiation (B = 2.09 W/m²/K); only the weak 2-D diffusion and the
in-cell land–ocean exchange help.

## Physics

In the tropics the Coriolis parameter is small, and gravity waves remove horizontal temperature
differences of the free troposphere within about a day: the **weak temperature gradient (WTG)**
balance (Sobel & Bretherton, 2000; Sobel, Nilsson & Polvani, 2001). The free troposphere above a
tropical desert has about the temperature of the free troposphere above the sea of its latitude.
The divergent (Hadley and Walker) circulation brings the heat that the bright surface lacks
(subsidence warming; Rodwell & Hoskins, 1996). A surface below that air cannot drift far from it:
it exchanges heat with the air by longwave radiation and by sensible heat in the boundary layer.

The model has one temperature per surface (land: the air column, `C = 1e7 J/m²/K`; ocean: the
mixed layer; lakes) and no separate free troposphere. The coupling therefore relaxes every
surface of a latitude band towards the **air of its band**, which is the mean of the band's
surfaces. It is defined so that it is exactly zero-sum.

### The exchange

For every coarse cell `c` with the land, ocean and lake fractions `f_s` (they sum to 1) and the
surface temperatures `T_s`, in model band `b` (the 18 equal-area bands of the meridional
transport), with the coupling weight `w_c ∈ [0, 1]` (below):

```text
T̄_b   = Σ_{c∈b} w_c Σ_s f_s T_s  /  Σ_{c∈b} w_c          (the band's air, weighted like the flux)
F_s,c = k w_c (T̄_b − T_s,c)                                  (W/m² of that surface)
```

The heat the band's surfaces gain is `A Σ_c w_c Σ_s f_s k (T̄_b − T_s) = 0` exactly, for any
`T`, since the model's coarse cells have equal area `A` (as it assumes everywhere, e.g. the band
means of the meridional transport). The coupling moves heat only **along** a band: it does not
change the band's heat, so the 1-D meridional transport, and the band-mean energy budget, stay
as they are. It is a pure internal transport and adds no source or sink (#265: one more internal
term that sums to zero; the tracker can check it like the others).

**Time stepping:** `F` is computed from the surface temperatures at the start of the substep
(explicit) and enters each surface's update as a fixed heat input, like the band transport and
the currents. The sum is then zero to rounding in every substep. Stability: `k dt / C` is 0.2 for
land (dt = 1/192 yr), ≪ 1 for the mixed layer; for an ice surface (no heat capacity, its
temperature follows its balance) the explicit flux is stable because its damping (B + the 2-D
diffusion of ~25–40 W/m²/K + the in-cell exchange + the ice conductance) exceeds `k`. An
implicit version would not be exactly zero-sum, because the surfaces end at different
temperatures than the band mean saw.

### Strength `k` (not tuned)

`k` is the exchange between a surface and the air above it that the WTG holds at the band's
temperature:

- longwave: `4 σ T³` with `T ≈ 295 K` and the near-surface air as a black body (humid tropical
  boundary layer; on the barren planet bars of CO₂): **5.8 W/m²/K**;
- sensible heat, bulk formula `ρ c_p C_H U`: ρ = 1.2 kg/m³, c_p = 1005 J/kg/K, C_H ≈ 1.2e-3
  (neutral bulk transfer coefficient over land and sea, Garratt 1992, ch. 4; Stull 1988), U ≈ 5
  m/s (tropical surface wind, trades): **7.2 W/m²/K**.

Sum **k ≈ 13 W/m²/K**, a parameter `tropical_coupling` (0 turns it off). No latent heat: the
model has no surface latent flux anywhere (the check's remaining −2…−3 K is that), so the same `k`
applies to land, sea and lakes. The air density and `c_p` are Earth's, as for the rest of the
energy balance (A, B and the land heat capacity are Earth's 1-bar values too).

Not a tuning to a target: `k` comes from the two exchange terms above, and the 2026-11-27 trial
showed the response is flat around it (5 → −5.2 K, 10 → −3.6 K, 20 → −2.4 K on the barren gap).
It is not set to close the gap; the latent part will stay missing.

### Width: the Hadley cell of #255

WTG holds where the circulation is the thermally direct Hadley cell; beyond its edge,
baroclinic eddies carry the heat (which the model's diffusion represents). The edge moves with
the seasons by about ±5° (the winter cell reaches further). The weight is therefore
`w = 1` up to 5° short of the edge and falls linearly to `w = 0` at 5° beyond it, in the latitude
of Earth's circulation that [`Rotation::reference_latitude`] maps to (the same mapping that moves
`free_air_latitude` and `subduction_latitude` with Ω):

```text
w(φ) = clamp((35° − |φ_ref|) / 10°, 0, 1),   φ_ref = rotation.reference_latitude(φ)
```

Edge `30° (Ω/Ω₀)^(−1/2)` (#255): at today's day, full to 25°, zero from 35°; at the 13.2 h day
of epoch 0 (edge 22.25°), full to 18.5°, zero from 27.9°. Implemented as
`rotation.actual_latitude(25)` and `rotation.actual_latitude(35)`, so it follows the day length
over a run. Outside the coupled belt nothing changes: mid- and high-latitude continents keep their
continental climates.

## Code

`src/temperature.rs`, `TemperatureModel::update`:

- new parameter `tropical_coupling` (13.0, settable via `--set temperature.tropical_coupling`);
- per update: `w_c` of every coarse cell from the rotation;
- per substep, after the air means: per band `T̄_b`, then `F` for land, ocean, lake added to
  each surface's forcing (land: the explicit part of its implicit step; ocean and lakes: the
  `forcing` of `WaterColumn::step`), using the temperatures at the start of the substep;
- a small pure function for `w` and one for the band means/fluxes, so they can be tested;
- module docs and the `free_air_*` docs updated (the #33 free-air shift stays for high ground;
  the coupling makes it smaller on its own, as the land comes closer to the sea).

## Tests

1. **Conservation:** the area- and fraction-weighted sum of `F` over every band is zero (to
   1e-12 relative) for random temperatures, fractions and weights; and one model-level test that
   the coupling's fluxes, accumulated over a run of the model on a test continent, sum to zero
   per band.
2. **Width and Ω:** `w` is 1 at 0°, 0 beyond the edge + 5°; the half-weight latitude is the
   Hadley edge, exactly 30° today and 22.25° at a 13.2 h day; it moves as Ω^(−1/2).
3. **Effect:** a tropical continent on a test planet is within a few K of its band sea with the
   coupling and much colder without; a mid-latitude continent's seasonal range barely changes.
4. Off (`k = 0`) is bit-identical to today.

## Evaluation

8 seeds × 1000 Myr, barren default (`--duration 1000 --cell-dump --snapshot-interval 100`), main
against the branch, snapshots 500–1000 Myr. The modern biosphere preset was removed in #245,
so there is no modern regression check.

- tropical land–sea gap (#33 definition: land 0–300 m, |lat| < 25°, minus the sea of its 5° band),
  coastal and inland;
- tropical seasonal range (|July − January| of lowland 10–25°, the dump has no other months);
- global mean temperature, pCO₂, weathering (land sink), permanent ice, snow;
- Köppen group shares; precipitation (tropical land, global).

Statistics: paired permutation test over seeds (seed s of main and of the branch share the same
tectonic start; the climate feedback changes the tectonics only through erosion, so pairs are
close), sign-flip of the 8 per-seed differences (2^8 = 256 permutations, exact). Effects reported
with the per-seed spread; no conclusion from p > 0.05.

An independent reviewer checks this plan against the code before the evaluation, and a second
one the results write-up.
