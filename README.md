# World Simulator

A simulation of an Earth-like planet: plate tectonics, climate, water cycle and erosion on an
icosphere, with a 3D viewer (eframe/egui + wgpu). It runs as a desktop program
(`cargo run --release -- --help`; `--headless` for batch runs with PNG snapshots) and in the
browser: **https://isibboi.github.io/world-simulator/** (parameters as URL query parameters,
e.g. `?seed=3&subdivisions=5`). Without a seed, the desktop 3D view and the web page start a
new planet with a random seed; the parameter panel shows it, and the web page puts it into its
URL, so a reload or a shared link makes the same planet. `--headless` runs use seed 0 unless
given one.

Every run starts with a **barren planet right after its oceans rained out** (epoch 0, 4.0 Ga;
#190, #239, #245): a sun at 74% of today's brightness, which brightens with the simulated time
(~1% per 100 Myr), and a planet without life (bare land, no transpiration, braided rivers, no
biogenic pelagic sediment). The ocean holds 1.25 times today's water (a hotter mantle held less;
the continents, ~40% of the surface, start largely under water), there is no sediment yet, the
sea floor is unaltered, and the exogenic carbon is one prescribed inventory, 1.884 × 10²¹ mol:
10 bar of CO₂ in equilibrium with the ocean by the real laws, which the model's trace-gas laws
count as ~7.2 bar (#250, #247;
`--set carbon.start_carbon=` or `--co2` change it; `src/presets.rs`, `notes/issue-245/`). The
start's CO₂ sets its greenhouse forcing (far beyond the range of the forcing fit, #243; the
climate model keeps a 1 atm atmosphere); then a **carbon cycle** (#154) changes the CO₂ in every step: tectonic degassing (ridges, arcs, plumes, metamorphism) against silicate weathering on
land and seafloor weathering, the carbonate–silicate feedback that counters the brightening sun.
Each step logs the CO₂, the forcing and the fluxes (`carbon:` lines); `--no-carbon-cycle` keeps
the forcing of the start for the whole run, and `--set carbon.NAME=VALUE` changes its parameters
(`src/carbon.rs`, `notes/issue-154/`). Bare rock weathers into a thin **regolith** (#197) that
the rivers carry away: erosion is weathering-limited where the rock weathers slowly (cold or dry
bare highlands) and transport-limited where the regolith is thick, and the land weathering of the
carbon cycle follows the regolith (`--set erosion.regolith=0` turns it off; `src/erosion/regolith.rs`,
`notes/issue-197/`). The carbonate the cycle buries becomes **carbonate sediment** (#200): it
precipitates where the sea floor is most supersaturated (warm, shallow shelves), the plates carry
it, eroded carbonate dissolves and precipitates again, and the arc and metamorphic CO₂ follow the
carbonate that subducts or decarbonates (`--set carbon.carbonate_sediment=0` turns it off;
`src/carbonate.rs`, `notes/issue-200/`). The **mantle** starts hot (1550 °C potential
temperature, ~200 K above today's) and evolves (#208 phase 3): the decay of U, Th and K heats it
(3.7 times today's radiogenic heat at the start), the plates cool it through the sea floor (the
GDH1 plate model's heat flow of the sea floor's ages). A hotter mantle melts more at the ridges:
the oceanic crust is thicker (23 km at 1550 °C) and denser, the sea floor stands higher and
floods the continents, the ridges degas more CO₂ per area, and thick mafic crust founders faster.
Each snapshot logs a `mantle:` line (temperature, heat flows); `--set thermal.NAME=VALUE`
changes its parameters (`src/tectonics/thermal.rs`, `notes/issue-208/phase3/`). With **true polar wander**
(#219; `--set polar_wander=1`) the whole solid planet turns relative to its spin axis, at the rate
its rotational bulge's viscous readjustment allows, so that the mantle's sunken slabs (degree-2
geoid lows through the flow they drive) move towards the poles and slab-free regions towards the
equator; each snapshot logs a `polar wander:` line, and a `latitudes:` line with where the land
and the slabs lie (`src/tectonics/polar_wander.rs`, `notes/issue-219/`).

The planet builds its continental cover, carbonate and carbon reservoirs itself: starting at a
later epoch, with an invented state of a planet with a history (`--epoch`,
`--present-day-start`), and the modern living preset (`--biosphere modern`) were removed (#245).
A run ends at the latest 5904 Myr after the start (epoch 5.90), when the sun is 1.2 times as
bright as today: beyond, an ocean planet enters a runaway greenhouse, which the model does not
simulate, so a longer `--duration` is shortened to end there (#212).

## Supported browsers

The web version supports these platforms and browsers (current versions):

| Platform | Browsers |
| --- | --- |
| Desktop (Linux, macOS, Windows) | Firefox, Chrome, Safari (macOS) |
| Android | Chrome, Firefox |
| iOS / iPadOS | Safari (Chrome and Firefox on iOS use Safari's engine, WebKit, and behave like it) |

Other browsers built on the same engines (Chromium, Gecko, WebKit) usually work as well but are
not tested; Opera is not tested separately. The web version needs WebGL 2 (or WebGPU), module
Web Workers and WebAssembly; the frame history of the time bar is kept in IndexedDB (in memory
if the browser's storage is not available).

### Browser tests

`web/tests/browser_test.py` checks in one browser that the simulator loads (no error banner, the
simulation worker runs), that the 3D view draws the planet, and that the frame history is
stored in IndexedDB and read back. The workflow `.github/workflows/browser-tests.yml` runs it
on Linux (Chrome, Firefox, WebKit), Windows (Chrome, Firefox) and in an Android emulator set up
like a low-end phone (Chrome, Firefox). It runs only on request: by hand (Actions → Browser
tests → Run workflow), or on a pull request with the label `browser-tests`. The runners have no
GPU, so everything renders in software. Safari (macOS, iOS) is not tested in CI: WebKit on
GitHub's macOS runners has no working WebGL, so the 3D view cannot run there at all.
Safari's engine, WebKit, is covered by the Linux WebKit test. Locally, e.g.:

```sh
trunk build --release
pip install selenium pillow
python web/tests/browser_test.py --browser firefox --dist dist
```
