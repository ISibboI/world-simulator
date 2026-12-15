# #230: independent check (summary)

An independent agent rechecked the code claims and recomputed key numbers from the cell dumps.

**Confirmed:**
- area ≥ 10⁻¹⁶ s⁻¹ 13.7 / 5.9 % at 4 / 6 subdivisions;
- the continental shares;
- orogenic-weak continent 32.4 / 15.6 %;
- 85 / 91 % of the deforming area weak, median viscosity exactly 10²⁷;
- the per-seed means;
- the Q3 numbers at 6 subdivisions;
- rigid blocks, the strength thresholds, the collision band (4 / 2 / 1 rings, full weakening at
  ≥ 1 % thickening);
- the missing rate threshold for sheet shortening vs the rift fabric's 10⁻¹⁵ s⁻¹.

**Corrected in the notes after the check:**
- the rift-fabric threshold (r ≥ 0.87 alone);
- magma weakening (×0.1 above plumes) added;
- the collision band's 1 % is per step (depends on dt), and `OROGENIC_THICKNESS` applies;
- first-order upwind mixing of the weak state (~u·L) added as a resolution term;
- "two states" holds only for the deforming set;
- small curvature errors and duplicate-sample cells in the rigid strain estimate;
- Q3: the integrals are at a fixed place in the plate frame (net crust flux, not parcel
  strain), 64 % of strained samples are rigid now, and ~15–20 % of the strain reverses (not a
  third);
- ocean rigidity is by construction;
- the GSRM threshold mismatch;
- F1 is a rate filter, not a net filter;
- the variants' significance: only F1 + F3 at 4 subdivisions is clearly significant with 4
  seeds (t ≈ 4); the others are suggestive.
