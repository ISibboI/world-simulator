//! Presets of the planet at the start of a run.
//!
//! Every run starts at **epoch 0**, right after the oceans rained out (4.0 Ga; #190, #239,
//! #245), with a **barren planet**. The default values of the parameter structs are those of a
//! living planet with vegetation and a biogenic ocean, the general mechanisms that a later
//! biosphere can switch on again (biotics are deferred, #190); the presets set the parameters of
//! the barren planet at its start on top, each with its physical reasoning. They are applied
//! before the `--set` overrides, so a single parameter can still be changed on top.
//!
//! - [`barren`]: a planet without life: bare land, no transpiration or root-zone soil water,
//!   rivers without root-bound banks (braided), no biogenic pelagic sediment, cloud nuclei or
//!   gases, and silicate weathering without plants.
//! - [`Start`]: the planet right after its oceans condensed. The Sun is that of epoch 0 (Gough,
//!   1981; it then brightens with the simulated time, #149); the ocean is 1.25 times today's
//!   ([`EARLY_OCEAN_FACTOR`]), there is no sediment yet, the sea floor is unaltered, and the
//!   exogenic carbon is a prescribed inventory ([`START_CARBON`]: 10 bar of CO₂ by the real
//!   laws in phase 1's 1.5× ocean, ~7.7 bar as the model counts it), or the CO₂ of
//!   `--co2`.
//!
//! The CO₂ of the start and its forcing are the start of the carbon cycle ([`crate::carbon`],
//! #154), which then changes them during the run (`--no-carbon-cycle` keeps the forcing).
//!
//! Starts at a later epoch, with a state invented for a planet with a history, were removed
//! (#245): the planet builds its continental cover, carbonate and carbon reservoirs itself.
//!
//! The time-dependent inputs evolve from epoch 0: the Sun ([`crate::sun`]), the day
//! ([`crate::rotation`]) and the radiogenic heat, which keeps the mantle hot (1550 °C at the
//! start, [`crate::tectonics::ThermalParams`], #208 phase 3).
//!
//! Not covered: dynamic vegetation, soils, ocean chemistry beyond the carbonate buffer, the
//! ocean's exchange of water with the mantle (#235).

use crate::carbon::CarbonParams;
use crate::climate::ClimateParams;
use crate::erosion::ErosionParams;
use crate::escape::EscapeParams;
use crate::math;
use crate::sun;
use crate::tectonics::TectonicParams;
use crate::temperature::TemperatureParams;

/// Earth's Bond albedo (CERES: 0.29–0.30; Stephens et al., 2015), to turn a change of the solar
/// constant into a change of absorbed sunlight.
pub const BOND_ALBEDO: f64 = 0.3;
/// Radiative forcing per e-fold of CO₂ in W/m² (Myhre et al., 1998: `F = 5.35 ln(C/C₀)`).
pub const CO2_FORCING_PER_E_FOLD: f64 = 5.35;
/// Curvature of the CO₂ forcing at high CO₂ in W/m² per e-fold squared (Byrne & Goldblatt,
/// 2014: `F = 5.32 ln(C/C₀) + 0.39 ln²(C/C₀)`, fitted over 200–10 000 ppmv; see
/// [`co2_forcing`]).
pub const CO2_FORCING_CURVATURE: f64 = 0.39;

/// Radiative forcing (W/m²) of CO₂ at `ratio` times the pre-industrial 280 ppm, relative to
/// it: Myhre et al. (1998), `5.35 ln r`, below today's CO₂, and with the quadratic term of Byrne
/// & Goldblatt (2014) above it, where the logarithmic fit underestimates the forcing (by a
/// quarter at 10 000 ppmv). Their fit reaches 10 000 ppmv (r ≈ 36); beyond, e.g. the ~0.5 bar
/// that a forcing of +61.8 W/m² needs, or the ~7 bar of the start, it is an extrapolation:
/// radiative–convective models with pressure broadening reach +61.8 W/m² with ~0.1–0.3 bar, so
/// the CO₂ of thick atmospheres is indicative. Smooth at `r = 1`.
///
/// Bounded below by [`ZERO_CO2_FORCING`], which `5.35 ln r` reaches at ~1 ppm: below, the
/// forcing stays at that of an atmosphere without CO₂ (also for `r = 0`).
pub fn co2_forcing(ratio: f64) -> f64 {
    let x = math::ln(ratio);
    (CO2_FORCING_PER_E_FOLD * x + CO2_FORCING_CURVATURE * x.max(0.0) * x.max(0.0))
        .max(ZERO_CO2_FORCING)
}

/// The CO₂ ratio at which [`co2_forcing`] reaches [`ZERO_CO2_FORCING`] (~1 ppm).
pub fn zero_co2_forcing_ratio() -> f64 {
    math::exp(ZERO_CO2_FORCING / CO2_FORCING_PER_E_FOLD)
}

/// The CO₂ ratio whose forcing is `forcing` (W/m²): the inverse of [`co2_forcing`]. At or
/// below [`ZERO_CO2_FORCING`], where every CO₂ under ~1 ppm has the same forcing, the largest
/// of them, [`zero_co2_forcing_ratio`].
pub fn co2_ratio_for_forcing(forcing: f64) -> f64 {
    if forcing <= ZERO_CO2_FORCING {
        return zero_co2_forcing_ratio();
    }
    let (a, b) = (CO2_FORCING_PER_E_FOLD, CO2_FORCING_CURVATURE);
    let x = if forcing <= 0.0 {
        forcing / a
    } else {
        // b x² + a x − F = 0, in the form without cancellation.
        2.0 * forcing / (a + (a * a + 4.0 * b * forcing).sqrt())
    };
    math::exp(x)
}
/// The forcing (W/m²) of an atmosphere without any CO₂, relative to today's: the lowest
/// greenhouse forcing that removing CO₂ can give. Radiative transfer puts the effect of all of
/// today's CO₂ at ~30 W/m² (clear sky ~30–32 W/m²: Kiehl & Trenberth, 1997; van Wijngaarden &
/// Happer, 2020; ~20% of the 155 W/m² greenhouse effect: Lacis et al., 2010; Schmidt et al.,
/// 2010), about a fifth of the model's own greenhouse effect `σT⁴ − (A + B T)` = 155 W/m² at
/// 14.5 °C. Bounds [`Start::greenhouse_forcing`]: `5.35 ln(C/C₀)` diverges for `C → 0` and
/// reaches this value at ~1 ppm, below which the logarithmic fit does not hold (the absorption
/// of the 15 µm band is no longer saturated and the forcing tends to a finite limit).
pub const ZERO_CO2_FORCING: f64 = -30.0;

/// Sets the parameters of a planet without life, like Earth before land plants (and before
/// plankton for the pelagic sediment), on top of the struct defaults, which are those of a living
/// planet (#190). Every run is barren (#245); the living planet's values stay as the defaults of
/// the mechanisms, for a later biosphere. Measured against the living planet at epoch 4 (4 seeds,
/// 1000 Myr, #190): 1.3 K colder with 0.9% more permanent ice (bright land), 31% less rain on
/// land and 6% more arid land (less recycling), ~340 m lower land and ~2% less land (more
/// erosion: K ×2 and more runoff), and 50% more river sediment to the sea; see
/// `notes/issue-190/results.md`.
pub fn barren(
    erosion: &mut ErosionParams,
    climate: &mut ClimateParams,
    temperature: &mut TemperatureParams,
    carbon: &mut CarbonParams,
    escape: &mut EscapeParams,
) {
    // Bare rock, regolith and desert instead of today's vegetation. Snow-free land
    // surfaces have an albedo of ~0.15–0.2 under vegetation and ~0.3–0.4 bare
    // (deserts 0.35–0.45, granite 0.3, basalt 0.1–0.15), so the land mean rises by
    // ~0.1. The top of the atmosphere sees about half of a change of the surface
    // albedo (Donohoe & Battisti, 2011): +0.05 for the planetary albedo of land.
    temperature.land_albedo = 0.37;
    // No cloud nuclei of life (#204): no DMS sulfate or marine organics of plankton,
    // no secondary organic aerosol of plants and no smoke of wildfires. Sea salt,
    // volcanic sulfate and the dust of bare land remain (see [`crate::aerosol`]); the
    // clouds above bare land see its brighter surface (~0.3).
    temperature.aerosol.marine_biogenic = 0.0;
    temperature.aerosol.land_biogenic = 0.0;
    temperature.aerosol.land_surface_albedo = 0.3;
    // No forest that sticks out of seasonal snow and masks it (#207).
    temperature.snow_forest_cover = 0.0;
    // Without transpiration (~60% of today's land evapotranspiration; Jasechko et
    // al., 2013; Schlesinger & Jasechko, 2014) and without the water storage of a
    // root zone, less of the rain returns to the air. Fu's ω grows with plant
    // available water storage (Milly, 1994; Donohue et al., 2012); fits to catchments
    // range from ~1.4 (sparse cover) to ~3.5 (Zhang et al., 2004; Li et al., 2013).
    // The potential evaporation, a property of the air above a wet surface, stays.
    climate.budyko_omega = 1.6;
    // Hillslopes and channels without root cohesion or a protective cover: sediment
    // yields of humid regions were several times higher before land plants (Langbein &
    // Schumm, 1958; Schumm, 1968), and erosion rises steeply as vegetation cover
    // falls (Vanacker et al., 2007). Bedrock incision depends on vegetation only
    // indirectly, so K doubles (the low end of ×2–5). It applies to sediment as well
    // (its erodibility relative to bedrock is a lithological contrast and stays).
    // Rivers carry the runoff (`erosion.runoff_discharge`, #7), so the lower ω above
    // (less evapotranspiration, a larger runoff fraction) raises the discharge as
    // well: both effects make an abiotic planet erode more.
    erosion.erodibility *= 2.0;
    // Pre-vegetation rivers were braided and sheet-braided (Davies & Gibling, 2010;
    // Gibling & Davies, 2012), without the bank strength of roots and mud that makes
    // channels single-threaded (Tal & Paola, 2007; McMahon & Davies, 2018: alluvial
    // mudrock is scarce before land plants): wide, laterally unstable channels spread the sediment
    // over braidplains, the upper end of the alluvial diffusivities (10³–10⁴ m²/yr;
    // Paola et al., 1992).
    erosion.sediment_diffusivity = 1e4;
    // Inorganic carbonate only (#200): no pelagic ooze of coccoliths and foraminifera, so
    // all of it precipitates by saturation on the sea floor.
    carbon.precipitation.pelagic_share = 0.0;
    // Silicate weathering without plants (#154): roots, mycorrhiza and soil
    // organic acids speed up weathering several times; GEOCARB takes 1/4 of today's
    // rate before vascular plants (f_E = 0.25; Berner, 1994; Moulton & Berner, 1998:
    // 2–10×). Without roots the soil's CO₂ is the atmosphere's, so the weathering
    // follows the CO₂ directly instead of through the saturating law of a rooted
    // soil: `r^0.3` (Walker et al., 1981; GEOCARB's pre-plant law has `r^0.5`, which
    // overstates the dependence at the ~10³ times today's CO₂ of a young planet,
    // where the pH of the soil water limits it).
    carbon.plant_factor = 0.25;
    carbon.co2_exponent = 0.3;
    carbon.soil_co2_saturation = 0.0;
    // No photosynthetic O₂ and no methanogens: the reduced gases (#202) meet only
    // the O₂ that the escape leaves, and the CH₄ is abiotic alone.
    escape.gases.background_oxygen = 0.0;
    escape.gases.background_methane = 0.0;
}

/// The exogenic carbon (mol) of the start, in the atmosphere and the ocean (#245; Sebastian's
/// decision on #250: one explicit number of moles; [`CarbonParams::start_carbon`],
/// `--set carbon.start_carbon=`): 2.02 × 10²¹ mol, the CO₂ of 10 bar of CO₂ partial pressure
/// in the air (20 °C) in equilibrium with the ocean (10 °C), by the real laws (derivation:
/// `notes/issue-245/start_carbon.py`):
///
/// - atmosphere: `p = n M_CO₂ g / A` with p = 10⁶ Pa, M_CO₂ = 44.01 g/mol, g = 9.81 m/s² and
///   A = 4π (6371 km)² = 5.1006 × 10¹⁴ m² (the temperature does not enter): 1.181 × 10²¹ mol;
/// - ocean, the then 1.5× ocean (2.053 × 10²¹ kg; 1.25× since #208 phase 3, which keeps the
///   number of moles: ~10.7 bar by the real laws), salinity 35, 10 °C: dissolved CO₂ by
///   Henry's law with the fugacity, K₀ = 0.0439 mol/(kg atm) (Weiss, 1974) and the fugacity
///   coefficient 0.943 (Weiss's virial coefficient): 0.408 mol/kg; with today's alkalinity of
///   2.3 mmol/kg (the start has no carbonate to dissolve) and K₁, K₂ of Lueker et al. (2000)
///   the ocean is at pH 3.8 and holds 2.5 mmol/kg of HCO₃⁻ and ~10⁻⁸ of CO₃²⁻: DIC
///   0.411 mol/kg, 8.43 × 10²⁰ mol (an ocean saturated with calcite instead would hold
///   0.577 mol/kg, 2.37 × 10²¹ mol in all);
/// - together 2.025 × 10²¹ mol.
///
/// The model's own laws are those of a trace gas: it converts the atmosphere's moles to pCO₂
/// with the molar mass of air (29 g/mol) and partitions with a fixed solubility (0.04 mol/(kg
/// bar)) and buffer ([`crate::carbon::exogenic_carbon`]; #247 is to fix the conversion, #252 the
/// solubility's temperature), so it reads this inventory as **7.74 bar** of CO₂ (in the 1.25×
/// ocean), with a forcing
/// of +95.5 W/m², far beyond the fit of [`co2_forcing`] (valid to 36 times today's CO₂; this is
/// ~26 000 times; #243 is to derive the greenhouse effect from the atmosphere's composition and
/// pressure). The weathering laws are not made for bar-level CO₂ either (#251). The other gases
/// keep their background; #247 is to set their start explicitly. The climate model itself keeps
/// a 1 atm atmosphere (#243, #247).
///
/// Right after the oceans rained out, the carbon that a planet with a history keeps in
/// sedimentary carbonate and altered sea floor is still CO₂ of the atmosphere and the ocean
/// (Sleep & Zahnle, 2001; Zahnle et al., 2010; `notes/issue-208/early-co2-and-escape.md`). The
/// inventory lies between the 100–200 bar right after the steam atmosphere condensed (Zahnle et
/// al., 2010; ~110–290 bar, Miyazaki & Korenaga, 2022) and the ~0.01–1 bar of carbon-cycle
/// models at 4.0 Ga (Krissansen-Totton et al., 2018; Catling & Zahnle, 2020; up to 7 bar
/// without seafloor weathering): an early state that the run's own drawdown, mostly into the
/// unaltered sea floor, then reduces. Before #245 the start's CO₂ was derived (the forcing that
/// offsets the faint Sun, the carbonate of a generated sediment cover and the seafloor law's
/// alteration of the start's sea floor: ~1.7 bar, 5.2 × 10²⁰ mol plus the sea floor's share).
pub const START_CARBON: f64 = 2.02e21;

/// The ocean volume at the start relative to today's (#208; 1.5 in phase 1, #239; 1.25 since
/// phase 3, from the evidence on the water volume alone, not on freeboard:
/// `notes/issue-208/phase3/ocean-volume.md`). Hydrogen isotopes of 3.8 Ga seawater allow at most
/// ~26% more water than today (Pope et al., 2012, PNAS 109); a hotter mantle stores less water
/// (Dong et al., 2021, AGU Adv. 2: 2.3 ocean masses at today's 1600 K, 0.7 at 1900 K; at the
/// model's start, ~1820 K, ~1.1, so the ocean is larger only if the mantle now holds more than
/// ~1 ocean mass); subaerial land through most of Earth's history allows less than 1.5 oceans
/// at the start even with today's basins (Chotalia, Brodholt & Lithgow-Bertelloni, UCL). Larger
/// values rest on freeboard (Korenaga et al., 2017: net regassing of 3–4.5 × 10¹⁴ g/yr since
/// the early Proterozoic, with a hot mantle whose basins are not the model's) or on a mantle
/// whose water all came from regassing (Kurokawa et al., 2018: 2–3×). Simulated state: it
/// changes only by escape during a run (#210); regassing is #235.
///
/// The continental crust starts at today's ~40% (Sebastian's decision on #239): in Korenaga's
/// view the net crust volume was >80% of today's by the early Archean and near-steady after
/// (Armstrong, 1981; Korenaga, 2018; Guo & Korenaga, 2020), as in the model, whose crust volume
/// stays near-steady; zircon-based growth curves (Dhuime et al., 2012) are biased by
/// preservation. With today's crust, the hot mantle's thick sea floor (#208 phase 3) and 1.25
/// times the ocean the continents start under water and stay largely flooded for the first
/// ~100 Myr (in the direction of the mostly submerged Archean continents of Flament et al.,
/// 2008; results in `notes/issue-208/phase3/`).
pub const EARLY_OCEAN_FACTOR: f64 = 1.25;

/// The planet at the start of every run: epoch 0 (4.0 Ga, see [`crate::sun`]), right after the
/// oceans rained out, when the planet has cooled enough for plates and oceans.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Start {
    /// CO₂ relative to the pre-industrial 280 ppm (`--co2`), if given; otherwise the start's
    /// CO₂ follows from [`START_CARBON`]. Its forcing is taken as that of all gases at the
    /// start: with the reduced gases (#202) on, the CO₂ makes up what they do not give, so the
    /// start's CO₂ differs from it slightly (`--set carbon.start_carbon=` gives the CO₂
    /// exactly and wins over it).
    pub co2: Option<f64>,
}

impl Start {
    pub fn new(co2: Option<f64>) -> anyhow::Result<Self> {
        if let Some(co2) = co2 {
            anyhow::ensure!(co2 > 0.0, "the CO₂ ratio must be positive");
        }
        Ok(Self { co2 })
    }

    /// The solar constant (W/m²) at the start, from the brightening of the Sun on the main
    /// sequence (Gough, 1981): `S(t) = S₀ / (1 + 0.4 (1 − t/t₀))` for the age `t` of the Sun and
    /// its present age `t₀`; 0.74 S₀ at epoch 0. The sun model of the view
    /// ([`crate::sun::Sun`]) uses the same formula.
    pub fn solar_constant() -> f64 {
        sun::solar_constant(sun::age_of_run(0.0))
    }

    /// The greenhouse forcing (W/m²) of the CO₂ of `--co2`, relative to today's atmosphere:
    /// [`co2_forcing`], `5.35 ln(C/C₀)` (Myhre et al., 1998) with the quadratic term of Byrne &
    /// Goldblatt (2014) above today's CO₂, bounded below by [`ZERO_CO2_FORCING`]. `None`
    /// without it: the forcing then follows from [`START_CARBON`] when the planet is built.
    pub fn greenhouse_forcing(&self) -> Option<f64> {
        self.co2.map(|co2| co2_forcing(co2).max(ZERO_CO2_FORCING))
    }

    /// Sets the Sun of the start (from which it brightens during the run), the day that
    /// lengthens by tidal braking from the start's 13.2 h ([`crate::rotation::day_length`],
    /// #208) and, with `--co2`, the greenhouse forcing of the start, from which the carbon cycle
    /// goes on.
    pub fn apply_sun(&self, temperature: &mut TemperatureParams) {
        temperature.orbit.solar_constant = Self::solar_constant();
        temperature.day_length = 0.0;
        if let Some(forcing) = self.greenhouse_forcing() {
            temperature.greenhouse_forcing = forcing;
        }
    }

    /// Sets the initial state right after the oceans rained out (Sebastian's decision on #239):
    /// the larger ocean ([`EARLY_OCEAN_FACTOR`]); no sediment, since the planet has had no
    /// erosion history (no platform cover, margin prisms, pelagic sediment or their carbonate),
    /// so it builds its own from the first step; and an unaltered sea floor. The carbon of the
    /// cover's carbonate and of the sea floor's alteration is still CO₂ of the atmosphere and
    /// the ocean (before carbonate forms the carbon is still CO₂; Sleep & Zahnle, 2001; Zahnle
    /// et al., 2010): the exogenic carbon is [`START_CARBON`], unless `--co2` gives the CO₂.
    pub fn apply_state(&self, tectonics: &mut TectonicParams, carbon: &mut CarbonParams) {
        tectonics.ocean_volume *= EARLY_OCEAN_FACTOR;
        if self.co2.is_none() {
            carbon.start_carbon = START_CARBON;
        }
        carbon.unaltered_start = true;
    }
}

/// The parameters of a run: the defaults with the planet radius, then the presets ([`barren`]
/// and the [`Start`]), then the individual overrides `NAME=VALUE` (see [`Parameters::set`]).
pub struct Parameters {
    pub tectonics: TectonicParams,
    pub erosion: ErosionParams,
    pub climate: ClimateParams,
    pub temperature: TemperatureParams,
    pub carbon: CarbonParams,
    pub escape: EscapeParams,
}

impl Parameters {
    /// The defaults with the presets applied.
    pub fn new(planet_radius: f64, start: Start) -> Self {
        let mut parameters = Self {
            tectonics: TectonicParams::default(),
            erosion: ErosionParams {
                planet_radius,
                ..ErosionParams::default()
            },
            climate: ClimateParams::default(),
            temperature: TemperatureParams::default(),
            carbon: CarbonParams::default(),
            escape: EscapeParams::default(),
        };
        barren(
            &mut parameters.erosion,
            &mut parameters.climate,
            &mut parameters.temperature,
            &mut parameters.carbon,
            &mut parameters.escape,
        );
        start.apply_sun(&mut parameters.temperature);
        start.apply_state(&mut parameters.tectonics, &mut parameters.carbon);
        parameters
    }

    /// Overrides one parameter: `erosion.`, `climate.`, `temperature.`, `carbon.`, `escape.`,
    /// and `reduced.` (the reduced gases of the escape) select those parameters, anything else
    /// is a tectonic parameter.
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        if let Some(name) = name.strip_prefix("reduced.") {
            self.escape.gases.set(name, value)
        } else if let Some(name) = name.strip_prefix("escape.") {
            self.escape.set(name, value)
        } else if let Some(name) = name.strip_prefix("carbon.") {
            self.carbon.set(name, value)
        } else if let Some(name) = name.strip_prefix("erosion.") {
            self.erosion.set(name, value)
        } else if let Some(name) = name.strip_prefix("climate.") {
            self.climate.set(name, value)
        } else if let Some(name) = name.strip_prefix("temperature.") {
            self.temperature.set(name, value)
        } else {
            self.tectonics.set(name, value)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sun::{MAX_EPOCH, PRESENT_EPOCH, PRESENT_SOLAR_CONSTANT};

    const RADIUS: f64 = 6.371e6;

    /// The parameters printed with `Debug`, which prints every f64 exactly (shortest
    /// round-trip representation), so equal strings mean bit-identical parameters.
    fn fingerprint(parameters: &Parameters) -> [String; 6] {
        [
            format!("{:?}", parameters.tectonics),
            format!("{:?}", parameters.erosion),
            format!("{:?}", parameters.climate),
            format!("{:?}", parameters.temperature),
            format!("{:?}", parameters.carbon),
            format!("{:?}", parameters.escape),
        ]
    }

    /// The struct defaults: a living planet under today's Sun and atmosphere.
    fn defaults() -> Parameters {
        Parameters {
            tectonics: TectonicParams::default(),
            erosion: ErosionParams {
                planet_radius: RADIUS,
                ..ErosionParams::default()
            },
            climate: ClimateParams::default(),
            temperature: TemperatureParams::default(),
            carbon: CarbonParams::default(),
            escape: EscapeParams::default(),
        }
    }

    /// The defaults with the barren preset, without the start.
    fn barren_defaults() -> Parameters {
        let mut parameters = defaults();
        barren(
            &mut parameters.erosion,
            &mut parameters.climate,
            &mut parameters.temperature,
            &mut parameters.carbon,
            &mut parameters.escape,
        );
        parameters
    }

    /// The CO₂ forcing is Myhre's below today's CO₂, larger above, smooth at today's CO₂, and
    /// its inverse undoes it; offsetting the faint Sun of the start needs ~0.5 bar.
    #[test]
    fn co2_forcing_and_its_inverse() {
        assert_eq!(co2_forcing(1.0), 0.0);
        assert!((co2_forcing(0.5) - 5.35 * math::ln(0.5)).abs() < 1e-12);
        assert!(co2_forcing(2.0) > 5.35 * math::ln(2.0));
        // Byrne & Goldblatt (2014): 38.1 W/m² at 50 000 ppmv (with their 5.32).
        assert!((co2_forcing(50_000.0 / 280.0) - 38.1).abs() < 0.3);
        for forcing in [-17.8, -1.0, 0.0, 0.5, 3.7, 20.0, 61.8, 120.0] {
            let ratio = co2_ratio_for_forcing(forcing);
            assert!((co2_forcing(ratio) - forcing).abs() < 1e-9, "{forcing}");
        }
        // The forcing that offsets the faint Sun needs ~0.5 bar.
        let bar = co2_ratio_for_forcing(faint_sun_forcing()) * 280e-6;
        assert!((0.4..0.6).contains(&bar), "{bar}");
    }

    /// The forcing (W/m²) that offsets the faint Sun of the start, `(S₀ − S)(1 − α)/4`: +61.8.
    fn faint_sun_forcing() -> f64 {
        (PRESENT_SOLAR_CONSTANT - Start::solar_constant()) * (1.0 - BOND_ALBEDO) / 4.0
    }

    /// Without CO₂ the forcing is that of an atmosphere without any, not −∞: below ~1 ppm the
    /// forcing stays at [`ZERO_CO2_FORCING`], and the inverse gives the CO₂ where it is reached.
    #[test]
    fn co2_forcing_is_bounded_by_an_atmosphere_without_co2() {
        let zero = zero_co2_forcing_ratio();
        assert!((co2_forcing(zero) - ZERO_CO2_FORCING).abs() < 1e-9);
        for ratio in [0.0, 1e-9, 1e-4, 0.5 * zero] {
            assert_eq!(co2_forcing(ratio), ZERO_CO2_FORCING, "{ratio}");
        }
        assert!(co2_forcing(1.01 * zero) > ZERO_CO2_FORCING);
        for forcing in [ZERO_CO2_FORCING, -31.0, -1000.0, f64::NEG_INFINITY] {
            assert_eq!(co2_ratio_for_forcing(forcing), zero, "{forcing}");
        }
        assert!((co2_ratio_for_forcing(-29.0) - math::exp(-29.0 / 5.35)).abs() < 1e-15);
        // A start with traces of CO₂ only.
        let traces = Start::new(Some(1e-6)).unwrap();
        assert_eq!(traces.greenhouse_forcing(), Some(ZERO_CO2_FORCING));
    }

    /// The start (#208, #239, #245) sets exactly its parameters on top of the barren planet: the
    /// Sun of epoch 0, the 1.25× ocean, the exogenic carbon, an unaltered sea floor, and today's
    /// continental crust; `--co2` gives the forcing instead of the carbon.
    #[test]
    fn the_start_sets_only_its_parameters() {
        let started = Parameters::new(RADIUS, Start::default());
        let defaults = defaults();
        assert_eq!(
            started.tectonics.continental_fraction,
            defaults.tectonics.continental_fraction
        );
        assert_eq!(
            started.tectonics.ocean_volume,
            1.25 * defaults.tectonics.ocean_volume
        );
        assert_eq!(started.carbon.start_carbon, START_CARBON);
        assert!(started.carbon.unaltered_start);
        assert_eq!(
            started.temperature.orbit.solar_constant,
            Start::solar_constant()
        );
        assert_eq!(started.temperature.greenhouse_forcing, 0.0);
        let with_co2 = Parameters::new(RADIUS, Start::new(Some(10.0)).unwrap());
        assert_eq!(with_co2.carbon.start_carbon, 0.0);
        assert_eq!(with_co2.temperature.greenhouse_forcing, co2_forcing(10.0));
        // Undo the start and compare with the barren planet.
        let mut undone = Parameters::new(RADIUS, Start::default());
        let barren = barren_defaults();
        undone.tectonics.ocean_volume = barren.tectonics.ocean_volume;
        undone.carbon.start_carbon = barren.carbon.start_carbon;
        undone.carbon.unaltered_start = false;
        undone.temperature.orbit.solar_constant = barren.temperature.orbit.solar_constant;
        undone.temperature.greenhouse_forcing = barren.temperature.greenhouse_forcing;
        undone.temperature.day_length = barren.temperature.day_length;
        assert_eq!(fingerprint(&undone), fingerprint(&barren));
        assert!(Start::new(Some(0.0)).is_err());
        assert!(Start::new(Some(-1.0)).is_err());
    }

    #[test]
    fn the_young_sun_is_fainter() {
        let start = Start::solar_constant() / PRESENT_SOLAR_CONSTANT;
        // Epoch 0: 4.0 Ga, 0.57 Gyr after the zero age of the Sun.
        assert!((start - 0.741).abs() < 1e-3, "{start}");
        // Today after 4 Gyr, 1.2 S₀ at the latest end of a run.
        let at = |gyr: f64| sun::Sun::of_run(gyr * 1000.0).luminosity;
        assert!((at(PRESENT_EPOCH) - 1.0).abs() < 1e-12);
        assert!((at(0.5) - 0.766).abs() < 1e-3, "{}", at(0.5));
        assert!((at(MAX_EPOCH) - 1.2).abs() < 1e-9, "{}", at(MAX_EPOCH));
    }

    #[test]
    fn the_climate_follows_the_brightening_sun() {
        let parameters = Parameters::new(RADIUS, Start::default());
        let temperature = &parameters.temperature;
        // The start keeps its solar constant bit for bit.
        assert_eq!(
            temperature.solar_constant(0.0).to_bits(),
            temperature.orbit.solar_constant.to_bits()
        );
        for time in [37.5, 500.0, 1000.0, 4000.0, 5800.0] {
            // Later the sun model's, as the view shows it.
            let sun = crate::sun::Sun::of_run(time);
            let climate = temperature.solar_constant(time);
            assert!(
                (climate - sun.luminosity * PRESENT_SOLAR_CONSTANT).abs() < 1e-9,
                "{time} Myr: {climate} vs {}",
                sun.luminosity * PRESENT_SOLAR_CONSTANT
            );
            // About 1% brighter per 100 Myr (0.7% at the start, 0.9% today, 1.1% at the end).
            let per_100_myr =
                temperature.solar_constant(time + 100.0) / temperature.solar_constant(time);
            assert!((1.006..1.013).contains(&per_100_myr), "{per_100_myr}");
        }
        // An override of the solar constant is scaled by the brightening; `solar_brightening`
        // 0 keeps it.
        let mut parameters = Parameters::new(RADIUS, Start::default());
        parameters
            .set("temperature.solar_constant", 1300.0)
            .unwrap();
        let scaled = parameters.temperature.solar_constant(500.0);
        let expected = 1300.0 * crate::sun::Sun::of_run(500.0).luminosity
            / crate::sun::Sun::of_run(0.0).luminosity;
        assert!((scaled - expected).abs() < 1e-9, "{scaled} vs {expected}");
        parameters
            .set("temperature.solar_brightening", 0.0)
            .unwrap();
        assert_eq!(parameters.temperature.solar_constant(500.0), 1300.0);
    }

    /// The start's inventory is that of 10 bar of CO₂ in the air by its molar mass, with the
    /// ocean's share at 10 °C in phase 1's 1.5× ocean (`notes/issue-245/start_carbon.py`); the
    /// model counts it as ~7.7 bar in the start's 1.25× ocean, with a forcing far beyond the fit.
    #[test]
    fn the_start_carbon_is_ten_bar_of_co2() {
        let parameters = Parameters::new(RADIUS, Start::default());
        let ocean = crate::carbon::ocean_mass(parameters.tectonics.ocean_volume);
        let area = 4.0 * std::f64::consts::PI * RADIUS * RADIUS;
        // The derivation: the atmosphere by CO₂'s molar mass, the ocean's DIC of 0.411 mol/kg,
        // in the 1.5× ocean of phase 1 (the number of moles stayed when the ocean became 1.25×).
        let derivation_ocean = crate::carbon::ocean_mass(1.5 * 1.335e18);
        let derived = 1e6 * area / (9.81 * 0.04401) + 0.4108 * derivation_ocean;
        assert!((derived / START_CARBON - 1.0).abs() < 3e-3, "{derived:e}");
        // As the model counts it.
        let carbon = |bar: f64| {
            crate::carbon::exogenic_carbon(
                &parameters.carbon,
                bar / crate::carbon::REFERENCE_PRESSURE,
                ocean,
                area,
            )
        };
        assert!(carbon(7.65) < START_CARBON && START_CARBON < carbon(7.8));
        let forcing = co2_forcing(7.74 / crate::carbon::REFERENCE_PRESSURE);
        assert!((95.0..96.0).contains(&forcing), "{forcing}");
    }

    #[test]
    fn greenhouse_forcing_follows_co2() {
        // A doubling of CO₂: 3.7 W/m² (Myhre) plus 0.19 W/m² of the quadratic term.
        let doubled = Start::new(Some(2.0)).unwrap().greenhouse_forcing().unwrap();
        assert!((doubled - 3.895).abs() < 1e-3, "{doubled}");
        assert_eq!(Start::default().greenhouse_forcing(), None);
        let mut temperature = TemperatureParams::default();
        Start::new(Some(2.0)).unwrap().apply_sun(&mut temperature);
        assert_eq!(temperature.greenhouse_forcing, doubled);
        assert_eq!(temperature.orbit.solar_constant, Start::solar_constant());
        // The logarithmic fit reaches the atmosphere without CO₂ at ~1 ppm.
        let ppm = 280.0 * math::exp(ZERO_CO2_FORCING / CO2_FORCING_PER_E_FOLD);
        assert!((0.9..1.2).contains(&ppm), "{ppm}");
    }

    #[test]
    fn the_barren_preset_changes_only_its_parameters() {
        let living = defaults();
        let barren = barren_defaults();
        assert_eq!(barren.temperature.land_albedo, 0.37);
        assert_eq!(barren.temperature.aerosol.marine_biogenic, 0.0);
        assert_eq!(barren.temperature.aerosol.land_biogenic, 0.0);
        assert_eq!(barren.temperature.snow_forest_cover, 0.0);
        assert_eq!(barren.climate.budyko_omega, 1.6);
        assert_eq!(barren.erosion.erodibility, 2.0 * living.erosion.erodibility);
        assert_eq!(barren.erosion.sediment_diffusivity, 1e4);
        // Everything else stays: undo the preset's changes and compare.
        let mut undone = barren_defaults();
        undone.temperature.land_albedo = living.temperature.land_albedo;
        undone.temperature.aerosol = living.temperature.aerosol.clone();
        undone.temperature.snow_forest_cover = living.temperature.snow_forest_cover;
        undone.climate.budyko_omega = living.climate.budyko_omega;
        undone.erosion.erodibility = living.erosion.erodibility;
        undone.erosion.sediment_diffusivity = living.erosion.sediment_diffusivity;
        undone.carbon.plant_factor = living.carbon.plant_factor;
        undone.carbon.co2_exponent = living.carbon.co2_exponent;
        undone.carbon.soil_co2_saturation = living.carbon.soil_co2_saturation;
        undone.carbon.precipitation.pelagic_share = living.carbon.precipitation.pelagic_share;
        undone.escape.gases.background_oxygen = living.escape.gases.background_oxygen;
        undone.escape.gases.background_methane = living.escape.gases.background_methane;
        assert_eq!(fingerprint(&undone), fingerprint(&living));
    }

    #[test]
    fn overrides_win_over_presets() {
        let mut parameters = Parameters::new(RADIUS, Start::new(Some(10.0)).unwrap());
        assert!(
            (parameters.temperature.greenhouse_forcing
                - (5.35 * math::ln(10f64) + 0.39 * math::ln(10f64) * math::ln(10f64)))
            .abs()
                < 1e-12
        );
        parameters.set("climate.budyko_omega", 2.0).unwrap();
        parameters.set("temperature.land_albedo", 0.3).unwrap();
        parameters
            .set("temperature.greenhouse_forcing", 12.0)
            .unwrap();
        parameters
            .set("temperature.solar_constant", 1300.0)
            .unwrap();
        parameters.set("erosion.erodibility", 1e-7).unwrap();
        parameters.set("carbon.start_carbon", 1e20).unwrap();
        parameters.set("ocean_volume", 1.335e18).unwrap();
        assert_eq!(parameters.climate.budyko_omega, 2.0);
        assert_eq!(parameters.temperature.land_albedo, 0.3);
        assert_eq!(parameters.temperature.greenhouse_forcing, 12.0);
        assert_eq!(parameters.temperature.orbit.solar_constant, 1300.0);
        assert_eq!(parameters.erosion.erodibility, 1e-7);
        assert_eq!(parameters.carbon.start_carbon, 1e20);
        assert_eq!(parameters.tectonics.ocean_volume, 1.335e18);
        assert!(parameters.set("no_such_parameter", 1.0).is_err());
    }

    /// Global mean temperature (°C), mean temperature poleward of 60° and permanently frozen
    /// fraction of a planet with one continent, under the temperature parameters `temperature`.
    fn climate(mut temperature: TemperatureParams) -> (f64, f64, f64) {
        use crate::sphere::SphereMesh;
        use crate::temperature::TemperatureModel;
        let mesh = SphereMesh::icosphere(4);
        // Land between 30°S and 50°N at longitudes -60°..60°, the rest is ocean.
        let elevation: Vec<f64> = (0..mesh.len() as u32)
            .map(|cell| {
                let p = mesh.vertex(cell);
                let latitude = math::asin(p.z).to_degrees();
                let longitude = math::atan2(p.y, p.x).to_degrees();
                if (-30.0..50.0).contains(&latitude) && longitude.abs() < 60.0 {
                    300.0
                } else {
                    -4000.0
                }
            })
            .collect();
        temperature.spin_up_years = 60;
        let mut model = TemperatureModel::new(&mesh, temperature);
        model.update(&elevation, None, &[], None, 0.0);
        let fields = model.fields();
        let count = mesh.len() as f64;
        let global = fields.annual_mean.iter().sum::<f64>() / count;
        let polar: Vec<f64> = (0..mesh.len())
            .filter(|&c| mesh.vertex(c as u32).z.abs() > math::sin(60f64.to_radians()))
            .map(|c| fields.annual_mean[c])
            .collect();
        let polar = polar.iter().sum::<f64>() / polar.len() as f64;
        let frozen = fields.ice.iter().filter(|&&i| i > 0.5).count() as f64 / count;
        (global, polar, frozen)
    }

    /// The faint Sun of the start freezes the planet without a greenhouse forcing, and a forcing
    /// that offsets it keeps it temperate: the forcing is uniform while the missing sunlight is
    /// largest in the tropics, so the poles end up warmer than under today's Sun.
    #[test]
    fn a_greenhouse_forcing_resolves_the_faint_young_sun() {
        let living = |start: Start| {
            let mut temperature = TemperatureParams::default();
            start.apply_sun(&mut temperature);
            // Today's day, to compare the Sun and the forcing alone (the start's faster
            // rotation cools the poles by itself, #208).
            temperature.day_length = crate::rotation::PRESENT_DAY_LENGTH;
            climate(temperature)
        };
        let today = climate(TemperatureParams::default());
        let compensated =
            living(Start::new(Some(co2_ratio_for_forcing(faint_sun_forcing()))).unwrap());
        // The faint Sun alone, with today's atmosphere.
        let unforced = living(Start::new(Some(1.0)).unwrap());
        let barren = {
            let mut temperature = Parameters::new(RADIUS, Start::default()).temperature;
            temperature.greenhouse_forcing = faint_sun_forcing();
            temperature.day_length = crate::rotation::PRESENT_DAY_LENGTH;
            climate(temperature)
        };
        let all = format!("{today:?} {compensated:?} {unforced:?} {barren:?}");
        assert!(unforced.2 > 0.5 && unforced.0 < -10.0, "{all}");
        assert!((compensated.0 - today.0).abs() < 3.0, "{all}");
        assert!(compensated.1 > today.1 + 3.0, "{all}");
        assert!(compensated.2 < today.2, "{all}");
        // Bright bare land cools the planet.
        assert!(barren.0 < compensated.0, "{all}");
    }
}
