# #263: felsic budget (two seeds, `--material-budget`)

Seeds 0 and 1, 1000 Myr, main (`base-mb`, ee19ea7) and the branch (`final-mb`, ff6b274). The
log line `felsic crust/sediment (Gt/yr)` gives per phase the change of the felsic mass of the
crystalline crust / of the sediment mass. Means over the snapshots 500–1000 Myr:

| | main seed 0 | main seed 1 | branch seed 0 | branch seed 1 |
|---|---|---|---|---|
| substeps (arcs, subduction, collisions, foundering) | +2.4 / −2.9 | +3.6 / −3.1 | +3.0 / −4.5 | +2.3 / −4.9 |
| surface (erosion, deposition) | −4.0 / +4.2 | −3.9 / +4.2 | −3.8 / +5.2 | −5.0 / +6.8 |
| burial metamorphism | +0.8 / −0.8 | +0.6 / −0.7 | +0.5 / −0.5 | +1.1 / −1.1 |
| net | −0.9 / +0.6 | +0.3 / +0.4 | −0.2 / +0.2 | −1.6 / +0.8 |

(main's felsic numbers are in its old units, where 1.0 = continental crust.)

- Metamorphism moves sediment to felsic crust one to one on both: conserved.
- **Surface processes:** sediment gains more than the felsic crust loses, +0.2–0.3 Gt/yr on
  main and +1.4–1.8 Gt/yr on the branch. That is the mafic part of eroded crust, which becomes
  sediment (and felsic crust again when it is metamorphosed, accreted or stacked). On the
  branch continental crust is 37% mafic, so the share grows. Physically erosion takes the
  felsic upper crust and sediment is upper-crust-like; the tracer instead takes the column's
  mean composition (`Crust::thin_from_top`), so the column's mafic lower crust shrinks by
  erosion. This is the tracer artefact named in `results.md` §2; follow-up: erosion takes
  felsic material first.
- Felsic crust and sediment together stay within ±1 Gt/yr on both (the arcs add ~5 Gt/yr of
  felsic material at 0.63; subduction and subduction erosion take it away).
