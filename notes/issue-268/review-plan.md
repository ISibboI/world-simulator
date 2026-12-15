# Review of plan-crust-heat.md (adversarial self-review, fresh eyes)

The brief allows no subagents, so this is a self-review written after the plan, reading it as
someone who distrusts it. Findings, then what changed.

## 1. The anchor statistic (median vs mean; samples vs crust average) — significant

`E = 0.465` comes from Reimink & Smye's **median** of Archean felsic rocks at 2.8 Ga (1.28
µW/m³). Heat production is right-skewed (their s.d. 1.76 > median; 75th percentile 2.2), so the
**mean**, which is what a crust's heat budget needs, is larger, plausibly 1.6–1.9 µW/m³. On the
other side, those are outcrop samples (upper and middle crust), while the model's 1.31 µW/m³ is
the felsic part of a whole-crust average (bulk 0.9), which includes depleted granulite felsic
material; the like-for-like modern comparison is upper crust, 1.68 µW/m³ (Rudnick & Gao via Huang
et al. 2013), 28% more than 1.31. The two biases go in opposite directions: mean/UCC gives
roughly (1.7 / 2.10) / 1.68 ≈ 0.48; mean/model-felsic gives ~0.6. So `E` is uncertain at
**0.45–0.6**, not a point value.

Cross-check with bulk Archean crust: Vanderhaeghe et al. (2019, *C. R. Geosci.* 351, read from
the open PDF) quote 0.29–1.00 µW/m³ for the present radiogenic heat production of Archean
regions (Artemieva & Mooney 2001; Rudnick et al. 1998) and use 0.74 for a generic craton. The
plan's bulk Archean crust is 0.63 × 0.61 + 0.37 × 0.2 = 0.46 µW/m³ today-equivalent (0.57 with
E = 0.6); #269's is 0.9, at the top of the range. Present heat production of Archean regions is
also a lower bound for their Archean content (erosion has removed their upper crust), which
again argues for the upper end of the E range.

**Change:** a sensitivity run with E = 0.6 (`ch-e60`) beside the default, and the results report
both. The default stays at the directly cited number (0.465) rather than a judgement call; the
decision is listed for Sebastian.

## 2. The counter-view: a hot Archean Moho is defended in the literature

Vanderhaeghe et al. (2019) back-decay the heat production of a generic craton (0.74 µW/m³ today,
uniform in the crust) and get a **Moho near 900 °C at 3.5 Ga** and a crust that stays partly
molten for ~1 Gyr; they read the Archean's dome-and-keel structures and long high-T metamorphism
as its record. So #270's 870–1030 °C is not absurd on its own. But their crust has 2.04 µW/m³ at
3.5 Ga, which is about what the plan gives at 4.0 Ga (2.16 felsic, less in bulk), while #269 had
4.84 for the felsic part. The plan does not target a temperature; this is a plausibility frame
for the result: a Moho of ~700–850 °C early would be within the published Archean range, and
~900 °C is the hot end, not an error.

## 3. "The mantle holds what the crust lacks" heats the mantle by tens of K

Withheld at the start: ~11.6 TW (logged: felsic 21 TW under #269 → 9.3 TW, quick check), against
the mantle's own 41 TW. Over 1 Gyr that warms T_p by tens of K, which raises the continental
basal heat flow (scaled with T_p), ridge crust thickness, and the foundering density contrast.
A reviewer could argue the crust deficit should simply vanish (crust poorer, nothing else). The
plan's argument (mass balance with a fixed crust volume) is sound; the run `ch-nm`
(`crust_deficit_to_mantle=0`) separates the two effects so that the result does not hinge on it.
Kept.

## 4. One enrichment for all felsic crust of an epoch

Within 0–1200 Myr (4.0–2.8 Ga) there is no artefact: all felsic crust is Archean. After 2.8 Ga
every column enriches together, including 1-Gyr-old TTG; a long run's late heat flow is then too
high in old cratons and too low in young crust. The evaluation stops at 1000 Myr; the plan says
#278's per-layer state should carry `E`. Acceptable, documented.

## 5. Restite vs fertile not used

The brief names it. The plan's reason (a depleted restite without per-layer HPE state loses HPE
at every melting; column conservation is #278's explicit scope) is correct, and mixing "how
much" with "where" would make both PRs harder to evaluate. Must be stated in the PR as a
decision Sebastian can overrule.

## 6. Mafic crust unchanged

Reimink & Smye's Archean low-SiO₂ rocks have a median 1.13 µW/m³ at 2.8 Ga, the model's mafic
crust 0.42 at 2.8 Ga. That group includes intermediate rocks (< 60 wt% SiO₂) and altered
greenstones, so it is not the model's basalt end member; but it says the model's mafic heat is
not too high. The thick hot-mantle ridge crust's dilution (plan §3) would lower oceanic mafic heat
per kg and leave its per-area inventory ~1.9× higher at 200 K; neither is in scope. Listed.

## 7. Conservation bookkeeping

Checked: `felsic + withheld = F_cc` at every time (test); crust + mantle = `F_cc A_f h_f + 13
TW × F_BSE` (test). The planet total differs from #269 by `A_f h_f (F_cc − F_BSE)`, −0.16× the
felsic heat today-equivalent at 4.0 Ga (~−0.9 TW): a correction, not a leak. Felsic mass changes
still change the inventory (inherited).

## 8. Bit-for-bit

Verified before the runs: main (6c7b55b) and the branch with `thermal.crust_heat_composition=0`
give identical state hashes at 20, 40, 60 Myr (seed 3, 4 subdivisions).

## Verdict

Plan sound with the additions: E bracket (0.465 and 0.6), the ablation of the mantle share, and
the decisions (E, restite, mafic) stated in the PR.
