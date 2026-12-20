# Review of results.md (#303, A + B + C on by default)

2026-12-20, independent reviewer. I re-ran the analysis scripts (planet.py, arms.py, triggers.py
--rot, samples.py) on the raw runs, used my own extraction from the snapshot summaries, and read
the code diff 251f63e..a5c931d. I ran no simulations or builds.

**Verdict:** the numbers are reproduced, and so are the abort counts and the lag-kick
classification. Default-on is supported. The land effect of C at 1000 Myr is probably real.
The stated mechanism (fewer plates, less trench length, thinner continents) is only partly
supported: the robust signal is far less collision-boundary length and collisional stacking,
not trench length, and at weak drag the same changes come with *more* land. I found no
correctness bug in the diff. Switches off is bit-identical to main by inspection.

## Findings

1. **Weak-drag table: confirmed.** arms.py: steps 3910 / 4712, 6 / 0 stops; rotation > 100 cm/yr
   14 / 2, > 300 cm/yr 5 / 0; max rotation 555 / 187; deformation median / p99 / max 77.7 / 1259 / 2279 against
   12.5 / 47 / 315; substeps 5.1 (93) / 4.3 (32). Steps with deformation > 500 cm/yr (t ≥ 5 Myr): 210 / 0
   (my count). Counted per DIAG303 sample, main has 216 such steps, so 210 depends on the counting method. That does not matter.
2. **Aborts: confirmed, one small error.** exit 101 on seeds 5, 8, 11, 12, 13 and 14, all from the #306 "by its deforming
   sheet at one of its samples" check, at 68–273 Myr. The speeds are 28.6–42.6 m/yr. Seed 12 is at 28.6, so "30–43" should
   read "29–43". None of the 16 A + B + C seeds aborted.
3. **"No lag kick survives": confirmed.** On main, 9 of the 14 triggers have lag→resp ≫ drive→resp (seed 1 ×2, seed 4 ×2,
   seed 6 at 240 Myr, seed 7 at 119 Myr, seed 11, seed 14, seed 15). Four are 1–2-cell ridge-push remnants. One is the
   378-cell plate, with drive 79 against lag 3. Note that one main lag kick is a 1499-cell plate at 555 cm/yr (seed 11), not a sliver.
   A + B + C has 3 triggers: remnants of 3 cells at 187 cm/yr and 1 cell at 102 cm/yr, and the 255-cell plate at 4 Myr, with lag 0.06 cm/yr.
   For that plate, drive→resp explains only 40 of its 101 cm/yr. The rest is coupling to its
   neighbour 15, which moves at 80 cm/yr (pair_rot 51, shear_rot 260): an early transient, not a lag kick. The table's "2" steps
   excludes it through arms.py's t ≥ 5 Myr cut, so the table and the text are consistent.
4. **Weak-drag planet table: confirmed** (planet.py: land +1.80 ± 0.63, plates −7.2 ± 2.5,
   crust −0.10 ± 0.01, captures 6.5 / 22.1, etc.). The 300 Myr column uses only the 10 surviving main seeds, which is survivor
   selection, as the text states. Not reported: flooded continental crust at 300 Myr is −7.8 (3.4 SE), the *opposite*
   sign to the default-settings effect.
5. **Default-settings and attribution tables: confirmed** to the stated digits (16 seeds, and seeds 0–7
   for A+B−main and pack−A+B). The arms were set correctly: the logs show "Overrode parameter"
   lines for the three switches (d-pack, w-pack) and capture_stalled=0 (d-ab). 3b5baa6 and 251f63e
   have the same tree. Both state hashes at 100 Myr for seed 8 in the logs match the claims (main aec568e77cfad4d5,
   pack 18946d0c49e2cc78). I did not check the hash of the switches-off branch run itself.
6. **Land effect at default settings: probably real (confirmed with caveats).** Land diff over time (16 seeds): +0.7, +1.1,
   +1.0, +0.2, −0.8, −2.1, −3.4, −2.4, −4.0, −3.5 at 100…1000 Myr. It is a steady late divergence, and both halves agree
   (seeds 0–7 −4.0, seeds 8–15 −2.9). On seeds 0–7, the −5.6 for C alone is inflated by A + B
   happening to be high (+1.6 ± 2.0); pack−main on the same seeds is −4.0. The effect comes from main gaining land late
   (15.7 → 18.7 %) while A + B + C stays around 15 %. Several quantities were tested at several times,
   so 2.6 SE is moderate evidence, not strong.
7. **Mechanism: partly supported (uncertain).** The quoted 1000 Myr numbers for seeds 0–7 reproduce (trenches 116k / 107k / 97k km,
   freeboard −423 / −517 / −644 m, median thickness 37 / 36 / 35 km). But:
   - On seeds 8–15, trench length differs by only 3.5 % (105.6k against 101.9k) and the median thickness is equal (36 / 36).
     The 90 % thickness is 45 against 42, and freeboard −479 against −550.
   - At 500 Myr, plates are already −4 while trench length is equal (120.8k against 119.5k) and land is unchanged.
   - What changes consistently is **collision length** (seeds 0–7: 39.7k → 25.1k km; seeds 8–15:
     45.7k → 21.4k) and **collision stacking** (1.50 → 0.82 and 1.56 → 0.89 Gt/yr, about −45 %). Collision stacking
     is already down at 500 Myr (1.08 → 0.78), which fits a lagged loss of thickening and freeboard. So "less
     collisional thickening" is the supported link; "less trench length" is not needed and is not consistent.
   - At weak drag the same changes appear (trench −8 %, collision −20 %, stacking 3.5 → 3.1, 10 seeds at
     300 Myr), but freeboard *rises* (+29 → +191 m) and land is +1.8. The chain is therefore regime-dependent, and
     the results should not present it as established. Suggest wording it as "most likely: fewer collisions
     between microplates and continents, less collisional stacking", and dropping trench length as the cause.
   - C also captures plates whose boundary became Diffuse/Other or diverges, not only collisions
     (a Trench needs `subducts_here`, which includes the slab hysteresis). "Stalled at a collision" is one case of several.
8. **Against default-on: nothing decisive.** These caveats should be stated in the results:
   (a) the land/flooding effect grows until 1000 Myr, and A + B + C was not run beyond that. Main's 4000 Myr baseline
   aborts in 6 of 8 seeds, but whether A removes that is inferred, not shown;
   (b) T_p +7.8 °C (3.6 SE) at 1000 Myr and heat flow −1.3 TW (3.7 SE, mean): small but significant, and growing;
   (c) at weak drag, continental crust is −5 % (7 SE) and continental area −1.7 points (3.7 SE): a real effect on crust
   production in that regime, though not at default settings (−0.02, 1 SE). All of these are plausible for an Earth-like
   planet (14–19 % land, 50–61 % of continental crust flooded). A + B alone fixes the aborts and is neutral, so the
   offered fallback (C off) is valid.
9. **Run time: confirmed.** Seeds 8–15 average 1744 s against 2275 s, all on GitHub runners (−23 %). Runner
   variability is not controlled, but the gap is consistent across seeds (1564–1944 against 2196–2329 s).
10. **Code, switches off is bit-identical to main: confirmed by inspection.** The diff against 251f63e touches only sheet.rs,
    events.rs and mod.rs (dynamics.rs is back to main after D was removed). With the switches off, `few`, `members`, `slivers_only` and `slivers` have no
    effect on the state, `extra_drag` is empty (the weak rhs and drag are the same values), and no sample is a
    sliver. The new edge-loop guard `other == index` cannot trigger, because every node has its own sample. C's retain is
    gated on the switch.
11. **Sliver master/edge handling: no bug found, one minor loss of coupling (uncertain).** A slivers-only block is a maximal
    rigid component, so its members' in-plate neighbours are weak samples or samples of the same block. As a result,
    master propagation reaches all members or none, masters are always weak nodes (extra drag and force go only to Weak
    rows), and block- or frame-attached slivers have no edges to nodes. An edge K–sliver is seen only from K
    (slivers have no node entry), and from the master side it is skipped (`other == index`), so it is counted once.
    Minor: an edge between two adjacent slivers with *different* masters (each takes its first weak neighbour)
    is never visited, so that spring between M1 and M2 is dropped. Also, the K–sliver spring uses the K→sliver chord
    to couple K with M. Both effects are small stiffness approximations, not errors. The tangent velocity of a weak master
    is reused at the sliver's position (off-tangent by about one cell's angle). This is negligible.
12. **mean_frame fit: correct.** It solves Σ drag (I − r rᵀ) ω = Σ drag r × u for the least-squares rigid rotation of the
    solved velocities, in the solve's frame, then subtracts ω × r from all samples. Small caveats: frame-attached
    slivers (no node, no block) are left out of the fit, and their force and drag are dropped from the solve entirely. Their
    material velocity also *changes* with mean_frame (they move with the new frame), so "material velocity
    unchanged" holds for all samples except these isolated ones. The regularisation 1e-3·drag·I biases ω slightly towards zero. This is harmless.
13. **C code: correct for its stated intent.** `BoundaryKind::Trench` is only assigned on the subducting side,
    so `at_trench` means "goes down at a trench now". It is evaluated only when a tiny subducting plate exists.
    I did not verify: arc production −8 % at weak drag, and the test and CI claims.
