# Issue #215 re-check (2026-12-17): are the largest plate and supercontinent dispersal still a problem?

Request (Sebastian, 2026-12-17): "recheck 215". #215 had been on hold since 2026-12-05 until #214
(PR #256) and #216 (PR #260) were done. Both are merged, and since then #287 (trench suction),
#275 (plates respond to mantle temperature), #291, #288, #290 and #296 have been merged too. The
question: does the planet still have the problems that motivated #215, a too-large largest plate
(~34%, up to 59%, in #195) and supercontinents that never disperse (nothing broke a supercontinent
start up within 500 Myr)?

Measurement only, **no new runs**. Two registered 8-seed baselines (barren default, 1000 Myr,
6 subdivisions, cell dumps) from `~/baselines/INDEX.tsv`:

| Label | Commit | Snapshots | Note |
| --- | --- | --- | --- |
| A | `8698799` | every 100 Myr | from #277; current main `9fe8062` adds only #296, which does not change behaviour by default |
| B | `44ba184` | every 50 Myr | from #297, all switches off (state hashes equal main 44ba184); before #288/#290 |

The two baselines agree closely, so the result does not hinge on the last merges. B gives the timing.

## Metrics

Script: [recheck/sc.py](recheck/sc.py), summary: [recheck/stats.py](recheck/stats.py), per-seed
tables: [recheck/m8698799.tsv](recheck/m8698799.tsv), [recheck/m44ba184.tsv](recheck/m44ba184.tsv).
Areas are cell counts. Icosphere cells are close to equal-area, and the largest-plate value
matches the simulator's own `largest X%` log line.

- **Largest plate**: the area share of the plate with the most cells.
- **Continental crust**: cells with `cls = 0` (continental origin), 33–41% of the surface.
- **Largest continent**: the largest connected component of continental crust over mesh
  neighbours, as a share of all continental crust. Two variants are less sensitive to thin links:
  - *core*: only cells whose neighbours are all continental (removes 1–2-cell bridges);
  - *thick*: only continental crust ≥ 30 km.
- **R**: the length of the mean unit vector of all continental cells. It measures clustering:
  0 means spread evenly over the sphere, 0.6 means all continental crust (at 40% cover) in one
  round cap. It is robust against the grid connectivity problem described below.
- **Max continental share on one plate**: whether a supercontinent sits on one super-plate.

## Results

### Largest plate: no longer a problem

| | A (8698799) | B (44ba184) |
| --- | --- | --- |
| median, t ≥ 100 Myr | 19.4% | 19.0% |
| 10–90% range | 14–29% | 13–26% |
| maximum | 41% (seed 5, 400–800 Myr) | 34% |
| samples > 30% | 9% | 3% |

The initial state has 17–38%, and plates break up within 100 Myr. After that the largest plate
stays around 20%, Earth's Pacific value. Only one seed in A (seed 5) holds a 35–41% plate for
~400 Myr, and that seed then breaks it down to 26%. The continental crust is spread over several
plates: one plate carries a median of 32–35% of the continental crust (90th percentile 50–56%).
So assembled supercontinents are collages of several plates, not one super-plate. The #195
situation (34% mean, up to 59%) is gone.

### Supercontinents form and break up again: a cycle of about 500 Myr

B, R per seed (0 = dispersed, 0.6 = one cap):

```
  t    0   100  200  300  400  500  600  700  800  900 1000
 s0  0.15 0.14 0.41 0.53 0.48 0.38 0.30 0.36 0.38 0.39 0.32
 s1  0.14 0.24 0.37 0.46 0.35 0.24 0.34 0.48 0.50 0.53 0.47
 s2  0.11 0.12 0.24 0.32 0.37 0.33 0.22 0.19 0.38 0.45 0.43
 s3  0.16 0.26 0.37 0.40 0.30 0.21 0.36 0.47 0.49 0.28 0.19
 s4  0.12 0.09 0.28 0.46 0.51 0.52 0.45 0.38 0.49 0.53 0.47
 s5  0.21 0.15 0.40 0.50 0.52 0.32 0.11 0.28 0.38 0.41 0.41
 s6  0.38 0.15 0.20 0.43 0.50 0.49 0.24 0.22 0.41 0.45 0.44
 s7  0.34 0.04 0.41 0.58 0.57 0.52 0.25 0.13 0.32 0.36 0.37
```
(At 50-Myr resolution the minima are lower: s2 0.13 at 650, s6 0.11 at 650, s7 0.13 at 700.)

- **Assembly.** Every seed starts dispersed (largest continent 30–65% of the continental crust)
  and assembles a supercontinent by **200–400 Myr**. The largest core then holds ≥ 90–99% of the
  continental crust, and R reaches 0.45–0.59.
- **Dispersal.** In B, 7 of 8 seeds clearly break the first supercontinent up again
  (largest core < 75%, or R falling by 0.2–0.45); seed 0 only partially (R 0.53 → 0.30 while a thin
  link stays). Peak to trough takes **200–350 Myr**. In A, 7 of 8 do.
- **Reassembly.** 7 of 8 seeds reassemble at **750–900 Myr**, and seed 3 starts its second
  dispersal by 950 Myr. Assembly to reassembly is about **450–550 Myr**, inside Earth's
  supercontinent cycle of ~300–600 Myr.
- **Time assembled.** Episodes with largest core ≥ 90% last 50–400 Myr, typically 150–250 Myr
  (Pangaea was intact for ~150 Myr, Rodinia for ~250 Myr). About 40% of the samples after
  100 Myr are in that state.
- **How complete.** An assembled supercontinent holds 90–100% of the continental crust (Pangaea:
  ~70% in the brief's figure, more by most definitions). Grid effect, accepted per #64: at ~110 km
  cells, any collisional contact a few cells wide connects two continents. The connectivity
  share is therefore inflated, which is why R and the eroded core metric are also given.

**Long-held cases.** One seed per baseline keeps its continental crust connected for a long time:
- A seed 6: from 400 Myr to the end, 600 Myr;
- B seed 0: from 250 Myr to the end, but its core share dips to 0.80–0.83.

Both still disperse in the R sense. R falls from 0.55 to 0.33 (A s6) and from 0.53 to 0.30 (B s0).
The B s0 map at 650 Myr shows two large separate landmasses joined only by a narrow continental
strip along the south polar margin. So these are connectivity artefacts of a strip around the
pole, not a stuck supercontinent.

## Answer

Neither problem that motivated #215 is present on current main:
- the largest plate is ~19% median and rarely above 30%;
- supercontinents assemble, break up within ~200–350 Myr and reassemble with a period of
  ~500 Myr, in all or nearly all seeds.

The improvement comes from the work since 2026-12-05: weaker non-cratonic lithosphere (#256),
trench suction (#287), and the mantle-temperature-dependent drag and slab column (#275).
#216 itself had a negligible effect.

**Verdict: #215 is not needed as a dispersal or plate-size fix.** The insulation mechanism remains
physically real (research.md: ~50–80 K untuned from an energy balance). If added later, it would
be a realism feature, not a fix: rift and flood-basalt magmatism and higher heat flow at a
supercontinent's breakup margins. It should come with a check that it does not make breakup
faster than the plausible 100–300 Myr range.

**Recommendation:** close #215, or label it `low priority` and keep it on hold as a realism
add-on. No implementation now.

Caveats:
- 8 seeds; sampling every 100/50 Myr (a cycle of ~500 Myr is resolved, rift timing only to
  ±50 Myr).
- The default start is dispersed (epoch zero). A forced supercontinent start, as in #195, was not
  re-run, because every seed builds and breaks up its own supercontinent anyway.
