# #228: thick mafic crust — investigation and plan

Sebastian asked (2026-12-05) whether this depends on mantle temperature, and to investigate and
then fix. Short answer: **the eclogite reaction rate and the foundering rate depend strongly on
temperature; the depth of the transition depends on it weakly; the thickness does not.** The fix
below uses the Moho temperature that the model's thermal state already gives, and takes the
mantle temperature as an argument for #208 phase 3.

Project goal: an Earth-like planet, not Earth. ~110 km cells: a "column" is a cell mean.

## 1. Re-measurement on main (5322e16)

Barren default, 8 seeds × 1000 Myr, cell dumps every 100 Myr
(`agent-scratch/runs/main-base`, tools in `tools/`). Mafic thickness of a column =
thickness × (1 − felsic mass fraction), as in the issue.

| | main |
|---|---|
| cells with > 40 km mafic crust (mean over seeds, dumps ≥ 100 Myr) | **0.090%** (max 0.44%, seed 1 at 1000 Myr) |
| … with felsic < 0.3 and > 40 km thick (the #106 measure) | 0.096% |
| cells with > 30 km mafic crust | 0.30% |
| thickest mafic column per dump (mean, ≥ 500 Myr) | 62 km (up to 75 km, the thickness cap) |
| class of the > 40 km cells | 100% "transitional"; mean thickness 59 km, felsic 0.17 |
| where | 78% above mantle downwellings (dynamic topography < −1 km, mean −1.6 km): long-lived convergent systems; 25% on land; mean elevation +50 m (−4.8 to +2.8 km) |

**Origin.** The > 40 km columns grow at convergent margins, not at plumes (the #221 cap stops
plume crust at 40 km of mafic crust). By felsic fraction: 24% < 0.1 (stacked oceanic crust and
plateaus), 53% 0.1–0.3, 23% ≥ 0.3 (intra-oceanic arc crust is 0.4 felsic). They carry a sea-floor
age (oceanic crust stacked in), and only 6% are marked as orogens (the orogeny mark is only set
on crust of continental origin). So: arc crust plus stacked plateau/oceanic crust, thickened by
arc addition, collision and terrane stacking at the same margin for hundreds of Myr, up to the
75 km cap. Nothing removes the dense lower part.

**Orogens.** Highest land 2.8 km (mean over seeds of the 500–1000 Myr snapshot means; 1.6–3.7),
land p99 2.4 km; 3% of continental crust > 50 km.

**Plateaus at trenches.** In the model, crust whose crystalline buoyancy exceeds
`SUBDUCTION_RESISTANCE_BUOYANCY` (2000 m; basalt thicker than ~17 km, Cloos 1993) resists
subduction and is accreted or stacked; thinner plateau crust subducts. This is the Cloos rule
by construction. Budget: subducted transitional crust −3.0 Gt/yr, collision stacking +20 Gt/yr
(mostly continental), ~75 terrane accretions per run. Mafic plateaus (felsic < 0.3, > 12 km)
cover 1.6% of the surface.

## 2. Literature

- **Phase boundaries.** Gabbro → garnet granulite from ~1.0 GPa, → eclogite (plagioclase out)
  at ~1.4–1.6 GPa at 800–1000 °C; positive Clapeyron slope, ~1–2 MPa/K (Green & Ringwood 1967;
  Ito & Kennedy 1971; *mem.*). Mafic garnet granulite–eclogite becomes denser than the mantle
  near 1.2 GPa (~42 km); depending on composition, P and T, lower-crustal rocks exceed the
  mantle by 50–250 kg/m³ (Jull & Kelemen 2001, JGR 106, 6423). Eclogite ~3400–3600 kg/m³,
  mantle ~3300.
- **Kinetics.** Dry granulite stays metastable far inside the eclogite field. The Bergen Arcs
  (Holsnøy) granulites turned to eclogite only where fluids entered along fractures and shear
  zones, at ~700 °C and 1.8–2.1 GPa (Austrheim 1987; Jamtveit et al. 1990). Garnet diffusion
  gives 10⁵–10⁷ yr once it starts. Below ~600 °C dry crust is effectively metastable (Ahrens &
  Schubert 1975; Hacker 1996; *mem.*). Collision zones have fluids (dehydrating stacked crust).
- **Foundering.** Rayleigh–Taylor growth time `τ ≈ C η / (Δρ g h)`, C ≈ 1/0.15 at the fastest
  wavelength (Conrad & Molnar 1997, *mem.*). Jull & Kelemen (2001): instability on Myr scales
  needs Moho temperatures above ~700 °C (above ~500 °C with background strain). Krystopowicz &
  Currie (2013, EPSL): eclogitisation of ≥ 7% density increase (their models: 130 kg/m³, ~90%
  eclogitised) localises shortening above the root and removes the lithosphere below; removal
  depends on the weakness of the eclogitised lower crust. Kay & Kay (1993): delamination of
  arc/orogenic roots (Puna, Sierra Nevada) with uplift and mafic volcanism after it.
- **Mantle temperature.** A hotter mantle is less dense (α ≈ 3 × 10⁻⁵ /K: +200 K → −20 kg/m³,
  larger contrast), less viscous, and gives a hotter Moho. Johnson et al. (2014, Nat. Geosci. 7,
  47): the base of thick Mg-rich Archean crust was gravitationally unstable at mantle
  temperatures above ~1500–1550 °C and dripped, driving more melting.
- **Plateaus at trenches.** Cloos (1993): basaltic plateaus thicker than ~17 km resist
  subduction and accrete (Wrangellia, Caribbean, Ontong Java at the Solomons); accreted
  plateaus are sliced thin. Their deep part eclogitises and goes down with the slab.

Earth's thickest mafic crust today: Ontong Java 30–38 km, Iceland up to ~40 km.

## 3. What the model can do now, what waits for #208 phase 3

The model has the crust thickness, the felsic fraction, the thermal age of the lithosphere (and
its plume reheating) and the "thermal weight" that already decides between oceanic and
continental geotherms for the thermal subsidence. No mantle temperature yet.

**Now:**
1. **Moho temperature** (revised after the review, A1): the hotter of a steady conductive
   geotherm below thick, cold lithosphere (`T_s + q_b h / k`, q_b = 30 mW/m², k = 2.5 W/m/K,
   T_s = 10 °C) and half-space cooling of the lithosphere's thermal age with plume reheating
   (`T_s + (T_m − T_s) erf(h / 2√(κt))`, κ = 10⁻⁶ m²/s), plus layered radiogenic heat (felsic,
   0.9 µW/m³, on top of mafic, 0.2 µW/m³: `(A_f h_f² + A_m (h² − h_f²)) / 2k`); at most the mantle
   temperature. It rises with thickness and mantle temperature and falls with age. The draft
   blended the basal heat flow by the subsidence's thermal weight; that made the Moho colder in
   thicker young crust. Old lithosphere gives ~550 °C under 40 km of mafic crust, ~710 °C at
   50 km and ~870 °C at 60 km; young (20 Myr) lithosphere gives 950–1350 °C (`tools/table.py`).
2. **Transition depth**: where the overburden of sediment and crust reaches
   `P_ecl(T) = 1.2 GPa + 1 MPa/K × (min(T, 1100 °C) − 800 °C)`. The cap sits near the mafic
   solidus, above which the base would melt (not modelled).
3. **Eclogite**: the mafic part of the column below that depth, with mafic crust as the lower
   part of the column (felsic upper crust).
4. **Foundering rate** `1 / (τ_reaction + τ_drip)`, one function of the Moho temperature, the
   mantle temperature and the eclogite thickness:
   - τ_reaction = 1 Myr at 800 °C, Arrhenius E = 250 kJ/mol (~18 Myr at 700 °C, ~600 Myr at 600 °C);
   - τ_drip = C η(T) / (Δρ g h), η = 10²⁰ Pa s at 800 °C, E = 300 kJ/mol (wet olivine-like),
     Δρ = 3450 − ρ_mantle(T_m) = 150 kg/m³ at the reference mantle temperature.
   Per step, `h (1 − e^(−rate dt))` is removed. Mafic columns on old lithosphere: 60 km τ ≈ 0.3 Myr
   (fast), 50 km ~40 Myr, 45 km ~1000 Myr, 40 km effectively stable. Young, hot columns: none
   below ~52 km, and instant removal deeper.
5. **Books**: mass leaves via a new ledger term "eclogite foundering" (recycled crust), at a mafic
   density (≥ 2950 kg/m³ and ≥ the column's; the column's density follows); felsic
   mass, metasediment and marble stay in the column (upper crust); the altered crust's carbon
   leaves with the mass (as a concentration) and joins the subducted altered carbon (its buffer
   degasses `slab_return` at arcs, the rest to the mantle), so the carbon books close; the
   sea-floor age (mafic-mass weighted) is unchanged. Runs once per step over all samples,
   hidden ones included, after the volcanism and before the sea-level solve: isostasy follows.

**For #208 phase 3:** `EclogiteParams::mantle_temperature` (1350 °C, the reference of GDH1 and the
continental heat flow) becomes simulated state and is passed to `moho_temperature` and
`foundering_rate`; a hotter mantle scales the basal heat flow by `(T_m − T_s)/(1350 − T_s)`,
lowers the mantle density and caps the Moho higher, so thick Archean-style mafic crust founders
faster (Johnson et al. 2014). Also for phase 3: **slab eclogitisation** (the #141 point: thick
basaltic crust resists subduction by the crustal buoyancy rule; with hot-mantle thick ridge crust
this needs a slab density that includes eclogite) — it touches the subduction-resistance rule
and the slab pull, so it stays a follow-up there, not here. The 40 km plume cap of #221 stays;
the eclogite rule would remove plume crust beyond it as well, and phase 3 may replace the cap.

**Simplifications** (documented in the code): one stage (reaction and foundering combined; no
un-foundered dense eclogite in the isostasy, the existing 50 km "dense lower crust" rule stays
for all crust); the transient warming of freshly thickened crust (~h²/κ, tens of Myr) is left
out. Crust that started continental is all felsic in the tracer, so its own mafic lower crust
never founders (Tibet/Puna-type root delamination is not covered; follow-up). Not-yet-foundered
eclogite counts at crust density, so the transient isostatic sign is wrong (Earth: subsidence on
eclogitisation, uplift on removal); the end state is right. Crust thinner than the transition depth is never
affected, so normal oceanic, arc and continental crust are unchanged.

## 4. Draft result (v1, before the review fixes; final numbers in `results.md`)

8 seeds × 1000 Myr (`agent-scratch/runs/v1`):

| | main | v1 |
|---|---|---|
| cells > 40 km mafic | 0.090% | **0.004%** |
| felsic < 0.3 and > 40 km | 0.096% | 0.023% |
| cells > 30 km mafic | 0.30% | 0.12% |
| thickest mafic column (mean per dump ≥ 500 Myr) | 62 km | 39 km |
| eclogite foundering | – | 1.0 Gt/yr (0.7–1.4) ≈ 0.35 km³/yr |

The few remaining > 40 km columns are submarine plateaus on young, hot lithosphere (Moho near
1000 °C), where the transition lies deeper (Clapeyron slope). Climate, plates and sea level stay
within seed noise; details in `results.md` after the final runs.

The independent plan review is in `plan-review.md`.
