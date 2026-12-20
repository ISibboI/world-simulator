# #274: cratonic keels — the physics, and what a 110 km model can carry

Research for [plan.md](plan.md). Project framing: an Earth-like planet, not Earth; judged by
processes, conservation and plausible ranges. Coarse-grid effects are accepted (#64) and listed
in §7. Barren planet. Where the literature is open, the plan leans towards Korenaga's mechanisms
(a dehydrated, depleted lid over a hotter mantle).

Citations marked *(mem.)* are quoted from memory and were not re-read for this note (the
convention of the code's comments); the others were checked against an abstract or are already
used and checked in the code. Numbers computed "with the model's melting law" use the constants
in `src/tectonics/crust.rs`, `underplating.rs` and `lithosphere.rs` (ridge crust
`h_r = 7 km + 80 m/K · (T_p − 1350 °C)`, melting depth `z_s = 61.8 km · (T_p − 1120)/230`).

## 1. What a keel is

Under Archean cratons the lithosphere is 150–250 km thick, against ~100 km under oceans and
younger continents (Rudnick, McDonough & O'Connell 1998 *mem.*; Artemieva & Mooney 2001 *mem.*;
Pearson et al. 2021: stable roots 150–250 km, tectonically quiet since ~1 Ga, "over 60 %" of the
continental landmass counting Proterozoic platforms). The mantle part is

- **depleted**: harzburgite with olivine Mg# 92–93, the residue of 30–45 % melt extraction
  (Bernstein, Kelemen & Hanghøj 2007 *mem.*; Herzberg 2004 *mem.*), against Mg# ~89 and ≤ 20 %
  for the residue of today's ridges;
- **buoyant**: 1.5–2.5 % less dense than fertile mantle at the same temperature (Jordan 1978,
  1979; Poudjom Djomani et al. 2001 *mem.*: Archean 3310, Proterozoic 3340, Phanerozoic
  3360 kg/m³);
- **dry and therefore stiff**: melting extracts water (it partitions into the melt like an
  incompatible element, so a few per cent of melting dry the residue), and dry olivine is
  ~100–500 times more viscous than olivine with the water of the MORB source (Hirth & Kohlstedt
  1996; Pollack 1986 proposed devolatilisation as the cause of craton stability). Xenolith and
  conductivity data support dry Archean roots (Hirth, Evans & Chave 2000 *mem.*; Peslier et al.
  2010 *mem.*: dry olivine at the base of the Kaapvaal root);
- **cold**: a conductive geotherm down to the base, surface heat flow ~40 mW/m², of which only
  12–18 mW/m² comes from the mantle (Jaupart & Mareschal 1999 *mem.*; Mareschal & Jaupart 2004
  *mem.*), against ~30 mW/m² under ~100 km lithosphere.

## 2. Origin: residue of high-degree melting in a hot mantle

**The melting.** Cratonic peridotites record melting that ended at low pressure (1–4 GPa) at
high temperature (Lee 2006 *mem.*; Lee & Chin 2014 *mem.*; Pearson & Wittig 2008 *mem.*): the
residue of decompression melting of mantle with T_p ≈ 1500–1650 °C (Herzberg, Condie & Korenaga
2010; Herzberg & Rudnick 2012), not of melting at the depth where the keel now sits. So the
residue formed shallow and was **thickened or stacked afterwards**. With the model's melting
law:

| T_p (°C) | melting depth z_s (km) | ridge crust h_r (km) | mean / top melt fraction of the residue column |
|---|---|---|---|
| 1350 (today) | 62 | 7 | 0.10 / 0.20 |
| 1450 | 89 | 15 | 0.15 / 0.30 |
| 1550 (model start) | 116 | 23 | 0.18 / 0.36 |
| 1575 (model, 200–1000 Myr) | 122 | 25 | 0.19 / 0.37 |
| 1650 | 142 | 31 | 0.20 / 0.40 |

(Mean melt fraction `F̄ = h_r ρ_r / (z_s ρ_m)`; the model's melt fraction rises linearly from 0
at `z_s` to `2F̄` at the top, `underplating::Melting::melt_fraction`.) A hot mantle's residue
column is twice as thick and twice as depleted as today's: the model's own melting already gives
the Archean numbers (top 0.36–0.40 against the observed 0.30–0.45). **This is why keels are
Archean**: after the same tectonic thickening by a factor 2, today's 62 km of residue is ~125 km,
barely more than a normal plate, while a 1575 °C mantle's 122 km becomes ~245 km. No rule about
age is needed, only the mantle temperature at which the lithosphere formed.

**How the residue gets under a continent.** Three families of models (Lee, Luffi & Chin 2011;
Pearson & Wittig 2008 *mem.*; Aulbach 2012 *mem.*; Arndt et al. 2009 *mem.*):

1. *Plume residue*: a plume head melts under the lithosphere and its residue underplates it
   (Griffin et al. 2003 *mem.*). The low melting pressures argue against it as the main source.
2. *Stacking / imbrication of oceanic lithosphere*: slabs of depleted oceanic mantle are thrust
   under each other at subduction and collision zones (Helmstaedt & Schulze 1989 *mem.*).
3. *Accretion and thickening of arc or oceanic lithosphere*: lithosphere with a shallow residue
   is shortened in collisions (pure-shear thickening, by a factor ~2), as Tibet's is today; the
   crust then erodes and founders back to normal thickness while the buoyant, stiff mantle part
   stays thick (Jordan 1978; McKenzie & Priestley 2016 *mem.*; Wang, van Hunen & Pearson 2018:
   tectonic shortening of depleted mantle starts cratonisation, gravitational self-thickening
   adds about as much again, and the mantle's secular cooling helps the root survive).
   Herzberg & Rudnick (2012) add a fourth path: buoyant harzburgite of foundered lithosphere
   rising back as diapirs under cratonic nuclei.

Current consensus favours shallow, hot melting followed by lateral compression (3), with (2)
as its discrete-thrust version (Pearson et al. 2021). All three conserve the residue: none makes
depleted mantle anywhere except where mantle melts.

## 3. Density and buoyancy: the isopycnic hypothesis

Jordan (1978, 1988 *mem.*): the keel's chemical buoyancy offsets its thermal contraction at
every depth, so cratons stand at the same height as other continents and their roots leave no
geoid signal. Density falls by `Δρ/ρ ≈ β F` for a melt fraction F, with β = 0.02–0.055 (Schutt
& Lesher 2006: 0.4–1.1 % at F = 0.2, larger in the garnet field; the code's
`lithosphere::DEPLETION_BUOYANCY` is 0.04).

Tests find the balance approximate rather than exact: cratonic roots are close to neutral, some
slightly dense (Kelly, Kelemen & Jull 2003 *mem.*; Schutt & Lesher 2006), and the balance changes
as the mantle cools (Eaton & Perry 2013: "ephemeral isopycnicity"). A budget with the model's
numbers, for a keel of 245 km made of a ridge column doubled at T_p = 1575 °C, against fertile
continental lithosphere of the plate thickness (110 km):

- depletion buoyancy: `β · D` with the melt mass `D = 2 h_r ρ_r` = 1.5·10⁸ kg/m² → +6.0·10⁶ kg/m²;
- extra thermal contraction of the thicker conductive lid, `ρ α (T_p − T_s)/2 · (L − 110 km)`
  → −8.8·10⁶ kg/m² with the base at 1330 °C, −10.4·10⁶ at 1575 °C;
- net: −0.9 to −1.3 km of dry elevation (÷ 3300 kg/m³); zero within the range of β
  (β = 0.055 gives +8.2·10⁶).

So a keel is isopycnic to within ±1 km of elevation, with an uncertain sign. The model's isostasy
today gives continental lithospheric mantle **no weight at all** (`Crust::thermal_weight` is 0
for normal continental crust; confirmed by #299): it already assumes every continent is
isopycnic. A keel therefore changes no elevation unless both of its terms are added.

## 4. Viscosity and strength

- **Viscosity.** Dry residue is ×100–500 stiffer than damp asthenosphere at the same
  temperature and pressure (Hirth & Kohlstedt 1996; the code uses ×100,
  `lithosphere::DRAG_WATER_WEAKENING`). Korenaga (2003, 2006) builds his plate scaling on it:
  the stiff layer is as thick as melting is deep, so a hotter mantle has a *thicker* stiff lid.
  The model has this for the bending of oceanic plates (`LidShape::dry`, `bending`).
- **Survival needs both stiffness and buoyancy.** Convection models keep a root for Gyr only if
  it is ≳ 10²–10³ times more viscous than the surrounding mantle; buoyancy alone does not do it
  (Doin, Fleitout & Christensen 1997 *mem.*; Lenardic & Moresi 1999; Shapiro, Hager & Jordan
  1999 *mem.*; Sleep 2003 *mem.*; Wang et al. 2014 *mem.*; Karato 2010 *mem.* discusses how
  much of the contrast dehydration can supply at the base of a keel).
- **Thermal thickness follows chemical thickness.** In a convecting mantle the conductive lid
  is the chemical layer plus a thin thermal sublayer below it (Cooper, Lenardic & Moresi 2004
  *mem.*). Fertile, damp mantle cannot stay in the lid below ~100 km: small-scale convection
  removes it (Parsons & McKenzie 1978 *mem.*; the code's `PLATE_THICKNESS` = 110 km).
- **Plate-scale strength.** The lithosphere's integrated strength is carried by its cold part.
  Under a keel the 700 °C isotherm (the base of the competent olivine lid, Burov & Diament
  1995) lies at ~130 km instead of ~58 km, so the competent mantle lid below a 35 km crust is
  ~4 times thicker. Elastic thickness: 60–100+ km on cratons, < 20–30 km in Phanerozoic belts
  (Audet & Bürgmann 2011 *mem.*). The code's `weak_zones::continental_strength` already
  computes this from a lithosphere thickness.
- **Weak belts protect cratons.** Strain localises in the weak mobile belts around a craton and
  spares it (Lenardic, Moresi & Mühlhaus 2000, 2003 *mem.*). Cratons are not thickened
  further: thick roots are too strong (Cooper et al. 2006 *mem.*), and mantle tractions limit
  them to ~225–300 km (Cooper & Conrad 2009 *mem.*).
- **Thick crust stays weak even on a strong root.** Tibet deforms although Indian cratonic
  mantle lies under much of it: 60–70 km of radiogenic crust is hot and decoupled from the
  mantle. The thin sheet cannot decouple crust and mantle; it needs the crust's weakening to
  survive a keel (the plateau runaway of #214's "unified sheet").

## 5. Timescales

| process | time | source |
|---|---|---|
| melt extraction, dehydration of the residue | < 1 Myr (within a step) | ridge melting |
| tectonic thickening ×2 at 10⁻¹⁵ s⁻¹ | ~20–30 Myr | ln 2 / ε̇ |
| conductive cooling of the thickened lid, `L²/(π²κ)` | 40 Myr (110 km), 130 Myr (200 km), 200 Myr (250 km) | the code's `OROGENIC_HEALING_TIME` = 200 Myr |
| full thermal equilibrium of a root with its radiogenic crust | 1–2 Gyr | Michaut, Jaupart & Mareschal 2009 *mem.* |
| crust back to normal thickness (erosion, foundering) | tens to ~200 Myr | the model's own erosion and #228 |
| convective erosion of a dry, buoyant root | > 1–3 Gyr | Lenardic & Moresi 1999; Sleep 2003 *mem.* |
| destruction when rehydrated (North China, Wyoming) | ~100 Myr | Zhu et al. 2012 *mem.*; Lee, Luffi & Chin 2011 |

So a keel becomes strong ~100–300 Myr after the last shortening of its lithosphere and then
outlives every model run, unless it is stretched, subducted or rehydrated.

## 6. Archean stabilisation ages

Re–Os depletion ages of cratonic mantle cluster at 2.5–3.2 Ga and match the age of the crust
above (Pearson 1999 *mem.*; Carlson, Pearson & James 2005 *mem.*): roots formed with their
crust and stayed attached for ~3 Gyr. Stabilisation (last penetrative deformation, first
undeformed cover): Kaapvaal ~3.1–2.7 Ga, Pilbara ~2.9 Ga, Superior, Slave, Yilgarn and Zimbabwe
~2.7–2.6 Ga; a few nuclei from ~3.5–4.0 Ga (Bleeker 2003 *mem.*). That is 0.5–1.5 Gyr after the
model's epoch 0 (~4.0 Ga), with crust formation 100–300 Myr before each stabilisation. Roots
made after ~2.5 Ga are thinner (150–180 km under Proterozoic belts, ~100 km under Phanerozoic
ones; Artemieva 2006 *mem.*), as the cooling mantle predicts (§2).

For an Earth-like planet this gives plausible ranges, not targets: first strong keels a few
hundred Myr into the run, a growing share of the continents keeled over the first 1–2 Gyr,
little keel growth once T_p is below ~1450 °C.

## 7. What a coarse model can represent

Cells are ~110 km wide, as wide as the lithosphere is thick, steps are 1 Myr, and each crust
sample is a single column that moves with its plate.

**Representable (column physics and plate-scale transport):**
- the residue column a sample is born with, from the mantle temperature of its birth;
- pure-shear thickening and thinning of the whole column with the crust (the thin sheet's
  transport, rift stretching);
- whole samples changing plate (terranes, sutures, captures): the lithosphere goes with them;
- loss with subducted samples;
- the keel's effect on the lid's thickness, and through it on strength, on the heat flow into
  the crust and on where plumes melt;
- its buoyancy in the column's isostasy and in the slab's buoyancy.

**Not representable; accepted grid effects (#64):**
- *The geometry of stacking.* Imbricated slabs, thrust wedges of mantle lithosphere and the
  100–150 km thrust belt are narrower than or as wide as a cell. Whether the lower plate's
  mantle lithosphere subducts or is underthrust in a collision is a per-collision detail the
  model cannot derive; the plan brackets it with a switch.
- *Keel edges.* Edge-driven convection, erosion of the sides and the step in lithosphere
  thickness at a craton margin happen within one cell. A keel ends at a cell boundary.
- *Numerical smearing.* The sheet's upwind transport smears the keel's thickness across a
  deforming zone by about a cell per cell travelled, as it smears crust thickness. Rigid blocks
  do not transport, so stable keels keep sharp edges.
- *Decoupling.* The keel moves with its crust sample. Crust sliding over its mantle (lower-crust
  channel flow, delamination of the whole mantle lithosphere) is only represented where the
  model already moves crust alone (collision stacking, crustal flow); the keel then stays.
- *Vertical structure.* One thickness and one depletion per column: depletion that decreases
  with depth, metasomatised layers and mid-lithosphere discontinuities are averaged.
- *Convective erosion and rehydration.* The slow basal erosion (> Gyr) is below what a run can
  test and is left out; rehydration by flat slabs (the documented way to destroy a craton) needs
  a mantle water budget the model does not have (#235). Keels are therefore destroyed only by
  stretching, by subduction of their sample and by the cap on their thickness.
- *Resolution.* Thresholds in the sheet (rigid or not) act per cell; the deforming share of the
  continents already depends on the resolution (26 / 33 / 44 % at 6 / 5 / 4 subdivisions), and
  keels will not remove that.

## References

Checked (abstract or already in the code): Eaton & Perry 2013, *Nat. Geosci.* 6, 967; Herzberg,
Condie & Korenaga 2010, *EPSL* 292, 79; Herzberg & Rudnick 2012, *Lithos* 149, 4; Hirth &
Kohlstedt 1996, *EPSL* 144, 93; Jordan 1978, *Nature* 274, 544; Korenaga 2003, *GRL* 30, 1437;
Korenaga 2006, *AGU Monogr.* 164, 7; Lee, Luffi & Chin 2011, *Annu. Rev. Earth Planet. Sci.* 39,
59; Lenardic & Moresi 1999, *JGR* 104, 12747; Pearson et al. 2021, *Nature* 596, 199; Pollack
1986, *EPSL* 80, 175; Schutt & Lesher 2006, *JGR* 111, B05401; Wang, van Hunen & Pearson 2018,
*Tectonophysics* 746, 562; Burov & Diament 1995, *JGR* 100, 3905.

From memory (*mem.*; verify before quoting numbers elsewhere): Arndt et al. 2009, *Lithos* 109,
61; Artemieva 2006, *Tectonophysics* 416, 245; Artemieva & Mooney 2001, *JGR* 106, 16387; Audet
& Bürgmann 2011, *Nat. Geosci.* 4, 184; Aulbach 2012, *Lithos* 149, 16; Bernstein, Kelemen &
Hanghøj 2007, *Geology* 35, 459; Bleeker 2003, *Lithos* 71, 99; Carlson, Pearson & James 2005,
*Rev. Geophys.* 43, RG1001; Cooper, Lenardic & Moresi 2004, *EPSL* 222, 807; Cooper et al. 2006,
*AGU Monogr.* 164, 75; Cooper & Conrad 2009, *Lithosphere* 1, 67; Doin, Fleitout & Christensen
1997, *JGR* 102, 2771; Griffin et al. 2003, *Precambrian Res.* 127, 19; Helmstaedt & Schulze
1989, *GSA Spec. Publ.* 14, 358; Herzberg 2004, *J. Petrol.* 45, 2507; Hirth, Evans & Chave 2000,
*G³* 1; Jaupart & Mareschal 1999, *Lithos* 48, 93; Jordan 1979, *Proc. 2nd Int. Kimberlite
Conf.*; Jordan 1988, *J. Petrol.* Spec. Vol., 11; Karato 2010, *Tectonophysics* 481, 82; Kelly,
Kelemen & Jull 2003, *G³* 4, 1017; Lee 2006, *AGU Monogr.* 164, 89; Lee & Chin 2014, *EPSL* 403,
273; Lenardic, Moresi & Mühlhaus 2000, *GRL* 27, 1235, and 2003, *JGR* 108, 2303; Mareschal &
Jaupart 2004, *EPSL* 223, 65; McKenzie & Priestley 2016, *EPSL* 435, 94; Michaut, Jaupart &
Mareschal 2009, *Lithos* 109, 47; Parsons & McKenzie 1978, *JGR* 83, 4485; Pearson 1999, *Lithos*
48, 171; Pearson & Wittig 2008, *J. Geol. Soc.* 165, 895; Peslier et al. 2010, *Nature* 467, 78;
Poudjom Djomani et al. 2001, *EPSL* 184, 605; Rudnick, McDonough & O'Connell 1998, *Chem. Geol.*
145, 395; Shapiro, Hager & Jordan 1999, *Lithos* 48, 115; Sleep 2003, *JGR* 108, 2302; Wang et
al. 2014, *EPSL* 391, 224; Zhu et al. 2012, *Sci. China Earth Sci.* 55, 1565.
