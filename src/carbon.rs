//! The long-term carbon cycle (#154): CO₂ of the atmosphere and ocean as a global state, with
//! sources from the tectonics and sinks by weathering, which sets the greenhouse forcing of the
//! temperature model in every step.
//!
//! On a planet without life, carbon leaves the interior by **tectonic degassing** (magmatic CO₂
//! at ridges, arcs and plumes, and decarbonation of buried and collided sediment) and returns to
//! the rock by **silicate weathering** followed by inorganic carbonate burial (on land: one C
//! per Ca or Mg released; Walker et al., 1981; Berner, 2004) and by the **alteration of young
//! oceanic crust** (seafloor weathering). Both sinks speed up as the climate warms and the CO₂
//! rises, which stabilises the climate while the sun brightens: the carbonate–silicate feedback.
//!
//! - **State**: the exogenic carbon `N` (mol) of the atmosphere and the ocean, which the fluxes
//!   change. The atmospheric CO₂ follows from it ([`exogenic_carbon`]): the atmosphere holds
//!   `p A / (g M̄)`, the ocean `M (DIC₀ r^{1/3} + K₀ p)` (calcite-saturated, so the bicarbonate
//!   grows with the cube root of the CO₂).
//! - **Forcing**: [`crate::presets::co2_forcing`], with a quadratic term at high CO₂ (Byrne &
//!   Goldblatt, 2014). The CO₂ at the start follows from the start's forcing, so the start is
//!   continuous.
//! - **Sources** ([`Sources`]): coefficients (mol C per unit of a tectonic rate) from Earth's
//!   fluxes and rates, applied to the model's rates per step: new sea floor, subducted crust and
//!   sediment, the plumes' flux, and metamorphosed and collided sediment.
//! - **Sinks** ([`Sinks`]): silicate weathering of every land cell, kinetic (runoff, Arrhenius
//!   temperature, CO₂, lithology, plants) but limited by the supply of fresh rock from the
//!   erosion (`w = w_sup (1 − e^{−w_kin/w_sup})`); seafloor weathering per kg of new crust.
//! - **No calibration** (#232): one factor φ scales both kinetic laws ([`CarbonParams::phi`]),
//!   1 by default, i.e. the published laws as they are. The cycle acts from the first step, so
//!   the CO₂ moves from the start's towards where the sinks balance the planet's degassing.
//! - **Coupling**: an implicit (backward Euler) step for `ln r` with the temperature change the
//!   new forcing will cause predicted by a fixed sensitivity λ, which is stable at the 1 Myr
//!   step also when the feedback is faster than the step.
//!
//! See `notes/issue-154/plan.md` for the values and their sources.

use crate::carbonate::{CARBONATE_MOLAR_MASS, CO2_MOLAR_MASS, PrecipitationParams};
use crate::isostasy::OCEANIC_DENSITY;
use crate::mantle::{MantleParams, PHI_BINS, SlabLevel, SlabRecord};
use crate::math;
use crate::presets::{co2_forcing, co2_ratio_for_forcing};
use crate::tectonics::OCEANIC_THICKNESS;

/// Areal mass (kg/m²) of oceanic crust of normal thickness: the tectonics' reference thickness
/// and density. Ridge crust is thinner at slow spreading (#141), so the seafloor weathering
/// takes the new sea floor's area from the tectonics ([`TectonicDrivers::new_sea_floor_area`]);
/// this converts the per-kg parameters of the 7 km crust into per m² ones.
pub const NEW_CRUST_AREAL_MASS: f64 = OCEANIC_DENSITY * OCEANIC_THICKNESS;

/// Pre-industrial partial pressure of CO₂ in bar (280 ppm of a 1 bar atmosphere), the reference
/// of the CO₂ ratio `r`.
pub const REFERENCE_PRESSURE: f64 = 280e-6;
/// Mean molar mass of the air in kg/mol: a partial pressure `p` holds `p / (g M̄)` mol per m².
const AIR_MOLAR_MASS: f64 = 0.029;
/// Surface gravity in m/s².
const GRAVITY: f64 = 9.81;
/// Density of sea water in kg/m³.
pub const SEA_WATER_DENSITY: f64 = 1025.0;
/// Molar gas constant in J/(mol K).
const GAS_CONSTANT: f64 = 8.314;
/// 0 °C in K.
const ZERO_CELSIUS: f64 = 273.15;
/// Freezing point of sea water in °C: the coldest bottom water.
const SEA_WATER_FREEZING: f64 = -1.8;

/// Parameters of the carbon cycle; the defaults describe today's Earth (with plants, see
/// [`crate::presets::barren`] for the barren planet of every run). Rates in mol C per year.
#[derive(Clone, Debug)]
pub struct CarbonParams {
    /// Whether the CO₂ follows the carbon cycle (`--no-carbon-cycle` turns it off): otherwise
    /// the forcing stays that of the start, and the fluxes at that CO₂ are only logged.
    pub enabled: bool,
    /// Ridge degassing per kg of new oceanic crust (mol/kg): ~2 Tmol/yr on Earth's ~65 Gt/yr.
    pub ridge_carbon: f64,
    /// Arc degassing per kg of subducted oceanic crust from the mantle wedge's own carbon
    /// (mol/kg).
    pub wedge_carbon: f64,
    /// Share of the carbon of the altered oceanic crust (its seafloor uptake) that returns at
    /// arcs when it subducts, and the time (Myr) over which the uptake is averaged for the
    /// crust arriving at the trenches (about its mean age there).
    pub slab_return: f64,
    pub slab_age: f64,
    /// Arc degassing per kg of subducted sediment (mol/kg): its carbonate, about half returns.
    pub slab_sediment_carbon: f64,
    /// Plume degassing per m²/s of plume flux ([`crate::tectonics::Plume::flux`]), mol/yr per
    /// m²/s: 1 Tmol/yr for the model's typical ~9 plumes (0.036 m²/s). Only used with
    /// [`Self::tail_magma_carbon`] off.
    pub plume_carbon: f64,
    /// Whether the plume tails degas the CO₂ of the magma they actually add (#229):
    /// [`Self::tail_carbon`] per kg of tail crust ([`TectonicDrivers::tail_crust`]), so the
    /// source follows the tail magmatism (its lid factor, the plumes' fluxes). Off
    /// (`tail_magma_carbon=0`): #196's fixed [`Self::plume_carbon`] per plume flux, which
    /// implies ~0.8 mol C (~3.5 wt% CO₂) per kg of the tails' magma.
    pub tail_magma_carbon: bool,
    /// Degassing per kg of plume-tail crust (mol/kg; #229): 0.5 wt% CO₂, the middle of the
    /// 0.3–1 wt% of plume-enriched primary basalt (Dasgupta & Hirschmann 2010; Kīlauea ~0.7 wt%,
    /// Gerlach et al. 2002). More than the LIPs' [`Self::lip_carbon`]: tails melt less, so their
    /// melt is richer in the incompatible CO₂.
    pub tail_carbon: f64,
    /// Degassing per kg of crust emplaced by large igneous provinces (mol/kg; #106): the CO₂ of
    /// a plume head's magma, erupted and intruded (~0.3 wt% CO₂; basaltic magmas carry
    /// 0.1–0.5 wt%). Booked into the plume source in the step of the LIP, as a pulse. The tails'
    /// magma is [`Self::tail_carbon`]'s (or, with [`Self::tail_magma_carbon`] off,
    /// [`Self::plume_carbon`]'s, so their crust adds no carbon of its own).
    pub lip_carbon: f64,
    /// Metamorphic decarbonation per kg of sediment metamorphosed by burial or stacked in
    /// collisions (mol/kg).
    pub metamorphic_carbon: f64,
    /// Kinetic silicate weathering of felsic rock in mol Ca+Mg per m² and year at the reference
    /// temperature, today's CO₂, a runoff of 1 m/yr and with plants (scaled by
    /// [`Self::plant_factor`] and the runoff to the power of [`Self::runoff_exponent`]).
    pub land_weathering: f64,
    /// Weathering with the plants of today's land relative to [`Self::land_weathering`]: 1
    /// with plants, 0.25 on barren land.
    pub plant_factor: f64,
    /// Exponent of the CO₂ dependence of land weathering, and whether plants saturate it: with
    /// plants the dependence is `(2r / (1 + r))^e` (roots raise the soil's CO₂; GEOCARB), on
    /// barren land `r^e` (soil CO₂ is atmospheric). 1 or 0.
    pub co2_exponent: f64,
    pub soil_co2_saturation: f64,
    /// Exponent of the runoff (m/yr) in the kinetic weathering.
    pub runoff_exponent: f64,
    /// Activation energy of land weathering in J/mol and the temperature (°C) of
    /// [`Self::land_weathering`].
    pub activation_energy: f64,
    pub reference_temperature: f64,
    /// Kinetic weathering of basalt relative to felsic rock (5–10× faster).
    pub basalt_reactivity: f64,
    /// Ca + Mg content (mol/kg) of felsic and of basaltic rock; mixed crust is interpolated by
    /// its felsic fraction.
    pub felsic_cations: f64,
    pub basalt_cations: f64,
    /// Weatherable part of eroded sediment relative to fresh felsic rock.
    pub sediment_weatherable: f64,
    /// Kinetic weathering of bare rock relative to rock under regolith (#197): water runs off
    /// bare rock with little contact time, but still dissolves some of it. The kinetic rate is
    /// scaled by `b + (1 − b)(1 − bare)` with the bare fraction [`LandCell::bare`] (West 2012:
    /// weathering grows with the regolith's thickness and residence time; Gabet & Mudd 2009).
    pub bare_rock_weathering: f64,
    /// Seafloor weathering (#240: per m² of new sea floor): carbon taken up per m² of new sea
    /// floor (mol/m²) at today's CO₂ and the reference bottom water temperature (°C), `u₀`, its
    /// CO₂ exponent and activation energy (J/mol). The uptake saturates at
    /// [`Self::seafloor_max_areal_carbon`]. The default is #154's 0.015 mol per kg of new 7 km
    /// crust (~1.0 Tmol/yr on today's ~65 Gt/yr) times [`NEW_CRUST_AREAL_MASS`],
    /// ~3.05 × 10⁵ mol/m², so today's uptake is unchanged.
    pub seafloor_areal_carbon: f64,
    pub seafloor_co2_exponent: f64,
    pub seafloor_activation_energy: f64,
    pub seafloor_reference_temperature: f64,
    /// Carbonatable Ca + Mg of basalt (mol/kg), `X_cat`: what the altered part of the crust can
    /// bind as carbonate (#240, see `notes/issue-240/research.md`).
    pub seafloor_alterable_cations: f64,
    /// The depth (m) to which the carbonating alteration reaches, `d_alt`, at and below
    /// `seafloor_alteration_pressure_min` (bar of CO₂) and at and above
    /// `seafloor_alteration_pressure_max`; in between it is linear in log10(pCO₂) (#240).
    ///
    /// This is an **invented law**: CO₂-rich fluids carry carbon deeper before it is used up
    /// (Archean greenstones were carbonated ~1 km deep at North Pole, 3.5 Ga, and ~2.2 km at
    /// Cleaverville, 3.2 Ga, against ~0.5 km of today's sea floor), but nothing calibrates the
    /// dependence on the pressure. The defaults (500 m at 0.1 bar, 1000 m at 1 bar, 1500 m at
    /// 10 bar, 2000 m at 100 bar) were set by decision, not fitted.
    pub seafloor_alteration_depth_min: f64,
    pub seafloor_alteration_depth_max: f64,
    pub seafloor_alteration_pressure_min: f64,
    pub seafloor_alteration_pressure_max: f64,
    /// Latitude (degrees) poleward of which the annual-mean sea-surface temperature was the
    /// bottom water before the deep ocean's box model (#257); now only a diagnostic in the log.
    pub deep_water_latitude: f64,
    /// The deep ocean's box model, which sets the bottom water (#257).
    pub deep_ocean: crate::deep_ocean::DeepOceanParams,
    /// Dissolved inorganic carbon of the ocean at today's CO₂ (mol/kg) and the solubility of
    /// CO₂ (mol/(kg bar)).
    pub ocean_dic: f64,
    pub co2_solubility: f64,
    /// Global temperature change (K) per W/m² of forcing that the implicit step predicts for
    /// the next climate update; at least the model's own sensitivity (stability, see
    /// `notes/issue-154/plan.md`).
    pub climate_sensitivity: f64,
    /// Relative change of the runoff per kelvin that the implicit step predicts.
    pub runoff_sensitivity: f64,
    /// Whether the carbonate the cycle buries becomes carbonate sediment, carried by the plates
    /// (#200, see [`crate::carbonate`]): the land sink precipitates as carbonate on the sea floor,
    /// eroded carbonate is dissolved and precipitated again, and the arc and metamorphic sources
    /// follow the carbonate that actually subducts and decarbonates (`slab_carbonate_return`,
    /// [`crate::tectonics::TectonicParams::metamorphic_decarbonation`]) instead of the fixed
    /// `slab_sediment_carbon` and `metamorphic_carbon`. Off (`carbonate_sediment=0`): the
    /// cycle of #154 alone.
    pub carbonate_sediment: bool,
    /// Share of the subducted carbonate that returns at arcs; the rest goes into the mantle
    /// (20–80%: Dasgupta & Hirschmann 2010; Kelemen & Manning 2015).
    pub slab_carbonate_return: f64,
    /// Where the carbonate precipitates (see [`crate::carbonate`]).
    pub precipitation: PrecipitationParams,
    /// Whether the carbon of the altered oceanic crust is carried by the crust samples (#234,
    /// see [`crate::tectonics::CrustCarbon`]): the seafloor sink puts its carbon into the young
    /// sea floor, and the arcs return [`Self::slab_return`] of what the subducted crust actually
    /// holds (the rest goes into the mantle). Off (`altered_crust_samples=0`): #196's booked
    /// reservoir, whose arcs return the mean uptake of [`Self::slab_age`] per kg of subducted
    /// crust.
    pub altered_crust_samples: bool,
    /// Whether the sea floor of the start is unaltered (#208, epoch 0 right after the oceans
    /// rained out; needs [`Self::altered_crust_samples`]): it holds no carbon of alteration
    /// and takes up its own from the start's CO₂ ([`Self::start_carbon`]); otherwise it starts
    /// with the carbon the seafloor law gives sea floor of its age.
    pub unaltered_start: bool,
    /// The exogenic carbon (mol) of the start, in the atmosphere and the ocean (#245): the
    /// start's CO₂ and its forcing follow from it by the atmosphere–ocean partition
    /// ([`exogenic_carbon`]). 0 (the struct default) takes the start's CO₂ from the greenhouse
    /// forcing of the climate instead; the start sets [`crate::presets::START_CARBON`]
    /// (`--set carbon.start_carbon=`), unless `--co2` gives the start's CO₂.
    pub start_carbon: f64,
    /// Whether the carbonate that becomes crust (burial metamorphism, collisions, accretionary
    /// wedges) is carried by the crust samples as marble (#233, see
    /// [`crate::tectonics::CrustCarbon::marble`]; needs [`Self::carbonate_sediment`]): eroded,
    /// it dissolves like limestone; stacked again in a collision, a part decarbonates
    /// (metamorphic CO₂); subducted, it returns at arcs like subducted carbonate. Off
    /// (`marble=0`): #200's booked one-way sink "in crust".
    pub marble: bool,
    /// e-folding time (Myr) of the seafloor uptake with the crust's age: the sink is spread over
    /// the oceanic crust in proportion to its mass times `e^{−age/τ}` (alteration and carbonate
    /// veining mostly within the first 10–20 Myr; Alt & Teagle 1999, Coogan & Gillis 2018).
    pub alteration_time: f64,
    /// Scale of both kinetic weathering laws (> 0). 1 (the default, #232) takes the published
    /// laws as they are; nothing calibrates it. The laws' residual uncertainty (mainly the
    /// seafloor uptake ×3, the kinetics ×2, and the degassing coefficients ×2) would allow
    /// ~0.3–3 (`notes/issue-154/phi-barren.md`, `phi-modern.md`); where the sinks of the laws do
    /// not balance the model's degassing at the start's CO₂, the CO₂ moves to where they do.
    pub phi: f64,
    /// Time (Myr) over which the tectonic rates (of the degassing and of the new crust that the
    /// seafloor weathering alters) are smoothed: they jump with the grid. The smoothing starts
    /// from the rates of the first step.
    pub degassing_smoothing: f64,
    /// The mantle's reservoirs of carbon and water (#235, prefix `mantle.`).
    pub mantle: MantleParams,
}

impl Default for CarbonParams {
    fn default() -> Self {
        Self {
            enabled: true,
            carbonate_sediment: true,
            altered_crust_samples: true,
            unaltered_start: false,
            start_carbon: 0.0,
            marble: true,
            alteration_time: 10.0,
            slab_carbonate_return: 0.5,
            precipitation: PrecipitationParams::default(),
            ridge_carbon: 0.03,
            wedge_carbon: 0.015,
            slab_return: 0.5,
            slab_age: 100.0,
            slab_sediment_carbon: 0.15,
            plume_carbon: 1e12 / 0.036,
            tail_magma_carbon: true,
            tail_carbon: 0.005 / CO2_MOLAR_MASS,
            lip_carbon: 0.07,
            metamorphic_carbon: 0.5,
            land_weathering: 0.073,
            plant_factor: 1.0,
            co2_exponent: 0.4,
            soil_co2_saturation: 1.0,
            runoff_exponent: 0.65,
            activation_energy: 50e3,
            reference_temperature: 15.0,
            basalt_reactivity: 5.0,
            felsic_cations: 1.3,
            basalt_cations: 3.7,
            sediment_weatherable: 0.3,
            bare_rock_weathering: 0.1,
            seafloor_areal_carbon: 0.015 * NEW_CRUST_AREAL_MASS,
            seafloor_co2_exponent: 0.23,
            seafloor_activation_energy: 92e3,
            seafloor_reference_temperature: 2.0,
            seafloor_alterable_cations: 3.7,
            seafloor_alteration_depth_min: 500.0,
            seafloor_alteration_depth_max: 2000.0,
            seafloor_alteration_pressure_min: 0.1,
            seafloor_alteration_pressure_max: 100.0,
            deep_water_latitude: 55.0,
            deep_ocean: crate::deep_ocean::DeepOceanParams::default(),
            ocean_dic: 2.0e-3,
            co2_solubility: 0.04,
            climate_sensitivity: 0.8,
            runoff_sensitivity: 0.03,
            phi: 1.0,
            degassing_smoothing: 3.0,
            mantle: MantleParams::default(),
        }
    }
}

impl CarbonParams {
    /// Sets a parameter by its field name (`enabled` as 0 or 1).
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        if name == "enabled" {
            self.enabled = value != 0.0;
            return Ok(());
        }
        if name == "carbonate_sediment" {
            self.carbonate_sediment = value != 0.0;
            return Ok(());
        }
        if name == "altered_crust_samples" {
            self.altered_crust_samples = value != 0.0;
            return Ok(());
        }
        if name == "tail_magma_carbon" {
            self.tail_magma_carbon = value != 0.0;
            return Ok(());
        }
        if name == "marble" {
            self.marble = value != 0.0;
            return Ok(());
        }
        if name == "unaltered_start" {
            self.unaltered_start = value != 0.0;
            return Ok(());
        }
        if name == "phi" {
            anyhow::ensure!(
                value.is_finite() && value > 0.0,
                "carbon.phi must be positive and finite, not {value}"
            );
            self.phi = value;
            return Ok(());
        }
        let precipitation = &mut self.precipitation;
        let field = match name {
            "slab_carbonate_return" => &mut self.slab_carbonate_return,
            "start_carbon" => &mut self.start_carbon,
            "alteration_time" => &mut self.alteration_time,
            "carbonate_rate_constant" => &mut precipitation.rate_constant,
            "carbonate_reaction_order" => &mut precipitation.reaction_order,
            "carbonate_activation_energy" => &mut precipitation.activation_energy,
            "carbonate_reference_temperature" => &mut precipitation.reference_temperature,
            "carbonate_saturation_temperature" => &mut precipitation.saturation_temperature,
            "carbonate_pressure_depth" => &mut precipitation.pressure_depth,
            "thermocline_depth" => &mut precipitation.thermocline_depth,
            "carbonate_platform_top" => &mut precipitation.platform_top,
            "carbonate_pelagic_share" => &mut precipitation.pelagic_share,
            "carbonate_ccd" => &mut precipitation.ccd,
            "ridge_carbon" => &mut self.ridge_carbon,
            "wedge_carbon" => &mut self.wedge_carbon,
            "slab_return" => &mut self.slab_return,
            "slab_age" => &mut self.slab_age,
            "slab_sediment_carbon" => &mut self.slab_sediment_carbon,
            "plume_carbon" => &mut self.plume_carbon,
            "tail_carbon" => &mut self.tail_carbon,
            "lip_carbon" => &mut self.lip_carbon,
            "metamorphic_carbon" => &mut self.metamorphic_carbon,
            "land_weathering" => &mut self.land_weathering,
            "plant_factor" => &mut self.plant_factor,
            "co2_exponent" => &mut self.co2_exponent,
            "soil_co2_saturation" => &mut self.soil_co2_saturation,
            "runoff_exponent" => &mut self.runoff_exponent,
            "activation_energy" => &mut self.activation_energy,
            "reference_temperature" => &mut self.reference_temperature,
            "basalt_reactivity" => &mut self.basalt_reactivity,
            "felsic_cations" => &mut self.felsic_cations,
            "basalt_cations" => &mut self.basalt_cations,
            "sediment_weatherable" => &mut self.sediment_weatherable,
            "bare_rock_weathering" => &mut self.bare_rock_weathering,
            "seafloor_areal_carbon" => &mut self.seafloor_areal_carbon,
            "seafloor_co2_exponent" => &mut self.seafloor_co2_exponent,
            "seafloor_activation_energy" => &mut self.seafloor_activation_energy,
            "seafloor_reference_temperature" => &mut self.seafloor_reference_temperature,
            "seafloor_alterable_cations" => &mut self.seafloor_alterable_cations,
            "seafloor_alteration_depth_min" => &mut self.seafloor_alteration_depth_min,
            "seafloor_alteration_depth_max" => &mut self.seafloor_alteration_depth_max,
            "seafloor_alteration_pressure_min" => &mut self.seafloor_alteration_pressure_min,
            "seafloor_alteration_pressure_max" => &mut self.seafloor_alteration_pressure_max,
            "deep_water_latitude" => &mut self.deep_water_latitude,
            "deep_ocean_diffusivity" => &mut self.deep_ocean.diffusivity,
            "deep_ocean_overturning" => &mut self.deep_ocean.overturning,
            "ocean_dic" => &mut self.ocean_dic,
            "co2_solubility" => &mut self.co2_solubility,
            "climate_sensitivity" => &mut self.climate_sensitivity,
            "runoff_sensitivity" => &mut self.runoff_sensitivity,
            "degassing_smoothing" => &mut self.degassing_smoothing,
            _ => anyhow::bail!("unknown carbon parameter {name}"),
        };
        *field = value;
        Ok(())
    }

    /// The depth (m) of the carbonating alteration of new oceanic crust at the CO₂ partial
    /// pressure `pressure` (bar), `d_alt` (#240): linear in log10(pCO₂) between
    /// ([`Self::seafloor_alteration_pressure_min`], [`Self::seafloor_alteration_depth_min`]) and
    /// ([`Self::seafloor_alteration_pressure_max`], [`Self::seafloor_alteration_depth_max`]),
    /// constant outside, and not negative. An invented law (see the parameters). The caps
    /// take at most the thickness of the crust ([`Self::seafloor_max_areal_carbon`],
    /// [`crate::tectonics::Simulation::alter_sea_floor`]).
    pub fn alteration_depth(&self, pressure: f64) -> f64 {
        let (p_min, p_max) = (
            self.seafloor_alteration_pressure_min,
            self.seafloor_alteration_pressure_max,
        );
        // The depth never falls with the pressure (the implicit step needs sinks that rise
        // with the CO₂): a maximum below the minimum counts as the minimum.
        let d_min = self.seafloor_alteration_depth_min;
        let d_max = self.seafloor_alteration_depth_max.max(d_min);
        // Without a positive minimum pressure there is no log scale: the minimum depth.
        let depth = if pressure.is_nan()
            || pressure <= p_min
            || p_max <= p_min
            || p_min.is_nan()
            || p_min <= 0.0
        {
            d_min
        } else if pressure >= p_max {
            d_max
        } else {
            let share = math::ln(pressure / p_min) / math::ln(p_max / p_min);
            d_min + share * (d_max - d_min)
        };
        depth.max(0.0)
    }

    /// The carbon (mol/m²) that the crust of a sample of `density` (kg/m³) and `thickness` (m)
    /// can hold in its altered part when the alteration reaches `depth` (m):
    /// `X_cat ρ min(d_alt, thickness)` (#240). Thicker crust adds no capacity; thinner crust
    /// is altered through.
    pub fn alteration_capacity(&self, depth: f64, density: f64, thickness: f64) -> f64 {
        self.seafloor_alterable_cations.max(0.0) * density.max(0.0) * depth.min(thickness).max(0.0)
    }

    /// The most carbon (mol/m²) the seafloor weathering can put into new sea floor at the CO₂
    /// partial pressure `pressure` (bar), `u_max = X_cat ρ min(d_alt, H)` (#240): the alterable
    /// cations of the altered depth [`Self::alteration_depth`] of new crust (the tectonics'
    /// [`crate::isostasy::OCEANIC_DENSITY`] and [`crate::tectonics::OCEANIC_THICKNESS`]). Ridge
    /// crust is thinner at slow spreading (#141), but at least ~2.8 km (with the default
    /// `min_spreading_rate`), more than the deepest
    /// alteration (2 km by default), so the cap is the same; the samples' own capacity uses
    /// their thickness.
    pub fn seafloor_max_areal_carbon(&self, pressure: f64) -> f64 {
        self.alteration_capacity(
            self.alteration_depth(pressure),
            OCEANIC_DENSITY,
            OCEANIC_THICKNESS,
        )
    }

    /// [`Self::seafloor_max_areal_carbon`] per kg of new crust (mol/kg), `c_max = X_cat
    /// min(d_alt, H) / H`: a diagnostic, comparable to the crust samples' concentrations.
    pub fn seafloor_max_carbon(&self, pressure: f64) -> f64 {
        self.seafloor_max_areal_carbon(pressure) / NEW_CRUST_AREAL_MASS
    }

    /// The land weathering's dependence on the CO₂ ratio `r` (1 at `r = 1`).
    fn land_co2_factor(&self, ratio: f64) -> f64 {
        let base = if self.soil_co2_saturation > 0.0 {
            2.0 * ratio / (1.0 + ratio)
        } else {
            ratio
        };
        math::powf(base, self.co2_exponent)
    }
}

/// Cumulative tectonic quantities from which the degassing is computed, as the tectonics
/// reports them (see [`crate::tectonics::Simulation::carbon_drivers`]): masses in kg so far,
/// the plume flux now.
#[derive(Clone, Copy, Debug, Default)]
pub struct TectonicDrivers {
    /// New oceanic crust at ridges.
    pub new_sea_floor: f64,
    /// Area (m²) of the new sea floor: its thickness follows the spreading rate (#141), so it
    /// is not the mass over [`NEW_CRUST_AREAL_MASS`].
    pub new_sea_floor_area: f64,
    /// Subducted oceanic and transitional crust.
    pub subducted_crust: f64,
    /// Corrections (kg) of the new and the subducted crust for the degassing per melt (#208
    /// phase 3): the ridge degasses `ridge_carbon` per kg of `new_sea_floor + ridge_melt_extra`
    /// (the hotter mantle's melt carries less CO₂ per kg: its melting column grows less than
    /// its melt), the arcs' mantle wedge `wedge_carbon` per kg of `subducted_crust +
    /// wedge_extra` (per subducted area, at the areal mass of reference crust). 0 at the
    /// reference mantle temperature.
    pub ridge_melt_extra: f64,
    pub wedge_extra: f64,
    /// Subducted sediment.
    pub subducted_sediment: f64,
    /// Sediment metamorphosed by burial and stacked onto the upper plate in collisions.
    pub metamorphic_sediment: f64,
    /// Crust emplaced by large igneous provinces (#106).
    pub lip_crust: f64,
    /// Crust emplaced by the plume tails (#221; #229 degasses its CO₂).
    pub tail_crust: f64,
    /// Sum of the current plume fluxes in m²/s.
    pub plume_flux: f64,
    /// Carbonate (kg, #200) subducted (with the slab and by subduction erosion), and
    /// decarbonated by burial metamorphism and in collisions.
    pub subducted_carbonate: f64,
    pub decarbonated_carbonate: f64,
    /// Carbon (mol, #234) of the altered oceanic crust subducted (with the slab and by
    /// subduction erosion).
    pub subducted_altered: f64,
}

/// Degassing in mol C/yr.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sources {
    pub ridges: f64,
    pub arcs: f64,
    pub plumes: f64,
    pub metamorphic: f64,
}

impl Sources {
    pub fn total(&self) -> f64 {
        self.ridges + self.arcs + self.plumes + self.metamorphic
    }
}

/// Carbon removal in mol C/yr: silicate weathering on land (buried as carbonate in the ocean)
/// and seafloor weathering (carbonate in the altered crust).
#[derive(Clone, Copy, Debug, Default)]
pub struct Sinks {
    pub land: f64,
    pub seafloor: f64,
}

impl Sinks {
    pub fn total(&self) -> f64 {
        self.land + self.seafloor
    }
}

/// The state of the carbon cycle after a step, for the log and the statistics.
#[derive(Clone, Copy, Debug, Default)]
pub struct CarbonState {
    /// CO₂ relative to the pre-industrial 280 ppm, and as a partial pressure in bar.
    pub ratio: f64,
    pub pressure: f64,
    /// Greenhouse forcing of that CO₂ (W/m²), which the next climate update uses.
    pub forcing: f64,
    /// Exogenic carbon (mol) and the part of it in the atmosphere.
    pub carbon: f64,
    pub atmosphere: f64,
    pub sources: Sources,
    /// The sinks at the end of the step (the implicit step), i.e. with the new CO₂ and the
    /// predicted temperature change.
    pub sinks: Sinks,
    /// The scale of the kinetic laws ([`CarbonParams::phi`]).
    pub phi: f64,
    /// Temperature change (K) the step predicted for the next climate update.
    pub predicted_warming: f64,
    /// Bottom water temperature (°C) of the seafloor weathering.
    pub deep_water_temperature: f64,
    /// Share of the land weathering's supply limit that the kinetics use (0 to 1): near 1 the
    /// weathering is supply-limited.
    pub weathering_intensity: f64,
    /// New sea floor (m²/yr, smoothed like the degassing: the area that the seafloor weathering,
    /// the serpentinization and the seafloor oxidation act on, #141) and the degassing of the
    /// mantle at arcs and plumes (mol C/yr: the wedge's own carbon and the plumes', without
    /// recycled sediment and seafloor carbon), for the O₂ sinks of the escape (#210).
    pub new_sea_floor: f64,
    pub arc_plume_mantle_degassing: f64,
    /// The carbon buried in the step (mol/yr): as carbonate from the land weathering, which
    /// [`crate::carbonate`] precipitates, and in the altered sea floor. The sinks when the
    /// cycle is active; when it is off the degassing split in the proportion of the sinks, so
    /// that the fixed CO₂ is consistent with a balanced budget.
    pub land_burial: f64,
    pub seafloor_burial: f64,
    /// The arc degassing (mol/yr) by origin: the mantle wedge's own carbon, subducted sediment
    /// carbonate (or #154's fixed sediment term), and the altered oceanic crust.
    pub arc_wedge: f64,
    pub arc_carbonate: f64,
    pub arc_altered: f64,
    /// The seafloor weathering law's uptake (mol per m² of new sea floor, #240; at most
    /// [`CarbonParams::seafloor_max_areal_carbon`]) at the step's CO₂ and bottom water and the
    /// run's φ: what the sea floor of the start is given over its age (#234,
    /// [`crate::tectonics::Simulation::initialize_altered_carbon`]).
    pub seafloor_uptake: f64,
    /// The depth (m) of the carbonating alteration at the step's CO₂, and the cap of the
    /// seafloor uptake per m² of new sea floor and per kg of new crust (#240,
    /// [`CarbonParams::alteration_depth`], [`CarbonParams::seafloor_max_areal_carbon`],
    /// [`CarbonParams::seafloor_max_carbon`]).
    pub alteration_depth: f64,
    pub seafloor_max_areal_carbon: f64,
    pub seafloor_max_carbon: f64,
    /// Carbon (mol/yr) of the step's seafloor burial that found no room in the crust samples
    /// and stayed in the exogenic reservoir (#240, [`CarbonCycle::return_unplaced`]); already
    /// taken off [`Self::seafloor_burial`] and the seafloor sink.
    pub seafloor_unplaced: f64,
    /// The mantle's carbon (mol, #235; the budget's [`CarbonBudget::mantle`]) and the factor
    /// on the mantle sources, `N_m / N_ref` (1 with `mantle.carbon` off).
    pub mantle_carbon: f64,
    pub mantle_scale: f64,
    /// Mantle processed by melting (kg/yr): the mantle sources at the reference concentration
    /// over it (ridges, the arcs' wedge, plume tails, LIPs).
    pub processed_mantle: f64,
    /// Carbon into the mantle (mol/yr): the unreturned subducted carbonate and altered crust.
    pub deep_ingassing: f64,
    /// Share of the step's subducted altered crust's carbon and carbonate (with marble) that
    /// survived decarbonation (#235, 1 with the fixed shares).
    pub survived_altered: f64,
    pub survived_carbonate: f64,
}

/// Carbon reservoirs and cumulative flows of the cycle (mol), for the partition and the
/// closure with the sediment's carbonate (#200, see `notes/issue-200/plan.md` §4).
#[derive(Clone, Copy, Debug, Default)]
pub struct CarbonBudget {
    /// Exogenic carbon at the start.
    pub initial: f64,
    /// Degassed from the mantle so far: ridges, the mantle wedge at arcs, plumes.
    pub mantle_degassing: f64,
    /// Buried so far: as carbonate from the land weathering, and in the altered sea floor.
    pub land_burial: f64,
    pub seafloor_burial: f64,
    /// Carbon of the altered sea floor now (uptake less what subducted), and what subducted of
    /// it went into the mantle (the rest degassed at arcs).
    pub altered_crust: f64,
    pub altered_crust_to_mantle: f64,
    /// Carbonate that left the sediment and is not degassed yet (subducted, decarbonated), and
    /// carbon of the subducted altered crust (#234): the buffers that smooth the sources over
    /// `degassing_smoothing`.
    pub buffers: [f64; 3],
    /// Carbon of the subducted altered crust (#234) degassed at arcs and gone into the mantle
    /// so far, and the mantle wedge's arc degassing so far.
    pub altered_arcs: f64,
    pub altered_to_mantle: f64,
    pub wedge_arcs: f64,
    /// Subducted carbonate degassed at arcs and gone into the mantle so far, and decarbonated
    /// carbonate degassed so far.
    pub carbonate_arcs: f64,
    pub carbonate_to_mantle: f64,
    pub carbonate_metamorphic: f64,
    /// Carbonate (mol) that left the sediment before the cycle started (subducted or
    /// decarbonated while the planet was generated), which it never degasses.
    pub before_start: f64,
    /// Exogenic carbon given back by the reduced gases so far (#202: CH₄ destroyed less CH₄
    /// made).
    pub reduced_gases: f64,
    /// The mantle's carbon (#235): now (the start's plus what went into it less what it
    /// degassed, step by step) and at the start; 0 at the start with `mantle.carbon` off.
    pub mantle: f64,
    pub mantle_initial: f64,
    /// The parts of the buffers of subducted carbonate and of altered crust (`buffers[0]` and
    /// `buffers[2]`) that survived decarbonation (#235, `mantle.slab_thermal`): of what they
    /// release, the arcs return [`CarbonParams::slab_return`]'s share and the rest goes into
    /// the mantle; the other part returns at arcs in full.
    pub survived: [f64; 2],
}

impl CarbonState {
    /// One line for the log: CO₂, forcing, the sources and sinks in Tmol C/yr.
    pub fn summary(&self) -> String {
        let s = &self.sources;
        let k = &self.sinks;
        format!(
            "carbon: pCO₂ {:.4} bar ({:.1}× PAL), forcing {:+.2} W/m² | sources {:.2} Tmol/yr \
             (ridges {:.2}, arcs {:.2}, plumes {:.2}, metamorphic {:.2}) | sinks {:.2} (land \
             {:.2}, seafloor {:.2}) | φ {:.3}, weathering intensity {:.2}, bottom water {:.1} °C, \
             predicted ΔT {:+.3} K | exogenic carbon {:.3e} mol ({:.0}% in the air) | arcs: wedge \
             {:.2}, sediment {:.2}, altered crust {:.2} | seafloor cap: alteration depth {:.0} m, \
             {:.3e} mol/m² ({:.3} mol/kg), uptake {:.3e} mol/m², unplaced {:.3} Tmol/yr",
            self.pressure,
            self.ratio,
            self.forcing,
            s.total() / 1e12,
            s.ridges / 1e12,
            s.arcs / 1e12,
            s.plumes / 1e12,
            s.metamorphic / 1e12,
            k.total() / 1e12,
            k.land / 1e12,
            k.seafloor / 1e12,
            self.phi,
            self.weathering_intensity,
            self.deep_water_temperature,
            self.predicted_warming,
            self.carbon,
            100.0 * self.atmosphere / self.carbon,
            self.arc_wedge / 1e12,
            self.arc_carbonate / 1e12,
            self.arc_altered / 1e12,
            self.alteration_depth,
            self.seafloor_max_areal_carbon,
            self.seafloor_max_carbon,
            self.seafloor_uptake,
            self.seafloor_unplaced / 1e12,
        )
    }
}

/// One land cell as the weathering sees it.
#[derive(Clone, Copy, Debug)]
pub struct LandCell {
    /// Area in m².
    pub area: f64,
    /// Annual mean surface temperature in °C.
    pub temperature: f64,
    /// Runoff in m/yr.
    pub runoff: f64,
    /// Permanent ice cover, 0 to 1.
    pub ice: f64,
    /// Bedrock and sediment eroded from the cell in the step, in m/yr (≥ 0). The bedrock
    /// includes the rock turned into regolith (#197); the sediment excludes the regolith, which
    /// was counted when it was made.
    pub bedrock_erosion: f64,
    pub sediment_erosion: f64,
    /// Fraction of the step the cell's rock was bare of regolith (#197; 0 without regolith):
    /// water on bare rock runs off with little contact, so the kinetic rate scales with the
    /// covered fraction (see [`CarbonParams::bare_rock_weathering`]).
    pub bare: f64,
    /// Carbonate fraction of the eroded sediment (#200): it dissolves without taking up CO₂
    /// over the cycle, so it is not weatherable silicate.
    pub carbonate: f64,
    /// Carbonate mass fraction of the bedrock (#233: its marble): it dissolves without taking
    /// up CO₂ over the cycle, so it is not weatherable silicate.
    pub bedrock_carbonate: f64,
    /// Density of the bedrock in kg/m³.
    pub bedrock_density: f64,
    /// Mafic (basaltic) share of the bedrock, 0 to 1: one minus its felsic fraction.
    pub mafic: f64,
}

/// What one step of the carbon cycle needs of the planet.
pub struct StepInput<'a> {
    /// Length of the step in years.
    pub years: f64,
    pub drivers: TectonicDrivers,
    pub land: &'a [LandCell],
    /// Bottom water temperature in °C (before the predicted change).
    pub deep_water_temperature: f64,
    /// Change of the bottom water per kelvin of the predicted surface warming (#257): 1 while
    /// its source is above the freezing point, less once it is at it.
    pub deep_water_sensitivity: f64,
    /// Mass of the ocean in kg.
    pub ocean_mass: f64,
    /// Area of the planet in m².
    pub planet_area: f64,
    /// Change of the absorbed sunlight (W/m², global mean) from this step's climate update to
    /// the next, by the brightening sun.
    pub sunlight_change: f64,
    /// Net radiation at the top of the atmosphere (W/m²) of this step's climate update: the
    /// warming it has not reached yet is about [`CarbonParams::climate_sensitivity`] times it.
    pub toa_imbalance: f64,
    /// What subducted in the step by the slabs' thermal parameter (#235), and the mantle's
    /// potential temperature (°C): the slabs' deep shares of carbon follow their temperature.
    pub slab: SlabRecord,
    pub mantle_temperature: f64,
}

/// The per-cell parts of the land weathering that do not depend on the CO₂ or the temperature
/// change: supply limit (mol/m²/yr), the kinetic rate at φ = 1, r = 1 and no change, the
/// temperature in K, and the area.
#[derive(Clone, Debug)]
struct WeatheringCell {
    supply: f64,
    kinetic: f64,
    temperature: f64,
    area: f64,
}

/// The tectonic rates of a step in kg/yr: new and subducted oceanic crust, subducted sediment,
/// and metamorphosed or collided sediment.
#[derive(Clone, Copy, Debug, Default)]
struct Rates {
    ridge: f64,
    /// New crust (kg/yr) at the CO₂ per kg of the reference mantle's melt, and subducted crust
    /// at the areal mass of reference crust (see [`TectonicDrivers::ridge_melt_extra`]).
    ridge_melt: f64,
    wedge: f64,
    /// New sea floor (m²/yr).
    ridge_area: f64,
    subducted: f64,
    sediment: f64,
    metamorphic: f64,
}

impl Rates {
    /// `self + weight (other − self)`.
    fn towards(self, other: Rates, weight: f64) -> Rates {
        let mix = |a: f64, b: f64| a + weight * (b - a);
        Rates {
            ridge: mix(self.ridge, other.ridge),
            ridge_melt: mix(self.ridge_melt, other.ridge_melt),
            wedge: mix(self.wedge, other.wedge),
            ridge_area: mix(self.ridge_area, other.ridge_area),
            subducted: mix(self.subducted, other.subducted),
            sediment: mix(self.sediment, other.sediment),
            metamorphic: mix(self.metamorphic, other.metamorphic),
        }
    }
}

/// The carbon cycle (see the module documentation).
#[derive(Clone, Debug)]
pub struct CarbonCycle {
    params: CarbonParams,
    /// Exogenic carbon in mol.
    carbon: f64,
    /// CO₂ ratio of the current forcing, and the forcing (W/m²): exactly the start's until the
    /// CO₂ first changes.
    ratio: f64,
    forcing: f64,
    /// The drivers at the end of the last step.
    previous: Option<TectonicDrivers>,
    /// Simulated years so far.
    years: f64,
    /// Carbon of the altered oceanic crust that arrives at the trenches (mol/kg; #196's booked
    /// reservoir only): the seafloor uptake, averaged over [`CarbonParams::slab_age`] from the
    /// first step's. NaN before the first step.
    slab_carbon: f64,
    /// The tectonic rates smoothed over [`CarbonParams::degassing_smoothing`] from the first
    /// step's; `None` before it.
    smoothed: Option<Rates>,
    /// Reservoirs and cumulative flows (#200).
    budget: CarbonBudget,
    state: CarbonState,
}

impl CarbonCycle {
    /// The carbon cycle of a planet whose climate starts with the greenhouse `forcing` (W/m²),
    /// with an ocean of `ocean_mass` kg on a planet of `planet_area` m².
    pub fn new(params: CarbonParams, forcing: f64, ocean_mass: f64, planet_area: f64) -> Self {
        let ratio = co2_ratio_for_forcing(forcing);
        let carbon = exogenic_carbon(&params, ratio, ocean_mass, planet_area);
        let state = CarbonState {
            ratio,
            pressure: ratio * REFERENCE_PRESSURE,
            forcing,
            carbon,
            atmosphere: atmospheric_carbon(ratio, planet_area),
            phi: params.phi,
            deep_water_temperature: f64::NAN,
            alteration_depth: params.alteration_depth(ratio * REFERENCE_PRESSURE),
            seafloor_max_areal_carbon: params.seafloor_max_areal_carbon(ratio * REFERENCE_PRESSURE),
            seafloor_max_carbon: params.seafloor_max_carbon(ratio * REFERENCE_PRESSURE),
            ..CarbonState::default()
        };
        let mut cycle = Self {
            params,
            carbon,
            ratio,
            forcing,
            previous: None,
            years: 0.0,
            slab_carbon: f64::NAN,
            smoothed: None,
            budget: CarbonBudget {
                initial: carbon,
                ..CarbonBudget::default()
            },
            state,
        };
        cycle.start_mantle();
        cycle
    }

    pub fn params(&self) -> &CarbonParams {
        &self.params
    }

    /// Sets the exogenic carbon of the start to `total` mol (#245, [`CarbonParams::start_carbon`])
    /// before the first step: the CO₂ ratio, its forcing and the budget's initial carbon follow
    /// from the inventory by the atmosphere–ocean partition ([`exogenic_carbon`]). Returns the
    /// new forcing (W/m²).
    pub fn set_start_carbon(&mut self, total: f64, ocean_mass: f64, planet_area: f64) -> f64 {
        let x = solve_increasing(
            |x| exogenic_carbon(&self.params, math::exp(x), ocean_mass, planet_area) - total,
            math::ln(self.ratio),
        );
        let ratio = math::exp(x);
        let forcing = co2_forcing(ratio);
        self.carbon = total;
        self.ratio = ratio;
        self.forcing = forcing;
        self.budget.initial = total;
        self.state.ratio = ratio;
        self.state.pressure = ratio * REFERENCE_PRESSURE;
        self.state.forcing = forcing;
        self.state.carbon = total;
        self.state.atmosphere = atmospheric_carbon(ratio, planet_area);
        let pressure = self.state.pressure;
        self.state.alteration_depth = self.params.alteration_depth(pressure);
        self.state.seafloor_max_areal_carbon = self.params.seafloor_max_areal_carbon(pressure);
        self.state.seafloor_max_carbon = self.params.seafloor_max_carbon(pressure);
        self.start_mantle();
        forcing
    }

    pub fn state(&self) -> &CarbonState {
        &self.state
    }

    /// Simulated years so far (0 before the first step).
    pub fn years(&self) -> f64 {
        self.years
    }

    /// The reservoirs and cumulative flows (#200).
    pub fn budget(&self) -> &CarbonBudget {
        &self.budget
    }

    /// Records the tectonic drivers at the start of the run, so that the first step's degassing
    /// covers only that step.
    pub fn start(&mut self, drivers: TectonicDrivers) {
        self.previous = Some(drivers);
        self.budget.before_start =
            (drivers.subducted_carbonate + drivers.decarbonated_carbonate) / CARBONATE_MOLAR_MASS;
    }

    /// Sets the mantle's carbon of the start (#235): given, or the Earth-like total less the
    /// start's exogenic carbon. Before the first step.
    fn start_mantle(&mut self) {
        let mantle = &self.params.mantle;
        if mantle.carbon {
            let start = mantle.start_carbon_for(self.params.ridge_carbon, self.budget.initial);
            self.budget.mantle = start;
            self.budget.mantle_initial = start;
            self.state.mantle_carbon = start;
            self.state.mantle_scale = self.mantle_scale();
        }
    }

    /// The factor on the mantle sources (#235): `N_m / N_ref`, 1 with `mantle.carbon` off.
    fn mantle_scale(&self) -> f64 {
        let mantle = &self.params.mantle;
        let reference = mantle.reference_carbon(self.params.ridge_carbon);
        if mantle.carbon && reference > 0.0 {
            self.budget.mantle.max(0.0) / reference
        } else {
            1.0
        }
    }

    /// The share of the step's subducted carbon that survives decarbonation (#235), from the
    /// slabs' record by Φ: `(carbonate, marble, altered)` in mol by bin. Carbon that left the
    /// trench without a slab sample of its own (subduction erosion: `eroded`) takes the slabs'
    /// share; carbon that foundered with eclogite does not survive. Returns the survived carbon
    /// of `gained` mol (the step's subducted carbon of the kind).
    fn survived_carbon(
        &self,
        slab: &SlabRecord,
        mantle_temperature: f64,
        altered: bool,
        gained: f64,
    ) -> f64 {
        let mantle = &self.params.mantle;
        let (mut binned, mut survived) = (0.0, 0.0);
        for i in 0..PHI_BINS {
            let crust = if mantle.carbon_survives(SlabLevel::Crust, i, mantle_temperature) {
                1.0
            } else {
                0.0
            };
            if altered {
                binned += slab.altered[i];
                survived += crust * slab.altered[i];
            } else {
                let sediment = if mantle.carbon_survives(SlabLevel::Sediment, i, mantle_temperature)
                {
                    1.0
                } else {
                    0.0
                };
                binned += slab.carbonate[i] + slab.marble[i];
                survived += sediment * slab.carbonate[i] + crust * slab.marble[i];
            }
        }
        let foundered = if altered {
            slab.foundered.max(0.0)
        } else {
            0.0
        };
        let share = if binned > 0.0 {
            survived / binned
        } else {
            // No slab carbon of the kind: the crust level's share by subducted area.
            let area: f64 = slab.all_area.iter().sum();
            if area > 0.0 {
                (0..PHI_BINS)
                    .filter(|&i| mantle.carbon_survives(SlabLevel::Crust, i, mantle_temperature))
                    .map(|i| slab.all_area[i])
                    .sum::<f64>()
                    / area
            } else {
                1.0
            }
        };
        let eroded = (gained - binned - foundered).max(0.0);
        (survived + share * eroded).clamp(0.0, gained.max(0.0))
    }

    /// Whether the CO₂ follows the carbon cycle: it is enabled.
    fn active(&self) -> bool {
        self.params.enabled
    }

    /// Adds `carbon` mol to the exogenic carbon (negative: takes it): the carbon that the
    /// reduced gases (#202) gave back as CO₂ or took to make CH₄ in a step.
    pub fn exchange(&mut self, carbon: f64) {
        self.carbon += carbon;
        self.budget.reduced_gases += carbon;
        self.state.carbon = self.carbon;
    }

    /// Gives `carbon` mol of the last step's seafloor burial back to the exogenic carbon (#240):
    /// what found no room in the crust samples (see
    /// [`crate::tectonics::Simulation::alter_sea_floor`]). The step's seafloor sink and burial
    /// shrink by it (`years` long step), so the budget still closes. The CO₂ follows the
    /// exogenic carbon in the next step (as with [`Self::exchange`]).
    pub fn return_unplaced(&mut self, carbon: f64, years: f64) {
        if carbon <= 0.0 || years <= 0.0 {
            return;
        }
        self.carbon += carbon;
        self.budget.seafloor_burial -= carbon;
        let rate = carbon / years;
        let state = &mut self.state;
        state.carbon = self.carbon;
        state.seafloor_burial -= rate;
        state.sinks.seafloor -= rate;
        state.seafloor_unplaced += rate;
    }

    /// The forcing (W/m²) of the current CO₂.
    pub fn forcing(&self) -> f64 {
        self.forcing
    }

    /// Takes one step: degassing from the tectonics of the step, weathering from its climate
    /// and erosion, and the new CO₂ by the implicit step. Returns the greenhouse forcing for the
    /// next climate update: the new CO₂'s if the cycle is active, else the current.
    pub fn step(&mut self, input: &StepInput) -> f64 {
        let previous = self.previous.unwrap_or(input.drivers);
        self.previous = Some(input.drivers);
        self.years += input.years;
        let rate = |now: f64, before: f64| (now - before).max(0.0) / input.years;
        let drivers = input.drivers;
        // LIPs degas in the step they erupt (a pulse, not smoothed).
        let lip_crust = rate(drivers.lip_crust, previous.lip_crust);
        // The plumes' degassing from the mantle (mol/yr): their tails' (#229: the CO₂ of the
        // tail magma of the step, as it erupts and intrudes; else #196's per plume flux) and
        // their heads' LIPs. Neither is smoothed: the tail crust follows the plume fluxes, which
        // change over Myr, not with the grid, and the LIPs are pulses.
        // The mantle's carbon scales its sources (#235; exactly 1 with `mantle.carbon` off).
        let scale = self.mantle_scale();
        let (budget_degassed, budget_to_mantle) = (
            self.budget.mantle_degassing,
            self.budget.carbonate_to_mantle
                + self.budget.altered_to_mantle
                + self.budget.altered_crust_to_mantle,
        );
        let (tail_reference, lip_reference) = {
            let params = &self.params;
            let tails = if params.tail_magma_carbon {
                params.tail_carbon * rate(drivers.tail_crust, previous.tail_crust)
            } else {
                params.plume_carbon * drivers.plume_flux
            };
            (tails, params.lip_carbon * lip_crust)
        };
        let (tail_degassing, lip_degassing) = (scale * tail_reference, scale * lip_reference);
        // The slabs' deep shares follow their temperature (#235).
        let slab_thermal = self.params.mantle.carbon && self.params.mantle.slab_thermal;
        let gained_carbonate = (drivers.subducted_carbonate - previous.subducted_carbonate)
            .max(0.0)
            / CARBONATE_MOLAR_MASS;
        let gained_altered = (drivers.subducted_altered - previous.subducted_altered).max(0.0);
        let survived_gain = if slab_thermal {
            [
                self.survived_carbon(
                    &input.slab,
                    input.mantle_temperature,
                    false,
                    gained_carbonate,
                ),
                self.survived_carbon(&input.slab, input.mantle_temperature, true, gained_altered),
            ]
        } else {
            [gained_carbonate, gained_altered]
        };
        let raw = Rates {
            ridge: rate(drivers.new_sea_floor, previous.new_sea_floor),
            ridge_melt: rate(
                drivers.new_sea_floor + drivers.ridge_melt_extra,
                previous.new_sea_floor + previous.ridge_melt_extra,
            ),
            wedge: rate(
                drivers.subducted_crust + drivers.wedge_extra,
                previous.subducted_crust + previous.wedge_extra,
            ),
            ridge_area: rate(drivers.new_sea_floor_area, previous.new_sea_floor_area),
            subducted: rate(drivers.subducted_crust, previous.subducted_crust),
            sediment: rate(drivers.subducted_sediment, previous.subducted_sediment),
            metamorphic: rate(drivers.metamorphic_sediment, previous.metamorphic_sediment),
        };
        let cells = self.weathering_cells(input.land);
        let current_forcing = self.forcing;
        let x_now = math::ln(self.ratio);
        // The carbonate that left the sediment in the step goes into the buffers, which degas
        // a share per step (#200): mol/yr returning at arcs (and into the mantle) and
        // decarbonated.
        let carbonate = self.params.carbonate_sediment;
        let (carbonate_arcs, carbonate_metamorphic) = if carbonate {
            let params = &self.params;
            let release = if params.degassing_smoothing > 0.0 {
                -math::exp_m1(-input.years / (params.degassing_smoothing * 1e6))
            } else {
                1.0
            };
            let budget = &mut self.budget;
            let gained = [
                (drivers.subducted_carbonate - previous.subducted_carbonate).max(0.0),
                (drivers.decarbonated_carbonate - previous.decarbonated_carbonate).max(0.0),
            ];
            let mut released = [0.0; 2];
            for ((buffer, gained), released) in
                budget.buffers.iter_mut().zip(gained).zip(&mut released)
            {
                *buffer += gained / CARBONATE_MOLAR_MASS;
                *released = *buffer * release;
                *buffer -= *released;
            }
            let returned = params.slab_carbonate_return.clamp(0.0, 1.0);
            budget.carbonate_metamorphic += released[1];
            if slab_thermal {
                // Of the survived part the arcs return their share, the rest goes down; the
                // decarbonated part returns at arcs in full (#235).
                budget.survived[0] += survived_gain[0];
                let survived = budget.survived[0] * release;
                budget.survived[0] -= survived;
                let deep = (1.0 - returned) * survived;
                budget.carbonate_arcs += released[0] - deep;
                budget.carbonate_to_mantle += deep;
                (
                    (released[0] - deep) / input.years,
                    released[1] / input.years,
                )
            } else {
                budget.carbonate_arcs += returned * released[0];
                budget.carbonate_to_mantle += (1.0 - returned) * released[0];
                (
                    returned * released[0] / input.years,
                    released[1] / input.years,
                )
            }
        } else {
            (0.0, 0.0)
        };
        // The carbon of the subducted altered crust goes into its buffer likewise (#234):
        // mol/yr returning at arcs.
        let altered = self.params.altered_crust_samples;
        let altered_arcs = if altered {
            let params = &self.params;
            let release = if params.degassing_smoothing > 0.0 {
                -math::exp_m1(-input.years / (params.degassing_smoothing * 1e6))
            } else {
                1.0
            };
            let budget = &mut self.budget;
            budget.buffers[2] += (drivers.subducted_altered - previous.subducted_altered).max(0.0);
            let released = budget.buffers[2] * release;
            budget.buffers[2] -= released;
            let returned = params.slab_return.clamp(0.0, 1.0);
            if slab_thermal {
                budget.survived[1] += survived_gain[1];
                let survived = budget.survived[1] * release;
                budget.survived[1] -= survived;
                let deep = (1.0 - returned) * survived;
                budget.altered_arcs += released - deep;
                budget.altered_to_mantle += deep;
                (released - deep) / input.years
            } else {
                budget.altered_arcs += returned * released;
                budget.altered_to_mantle += (1.0 - returned) * released;
                returned * released / input.years
            }
        } else {
            0.0
        };
        let params = &self.params;
        // The mantle sources' coefficients at the mantle's carbon (#235).
        let ridge_carbon = scale * params.ridge_carbon;
        let wedge_carbon = scale * params.wedge_carbon;
        // Degassing without the slab's seafloor carbon (which depends on φ). With the carbonate
        // sediment, the sediment's carbon follows its carbonate (the buffers above).
        let degassing_of = |rates: &Rates| {
            let plumes = tail_degassing + lip_degassing;
            if carbonate {
                Sources {
                    ridges: ridge_carbon * rates.ridge_melt,
                    arcs: wedge_carbon * rates.wedge + carbonate_arcs,
                    plumes,
                    metamorphic: carbonate_metamorphic,
                }
            } else {
                Sources {
                    ridges: ridge_carbon * rates.ridge_melt,
                    arcs: wedge_carbon * rates.wedge + params.slab_sediment_carbon * rates.sediment,
                    plumes,
                    metamorphic: params.metamorphic_carbon * rates.metamorphic,
                }
            }
        };

        let params = &self.params;
        let phi = params.phi;
        // Smoothed over a few steps (the tectonic rates jump with the grid), from the first
        // step's.
        let weight = if params.degassing_smoothing > 0.0 {
            1.0 - math::exp(-input.years / (params.degassing_smoothing * 1e6))
        } else {
            1.0
        };
        let rates = match self.smoothed {
            Some(old) => old.towards(raw, weight),
            None => raw,
        };
        self.smoothed = Some(rates);
        let ridge_crust = rates.ridge;

        // The seafloor carbon returning at arcs (#196's booked reservoir): the slab's carbon,
        // from the first step's uptake on.
        // (Per kg of crust of normal thickness at first; then per kg of the crust made, whose
        // thickness follows the spreading rate, #141.)
        if self.slab_carbon.is_nan() {
            self.slab_carbon =
                seafloor_uptake(params, phi, x_now, input.deep_water_temperature, 0.0)
                    / NEW_CRUST_AREAL_MASS;
        }
        let slab_carbon = self.slab_carbon;
        let mut sources = degassing_of(&rates);
        let altered_crust_return = if altered {
            altered_arcs
        } else {
            params.slab_return * rates.subducted * slab_carbon
        };
        sources.arcs += altered_crust_return;
        let degassing = sources.total();

        let sinks_at = |x: f64, warming: f64| {
            sinks(
                params,
                &cells,
                rates.ridge_area,
                (input.deep_water_temperature, input.deep_water_sensitivity),
                phi,
                x,
                warming,
            )
        };
        // The equilibrium temperature change the forcing of `x` would bring: the change of the
        // forcing and the sunlight, and the warming the last update has not reached yet.
        let warming = |x: f64| {
            params.climate_sensitivity
                * (co2_forcing(math::exp(x)) - current_forcing
                    + input.sunlight_change
                    + input.toa_imbalance)
        };
        let active = self.active();
        let x_new = if active {
            let ocean_mass = input.ocean_mass;
            let area = input.planet_area;
            let target = self.carbon + input.years * degassing;
            let excess = |x: f64| {
                exogenic_carbon(params, math::exp(x), ocean_mass, area)
                    + input.years * sinks_at(x, warming(x)).0.total()
                    - target
            };
            solve_increasing(excess, x_now)
        } else {
            x_now
        };
        // Inactive, the sinks are those of the step's climate.
        let predicted = if active { warming(x_new) } else { 0.0 };
        let (sinks, intensity) = sinks_at(x_new, predicted);
        if active {
            // The carbon balance of the step: what the implicit step conserves.
            self.carbon += input.years * (degassing - sinks.total());
            self.ratio = math::exp(x_new);
        }
        // What is buried: the sinks, or with the cycle off the degassing in their proportion.
        let (land_burial, seafloor_burial) = if active {
            (sinks.land, sinks.seafloor)
        } else if sinks.total() > 0.0 {
            let land = degassing * sinks.land / sinks.total();
            (land, degassing - land)
        } else {
            (degassing, 0.0)
        };
        {
            let budget = &mut self.budget;
            let years = input.years;
            budget.mantle_degassing +=
                years * (sources.ridges + wedge_carbon * rates.wedge + sources.plumes);
            if !carbonate {
                // The fixed sediment terms count as degassed from the mantle (no carbonate is
                // tracked).
                budget.mantle_degassing += years
                    * (params.slab_sediment_carbon * rates.sediment
                        + params.metamorphic_carbon * rates.metamorphic);
            }
            budget.land_burial += years * land_burial;
            budget.seafloor_burial += years * seafloor_burial;
            budget.wedge_arcs += years * wedge_carbon * rates.wedge;
            if !altered {
                // #196's booked reservoir; with the samples (#234) the crust holds the carbon.
                let subducted = years * rates.subducted * slab_carbon;
                budget.altered_crust += years * seafloor_burial - subducted;
                budget.altered_crust_to_mantle += subducted - years * altered_crust_return;
            }
        }
        // The mantle's carbon (#235): what went into it less what it degassed in the step.
        let deep_ingassing = {
            let budget = &mut self.budget;
            let to_mantle = budget.carbonate_to_mantle
                + budget.altered_to_mantle
                + budget.altered_crust_to_mantle
                - budget_to_mantle;
            budget.mantle += to_mantle - (budget.mantle_degassing - budget_degassed);
            to_mantle / input.years
        };
        let processed_mantle = (params.ridge_carbon * rates.ridge_melt
            + params.wedge_carbon * rates.wedge
            + tail_reference
            + lip_reference)
            / params
                .mantle
                .reference_concentration(params.ridge_carbon)
                .max(1e-30);
        let survived_share = |survived: f64, gained: f64| {
            if gained > 0.0 { survived / gained } else { 1.0 }
        };
        // The law's uptake per m² of new sea floor at the step's CO₂ and bottom water, for the
        // sea floor of the start (#234).
        let law_seafloor_uptake = seafloor_uptake(
            params,
            phi,
            x_new,
            input.deep_water_temperature,
            input.deep_water_sensitivity * predicted,
        );
        if params.slab_age > 0.0 && ridge_crust > 0.0 {
            let uptake = sinks.seafloor / ridge_crust;
            let weight = 1.0 - math::exp(-input.years / (params.slab_age * 1e6));
            self.slab_carbon += weight * (uptake - self.slab_carbon);
        }
        if active {
            self.forcing = co2_forcing(self.ratio);
        }
        let forcing = self.forcing;
        self.state = CarbonState {
            ratio: self.ratio,
            pressure: self.ratio * REFERENCE_PRESSURE,
            forcing,
            carbon: self.carbon,
            atmosphere: atmospheric_carbon(self.ratio, input.planet_area),
            sources,
            sinks,
            phi,
            predicted_warming: predicted,
            deep_water_temperature: input.deep_water_temperature,
            weathering_intensity: intensity,
            new_sea_floor: rates.ridge_area,
            arc_plume_mantle_degassing: wedge_carbon * rates.wedge + tail_degassing + lip_degassing,
            land_burial,
            seafloor_burial,
            arc_wedge: wedge_carbon * rates.wedge,
            arc_carbonate: sources.arcs - wedge_carbon * rates.wedge - altered_crust_return,
            arc_altered: altered_crust_return,
            seafloor_uptake: law_seafloor_uptake,
            alteration_depth: params.alteration_depth(self.ratio * REFERENCE_PRESSURE),
            seafloor_max_areal_carbon: params
                .seafloor_max_areal_carbon(self.ratio * REFERENCE_PRESSURE),
            seafloor_max_carbon: params.seafloor_max_carbon(self.ratio * REFERENCE_PRESSURE),
            seafloor_unplaced: 0.0,
            mantle_carbon: self.budget.mantle,
            mantle_scale: scale,
            processed_mantle,
            deep_ingassing,
            survived_altered: survived_share(survived_gain[1], gained_altered),
            survived_carbonate: survived_share(survived_gain[0], gained_carbonate),
        };
        forcing
    }

    fn weathering_cells(&self, land: &[LandCell]) -> Vec<WeatheringCell> {
        let params = &self.params;
        land.iter()
            .filter(|cell| cell.ice < 1.0)
            .map(|cell| {
                let mafic = cell.mafic.clamp(0.0, 1.0);
                let cations =
                    params.felsic_cations + mafic * (params.basalt_cations - params.felsic_cations);
                let reactivity = 1.0 + mafic * (params.basalt_reactivity - 1.0);
                let supply = cell.bedrock_erosion
                    * cell.bedrock_density
                    * (1.0 - cell.bedrock_carbonate.clamp(0.0, 1.0))
                    * cations
                    + params.sediment_weatherable
                        * cell.sediment_erosion
                        * (1.0 - cell.carbonate.clamp(0.0, 1.0))
                        * crate::isostasy::SEDIMENT_ROCK_DENSITY
                        * params.felsic_cations;
                let kinetic = params.land_weathering
                    * params.plant_factor
                    * reactivity
                    * math::powf(cell.runoff.max(0.0), params.runoff_exponent)
                    * (1.0 - cell.ice)
                    * (1.0 - (1.0 - params.bare_rock_weathering) * cell.bare.clamp(0.0, 1.0));
                WeatheringCell {
                    supply,
                    kinetic,
                    temperature: cell.temperature + ZERO_CELSIUS,
                    area: cell.area,
                }
            })
            .filter(|cell| cell.supply > 0.0 && cell.kinetic > 0.0)
            .collect()
    }
}

/// Carbon (mol/m²) that new sea floor takes up at the CO₂ `e^x`, the bottom water temperature
/// `deep` (°C) plus `warming` (K) and the scale `phi` (#240): the kinetic uptake
/// `u = φ u₀ (CO₂ factor) (temperature factor)`, saturating softly at the cap
/// [`CarbonParams::seafloor_max_areal_carbon`] of that CO₂, `u_max (1 − e^{−u/u_max})`. The cap
/// rises with the CO₂, and so does the uptake (`c (1 − e^{−k/c})` grows with `c`), so the sinks
/// stay increasing in `x` for the implicit step.
fn seafloor_uptake(params: &CarbonParams, phi: f64, x: f64, deep: f64, warming: f64) -> f64 {
    let deep = (deep + warming).max(SEA_WATER_FREEZING) + ZERO_CELSIUS;
    let deep_reference = params.seafloor_reference_temperature + ZERO_CELSIUS;
    let kinetic = phi
        * params.seafloor_areal_carbon
        * math::exp(params.seafloor_co2_exponent * x)
        * math::exp(
            params.seafloor_activation_energy / GAS_CONSTANT * (1.0 / deep_reference - 1.0 / deep),
        );
    let max = params.seafloor_max_areal_carbon(math::exp(x) * REFERENCE_PRESSURE);
    if max > 0.0 {
        -max * math::exp_m1(-kinetic / max)
    } else {
        0.0
    }
}

/// The sinks (mol/yr) at the CO₂ `e^x` with a predicted temperature change `warming` (K), with
/// the share of the land's supply limit that is used.
fn sinks(
    params: &CarbonParams,
    cells: &[WeatheringCell],
    ridge_area: f64,
    (deep_water_temperature, deep_water_sensitivity): (f64, f64),
    phi: f64,
    x: f64,
    warming: f64,
) -> (Sinks, f64) {
    let co2 = params.land_co2_factor(math::exp(x));
    let runoff = math::exp(params.runoff_exponent * params.runoff_sensitivity * warming);
    let reference = params.reference_temperature + ZERO_CELSIUS;
    let activation = params.activation_energy / GAS_CONSTANT;
    let mut land = 0.0;
    let mut supply = 0.0;
    for cell in cells {
        let arrhenius =
            math::exp(activation * (1.0 / reference - 1.0 / (cell.temperature + warming)));
        let kinetic = phi * cell.kinetic * runoff * arrhenius * co2;
        land -= cell.area * cell.supply * math::exp_m1(-kinetic / cell.supply);
        supply += cell.area * cell.supply;
    }
    // New sea floor (m²/yr) times its uptake (mol/m²).
    let seafloor = ridge_area
        * seafloor_uptake(
            params,
            phi,
            x,
            deep_water_temperature,
            deep_water_sensitivity * warming,
        );
    let intensity = if supply > 0.0 { land / supply } else { 0.0 };
    (Sinks { land, seafloor }, intensity)
}

/// The root of an increasing function, starting the bracket at `start`: bisection to the
/// precision of f64.
fn solve_increasing(f: impl Fn(f64) -> f64, start: f64) -> f64 {
    let at_start = f(start);
    if at_start == 0.0 {
        return start;
    }
    // Expand the bracket away from the start in the direction of the root.
    let direction = if at_start > 0.0 { -1.0 } else { 1.0 };
    let mut step = 0.5;
    let mut near = start;
    let mut far = start + direction * step;
    let mut expansions = 0;
    while (f(far) > 0.0) == (at_start > 0.0) {
        near = far;
        step *= 2.0;
        far = start + direction * step;
        expansions += 1;
        if expansions > 60 {
            return far;
        }
    }
    let (mut low, mut high) = if direction > 0.0 {
        (near, far)
    } else {
        (far, near)
    };
    for _ in 0..200 {
        let middle = 0.5 * (low + high);
        if middle <= low || middle >= high {
            break;
        }
        if f(middle) > 0.0 {
            high = middle;
        } else {
            low = middle;
        }
    }
    0.5 * (low + high)
}

/// Carbon (mol) in the atmosphere at the CO₂ ratio `ratio` on a planet of `area` m².
fn atmospheric_carbon(ratio: f64, area: f64) -> f64 {
    ratio * REFERENCE_PRESSURE * 1e5 * area / (GRAVITY * AIR_MOLAR_MASS)
}

/// Exogenic carbon (mol) of the atmosphere and the ocean at the CO₂ ratio `ratio`.
pub fn exogenic_carbon(params: &CarbonParams, ratio: f64, ocean_mass: f64, area: f64) -> f64 {
    let ocean = ocean_mass
        * (params.ocean_dic * math::cbrt(ratio)
            + params.co2_solubility * ratio * REFERENCE_PRESSURE);
    atmospheric_carbon(ratio, area) + ocean
}

/// Mass of an ocean of `volume` m³ in kg.
pub fn ocean_mass(volume: f64) -> f64 {
    volume * SEA_WATER_DENSITY
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::presets::{ZERO_CO2_FORCING, zero_co2_forcing_ratio};

    const AREA: f64 = 5.1e14;

    /// The defaults with an infinite mantle (#235 off): the laws as before the reservoir.
    fn infinite() -> CarbonParams {
        let mut params = CarbonParams::default();
        params.mantle.carbon = false;
        params
    }
    const OCEAN: f64 = 1.37e21;

    /// The start's carbon (#245) is all in the exogenic inventory: the new CO₂ holds it,
    /// the budget starts from it, and the forcing is the new CO₂'s.
    #[test]
    fn start_carbon_raises_the_co2_and_the_inventory() {
        let mut cycle = CarbonCycle::new(infinite(), 60.0, OCEAN, AREA);
        let before = cycle.state().carbon;
        let forcing = cycle.set_start_carbon(before + 3.3e20, OCEAN, AREA);
        let state = *cycle.state();
        assert_eq!(state.carbon, before + 3.3e20);
        assert_eq!(cycle.budget().initial, state.carbon);
        let held = exogenic_carbon(cycle.params(), state.ratio, OCEAN, AREA);
        assert!((held - state.carbon).abs() < 1e-9 * state.carbon, "{held}");
        assert!(forcing > 60.0);
        assert_eq!(state.forcing, forcing);
        assert_eq!(co2_forcing(state.ratio), forcing);
    }

    #[test]
    fn todays_reservoirs() {
        let params = infinite();
        let atmosphere = atmospheric_carbon(1.0, AREA);
        // 600 GtC.
        assert!(
            (atmosphere * 12e-3 / 1e12 - 600.0).abs() < 30.0,
            "{atmosphere}"
        );
        let total = exogenic_carbon(&params, 1.0, OCEAN, AREA);
        // ~38 000 GtC of the ocean.
        assert!((2.5e18..4.0e18).contains(&total), "{total}");
    }

    /// Ridge crust thinner than normal (#141): the seafloor sink and the new sea floor follow
    /// the area, the ridge degassing the mass (the melt).
    #[test]
    fn seafloor_sink_follows_the_area_and_ridge_degassing_the_mass() {
        let land = vec![cell(15.0); 10];
        let params = CarbonParams {
            enabled: false,
            degassing_smoothing: 0.0,
            ..infinite()
        };
        let mut normal = CarbonCycle::new(params.clone(), 20.0, OCEAN, AREA);
        let mut thin = CarbonCycle::new(params, 20.0, OCEAN, AREA);
        normal.start(drivers(0.0, 1.0));
        thin.start(drivers(0.0, 1.0));
        for step in 1..=3 {
            let base = drivers(step as f64, 1.0);
            normal.step(&input(&land, base, 0.0));
            thin.step(&input(
                &land,
                TectonicDrivers {
                    new_sea_floor: 0.5 * base.new_sea_floor,
                    ..base
                },
                0.0,
            ));
            let (a, b) = (normal.state(), thin.state());
            assert!(a.sinks.seafloor > 0.0);
            assert!((b.sinks.seafloor / a.sinks.seafloor - 1.0).abs() < 1e-12);
            assert!((b.new_sea_floor / a.new_sea_floor - 1.0).abs() < 1e-12);
            assert!((b.sources.ridges / a.sources.ridges - 0.5).abs() < 1e-12);
        }
    }

    fn cell(temperature: f64) -> LandCell {
        LandCell {
            area: 1e12,
            temperature,
            runoff: 0.3,
            ice: 0.0,
            bedrock_erosion: 2e-5,
            sediment_erosion: 0.0,
            bedrock_density: 2800.0,
            mafic: 0.2,
            bare: 0.0,
            carbonate: 0.0,
            bedrock_carbonate: 0.0,
        }
    }

    fn input(land: &[LandCell], drivers: TectonicDrivers, toa_imbalance: f64) -> StepInput<'_> {
        StepInput {
            years: 1e6,
            drivers,
            land,
            deep_water_temperature: 2.0,
            deep_water_sensitivity: 1.0,
            ocean_mass: OCEAN,
            planet_area: AREA,
            sunlight_change: 0.0,
            toa_imbalance,
            slab: SlabRecord::default(),
            mantle_temperature: 1350.0,
        }
    }

    /// Cumulative drivers after `step` steps of `rate` times Earth's spreading.
    fn drivers(step: f64, rate: f64) -> TectonicDrivers {
        TectonicDrivers {
            new_sea_floor: step * 65e18 * rate,
            new_sea_floor_area: step * 65e18 * rate / NEW_CRUST_AREAL_MASS,
            subducted_crust: step * 65e18 * rate,
            ridge_melt_extra: 0.0,
            wedge_extra: 0.0,
            subducted_sediment: step * 2e18,
            metamorphic_sediment: step * 1e18,
            lip_crust: 0.0,
            // ~1 × 10¹² kg/yr of tail magma over steps of 1 Myr.
            tail_crust: step * 1e18,
            plume_flux: 0.03,
            subducted_carbonate: 0.0,
            decarbonated_carbonate: 0.0,
            subducted_altered: 0.0,
        }
    }

    /// A LIP's crust degasses `lip_carbon` per kg into the plume source in its step only; the
    /// other sources do not change.
    #[test]
    fn lip_crust_degasses_once_into_the_plume_source() {
        let land = vec![cell(15.0); 10];
        let params = CarbonParams {
            degassing_smoothing: 0.0,
            ..infinite()
        };
        let lip_carbon = params.lip_carbon;
        let mut plain = CarbonCycle::new(params.clone(), 20.0, OCEAN, AREA);
        let mut with_lip = CarbonCycle::new(params, 20.0, OCEAN, AREA);
        plain.start(drivers(0.0, 1.0));
        with_lip.start(drivers(0.0, 1.0));
        // 10⁶ km³ of basalt (~3 × 10¹⁸ kg) in the first step.
        let lip = 2.95e18;
        for step in 1..=2 {
            let base = drivers(step as f64, 1.0);
            plain.step(&input(&land, base, 0.0));
            with_lip.step(&input(
                &land,
                TectonicDrivers {
                    lip_crust: lip,
                    ..base
                },
                0.0,
            ));
            let (a, b) = (plain.state().sources, with_lip.state().sources);
            let expected = if step == 1 {
                lip_carbon * lip / 1e6
            } else {
                0.0
            };
            assert!(
                (b.plumes - a.plumes - expected).abs() <= 1e-9 * a.plumes,
                "{step}"
            );
            assert_eq!(
                (a.ridges, a.arcs, a.metamorphic),
                (b.ridges, b.arcs, b.metamorphic)
            );
        }
    }

    /// With `tail_magma_carbon` (#229) the tails degas `tail_carbon` per kg of the step's tail
    /// crust, whatever the plume flux; off, #196's `plume_carbon` per plume flux.
    #[test]
    fn plume_tails_degas_the_carbon_of_their_magma() {
        let land = vec![cell(15.0); 10];
        let params = CarbonParams {
            degassing_smoothing: 0.0,
            ..infinite()
        };
        assert!(params.tail_magma_carbon);
        // 0.5 wt% CO₂.
        assert!((params.tail_carbon * CO2_MOLAR_MASS - 0.005).abs() < 1e-12);
        let sources = |params: &CarbonParams, tail: f64, flux: f64| {
            let mut cycle = CarbonCycle::new(params.clone(), 20.0, OCEAN, AREA);
            cycle.start(drivers(0.0, 1.0));
            let base = drivers(1.0, 1.0);
            cycle.step(&input(
                &land,
                TectonicDrivers {
                    tail_crust: tail,
                    plume_flux: flux,
                    ..base
                },
                0.0,
            ));
            *cycle.state()
        };
        let tail = 3e18;
        for flux in [0.0, 0.03, 0.1] {
            let state = sources(&params, tail, flux);
            let expected = params.tail_carbon * tail / 1e6;
            assert!(
                (state.sources.plumes - expected).abs() <= 1e-12 * expected,
                "{flux}"
            );
            assert!(
                (state.arc_plume_mantle_degassing - state.arc_wedge - expected).abs()
                    <= 1e-9 * expected
            );
        }
        let off = CarbonParams {
            tail_magma_carbon: false,
            ..params.clone()
        };
        for tail in [0.0, 3e18] {
            let state = sources(&off, tail, 0.03);
            let expected = off.plume_carbon * 0.03;
            assert!((state.sources.plumes - expected).abs() <= 1e-12 * expected);
            // Main's order of the sum, bit for bit.
            assert_eq!(
                state.arc_plume_mantle_degassing.to_bits(),
                (state.arc_wedge + off.plume_carbon * 0.03 + off.lip_carbon * 0.0).to_bits()
            );
        }
        let mut set = infinite();
        set.set("tail_magma_carbon", 0.0).unwrap();
        set.set("tail_carbon", 0.2).unwrap();
        assert!(!set.tail_magma_carbon);
        assert_eq!(set.tail_carbon, 0.2);
    }

    /// The cycle acts from the first step (#232): the CO₂ moves at once where the sinks do not
    /// balance the sources; the implicit step conserves carbon; under steady drivers the CO₂
    /// settles where the sinks balance the sources; more degassing then raises it to a new
    /// balance without overshooting.
    #[test]
    fn active_start_conservation_and_response() {
        let land: Vec<LandCell> = (0..100).map(|i| cell(i as f64 * 0.3)).collect();
        let forcing = 20.0;
        let params = CarbonParams {
            degassing_smoothing: 0.0,
            // The fixed sediment terms (no carbonate is tracked here), and #196's booked
            // altered crust (no crust carries its carbon here).
            carbonate_sediment: false,
            altered_crust_samples: false,
            ..infinite()
        };
        assert_eq!(params.phi, 1.0);
        let mut cycle = CarbonCycle::new(params, forcing, OCEAN, AREA);
        cycle.start(drivers(0.0, 1.0));
        let first = cycle.step(&input(&land, drivers(1.0, 1.0), 0.0));
        assert_ne!(first, forcing, "the CO₂ moves from the first step");
        let settled = 400;
        for step in 2..=settled {
            let carbon = cycle.state().carbon;
            cycle.step(&input(&land, drivers(step as f64, 1.0), 0.0));
            let state = cycle.state();
            let balance = carbon + 1e6 * (state.sources.total() - state.sinks.total());
            assert!((state.carbon - balance).abs() <= 1e-9 * carbon);
        }
        let state = *cycle.state();
        assert_eq!(state.phi, 1.0);
        assert!(
            (state.sinks.total() / state.sources.total() - 1.0).abs() < 1e-3,
            "{state:?}"
        );

        // Twice the spreading from now on.
        let base = drivers(settled as f64, 1.0);
        let settled_ratio = state.ratio;
        let mut previous_ratio = state.ratio;
        let mut previous_rise = f64::INFINITY;
        for step in 1..80 {
            let carbon = cycle.state().carbon;
            let drivers = TectonicDrivers {
                new_sea_floor: base.new_sea_floor + step as f64 * 130e18,
                new_sea_floor_area: base.new_sea_floor_area
                    + step as f64 * 130e18 / NEW_CRUST_AREAL_MASS,
                subducted_crust: base.subducted_crust + step as f64 * 130e18,
                ..drivers((settled + step) as f64, 1.0)
            };
            cycle.step(&input(&land, drivers, 0.0));
            let state = cycle.state();
            let balance = carbon + 1e6 * (state.sources.total() - state.sinks.total());
            assert!((state.carbon - balance).abs() <= 1e-9 * carbon);
            let rise = math::ln(state.ratio / previous_ratio);
            assert!(rise >= -1e-12, "no overshoot");
            assert!(rise <= previous_rise + 1e-12, "monotone approach");
            previous_rise = rise;
            previous_ratio = state.ratio;
        }
        let state = cycle.state();
        assert!(
            state.ratio > 1.3 * settled_ratio,
            "{} {settled_ratio}",
            state.ratio
        );
        assert!((state.sinks.total() / state.sources.total() - 1.0).abs() < 0.05);
    }

    /// A climate that reaches only part of its equilibrium in an update (the mixed layer), with
    /// another sensitivity than the predicted one: after the degassing doubles, the forcing
    /// settles at its new balance without oscillating.
    #[test]
    fn lagged_climate_does_not_oscillate() {
        for (sensitivity, response) in [(0.6, 0.5), (1.0, 0.5), (0.8, 0.3)] {
            let params = CarbonParams {
                degassing_smoothing: 0.0,
                // #196's booked altered crust: no crust carries its carbon here.
                altered_crust_samples: false,
                ..infinite()
            };
            let mut cycle = CarbonCycle::new(params, 0.0, OCEAN, AREA);
            cycle.start(drivers(0.0, 1.0));
            let start = 10.0;
            let mut temperature = start;
            let mut forcing = 0.0;
            let mut forcings = Vec::new();
            // Settled under steady drivers first, then the degassing doubles.
            let settled = 400;
            let mut settled_forcing = 0.0;
            for step in 1..settled + 120 {
                let rate = if step <= settled { 1.0 } else { 2.0 };
                let doubled = (step - settled).max(0) as f64;
                let now = TectonicDrivers {
                    new_sea_floor: (step as f64 + doubled) * 65e18,
                    new_sea_floor_area: (step as f64 + doubled) * 65e18 / NEW_CRUST_AREAL_MASS,
                    subducted_crust: (step as f64 + doubled) * 65e18,
                    ..drivers(step as f64, 1.0)
                };
                let land: Vec<LandCell> = (0..50).map(|_| cell(temperature)).collect();
                let equilibrium = start + sensitivity * forcing;
                let imbalance = (equilibrium - temperature) / sensitivity;
                forcing = cycle.step(&input(&land, now, imbalance));
                // The climate update: part of the way to the new equilibrium.
                temperature += response * (start + sensitivity * forcing - temperature);
                if step == settled {
                    settled_forcing = forcing;
                }
                if rate > 1.0 {
                    forcings.push(forcing);
                }
            }
            let changes: Vec<f64> = forcings.windows(2).map(|w| w[1] - w[0]).collect();
            let reversals = changes
                .windows(2)
                .filter(|w| w[0] * w[1] < 0.0 && w[1].abs() > 1e-3)
                .count();
            assert_eq!(reversals, 0, "{sensitivity} {response}: {forcings:?}");
            assert!(*forcings.last().unwrap() > settled_forcing + 1.0);
        }
    }

    /// Without degassing the weathering draws the CO₂ down towards none, but the implicit step
    /// in ln r never makes it negative (the sinks vanish with the CO₂), and the forcing stops at
    /// that of an atmosphere without CO₂ ([`ZERO_CO2_FORCING`]) instead of diverging.
    #[test]
    fn co2_approaches_zero_without_negative_forcing_beyond_zero_co2() {
        let land = vec![cell(10.0); 50];
        let params = CarbonParams {
            degassing_smoothing: 0.0,
            ..infinite()
        };
        let start = ZERO_CO2_FORCING + 5.0;
        let mut cycle = CarbonCycle::new(params, start, OCEAN, AREA);
        cycle.start(drivers(0.0, 1.0));
        cycle.step(&input(&land, drivers(1.0, 1.0), 0.0));
        // The tectonics stops: no new sea floor, subduction or plumes.
        let stopped = TectonicDrivers {
            plume_flux: 0.0,
            ..drivers(1.0, 1.0)
        };
        let mut previous = cycle.state().ratio;
        for _ in 0..40 {
            let carbon = cycle.state().carbon;
            let forcing = cycle.step(&input(&land, stopped, 0.0));
            let state = cycle.state();
            assert!(forcing >= ZERO_CO2_FORCING, "{forcing}");
            assert!(
                state.ratio > 0.0 && state.ratio <= previous,
                "{}",
                state.ratio
            );
            assert!(state.carbon > 0.0 && state.carbon <= carbon);
            assert!(state.sinks.total() >= 0.0);
            let balance = carbon + 1e6 * (state.sources.total() - state.sinks.total());
            assert!((state.carbon - balance).abs() <= 1e-9 * carbon);
            previous = state.ratio;
        }
        assert!(cycle.state().ratio < 0.5 * zero_co2_forcing_ratio());
        assert_eq!(cycle.state().forcing, ZERO_CO2_FORCING);
    }

    /// Switched off, the CO₂ and the forcing stay, the fluxes are still computed.
    #[test]
    fn disabled_keeps_the_forcing() {
        let land = vec![cell(10.0); 10];
        let params = CarbonParams {
            enabled: false,
            ..infinite()
        };
        let mut cycle = CarbonCycle::new(params, 30.0, OCEAN, AREA);
        cycle.start(drivers(0.0, 1.0));
        for step in 1..40 {
            assert_eq!(
                cycle.step(&input(&land, drivers(step as f64, 1.0 + step as f64), 0.0)),
                30.0
            );
        }
        assert!(cycle.state().sources.total() > 0.0);
        assert!(cycle.state().phi.is_finite());
    }

    /// The carbonate that leaves the sediment (#200) goes into buffers, which degas it over
    /// `degassing_smoothing`: what was degassed (at arcs and metamorphic) and went into the
    /// mantle plus what the buffers hold is what left the sediment, and the sources follow it.
    #[test]
    fn carbonate_buffers_conserve_carbon() {
        let land = vec![cell(10.0); 20];
        let mut cycle = CarbonCycle::new(infinite(), 20.0, OCEAN, AREA);
        let with_carbonate = |step: f64| TectonicDrivers {
            subducted_carbonate: step * 1e11,
            decarbonated_carbonate: step * 5e10,
            ..drivers(step, 1.0)
        };
        cycle.start(with_carbonate(0.0));
        for step in 1..=30 {
            cycle.step(&input(&land, with_carbonate(step as f64), 0.0));
        }
        let budget = cycle.budget();
        let left = 30.0 * (1e11 + 5e10) / CARBONATE_MOLAR_MASS;
        let accounted = budget.buffers[0]
            + budget.buffers[1]
            + budget.carbonate_arcs
            + budget.carbonate_to_mantle
            + budget.carbonate_metamorphic;
        assert!((accounted / left - 1.0).abs() < 1e-12, "{accounted} {left}");
        assert!(budget.buffers[..2].iter().all(|&b| b > 0.0));
        // After ~10 smoothing times the sources reach the steady rates.
        let state = cycle.state();
        let metamorphic = 5e10 / CARBONATE_MOLAR_MASS / 1e6;
        assert!((state.sources.metamorphic / metamorphic - 1.0).abs() < 1e-3);
    }

    /// The subducted carbon of the altered crust (#234) degasses through its buffer:
    /// `slab_return` at arcs, the rest into the mantle, nothing created or lost, and the arc
    /// return never exceeds what subducted.
    #[test]
    fn altered_crust_buffer_conserves_carbon() {
        let land = vec![cell(10.0); 20];
        let mut cycle = CarbonCycle::new(infinite(), 20.0, OCEAN, AREA);
        let with_altered = |step: f64| TectonicDrivers {
            subducted_altered: step * 4e18,
            ..drivers(step, 1.0)
        };
        cycle.start(with_altered(0.0));
        let mut returned = 0.0;
        for step in 1..=30 {
            cycle.step(&input(&land, with_altered(step as f64), 0.0));
            let state = cycle.state();
            returned += state.arc_altered * 1e6;
            assert!(
                ((state.arc_wedge + state.arc_carbonate + state.arc_altered) / state.sources.arcs
                    - 1.0)
                    .abs()
                    < 1e-12
            );
        }
        let budget = cycle.budget();
        let left = 30.0 * 4e18;
        assert!((budget.altered_arcs / returned - 1.0).abs() < 1e-12);
        let accounted = budget.buffers[2] + budget.altered_arcs + budget.altered_to_mantle;
        assert!((accounted / left - 1.0).abs() < 1e-12, "{accounted} {left}");
        assert!(budget.altered_arcs <= 0.5 * left);
        assert_eq!(budget.altered_crust, 0.0);
        // After ~10 smoothing times the return reaches half the steady rate.
        let rate = 0.5 * 4e18 / 1e6;
        assert!((cycle.state().arc_altered / rate - 1.0).abs() < 1e-3);
    }

    /// Parameters with the mantle's carbon (#235) on and a given start.
    fn with_mantle(start: f64, slab_thermal: bool) -> CarbonParams {
        let mut params = CarbonParams::default();
        params.mantle.carbon = true;
        params.mantle.slab_thermal = slab_thermal;
        params.mantle.start_carbon = start;
        params
    }

    /// With the mantle at its reference inventory the first step's sources are the infinite
    /// mantle's bit for bit, and twice the inventory doubles the mantle sources (#235).
    #[test]
    fn mantle_carbon_scales_the_mantle_sources() {
        let land = vec![cell(10.0); 20];
        let off = infinite();
        let reference = off.mantle.reference_carbon(off.ridge_carbon);
        let first = |params: CarbonParams| {
            let mut cycle = CarbonCycle::new(params, 20.0, OCEAN, AREA);
            cycle.start(drivers(0.0, 1.0));
            cycle.step(&input(&land, drivers(1.0, 1.0), 0.0));
            *cycle.state()
        };
        let (a, b) = (first(off), first(with_mantle(reference, false)));
        assert_eq!(a.sources.ridges.to_bits(), b.sources.ridges.to_bits());
        assert_eq!(a.sources.arcs.to_bits(), b.sources.arcs.to_bits());
        assert_eq!(a.sources.plumes.to_bits(), b.sources.plumes.to_bits());
        assert_eq!(a.ratio.to_bits(), b.ratio.to_bits());
        let c = first(with_mantle(2.0 * reference, false));
        assert!((c.sources.ridges / a.sources.ridges - 2.0).abs() < 1e-12);
        assert!((c.arc_wedge / a.arc_wedge - 2.0).abs() < 1e-12);
        assert!((c.sources.plumes / a.sources.plumes - 2.0).abs() < 1e-12);
        assert!(c.processed_mantle > 0.0);
        assert!((c.processed_mantle / a.processed_mantle - 1.0).abs() < 1e-12);
    }

    /// The mantle's carbon gains what goes into it and loses what it degasses, step by step,
    /// and relaxes to the inventory at which its degassing balances the deep carbon (#235).
    #[test]
    fn mantle_carbon_closes_and_relaxes() {
        let land = vec![cell(10.0); 20];
        let params = with_mantle(1.5e22, false);
        let reference = params.mantle.reference_carbon(params.ridge_carbon);
        let mut cycle = CarbonCycle::new(params, 20.0, OCEAN, AREA);
        let with_altered = |step: f64| TectonicDrivers {
            subducted_altered: step * 4e18,
            subducted_carbonate: step * 1e11,
            ..drivers(step, 1.0)
        };
        cycle.start(with_altered(0.0));
        for step in 1..=40_000 {
            cycle.step(&input(&land, with_altered(step as f64), 0.0));
            let budget = cycle.budget();
            let to_mantle = budget.carbonate_to_mantle
                + budget.altered_to_mantle
                + budget.altered_crust_to_mantle;
            let expected = budget.mantle_initial + to_mantle - budget.mantle_degassing;
            assert!(
                (budget.mantle - expected).abs() <= 1e-9 * budget.mantle_initial,
                "{step}: {} {expected}",
                budget.mantle
            );
        }
        let state = cycle.state();
        let out = state.sources.ridges + state.arc_wedge + state.sources.plumes;
        assert!((state.deep_ingassing / out - 1.0).abs() < 1e-3, "{state:?}");
        assert!((state.mantle_carbon / reference / state.mantle_scale - 1.0).abs() < 1e-3);
        assert!(state.mantle_scale < 1.5e22 / reference);
    }

    /// The deep share follows the slabs' temperature (#235): carbon of cold slabs survives and
    /// splits as with the fixed shares, bit for bit; that of hot slabs returns at arcs in full;
    /// a hotter mantle lets less survive on the same slabs.
    #[test]
    fn deep_share_follows_the_slab_temperature() {
        let land = vec![cell(10.0); 20];
        let reference = infinite().mantle.reference_carbon(infinite().ridge_carbon);
        let run = |thermal: bool, bin: usize, mantle_temperature: f64| {
            let mut cycle = CarbonCycle::new(with_mantle(reference, thermal), 20.0, OCEAN, AREA);
            let with_altered = |step: f64| TectonicDrivers {
                subducted_altered: step * 4e18,
                subducted_carbonate: step * 1e11,
                ..drivers(step, 1.0)
            };
            let mut slab = SlabRecord::default();
            slab.altered[bin] = 4e18;
            slab.carbonate[bin] = 1e11 / CARBONATE_MOLAR_MASS;
            slab.area[bin] = 1e12;
            slab.all_area[bin] = 1e12;
            cycle.start(with_altered(0.0));
            for step in 1..=30 {
                let mut input = input(&land, with_altered(step as f64), 0.0);
                input.slab = slab;
                input.mantle_temperature = mantle_temperature;
                cycle.step(&input);
            }
            (*cycle.budget(), *cycle.state())
        };
        let (fixed, _) = run(false, PHI_BINS - 1, 1350.0);
        let (cold, cold_state) = run(true, PHI_BINS - 1, 1350.0);
        assert_eq!(
            fixed.altered_to_mantle.to_bits(),
            cold.altered_to_mantle.to_bits()
        );
        assert_eq!(
            fixed.carbonate_to_mantle.to_bits(),
            cold.carbonate_to_mantle.to_bits()
        );
        assert_eq!(cold_state.survived_altered, 1.0);
        let (hot, hot_state) = run(true, 0, 1350.0);
        assert_eq!(hot.altered_to_mantle, 0.0);
        assert_eq!(hot.carbonate_to_mantle, 0.0);
        assert_eq!(hot_state.survived_altered, 0.0);
        let accounted = hot.buffers[2] + hot.altered_arcs + hot.altered_to_mantle;
        assert!((accounted / (30.0 * 4e18) - 1.0).abs() < 1e-12);
        assert!(hot.survived.iter().all(|&s| s == 0.0));
        // A bin that survives today but not in a 1600 °C mantle.
        let bin = crate::mantle::phi_bin(1000.0);
        let (_, today) = run(true, bin, 1350.0);
        let (_, hadean) = run(true, bin, 1600.0);
        assert_eq!(today.survived_altered, 1.0);
        assert_eq!(hadean.survived_altered, 0.0);
    }

    /// The alteration depth (#240) passes through the decided anchors, is clamped outside them,
    /// rises with the CO₂ and never exceeds the thickness of new crust; the cap follows it.
    #[test]
    fn alteration_depth_anchors_clamping_and_cap() {
        let params = infinite();
        for (pressure, depth) in [(0.1, 500.0), (1.0, 1000.0), (10.0, 1500.0), (100.0, 2000.0)] {
            let got = params.alteration_depth(pressure);
            assert!((got - depth).abs() < 1e-9, "{pressure} bar: {got}");
        }
        for pressure in [0.0, 1e-6, 0.05, f64::NAN] {
            assert_eq!(params.alteration_depth(pressure), 500.0, "{pressure}");
        }
        for pressure in [200.0, 1e4, f64::INFINITY] {
            assert_eq!(params.alteration_depth(pressure), 2000.0, "{pressure}");
        }
        let mut previous = 0.0;
        for i in 0..=80 {
            let pressure = math::powf(10.0, -2.0 + 0.05 * f64::from(i));
            let depth = params.alteration_depth(pressure);
            assert!(depth >= previous, "{pressure}");
            previous = depth;
        }
        // Today's cap of #154 at 500 m: 3.7 × 500 / 7000 = 0.264 mol/kg; the barren default's
        // ~0.5 bar gives ~0.44.
        assert!((params.seafloor_max_carbon(0.1) - 0.264_285_714).abs() < 1e-6);
        let barren = params.seafloor_max_carbon(0.5);
        assert!((0.42..0.46).contains(&barren), "{barren}");
        // A depth beyond the crust: the cap takes the whole new crust's cations at most.
        let mut deep = infinite();
        deep.set("seafloor_alteration_depth_max", 20_000.0).unwrap();
        assert_eq!(deep.alteration_depth(1e3), 20_000.0);
        assert!((deep.seafloor_max_carbon(1e3) - 3.7).abs() < 1e-12);
        assert!(
            (deep.seafloor_max_areal_carbon(1e3) / (3.7 * NEW_CRUST_AREAL_MASS) - 1.0).abs()
                < 1e-12
        );
        // A sample's capacity: thicker crust adds none, thinner crust is altered through.
        let capacity = params.alteration_capacity(800.0, 2900.0, 7000.0);
        assert!((capacity - 3.7 * 2900.0 * 800.0).abs() < 1e-6);
        assert_eq!(
            params.alteration_capacity(800.0, 2900.0, 20_000.0),
            capacity
        );
        assert!((params.alteration_capacity(800.0, 2900.0, 400.0) - 0.5 * capacity).abs() < 1e-6);
        // Degenerate anchors: the minimum depth.
        let mut flat = infinite();
        flat.set("seafloor_alteration_pressure_max", 0.1).unwrap();
        assert_eq!(flat.alteration_depth(50.0), 500.0);
        // No positive minimum pressure: the minimum depth, never NaN.
        for p_min in [0.0, -1.0, f64::NAN] {
            let mut zero = infinite();
            zero.set("seafloor_alteration_pressure_min", p_min).unwrap();
            assert_eq!(zero.alteration_depth(5.0), 500.0, "{p_min}");
            assert!(zero.seafloor_max_carbon(5.0).is_finite());
        }
        // A maximum below the minimum: the depth does not fall with the pressure.
        let mut inverted = infinite();
        inverted
            .set("seafloor_alteration_depth_max", 100.0)
            .unwrap();
        assert_eq!(inverted.alteration_depth(50.0), 500.0);
        assert!(infinite().set("seafloor_max_carbon", 0.3).is_err());
    }

    /// The seafloor uptake stays below the cap of its CO₂, and rises with the CO₂ also where
    /// the cap binds.
    #[test]
    fn seafloor_uptake_follows_the_cap() {
        let params = CarbonParams {
            // Strong kinetics, so that the cap binds.
            seafloor_areal_carbon: 2.0 * NEW_CRUST_AREAL_MASS,
            ..infinite()
        };
        let mut previous = 0.0;
        for i in 0..=60 {
            let pressure = math::powf(10.0, -2.0 + 0.1 * f64::from(i));
            let x = math::ln(pressure / REFERENCE_PRESSURE);
            let uptake = seafloor_uptake(&params, 1.0, x, 2.0, 0.0);
            let cap = params.seafloor_max_areal_carbon(pressure);
            assert!(uptake > 0.0 && uptake <= cap, "{pressure}: {uptake} {cap}");
            assert!(uptake >= previous, "{pressure}");
            previous = uptake;
        }
        // Near saturation at 100 bar: the cap of 2000 m.
        assert!(previous > 0.9 * 3.7 * OCEANIC_DENSITY * 2000.0);
    }

    /// With the CO₂-dependent cap (#240) the implicit step still conserves carbon when the
    /// CO₂ crosses the interpolated range (~0.5 bar to several bar), and the state reports the
    /// step's alteration depth and cap.
    #[test]
    fn conservation_with_the_pressure_dependent_cap() {
        let land: Vec<LandCell> = (0..100).map(|i| cell(i as f64 * 0.3)).collect();
        let params = CarbonParams {
            degassing_smoothing: 0.0,
            carbonate_sediment: false,
            altered_crust_samples: false,
            // Weak sinks, so that the CO₂ climbs.
            phi: 0.05,
            ..infinite()
        };
        // ~0.5 bar, the barren default.
        let forcing = co2_forcing(0.5 / REFERENCE_PRESSURE);
        let mut cycle = CarbonCycle::new(params, forcing, OCEAN, AREA);
        cycle.start(drivers(0.0, 1.0));
        let mut previous_depth = 0.0;
        for step in 1..=60 {
            let carbon = cycle.state().carbon;
            // Ten times the spreading and its degassing: the CO₂ rises.
            cycle.step(&input(&land, drivers(f64::from(step), 10.0), 0.0));
            let state = cycle.state();
            let balance = carbon + 1e6 * (state.sources.total() - state.sinks.total());
            assert!((state.carbon - balance).abs() <= 1e-9 * carbon, "{step}");
            let params = cycle.params();
            assert_eq!(
                state.alteration_depth,
                params.alteration_depth(state.pressure)
            );
            assert_eq!(
                state.seafloor_max_carbon,
                params.seafloor_max_carbon(state.pressure)
            );
            assert!(state.seafloor_uptake <= state.seafloor_max_areal_carbon);
            assert!(state.alteration_depth >= previous_depth - 1e-9);
            previous_depth = state.alteration_depth;
        }
        let pressure = cycle.state().pressure;
        assert!(pressure > 2.0, "{pressure}");
        assert!(previous_depth > 1150.0, "{previous_depth}");
    }

    /// The uptake per m² (#240) is #154's per kg law on new 7 km crust: today's u₀ is 0.015
    /// mol/kg times the areal mass, and the sink at any CO₂ and bottom water equals the old
    /// per-kg uptake times the new crust's mass while the alteration is shallower than the
    /// crust.
    #[test]
    fn areal_uptake_matches_the_per_kg_law() {
        let params = infinite();
        assert_eq!(NEW_CRUST_AREAL_MASS, 2900.0 * 7000.0);
        assert!((params.seafloor_areal_carbon / NEW_CRUST_AREAL_MASS - 0.015).abs() < 1e-15);
        let ridge_crust = 65e12;
        for (ratio, deep) in [(1.0f64, 2.0f64), (1000.0, 5.0), (0.1, -1.0), (3e5, 10.0)] {
            let x = math::ln(ratio);
            let pressure = ratio * REFERENCE_PRESSURE;
            // #240's per-kg law.
            let deep_k = deep.max(SEA_WATER_FREEZING) + ZERO_CELSIUS;
            let reference = params.seafloor_reference_temperature + ZERO_CELSIUS;
            let kinetic = 0.015
                * math::exp(params.seafloor_co2_exponent * x)
                * math::exp(
                    params.seafloor_activation_energy / GAS_CONSTANT
                        * (1.0 / reference - 1.0 / deep_k),
                );
            let c_max = 3.7 * params.alteration_depth(pressure).min(7000.0) / 7000.0;
            let per_kg = -c_max * math::exp_m1(-kinetic / c_max);
            let (sinks, _) = sinks(
                &params,
                &[],
                ridge_crust / NEW_CRUST_AREAL_MASS,
                (deep, 1.0),
                1.0,
                x,
                0.0,
            );
            assert!(
                (sinks.seafloor / (ridge_crust * per_kg) - 1.0).abs() < 1e-12,
                "{ratio}"
            );
        }
        // Today: ~1 Tmol/yr on 65 Gt/yr of crust.
        let (today, _) = sinks(
            &params,
            &[],
            65e12 / NEW_CRUST_AREAL_MASS,
            (2.0, 1.0),
            1.0,
            0.0,
            0.0,
        );
        assert!(
            (0.9e12..1.0e12).contains(&today.seafloor),
            "{}",
            today.seafloor
        );
    }

    /// Carbon that found no room in the crust samples (#240) goes back to the exogenic carbon;
    /// the step's sink and burial shrink by it, so the balance still closes.
    #[test]
    fn unplaced_carbon_returns_to_the_reservoir() {
        let land = vec![cell(10.0); 10];
        let params = CarbonParams {
            degassing_smoothing: 0.0,
            ..infinite()
        };
        let mut cycle = CarbonCycle::new(params, 20.0, OCEAN, AREA);
        cycle.start(drivers(0.0, 1.0));
        let carbon = cycle.state().carbon;
        cycle.step(&input(&land, drivers(1.0, 1.0), 0.0));
        let before = *cycle.state();
        let buried = cycle.budget().seafloor_burial;
        let unplaced = 0.25 * before.seafloor_burial * 1e6;
        cycle.return_unplaced(unplaced, 1e6);
        let state = *cycle.state();
        assert_eq!(state.carbon, before.carbon + unplaced);
        assert!((state.seafloor_burial / before.seafloor_burial - 0.75).abs() < 1e-12);
        assert!((state.sinks.seafloor / before.sinks.seafloor - 0.75).abs() < 1e-9);
        assert!((state.seafloor_unplaced * 1e6 / unplaced - 1.0).abs() < 1e-12);
        assert!((buried - cycle.budget().seafloor_burial - unplaced).abs() < 1e-6 * unplaced);
        let balance = carbon + 1e6 * (state.sources.total() - state.sinks.total());
        assert!((state.carbon - balance).abs() <= 1e-9 * carbon);
        // Nothing to return: no change.
        cycle.return_unplaced(0.0, 1e6);
        assert_eq!(cycle.state().carbon, state.carbon);
    }

    /// With a seafloor sink far stronger than the degassing (much spreading, fast kinetics)
    /// the implicit step in ln r never takes more carbon than there is (#240): the step's sinks
    /// stay below the exogenic carbon plus the step's degassing, and the CO₂ stays positive.
    #[test]
    fn seafloor_sink_never_exceeds_the_exogenic_carbon() {
        let land = vec![cell(10.0); 10];
        let params = CarbonParams {
            degassing_smoothing: 0.0,
            seafloor_areal_carbon: 1e3 * 0.015 * NEW_CRUST_AREAL_MASS,
            ridge_carbon: 0.0,
            wedge_carbon: 0.0,
            plume_carbon: 0.0,
            tail_carbon: 0.0,
            slab_sediment_carbon: 0.0,
            metamorphic_carbon: 0.0,
            ..infinite()
        };
        let mut cycle = CarbonCycle::new(params, 40.0, OCEAN, AREA);
        cycle.start(drivers(0.0, 20.0));
        let mut previous = cycle.state().ratio;
        // Rounding of the balance once a step takes nearly all of the carbon.
        let rounding = 1e-15 * cycle.state().carbon;
        for step in 1..=12 {
            let carbon = cycle.state().carbon;
            cycle.step(&input(&land, drivers(f64::from(step), 20.0), 0.0));
            let state = cycle.state();
            let degassing = 1e6 * state.sources.total();
            assert!(
                1e6 * state.sinks.total() <= carbon + degassing + rounding,
                "{step}: {} of {carbon}",
                1e6 * state.sinks.total()
            );
            // Never negative (with sinks ∝ r^0.23 the step can draw the CO₂ down to underflow).
            assert!(
                state.carbon.is_finite() && state.carbon >= -rounding,
                "{step}: {}",
                state.carbon
            );
            assert!(state.ratio.is_finite() && state.ratio >= 0.0);
            assert!(state.forcing >= ZERO_CO2_FORCING);
            assert!(state.ratio <= previous);
            previous = state.ratio;
        }
        // Drawn down by orders of magnitude, never below zero.
        assert!(previous < 1e-2, "{previous}");
    }

    #[test]
    fn solver_finds_roots() {
        let root = solve_increasing(|x| x - 7.3, 0.0);
        assert!((root - 7.3).abs() < 1e-12);
        let root = solve_increasing(|x| math::exp(x) - 1e-3, 3.0);
        assert!((root - math::ln(1e-3)).abs() < 1e-12);
    }

    /// φ is a plain parameter: 1 by default, positive and finite.
    #[test]
    fn phi_is_a_plain_parameter() {
        let mut params = infinite();
        assert_eq!(params.phi, 1.0);
        params.set("phi", 2.5).unwrap();
        assert_eq!(params.phi, 2.5);
        for bad in [0.0, -1.0, f64::NAN, f64::INFINITY] {
            assert!(params.set("phi", bad).is_err(), "{bad}");
        }
        assert!(params.set("phi_min", 0.3).is_err());
    }

    /// Bare rock (#197) weathers at `bare_rock_weathering` of the kinetic rate of rock under
    /// regolith; the supply stays.
    #[test]
    fn bare_rock_slows_the_kinetics() {
        let params = infinite();
        let cycle = CarbonCycle::new(params.clone(), 0.0, OCEAN, AREA);
        let covered = cycle.weathering_cells(&[cell(15.0)]);
        let bare = cycle.weathering_cells(&[LandCell {
            bare: 1.0,
            ..cell(15.0)
        }]);
        let half = cycle.weathering_cells(&[LandCell {
            bare: 0.5,
            ..cell(15.0)
        }]);
        assert_eq!(covered[0].supply, bare[0].supply);
        let ratio = bare[0].kinetic / covered[0].kinetic;
        assert!((ratio - params.bare_rock_weathering).abs() < 1e-12);
        let ratio = half[0].kinetic / covered[0].kinetic;
        assert!((ratio - 0.5 * (1.0 + params.bare_rock_weathering)).abs() < 1e-12);
    }
}
