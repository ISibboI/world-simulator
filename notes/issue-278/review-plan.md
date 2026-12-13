# Review of plan.md (adversarial self-review)

Written after the plan, reading it as someone who distrusts it. Findings, then what changed.

## 1. The partition data are metapelites; the model's felsic crust at 4.0 Ga is TTG — significant

Smye & Kelemen's HT/UHT contrast, the Ivrea U and Th trends and Alessio et al. are mostly
peraluminous metasediments, where monazite carries Th. Archean felsic crust is dominantly
metaluminous tonalite–trondhjemite–granodiorite with Th and U in allanite, titanite, zircon and
apatite. Smye & Kelemen's meta-igneous group (> 55 wt% SiO₂, metaluminous) shows the same HT/UHT
contrast and a stronger UHT depletion (median ~1 → ~0.3 µW/m³), so the direction holds; the HT
retention of Th in tonalites is less well documented. **Change:** keep the cited values, run the
classical end member (all D = 0.1, `hp-inc`) as a bracket, and state the caveat.

## 2. Migration and representation are confounded — significant

Switching on the layered heat changes three things at once against #281: (a) the elements
migrate, (b) the start continents' lower layer is depleted by construction (~5% of their
felsic heat at the base instead of ~1%; ~+15 K at the Moho, warmer), (c) the depth profile is
per layer, not over the bulk felsic thickness. "Migration only vs ref" mixes all three.
**Change:** add the ablation `hp-d1` (layered heat, all D = 1, no latent heat): elements move in
proportion to the felsic mass, so (b) and (c) without (a). hp-mig − hp-d1 is the migration.

## 3. Exponential within each layer — acceptable, but check the start state

The within-layer exponential keeps #263's profile for one layer and makes the result
insensitive to thin layers appearing on top, but it means a thick lower layer's heat sits near
its top. The alternative (uniform within lower layers) warms the start Moho by ~70 K against
#281 (computed in the plan's derivation: A·238 vs A·160 km² for the start continent): a
representation artefact, not physics. Keep the exponential; report t = 0 Moho of hp vs ref.

## 4. Sediment has no element state — a real gap, honestly bounded

The brief asks for erosion and sediment to carry the elements. Erosion does (exact). Sediment
does not, and the complement bookkeeping silently books the eroded elements in the mantle term
until the sediment comes back as metasediment at the epoch's composition. Since the top layer
becomes enriched by migration, erosion now removes more heat per mass than metasediment brings
back (at the start already ~9% more, heat-weighted), and the mantle gets the difference
(warmer T_p). **Change:** log the heat production of eroded crust per mass relative to the
epoch's (a direct measure of the effect), and discuss it in the results; sediment element state
is a follow-up (decision for Sebastian).

## 5. D as a function of the restite's degree, not of the actual temperature — fine

The residue's retention `ρ_j(g)` uses the temperature on the melt-fraction curve at degree `g`.
For fertile processing that is the actual temperature (up to 950 °C, above which D is at its UHT
value anyway). For a restite of mixed history it is the shared degree's temperature — the same
approximation as one degree per layer. Monotonic: ρ falls with g, so remelting never puts
elements back into the residue.

## 6. Latent heat: one mode — fine, but test the sign and the steady state

A single-mode projection cannot resolve where the cold spot sits, but the Moho temperature is
the model's only thermal state, and the mode is the one the lag already uses. The heat is
conserved in the column (release in the top layer) — only its projection on the Moho changes.
Check in a test that a melt that does not move (same depth) gives zero, and that with the lag
off nothing changes.

## 7. Bit-for-bit with the switches off — check the subtle paths

The inventories must not enter Ward's merge criterion (else the layer geometry changes), the
state hash (else hashes differ while the state is the same), or anything else. The `mixed`
correction must only touch the inventories. **Change:** the hash includes the inventories only
when `thermal.crust_heat_layers` is on; the plan's bit-for-bit test is with both switches off.

## 8. Withheld can be negative in a cell

Removing a depleted base (thinning from below, foundering does not remove felsic) leaves a column
richer than `f`; its complement is negative. Summed over the planet it stays positive (the
crust as a whole never holds more than today's composition). Sum first, clamp the mantle's total
as before. Log the global withheld.

## 9. Expectations are honest about a small effect

Most continental melting in #281 happens in thick columns at ≥ 950 °C ("at the largest melt
fraction" was 3.1 of 4.0 Gt/yr after #269), i.e. UHT: there the partition is strong. But it only
moves heat within ~1% of the cells (> 50 km) plus normal columns at ~800–900 °C, where Th stays.
The mean continental Moho may change by only tens of K. That would be a result, not a failure:
it would say the melt pulse is limited by fertility (#270) and the long hot lower crust by the
thickness and the start heat, not by migration.
