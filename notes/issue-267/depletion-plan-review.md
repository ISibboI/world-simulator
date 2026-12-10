# Review of `depletion-plan.md` (#267, 2026-12-10)

Reviewed against HEAD 7e9bbec. The worktree already holds an uncommitted implementation of the
plan, which I also read: `layers.rs`/`eclogite.rs` lines marked "wt" refer to it. Nothing was run.

**Verdict:** the diagnosis is right and the bookkeeping is complete. Two points are blocking.
**B1:** the expected effect is overstated. **B2:** mass-weighted δ creates melt that does not
exist. A small change fixes B2 (store the extracted fertile mass instead of mass·δ) and keeps
every Profile code path the plan describes.

## 1. Diagnosis

- Correct. `melt_felsic` (HEAD eclogite.rs:438–443) moves `share·(f − f_res)·mobile·rise` each
  step from the *current* composition. At a fixed T the remaining fertile part decays as
  `(1 − m·rise)^n`, so the layer drains to the floor for any `m > 0`. `mobile` sets only the
  speed. At steady state the flux equals the rate at which fertile felsic is re-supplied to hot
  layers.
- Sources the plan does not name:
  - **Foundering creates fertility** (HEAD layers.rs:268–278, `remove_mafic`). The floor is a
    felsic *fraction*, so taking mafic mass out of a residue at 0.2 raises it above 0.2. Each
    unit of foundered mass from a floor layer creates `f_res` = 0.2 of fertile felsic. That is
    up to ~0.4 Gt/yr at 1.9 Gt/yr of foundering, and it melts back up whenever `m > δ`.
    Depletion contains this only if δ is already ≈ m (see B2).
  - **Melt moved into layer 0** thins the lower layer. Its middle then moves deeper and gets
    hotter, so `m` ratchets up. This is legitimate and small; with depletion it only raises δ.
  - **Zero-cost Ward merges** (HEAD layers.rs:381–388). Two layers of equal felsic but
    different δ merge first because the cost ignores δ. A drained residue at 0.2 and a fresh
    cumulate or start-continent lower layer at 0.2 merge at zero cost, which dilutes δ under
    mass weighting (see B2).
  - **K dependence.** k3b's flux is 9 Gt/yr against k2b's 5. More interval layers mean more
    numerical diffusion across boundaries, so expect the `k4` baseline to be ≥ k3b.

## 2. Does depletion cut the churn? (B1, blocking for the plan's goal and its reading of the runs)

- **Any consistent depletion scheme still melts the fertile material that mixing brings in, at
  the degree `m` of the hot layer.**
  - Example: a residue at δ = m receives a mass x of fresh granite (fertile 0.7 per unit
    mass). The plan's formula then extracts ≈ `0.7·m·x` (to first order in x).
  - The current code extracts `0.7·x`.
  - So the steady-state flux falls by a factor of about the flux-weighted mean `m`, i.e. it is
    cut by only `1 − ⟨m⟩`.
  - Where the middle of the bottom layer is above 800 °C (m = 1), nothing changes. lag0b
    (hot Moho, 12.8 Gt/yr) suggests that much of the flux comes from hot columns.
- At m = 1, melting the granite that numerical diffusion carried into a hot base back to the
  top is **anti-diffusion**: it restores the stratification that relative-depth mixing smears.
  That is not wrong in itself.
- What depletion physically fixes:
  - **(a)** At m < 1, the residue no longer drains below its equilibrium composition, so the
    bottom layer is more felsic and less of it founders. This is the effect that matters for
    the headline numbers.
  - **(b)** The over-extraction of material that was mixed in.
- Recommendation:
  - Restate the goal as "remove over-extraction at m < 1", not "remove the churn".
  - Before the 8-seed runs, add a cheap diagnostic: log the felsic melt flux split by
    `m < 1` / `m = 1`, or its flux-weighted mean `m`, from one short seed on HEAD. This
    predicts the achievable cut and answers "if the flux does not drop, find out why" in
    advance.
  - Compare the bottom-layer felsic and the foundering, not only the flux.
- **The argument for mass weighting versus fertile weighting is wrong as stated.**
  - Weighting δ by the *current* fertile felsic does give a drained residue no weight.
  - Mass weighting has the opposite defect (B2).
  - Neither changes the `≈ m·(fertile mixed in)` result above.

## 3. Mass weighting creates melt that does not exist (B2, blocking)

- All new material gets δ = 0: the start continents' lower layer at 0.2, `differentiated`
  cumulates, underplated plume crust, oceanic arc crust, and `uniform(0.0)` crust.
- Take a partly depleted hot layer (δ = m, fertile φ_l = (1−m)·φ₀) and mix in a mass x of such
  floor or mafic rock, which brings **no** fertile felsic.
  - The new δ is `m/(1+x)`.
  - The plan then extracts `φ_l·m·x/(1+x−m) ≈ m·x·φ₀`.
  - This is the same order as a genuine granite addition, created from nothing.
- This dilution happens all the time:
  - at continental margins (the bottom layer of a cold neighbour),
  - through underplating (Placement::Bottom, then a Ward merge),
  - through Wrapped cumulates,
  - through the zero-cost Ward merges in §1.
- The plan's line "the start continents' lower layer … has nothing to melt either way" misses
  this: the layer's δ = 0 is what dilutes its hot neighbours.
- The working-tree implementation makes it worse. `move_felsic_up` returns early when
  `amount <= 0` (wt layers.rs:322) before it sets `depleted`. A hot layer at the floor
  (φ = 0) therefore never records δ', and its δ stays 0 for good.
- **Fix: store the extracted fertile mass `e` instead of `d = mass·δ`.** Define
  `δ = e / (e + φ)` with `φ = mass·max(f − f_res, 0)`.
  - `e` is extensive and is carried exactly like `d` (per interval by mass, added in Ward
    merges, proportional in `remove*`). The Profile code stays as written; only the meaning of
    the array and `depletion_of` change. Computing `depletion_of` needs `f_res`, so compute δ
    in `melt_felsic`.
  - Extraction: `E = (δ' − δ)(e + φ) = φ (δ' − δ)/(1 − δ)`, the plan's formula, with no
    division in practice. Afterwards `e += E`.
  - Floor rock, basalt and cumulates add neither e nor φ, so they leave δ unchanged.
  - A granite addition x gives exactly `0.7·m·x`. That is the physical answer for fertile rock
    at that temperature, and it matches the plan's own semantic ("share of its fertile felsic
    lost").
  - The case "φ = 0, so δ is not updated" stops mattering.
  - Foundering (keep `e` absolute in `remove_mafic`) only lowers δ by `0.2·Δ/(e+φ)`; this is
    the §1 artefact, now bounded.
- If mass weighting is kept anyway:
  - give new material at or below the floor δ = 1, and
  - set δ' even when φ = 0 (drop the early return for that case).

  This is weaker than `e`: basalt dilution of a partly depleted layer stays spurious.

## 4. Code-path coverage, conservation, bounds

- **Coverage is complete.** `Layers` has private fields and is constructed only in layers.rs.
  Every outside mutation goes through `add`/`LayerMix`/`remove_top`/`remove_bottom`/
  `remove_mafic`/`move_felsic_up`/`remove_felsic_from_top`/`add_felsic_on_top`:
  - crust.rs:677, 695, 737, 771, 914
  - boundaries.rs:193/351, 608–618, 1738/1867
  - sheet.rs:448/492
  - topology.rs:52–71
  - volcanism and mod.rs through `Layers::uniform`/`continental`/`add`

  The state hash (planet.rs) and codec are in the plan. No serde on `Layers`.
- **`mixed`** (wt layers.rs:462–545):
  - `out.mass` is rescaled by `scale` (wt :529), but `depleted` is not. The per-layer
    `d/mass` can therefore exceed 1 by rounding; `to_layers` clamps it, which loses a little
    `d`.
  - Correcting the total on the largest layer, clamped to `0..mass`, is fine. Scaling
    `depleted` by the same factor would be cleaner.
  - The same applies to `e`, which is not bounded by the mass.
- **`remove` at fraction ≥ 1** keeps the last layer's δ (wt). This is consistent.
- **Empty layers**: `to_layers` drops zero-mass layers. A layer drained to zero mass (only
  possible with `residual_felsic = 0`) loses its d, which is correct.
- **`remove_felsic_from_top` and `remove_mafic`** keep δ (proportional). This is fine under
  mass weighting. Under `e`, `remove_felsic_from_top` should scale `e` with the felsic taken,
  not with the mass.
- **Switch off**: `move_felsic_up(…, 0.0)` sets the residue's δ to 0 and everything else
  carries zeros, so it reproduces the old behaviour.

## 5. The extraction formula

- Consistent under the plan's semantics (φ = (1−δ)·φ₀).
- No blow-up as δ → 1: `m > δ` implies `(δ'−δ)/(1−δ) = (m−δ)·rise/(1−δ) < rise ≤ 1`. The guard
  `δ >= 1 → continue` (wt eclogite.rs:467) suffices.
- Under mass weighting, δ of a mixture no longer satisfies `φ = (1−δ)φ₀`. The formula stays
  bounded by φ but has no physical meaning there (B2). With `e` it is exact by construction.

## 6. Removing latent cooling

- **Justified for both melts.**
- **Felsic melt.** Its heat is advected upward within the column.
  - A persistent advective flux F would offset the base by about `(L/c)·(F/M)·τ`. At the
    current churn (~3·10⁻⁴ of the mass per Myr, τ ≈ 30 Myr) that is ≈ 318 K × 0.009 ≈ 3 K.
  - After depletion it is less.
  - Negligible either way; say so with this number rather than "transiently".
- **Tonalitic melt of foundering eclogite.** It forms from material that has left the crust,
  so its latent heat is drawn below the Moho and released in the crust. The old code
  (HEAD eclogite.rs:537) had the **wrong sign**. Dropping it neglects a small heating
  (0.14 Gt/yr) and is the conservative choice. Worth one line in the docs.

## 7. Literature

The citations match the papers:

- Rudnick & Gao 2003 (lower crust 53.4, upper crust 66.6 wt% SiO₂)
- Vielzeuf & Montel 1994 (CMP 117, fluid-absent metagreywacke)
- Skjerlie & Johnston 1996 (J. Petrol. 37)
- Patiño Douce & Beard 1995 (J. Petrol. 36, biotite gneiss and quartz amphibolite)
- Clemens & Vielzeuf 1987 (EPSL 86)
- Patiño Douce & Harris 1998 (J. Petrol. 39, Himalayan muscovite/biotite melting)

Two small points:

- On the code's own linear scale (50.5 → 0, 66.6 → 1), 53–58 wt% is 0.16–0.47, not 0.2–0.45.
  Metagreywacke residues often keep quartz and can exceed 58 wt%. Write "≈ 0.15–0.5", which
  still supports 0.2 as the floor.
- The "53–58 wt%" range and the "20–40% at 850–950 °C" melt fractions are plausible syntheses
  rather than numbers from one table. Attribute them as "after …".

Keeping the 700 °C solidus and the 100 K range unchanged for this comparison is right. Noting
that full extraction would come nearer 950–1000 °C is correct and fair.

## 8. Simpler alternatives

- **Stateless equilibrium residue.** A layer melts only down to
  `f_eq(m) = f_res + (1 − m)(f_max − f_res)`, with f_max = `UPPER_FELSIC`. It extracts
  `share·max(f − f_eq, 0)·rise`.
  - No new state, codec, hash or Profile changes.
  - Mafic or floor dilution lowers f and creates no melt.
  - Granite added gives `m·(f_max − f_res)·x`, the same as the `e` scheme.
  - It differs only for fresh intermediate rock (e.g. a Ward-merged 0.55 layer), which then
    needs a higher T to melt. That is defensible, since less fertile rock melts less, but it
    behaves differently from the plan.
  - It loses the hydration memory: a granite mixed into dry granulite counts as already
    partly depleted.
  - Worth considering as the minimal variant, or as a second ablation.
- **Felsic melting off by default** (evaluation finding 5; fmelt0b changes no headline number).
  This remains the simplest option if B1's diagnostic shows `⟨m⟩` near 1.
- Reducing the diffusion itself (relative-depth mixing and interval merges) is the real cure
  for the m = 1 part. It is out of scope here, but name it as the remaining cause.

## Blocking summary

1. **B1:** expect only a `1 − ⟨m⟩` cut. Add the m-split diagnostic, restate the goal, and judge
   by the bottom-layer felsic and foundering.
2. **B2:** mass-weighted δ with fertile new floor or mafic material creates melt
   (≈ m·x·φ₀ per dilution). Switch the stored quantity to the extracted fertile mass `e`
   (δ = e/(e+φ)), or at least give floor material δ = 1 and record δ' when φ = 0 (wt
   layers.rs:322).

Non-blocking: rescale `depleted` with the mass in `mixed`; fix the felsic-scale numbers in §7;
note the wrong sign of the old tonalite cooling and the ≈ 3 K size of the advective term.
