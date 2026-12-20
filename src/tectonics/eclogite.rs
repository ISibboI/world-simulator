//! Eclogitisation and foundering of thick mafic lower crust (#228).
//!
//! Below ~40–55 km (1.2–1.5 GPa), basalt and gabbro turn into garnet granulite and then
//! eclogite, which at ~3450 kg/m³ is denser than the mantle below it (~3300). Thickened mafic
//! lower crust therefore sinks into the mantle as drips or by delamination (Kay & Kay 1993;
//! Jull & Kelemen 2001; Krystopowicz & Currie 2013), more readily the hotter it is: the
//! reaction is sluggish in cold, dry crust (metastable granulite; Austrheim 1987, Hacker 1996),
//! and the viscosity that resists the foundering falls steeply with temperature. Archean
//! models with a hotter mantle predict frequent drips of the base of thick mafic crust
//! (Johnson et al. 2014).
//!
//! Each step, every crust sample (hidden ones included) loses the part of its mafic crust that
//! lies deeper than the eclogite transition, at the rate `1 / (τ_reaction + τ_drip)`
//! ([`foundering_rate`]). The mafic crust is taken to form the lower part of the column (the
//! felsic mass fraction is the upper part), and its thickness is the column's thickness times
//! its mafic mass fraction. The temperature is that of the Moho ([`moho_temperature`]): the
//! hotter of a steady continental geotherm and the half-space cooling of the lithosphere's
//! thermal age (with plume reheating), plus the radiogenic heat of the crust. The removed mass
//! (at a mafic density) leaves the crust
//! ledger as recycled crust ([`super::ledger::Term::EclogiteFoundering`]); the carbon of the
//! altered oceanic crust leaves with it like subducted crust, marble stays (it lies in the
//! upper crust), and isostasy follows (the column without its dense root).
//!
//! The mantle temperature is the simulated one (#208 phase 3), read in one place,
//! [`Simulation::eclogite_mantle_temperature`], and the crust's radiogenic heat decays with the
//! run time, the felsic crust's by its composition and epoch ([`super::thermal`], #268).
//!
//! Simplifications: reaction and foundering are one stage, so eclogite that has not foundered
//! yet still counts at crust density in the isostasy (on Earth eclogitisation first lowers the
//! surface and the removal then lifts it; here only the end state is right). Continental
//! crust has a mafic lower part ([`super::crust::CONTINENTAL_FELSIC`], #263), so thickened
//! continental roots founder too (Tibet, Puna, Sierra Nevada); felsic crust never does.
//! See `notes/issue-228/`.
//!
//! On the layered crust (#267) the same pass also
//! - lets the Moho temperature of each sample follow its steady value with the conductive lag
//!   of the crust (`τ = 4h²/(π²κ)`, 16 Myr for 35 km, 54 Myr for 65 km;
//!   [`relax_moho_temperature`]), so freshly thickened crust warms over tens of Myr;
//! - takes the eclogite from each layer's mafic part below the transition (not "all mafic at
//!   the base");
//! - melts the base of hot crust ([`melt_felsic`]): felsic material hotter than its solidus
//!   (fluid-absent mica dehydration melting: 10–50% of fertile crust at 800–950 °C) rises into
//!   the top layer and leaves restite, which melts again only when hotter, and of
//!   foundering eclogite hotter than the mafic solidus (amphibolite dehydration melting,
//!   850–1000 °C) a tonalitic melt fraction rises into the top layer before the dense residue
//!   sinks. See `notes/issue-267/`.

use super::crust::{CONTINENTAL_FELSIC, Crust, MAFIC_DENSITY};
use super::layers::{ELEMENTS, MAX_LAYERS, REFRACTORY_DEGREE};
use super::ledger::Term;
use super::underplating::Melting;
use super::*;
use crate::isostasy::{MANTLE_DENSITY, SEDIMENT_ROCK_DENSITY};

/// Gravitational acceleration (m/s²).
const GRAVITY: f64 = 9.81;

/// Gas constant (J/(mol K)).
const GAS_CONSTANT: f64 = 8.314;

/// 0 °C in K.
const ZERO_CELSIUS: f64 = 273.15;

const SECONDS_PER_MYR: f64 = 1e6 * 365.25 * 24.0 * 3600.0;

/// Parameters of the eclogite foundering (prefix `eclogite.` in `--set`).
#[derive(Clone, Debug)]
pub struct EclogiteParams {
    /// Whether thick mafic crust founders (`eclogite.enabled=0` for comparison runs).
    pub enabled: bool,
    /// Pressure (Pa) above which mafic rock is eclogite denser than the mantle, at
    /// [`EclogiteParams::reference_temperature`]: garnet grows from ~1.0 GPa and plagioclase
    /// is gone by ~1.4–1.6 GPa; mafic garnet granulite–eclogite passes the mantle density
    /// near 1.2 GPa (~42 km; Jull & Kelemen 2001).
    pub transition_pressure: f64,
    /// Clapeyron slope (Pa/K) of the transition: hotter crust needs more pressure (garnet
    /// granulite–eclogite, ~1–2 MPa/K; Green & Ringwood 1967, *mem.*).
    pub clapeyron_slope: f64,
    /// Temperature (°C) at which [`EclogiteParams::transition_pressure`],
    /// [`EclogiteParams::reaction_time`] and [`EclogiteParams::drip_viscosity`] apply.
    pub reference_temperature: f64,
    /// Time (Myr) the eclogite reaction takes at the reference temperature (with the fluids
    /// of a collision zone); 10⁵–10⁷ yr from garnet zoning in the Bergen Arcs.
    pub reaction_time: f64,
    /// Activation energy (J/mol) of the reaction kinetics (diffusion-controlled growth of
    /// garnet): with 250 kJ/mol the reaction slows ~30× from 700 to 600 °C, which leaves cold
    /// dry granulite metastable.
    pub reaction_activation: f64,
    /// Density (kg/m³) of mafic eclogite at the base of the crust (3400–3600).
    pub eclogite_density: f64,
    /// Effective viscosity (Pa s) that resists the foundering at the reference temperature:
    /// the lower crust and mantle lithosphere at the Moho.
    pub drip_viscosity: f64,
    /// Activation energy (J/mol) of that viscosity (wet olivine ~300–480 kJ/mol; Hirth &
    /// Kohlstedt 2003, *mem.*).
    pub creep_activation: f64,
    /// Basal heat flow (W/m²) into continental crust from its thick, cold lithosphere
    /// (stable continents 15–35 mW/m²; Jaupart & Mareschal 2003, *mem.*).
    pub continental_basal_heat_flow: f64,
    /// Radiogenic heat production (W/m³) of felsic and of mafic crust: bulk continental crust
    /// of [`CONTINENTAL_FELSIC`] produces ~0.9 µW/m³ (upper crust ~1.65, middle ~1.0, lower
    /// ~0.19; Rudnick & Gao 2003, *mem.*), MORB-like and plateau basalt ~0.1–0.3. With
    /// 0.2 µW/m³ for the mafic part, the felsic part produces (0.9 − 0.37 × 0.2) / 0.63 ≈ 1.31
    /// µW/m³ (#263).
    pub felsic_heat_production: f64,
    pub mafic_heat_production: f64,
    /// Whether the Moho temperature lags behind its steady value (#267; `eclogite.thermal_lag=0`
    /// gives #266's instant steady geotherm).
    pub thermal_lag: bool,
    /// Whether the base of hot crust melts (#267; `eclogite.basal_melting=0` to compare).
    pub basal_melting: bool,
    /// Fluid-absent solidus (°C) of fertile felsic crust: below it felsic crust does not melt
    /// (#267, Sebastian 2026-12-11). Fluid-absent (dehydration) melting of metapelites,
    /// metagreywackes and granitoids starts with muscovite breakdown near 800 °C; biotite
    /// breakdown at ~850–950 °C gives the bulk of the melt (Clemens & Vielzeuf 1987;
    /// Vielzeuf & Holloway 1988; Vielzeuf & Montel 1994).
    pub felsic_solidus: f64,
    /// Range (K) from the solidus to the largest melt fraction
    /// ([`EclogiteParams::felsic_melt_fraction`]); the melt fraction rises linearly over it
    /// (see [`felsic_melt_fraction_at`]).
    pub felsic_melting_range: f64,
    /// Melt fraction of fertile felsic crust at the solidus (the muscovite step and the
    /// low-temperature end of the spread of lithologies; 5–15% in pelites, less in greywackes
    /// and tonalites; 10%, Sebastian 2026-12-11).
    pub felsic_melt_onset: f64,
    /// Largest melt fraction of fertile felsic crust, reached at the solidus plus the range
    /// and kept above: 10–50% of fertile crust melts at 800–950 °C (Patiño Douce & Johnston
    /// 1991; Vielzeuf & Montel 1994; Rutter & Wyllie 1988 for tonalite). The refractory
    /// granulite of the start continents and of arc cumulates is restite at this default
    /// ([`REFRACTORY_DEGREE`]): set higher, it melts too.
    pub felsic_melt_fraction: f64,
    /// Solidus (°C) of mafic crust, the range (K) to the largest melt fraction, and that
    /// fraction: amphibolite dehydration melting gives 10–40% tonalitic (TTG) melt at
    /// 850–1100 °C, with a garnet-rich residue above ~1.2 GPa (Rapp & Watson 1995; Wolf &
    /// Wyllie 1994).
    pub mafic_solidus: f64,
    pub mafic_melting_range: f64,
    pub mafic_melt_fraction: f64,
    /// Time (Myr) in which mobile melt segregates and rises into the upper crust (melt
    /// extraction from partially molten crust takes 10⁴–10⁶ yr; Sawyer 1994, Brown 2007).
    pub melt_segregation_time: f64,
    /// Bulk residue/melt partition coefficients of U, Th and K (#278) in felsic melting below
    /// [`EclogiteParams::hpe_uht_onset`] (high-temperature, HT) and above
    /// [`EclogiteParams::hpe_uht_full`] (ultrahigh-temperature, UHT), linear in between (see
    /// [`partition_at`]). HT: monazite (Th) dissolves too slowly and the melt is saturated in
    /// it, so Th stays (invariant to ~900 °C in Ivrea metapelites that lost up to 40 vol% melt),
    /// while zircon releases U (4 → 2 µg/g, D ≈ 0.3; Smye & Kelemen 2025, *Nat. Geosci.*;
    /// Alessio et al. 2018, *Geology* 46). UHT: biotite breakdown exposes monazite, residua
    /// keep < 5 of 10–30 µg/g Th (D ≈ 0.1; Smye & Kelemen 2025). K partly stays in residual
    /// K-feldspar (the lower crust is depleted in U and Th relative to K): 0.5. See
    /// `notes/issue-278/plan.md`.
    pub hpe_partition_ht: [f64; ELEMENTS],
    pub hpe_partition_uht: [f64; ELEMENTS],
    /// Temperatures (°C) from which felsic melting is UHT-like and at which it is fully so
    /// (Smye & Kelemen 2025: > 900 °C; biotite gone by ~950 °C).
    pub hpe_uht_onset: f64,
    pub hpe_uht_full: f64,
    /// Latent heat of crustal melt (J/kg, #278): taken at the melting layer and released where
    /// the melt crystallises, in the top layer (3e5 J/kg for granitic melt; Leitch & Weinberg
    /// 2002, *EPSL* 200). 0 switches it off (#270's "no net latent heat").
    pub latent_heat: f64,
    /// Whether continental crust has a lithospheric geotherm (#298, see
    /// [`continental_geotherm`]): its Moho temperature and the mantle's heat flow into it come
    /// from a conductive lithosphere whose base is at a fixed temperature, instead of a fixed
    /// basal heat flow and the half-space cooling of the strength age.
    /// `eclogite.lithospheric_geotherm=0` gives main's geotherm bit for bit.
    pub lithospheric_geotherm: bool,
    /// Whether the geotherm's lithosphere follows the carried keel (#274,
    /// [`super::keel::carried_craton`]) instead of [`Crust::craton`]: set per step from
    /// `keel.heat_flow` by [`Simulation::eclogite_heat_params`], not a parameter of its own.
    pub keel: bool,
    /// Radiogenic heat production (W/m³) per unit of each element's inventory in the layers
    /// (#278, see [`super::Layers::elements_of`]) for the step, set by the simulation when the
    /// layers' element inventories carry the felsic heat (`thermal.crust_heat_layers`); `None`
    /// for the bulk felsic heat of #263/#268. Not a `--set` parameter.
    pub layer_heat: Option<[f64; ELEMENTS]>,
}

/// Mantle potential temperature (°C) that the plate model of the oceanic heat flow (GDH1)
/// and [`EclogiteParams::continental_basal_heat_flow`] stand for.
pub const REFERENCE_MANTLE_TEMPERATURE: f64 = 1350.0;

/// Radiogenic heat production (W/m³) of bulk continental crust (Rudnick & Gao 2003, *mem.*).
const BULK_CONTINENTAL_HEAT_PRODUCTION: f64 = 0.9e-6;

/// Radiogenic heat production (W/m³) of mafic crust (MORB-like and plateau basalt, mafic lower
/// crust).
const MAFIC_HEAT_PRODUCTION: f64 = 0.2e-6;

/// Thermal conductivity of the crust (W/(m K)).
const CRUST_CONDUCTIVITY: f64 = 2.5;

/// Mean surface temperature (°C) for the geotherm.
const SURFACE_TEMPERATURE: f64 = 10.0;

/// Thermal diffusivity of the lithosphere (m²/s), for the half-space geotherm.
const THERMAL_DIFFUSIVITY: f64 = 1e-6;

/// Highest temperature (°C) at which the Clapeyron slope of the transition is extrapolated:
/// near the solidus of mafic rock at 1.5–2 GPa (~1100–1200 °C) it would start to melt instead,
/// which the model does not follow.
const MAX_TRANSITION_TEMPERATURE: f64 = 1100.0;

/// Thermal expansivity of the mantle (1/K).
const MANTLE_EXPANSIVITY: f64 = 3e-5;

/// Dimensionless constant of the Rayleigh–Taylor growth time `C η / (Δρ g h)` of a dense layer
/// of thickness `h` over a viscous half-space (growth rate ~0.15 Δρ g h / η at the fastest
/// wavelength; Conrad & Molnar 1997, *mem.*).
const DRIP_CONSTANT: f64 = 1.0 / 0.15;

impl Default for EclogiteParams {
    fn default() -> Self {
        Self {
            enabled: true,
            transition_pressure: 1.2e9,
            clapeyron_slope: 1.0e6,
            reference_temperature: 800.0,
            reaction_time: 1.0,
            reaction_activation: 250e3,
            eclogite_density: 3450.0,
            drip_viscosity: 1e20,
            creep_activation: 300e3,
            continental_basal_heat_flow: 0.030,
            felsic_heat_production: (BULK_CONTINENTAL_HEAT_PRODUCTION
                - (1.0 - CONTINENTAL_FELSIC) * MAFIC_HEAT_PRODUCTION)
                / CONTINENTAL_FELSIC,
            mafic_heat_production: MAFIC_HEAT_PRODUCTION,
            thermal_lag: true,
            basal_melting: true,
            felsic_solidus: 800.0,
            felsic_melting_range: 150.0,
            felsic_melt_onset: 0.1,
            felsic_melt_fraction: REFRACTORY_DEGREE,
            mafic_solidus: 850.0,
            mafic_melting_range: 150.0,
            mafic_melt_fraction: 0.4,
            melt_segregation_time: 1.0,
            hpe_partition_ht: [0.3, 1.0, 0.5],
            hpe_partition_uht: [0.1, 0.1, 0.5],
            hpe_uht_onset: 900.0,
            hpe_uht_full: 950.0,
            latent_heat: 3e5,
            lithospheric_geotherm: true,
            keel: false,
            layer_heat: None,
        }
    }
}

impl EclogiteParams {
    /// Sets the parameter `name` (without the `eclogite.` prefix; `enabled` is off for 0).
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        match name {
            "enabled" => self.enabled = value != 0.0,
            "transition_pressure" => self.transition_pressure = value.max(0.0),
            "clapeyron_slope" => self.clapeyron_slope = value,
            "reference_temperature" => self.reference_temperature = value,
            "reaction_time" => self.reaction_time = value.max(0.0),
            "reaction_activation" => self.reaction_activation = value.max(0.0),
            "eclogite_density" => self.eclogite_density = value,
            "drip_viscosity" => self.drip_viscosity = value.max(0.0),
            "creep_activation" => self.creep_activation = value.max(0.0),
            "continental_basal_heat_flow" => self.continental_basal_heat_flow = value.max(0.0),
            "felsic_heat_production" => self.felsic_heat_production = value.max(0.0),
            "mafic_heat_production" => self.mafic_heat_production = value.max(0.0),
            "thermal_lag" => self.thermal_lag = value != 0.0,
            "basal_melting" => self.basal_melting = value != 0.0,
            "felsic_solidus" => self.felsic_solidus = value,
            "felsic_melting_range" => self.felsic_melting_range = value.max(1.0),
            "felsic_melt_onset" => self.felsic_melt_onset = value.clamp(0.0, 1.0),
            "felsic_melt_fraction" => self.felsic_melt_fraction = value.clamp(0.0, 1.0),
            "mafic_solidus" => self.mafic_solidus = value,
            "mafic_melting_range" => self.mafic_melting_range = value.max(1.0),
            "mafic_melt_fraction" => self.mafic_melt_fraction = value.clamp(0.0, 1.0),
            "melt_segregation_time" => self.melt_segregation_time = value.max(0.0),
            "hpe_d_u_ht" => self.hpe_partition_ht[0] = value.max(0.0),
            "hpe_d_th_ht" => self.hpe_partition_ht[1] = value.max(0.0),
            "hpe_d_k_ht" => self.hpe_partition_ht[2] = value.max(0.0),
            "hpe_d_u_uht" => self.hpe_partition_uht[0] = value.max(0.0),
            "hpe_d_th_uht" => self.hpe_partition_uht[1] = value.max(0.0),
            "hpe_d_k_uht" => self.hpe_partition_uht[2] = value.max(0.0),
            "hpe_uht_onset" => self.hpe_uht_onset = value,
            "hpe_uht_full" => self.hpe_uht_full = value,
            "latent_heat" => self.latent_heat = value.max(0.0),
            "lithospheric_geotherm" => self.lithospheric_geotherm = value != 0.0,
            _ => anyhow::bail!("unknown eclogite parameter {name}"),
        }
        Ok(())
    }

    /// Pressure (Pa) of the eclogite transition at the temperature `temperature` (°C), at most
    /// that at [`MAX_TRANSITION_TEMPERATURE`].
    pub fn transition_pressure_at(&self, temperature: f64) -> f64 {
        let temperature = temperature.min(MAX_TRANSITION_TEMPERATURE);
        (self.transition_pressure
            + self.clapeyron_slope * (temperature - self.reference_temperature))
            .max(0.0)
    }

    /// Arrhenius factor `exp(E/R (1/T − 1/T_ref))` for `temperature` (°C).
    fn arrhenius(&self, activation: f64, temperature: f64) -> f64 {
        let t = (temperature + ZERO_CELSIUS).max(1.0);
        let reference = self.reference_temperature + ZERO_CELSIUS;
        // Capped: far below the reference the process simply stops.
        math::exp((activation / GAS_CONSTANT * (1.0 / t - 1.0 / reference)).min(200.0))
    }

    /// Share of the source's concentration of U, Th and K that the refractory granulite of
    /// new crust ([`REFRACTORY_DEGREE`]: the start continents' lower layer, arc cumulates)
    /// keeps (#278): the residue of melting to that degree, `ρ(g) / (1 − g)`.
    pub fn refractory_residue(&self) -> [f64; ELEMENTS] {
        residue_share(self, REFRACTORY_DEGREE).map(|share| share / (1.0 - REFRACTORY_DEGREE))
    }

    /// Mantle density (kg/m³) at the mantle temperature `mantle_temperature` (°C): the
    /// isostatic [`MANTLE_DENSITY`] at the reference, less dense when hotter.
    pub fn mantle_density(&self, mantle_temperature: f64) -> f64 {
        MANTLE_DENSITY
            * (1.0 - MANTLE_EXPANSIVITY * (mantle_temperature - REFERENCE_MANTLE_TEMPERATURE))
    }
}

/// Rate (1/Myr) at which eclogite `thickness` m thick at the base of the crust, at the Moho
/// temperature `moho_temperature` (°C), founders into a mantle of potential temperature
/// `mantle_temperature` (°C): `1 / (τ_reaction + τ_drip)`, the reaction time (Arrhenius) and
/// the Rayleigh–Taylor growth time `C η(T) / (Δρ g h)` (Jull & Kelemen 2001; Δρ against the
/// mantle at its temperature). Zero for no eclogite or no density contrast; infinite (all of
/// it founders in a step) where both times vanish.
pub fn foundering_rate(
    params: &EclogiteParams,
    moho_temperature: f64,
    mantle_temperature: f64,
    thickness: f64,
) -> f64 {
    let contrast = params.eclogite_density - params.mantle_density(mantle_temperature);
    if thickness <= 0.0 || contrast <= 0.0 {
        return 0.0;
    }
    let reaction =
        params.reaction_time * params.arrhenius(params.reaction_activation, moho_temperature);
    let viscosity =
        params.drip_viscosity * params.arrhenius(params.creep_activation, moho_temperature);
    let drip = DRIP_CONSTANT * viscosity / (contrast * GRAVITY * thickness) / SECONDS_PER_MYR;
    let time = reaction + drip;
    if time.is_nan() || time == f64::INFINITY {
        0.0
    } else if time > 0.0 {
        1.0 / time
    } else {
        f64::INFINITY
    }
}

/// Temperature (°C) at the base of the crystalline crust of `crust` at the simulated time
/// `time` (Myr), below a mantle of potential temperature `mantle_temperature` (°C): the hotter
/// of
/// - a steady conductive geotherm below thick, cold lithosphere, `T_s + q_b h / k`, with the
///   continental basal heat flow `q_b` (scaled with the mantle's excess over the surface
///   temperature), and
/// - half-space cooling of the lithosphere's thermal age `t` ([`Crust::strength_age`], with
///   plume reheating), `T_s + (T_m − T_s) erf(h / 2√(κt))`, for young oceanic and reheated
///   lithosphere,
///
/// plus the radiogenic heat of the crust, felsic crust on top of the mafic crust: the felsic
/// heat concentrated towards the top ([`felsic_radiogenic_heating`]) and the mafic heat
/// uniform, `A_m (h² − h_f²) / 2k`; at most the mantle temperature. It rises with the
/// thickness and the mantle temperature and falls with the age. This is the steady value;
/// the crust's actual Moho temperature follows it with a lag ([`relax_moho_temperature`],
/// #267).
pub fn moho_temperature(
    params: &EclogiteParams,
    crust: &Crust,
    time: f64,
    mantle_temperature: f64,
) -> f64 {
    if let Some(geotherm) = continental_geotherm(params, crust, time, mantle_temperature) {
        return geotherm.moho;
    }
    let excess = (mantle_temperature - SURFACE_TEMPERATURE).max(0.0);
    let scale = excess / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_TEMPERATURE);
    let h = crust.thickness.max(0.0);
    let steady = scale * params.continental_basal_heat_flow * h / CRUST_CONDUCTIVITY;
    let age = crust.strength_age(time).max(1.0) * SECONDS_PER_MYR;
    let cooling = excess * (1.0 - math::erfc(h / (2.0 * (THERMAL_DIFFUSIVITY * age).sqrt())));
    let radiogenic = radiogenic_moment(params, crust) / CRUST_CONDUCTIVITY;
    (SURFACE_TEMPERATURE + steady.max(cooling) + radiogenic).min(mantle_temperature)
}

/// `∫₀^h A(z) z dz` (W/m) of the radiogenic heat of `crust`: the felsic heat concentrated
/// towards the top ([`felsic_radiogenic_heating`], or by layers with
/// [`EclogiteParams::layer_heat`]) and the mafic heat uniform, `A_m (h² − h_f²) / 2`. Divided
/// by the conductivity, the radiogenic warming of the Moho.
fn radiogenic_moment(params: &EclogiteParams, crust: &Crust) -> f64 {
    let h = crust.thickness.max(0.0);
    let felsic = h * crust.felsic();
    let felsic_heating = match &params.layer_heat {
        Some(production) => layered_radiogenic_heating(crust, production),
        None => felsic_radiogenic_heating(params.felsic_heat_production, felsic),
    };
    felsic_heating + params.mafic_heat_production * (h * h - felsic * felsic) / 2.0
}

/// Thermal conductivity (W/(m K)) of the lithospheric mantle below continental crust (#298):
/// ~3 for peridotite at 500–1300 °C with its radiative part (Jaupart & Mareschal 2003;
/// Hofmeister 1999, *mem.*).
const MANTLE_LID_CONDUCTIVITY: f64 = 3.0;

/// The steady geotherm of continental lithosphere (#298): the mantle's heat flow into the crust
/// (W/m²) and the Moho temperature (°C).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContinentalGeotherm {
    pub mantle_heat_flow: f64,
    pub moho: f64,
}

/// The steady geotherm of continental-origin `crust` at the simulated time `time` (Myr) below a
/// mantle of potential temperature `mantle_temperature` (°C), with
/// [`EclogiteParams::lithospheric_geotherm`] (#298; `None` without it and for crust that is not
/// continental lithosphere, which keeps the half-space geotherm of its ridge age).
///
/// The column is conductive crust `h` thick (conductivity [`CRUST_CONDUCTIVITY`], its
/// radiogenic heat [`radiogenic_moment`] `R`) over a mantle lid ([`MANTLE_LID_CONDUCTIVITY`])
/// down to the base of the lithosphere at the depth `L` and the temperature `T_L`, the base of
/// the plate model scaled with the mantle's excess over the surface like the oceanic heat flow
/// (`weak_zones::LITHOSPHERE_BASE_TEMPERATURE` at the reference mantle):
/// `q_m = (T_L − T_s − R/k) / (h/k + (L − h)/k_m)` (at least 0) and
/// `T_Moho = T_s + q_m h/k + R/k` (at most the mantle temperature). With the base temperature
/// fixed, a hotter crust takes less heat from the mantle: radiogenic and thick crust has a low
/// Moho heat flow (cratons 12–18 mW/m²; Jaupart & Mareschal 2003, *mem.*), where a fixed basal
/// heat flow drives its Moho up to the mantle temperature.
///
/// `L` is the steady continental lithosphere (`weak_zones`: the plate thickness on fertile
/// mantle, cratonic on a depleted keel, [`Crust::craton`]) times the thermal term of the age
/// that sets the strength ([`Crust::strength_age`]: plume heating, stretching, young
/// lithosphere; `weak_zones::thermal_strength`, `√(t / 100 Myr)`), the same thinning the plume
/// and breakup code assume, and at least the crust. Reheating thins the mantle lithosphere; it
/// does not put the crust at the mantle temperature, as the half-space solution of the age
/// would. The orogenic deficit ([`Crust::orogenic`]) is left out by choice: it is a proxy of
/// reworking (hydration, fabric) as much as a thermal state, and belts get their heat from
/// their thickened, radiogenic crust.
///
/// A continental-origin column keeps this geotherm for its Moho even where
/// [`Crust::thermal_weight`] blends some oceanic heat flow into its surface heat flow (rare
/// transitional columns). When the crust's own heat exceeds the base temperature (`R/k >
/// T_L − T_s`), `q_m` is 0 rather than negative: the Moho is then at most the mantle
/// temperature, a rare case of very thick crust.
///
/// At the reference mantle, 35 km of crust with today's ~0.9 µW/m³ over 110 km of fertile
/// lithosphere take ~31 mW/m², the [`EclogiteParams::continental_basal_heat_flow`] of the
/// geotherm it replaces; a full keel ~14 mW/m².
pub fn continental_geotherm(
    params: &EclogiteParams,
    crust: &Crust,
    time: f64,
    mantle_temperature: f64,
) -> Option<ContinentalGeotherm> {
    if !params.lithospheric_geotherm || !crust.is_continental_origin() {
        return None;
    }
    let excess = (mantle_temperature - SURFACE_TEMPERATURE).max(0.0);
    let scale = excess / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_TEMPERATURE);
    let base = (super::weak_zones::LITHOSPHERE_BASE_TEMPERATURE - SURFACE_TEMPERATURE) * scale;
    let h = crust.thickness.max(0.0);
    let lithosphere = (super::weak_zones::continental_lithosphere_thickness(
        0.0,
        super::keel::effective_craton(crust, params.keel),
    ) * super::weak_zones::thermal_strength(crust.strength_age(time)))
    .max(h);
    let radiogenic = radiogenic_moment(params, crust) / CRUST_CONDUCTIVITY;
    let resistance = h / CRUST_CONDUCTIVITY + (lithosphere - h) / MANTLE_LID_CONDUCTIVITY;
    let mantle_heat_flow = if resistance > 0.0 {
        ((base - radiogenic) / resistance).max(0.0)
    } else {
        0.0
    };
    let moho = (SURFACE_TEMPERATURE + mantle_heat_flow * h / CRUST_CONDUCTIVITY + radiogenic)
        .min(mantle_temperature);
    Some(ContinentalGeotherm {
        mantle_heat_flow,
        moho,
    })
}

/// Share of the felsic layer's thickness over which its heat production decays by `e`:
/// 10 km for 35 km of continental crust (exponential model, h_r ≈ 10 km; Lachenbruch 1970,
/// *mem.*), whose felsic layer is [`CONTINENTAL_FELSIC`] of it, scaled with the layer so that
/// thickened crust carries its heat-producing layer along.
const RADIOGENIC_DECAY_SHARE: f64 = 10.0 / (35.0 * CONTINENTAL_FELSIC);

/// `∫₀^h A(z) z dz` (W/m) over a felsic layer `thickness` m thick of bulk heat production
/// `production` (W/m³), with `A(z) = A₀ e^(−z/h_r)`, `h_r` = [`RADIOGENIC_DECAY_SHARE`] times
/// the thickness, and `A₀` such that the layer produces `production · thickness` in all
/// (upper crust ~1.6, lower crust ~0.2 µW/m³ for a bulk 0.9; Rudnick & Gao 2003, *mem.*).
/// Divided by the conductivity, it is the layer's radiogenic warming of the Moho: about half
/// of what the same heat spread uniformly would give.
fn felsic_radiogenic_heating(production: f64, thickness: f64) -> f64 {
    if thickness <= 0.0 || production <= 0.0 {
        return 0.0;
    }
    let decay = RADIOGENIC_DECAY_SHARE * thickness;
    let x = thickness / decay;
    let surface = production * thickness / (decay * -math::exp_m1(-x));
    surface * decay * decay * (1.0 - math::exp(-x) * (1.0 + x))
}

/// Mean depth below the top of a layer `thickness` m thick of heat production decaying
/// exponentially downward over `decay` m: `h_r (1 − e^{−x}(1 + x)) / (1 − e^{−x})`, `x` =
/// `thickness / decay`; half the thickness for a uniform layer (`decay` → ∞), 0 for `decay`
/// = 0.
fn exponential_mean_depth(thickness: f64, decay: f64) -> f64 {
    if thickness <= 0.0 || decay <= 0.0 {
        return 0.0;
    }
    let x = thickness / decay;
    if x < 1e-6 {
        return 0.5 * thickness;
    }
    decay * (1.0 - math::exp(-x) * (1.0 + x)) / -math::exp_m1(-x)
}

/// `∫₀^h A(z) z dz` (W/m) of the felsic heat of `crust` held by its layers (#278): each layer's
/// heat production from its element inventories (`production` per unit of each,
/// [`super::Layers::heat_production_of`]), concentrated towards the top within the layer with
/// the decay length of [`felsic_radiogenic_heating`] (#263's profile over the column's felsic
/// thickness; for one layer the same value). The layers resolve where melting moved the heat
/// sources; the exponential stands for the unresolved upward concentration within a layer.
fn layered_radiogenic_heating(crust: &Crust, production: &[f64; ELEMENTS]) -> f64 {
    let h = crust.thickness.max(0.0);
    let decay = RADIOGENIC_DECAY_SHARE * h * crust.felsic();
    let mut top = 0.0;
    let mut sum = 0.0;
    for (index, (share, _)) in crust.layers.iter().enumerate() {
        let thickness = share * h;
        let heat = thickness * crust.layers.heat_production_of(index, production);
        sum += heat * (top + exponential_mean_depth(thickness, decay));
        top += thickness;
    }
    sum
}

/// Felsic radiogenic heat (W/m²) of each layer of `crust` (top first; diagnostic, #278): from
/// the layers' element inventories with [`EclogiteParams::layer_heat`], else the part of the
/// bulk felsic heat of #263 (exponential over the column's felsic thickness) that lies within
/// each layer's depth interval.
pub fn felsic_heat_by_layer(params: &EclogiteParams, crust: &Crust) -> [f64; MAX_LAYERS] {
    let mut heat = [0.0; MAX_LAYERS];
    let h = crust.thickness.max(0.0);
    if let Some(production) = &params.layer_heat {
        for (index, (share, _)) in crust.layers.iter().enumerate() {
            heat[index] = share * h * crust.layers.heat_production_of(index, production);
        }
        return heat;
    }
    let felsic = h * crust.felsic();
    let decay = RADIOGENIC_DECAY_SHARE * felsic;
    if felsic <= 0.0 || decay <= 0.0 {
        return heat;
    }
    let total = params.felsic_heat_production * felsic;
    let norm = -math::exp_m1(-felsic / decay);
    let mut top = 0.0;
    for (index, (share, _)) in crust.layers.iter().enumerate() {
        let bottom = top + share * h;
        let (a, b) = (top.min(felsic), bottom.min(felsic));
        heat[index] = total * (math::exp(-a / decay) - math::exp(-b / decay)) / norm;
        top = bottom;
    }
    heat
}

/// Depth (m below the top of the crystalline crust) of the eclogite transition in `crust` at
/// the Moho temperature `temperature` (°C): where the overburden of sediment and crust reaches
/// the transition pressure (the water above is left out).
pub fn transition_depth(params: &EclogiteParams, crust: &Crust, temperature: f64) -> f64 {
    let pressure = params.transition_pressure_at(temperature);
    let density = crust.density.max(1.0);
    ((pressure / GRAVITY - crust.sediment.max(0.0) * SEDIMENT_ROCK_DENSITY) / density).max(0.0)
}

/// Thickness (m) of the eclogite of `crust` deeper than `depth` (m below the top of the
/// crystalline crust), per layer (#267): the mafic part of each layer's portion below the
/// depth (layers mix their two end members evenly).
pub fn mafic_below(crust: &Crust, depth: f64) -> [f64; MAX_LAYERS] {
    let mut eclogite = [0.0; MAX_LAYERS];
    let h = crust.thickness.max(0.0);
    let mut top = 0.0;
    for (index, (share, felsic)) in crust.layers.iter().enumerate() {
        let bottom = top + share * h;
        eclogite[index] = (bottom - top.max(depth)).max(0.0) * (1.0 - felsic);
        top = bottom;
    }
    eclogite
}

/// Conductive time constant (Myr) of crust `thickness` m thick: the slowest mode of a layer
/// with a fixed-temperature top, `4h²/(π²κ)`.
pub fn thermal_time(thickness: f64) -> f64 {
    4.0 * thickness * thickness
        / (std::f64::consts::PI.powi(2) * THERMAL_DIFFUSIVITY)
        / SECONDS_PER_MYR
}

/// Lets the Moho temperature of `crust` (#267) relax towards the steady value `steady` (°C)
/// for `dt` Myr with the crust's conductive time constant ([`thermal_time`]): crust thickened
/// or thinned keeps its temperature at first and warms or cools over tens of Myr (England &
/// Thompson 1984). An unknown temperature (new crust, the start) takes the steady value, and
/// so does every sample without the lag.
pub fn relax_moho_temperature(params: &EclogiteParams, crust: &mut Crust, steady: f64, dt: f64) {
    let t = crust.moho_temperature;
    crust.moho_temperature = if !params.thermal_lag || !t.is_finite() {
        steady
    } else {
        let tau = thermal_time(crust.thickness.max(0.0));
        if tau <= 0.0 {
            steady
        } else {
            steady + (t - steady) * math::exp(-dt / tau)
        }
    };
}

/// Melt fraction of fertile felsic crust at `temperature` (°C, #267, Sebastian 2026-12-11):
/// none at or below the fluid-absent solidus ([`EclogiteParams::felsic_solidus`], 800 °C), then
/// linear from [`EclogiteParams::felsic_melt_onset`] (0.1) at the solidus to
/// [`EclogiteParams::felsic_melt_fraction`] (0.5) at the solidus plus
/// [`EclogiteParams::felsic_melting_range`] (950 °C), constant above. Each lithology melts in
/// steps at its own reactions (muscovite, then biotite breakdown), but these lie at different
/// temperatures in pelites (~850–875 °C), greywackes (~950 °C) and tonalites (825–1000 °C); a
/// layer is the mean of a ~110 km cell and of kilometres of mixed rock, so the sum of the steps
/// is a ramp. See `notes/issue-267/plan-partial-melt.md`.
pub fn felsic_melt_fraction_at(params: &EclogiteParams, temperature: f64) -> f64 {
    if !params.basal_melting || temperature.is_nan() || temperature <= params.felsic_solidus {
        return 0.0;
    }
    let overstep = ((temperature - params.felsic_solidus) / params.felsic_melting_range).min(1.0);
    // The largest fraction is at least the onset (the curve never falls with temperature).
    let largest = params.felsic_melt_fraction.max(params.felsic_melt_onset);
    params.felsic_melt_onset + (largest - params.felsic_melt_onset) * overstep
}

/// Bulk residue/melt partition coefficients of U, Th and K in felsic melting at
/// `temperature` (°C, #278): the HT values up to [`EclogiteParams::hpe_uht_onset`], the UHT
/// values from [`EclogiteParams::hpe_uht_full`], linear in between.
pub fn partition_at(params: &EclogiteParams, temperature: f64) -> [f64; ELEMENTS] {
    let range = params.hpe_uht_full - params.hpe_uht_onset;
    let t = if range > 0.0 {
        ((temperature - params.hpe_uht_onset) / range).clamp(0.0, 1.0)
    } else if temperature >= params.hpe_uht_onset {
        1.0
    } else {
        0.0
    };
    let mut d = [0.0; ELEMENTS];
    for (j, d) in d.iter_mut().enumerate() {
        let (ht, uht) = (params.hpe_partition_ht[j], params.hpe_partition_uht[j]);
        *d = ht * (1.0 - t) + uht * t;
    }
    d
}

/// Temperature (°C) at which fertile felsic crust melts to the fraction `degree` on the
/// melt-fraction curve ([`felsic_melt_fraction_at`]): the inverse of the ramp, the solidus
/// below its onset and the end of the range at its largest fraction (#278).
pub fn degree_temperature(params: &EclogiteParams, degree: f64) -> f64 {
    let largest = params.felsic_melt_fraction.max(params.felsic_melt_onset);
    let span = largest - params.felsic_melt_onset;
    let t = if span > 0.0 {
        ((degree - params.felsic_melt_onset) / span).clamp(0.0, 1.0)
    } else if degree >= largest {
        1.0
    } else {
        0.0
    };
    params.felsic_solidus + params.felsic_melting_range * t
}

/// Share of a source's inventory of U, Th and K that stays in the residue when it has melted
/// to the degree `degree` by batch melting (#278): `ρ = (1 − g) D / (D + g (1 − D))` with the
/// partition coefficients `D` ([`partition_at`]) at the temperature of that degree
/// ([`degree_temperature`]). 1 at `g` = 0; falls with the degree.
pub fn residue_share(params: &EclogiteParams, degree: f64) -> [f64; ELEMENTS] {
    let g = degree.clamp(0.0, 1.0);
    partition_at(params, degree_temperature(params, g)).map(|d| {
        let denominator = d + g * (1.0 - d);
        if denominator > 0.0 {
            ((1.0 - g) * d / denominator).clamp(0.0, 1.0)
        } else {
            // D = 0 at g = 0: nothing has melted yet.
            1.0
        }
    })
}

/// Volumetric heat capacity of the crust (J/(m³ K)) that its conductivity and diffusivity imply
/// (the conductive lag of [`thermal_time`] uses the same).
const CRUST_HEAT_CAPACITY: f64 = CRUST_CONDUCTIVITY / THERMAL_DIFFUSIVITY;

/// Change (K) of the lagged Moho temperature of a column `thickness` m thick when the latent
/// heat `latent` (J/kg) of `mass` kg/m² of melt is taken at the depth `from` and released at the
/// depth `to` (m; #278): the projection of the two heat pulses onto the slowest conductive mode
/// `sin(πz/2h)` (the one [`relax_moho_temperature`] follows; fixed surface temperature, heat flow
/// at the base), `2 L m (φ(to) − φ(from)) / (ρc h)` with `φ(h)` = 1 at the Moho. Negative when
/// the heat moves up; a release from outside the column passes `from` = `None`.
pub fn latent_moho_change(
    latent: f64,
    mass: f64,
    from: Option<f64>,
    to: f64,
    thickness: f64,
) -> f64 {
    if latent <= 0.0 || mass <= 0.0 || thickness <= 0.0 {
        return 0.0;
    }
    let mode =
        |z: f64| math::sin_cos(std::f64::consts::FRAC_PI_2 * (z / thickness).clamp(0.0, 1.0)).0;
    let taken = from.map_or(0.0, mode);
    2.0 * latent * mass * (mode(to) - taken) / (CRUST_HEAT_CAPACITY * thickness)
}

/// Felsic melting at the base of hot crust (#267) for `dt` Myr: with a linear geotherm from
/// the surface to the Moho temperature, each layer below the top one melts by the temperature
/// at its middle (its composition is uniform; judged by its hot base alone it would drain whole
/// over many steps) and its melt rises into the top layer with the segregation time.
///
/// A layer holds fertile felsic material (upper-crust-like rock with micas), restite (the
/// granulitic residue of earlier melting, or dry granulite) and mafic material (see
/// [`super::Layers::restite_of`]). At the temperature `T` with the melt fraction `F(T)`
/// ([`felsic_melt_fraction_at`]) and the share `1 − e^{−dt/t_seg}` that segregates in this
/// step, the share of the fertile material processed melts by `F` and leaves restite of degree
/// `F`, and the restite gives up `max(0, F (r + e) − e)`, with `e` the melt it has already given
/// up ([`super::Layers::melt`]). At a constant temperature a layer gives up `F` of its fertile
/// material once and then nothing; it melts again only when it gets hotter or fertile material
/// is mixed in (dehydration melting exhausts the micas, the residue is refractory until
/// hotter). Basalt mixed in and foundering (mafic mass only) change neither the fertile
/// material nor the restite.
///
/// The melt takes the heat-producing elements along by their partition (#278,
/// [`residue_share`]) and crystallises in the same column (in the top layer), where it releases
/// the latent heat it took at depth: the column's heat content is unchanged, but the heat moves
/// up, which cools the lagged Moho transiently ([`latent_moho_change`], returned in
/// [`FelsicMelt::latent`] and applied by [`founder`]). Returns the felsic mass moved (kg/m²):
/// in total, from layers at the largest melt fraction (at or above the solidus plus the
/// range), and from restite melting again (both diagnostics), and the elements moved. Mass,
/// felsic mass and mafic mass of the column are unchanged; the layers' composition changes and
/// restite forms.
pub fn melt_felsic(params: &EclogiteParams, crust: &mut Crust, dt: f64) -> FelsicMelt {
    let t = crust.moho_temperature;
    let h = crust.thickness;
    if !params.basal_melting
        || dt <= 0.0
        || h <= 0.0
        || t.is_nan()
        || t <= params.felsic_solidus
        || crust.layers.count() < 2
    {
        return FelsicMelt::default();
    }
    let mass = h * crust.density;
    let rise = -math::exp_m1(-dt / params.melt_segregation_time.max(1e-9));
    let gradient = (t - SURFACE_TEMPERATURE) / h;
    let solidus_depth = (params.felsic_solidus - SURFACE_TEMPERATURE) / gradient;
    let full_temperature = params.felsic_solidus + params.felsic_melting_range;
    let mut melt = FelsicMelt::default();
    // Layer boundaries before any change, from the bottom (moving felsic mass from layer i
    // into layer 0 keeps the indices of the layers above i).
    let mut bounds = [(0.0, 0.0); MAX_LAYERS];
    let mut top = 0.0;
    for (index, (share, _)) in crust.layers.iter().enumerate() {
        bounds[index] = (top, top + share * h);
        top += share * h;
    }
    for index in (1..crust.layers.count()).rev() {
        let (upper, lower) = bounds[index];
        let middle = 0.5 * (upper + lower);
        if middle <= solidus_depth {
            continue;
        }
        let temperature = SURFACE_TEMPERATURE + gradient * middle;
        let fraction = felsic_melt_fraction_at(params, temperature);
        let moved = crust.layers.melt(index, fraction, rise, &|degree| {
            residue_share(params, degree)
        });
        if moved.total <= 0.0 {
            continue;
        }
        melt.total += moved.total * mass;
        melt.from_restite += moved.from_restite * mass;
        for (sum, element) in melt.elements.iter_mut().zip(moved.elements) {
            *sum += element * mass;
        }
        if temperature >= full_temperature {
            melt.full += moved.total * mass;
        }
        // The latent heat goes from this layer's middle to the top layer's (#278).
        melt.latent += latent_moho_change(
            params.latent_heat,
            moved.total * mass,
            Some(middle),
            0.5 * (bounds[0].0 + bounds[0].1),
            h,
        );
    }
    melt
}

/// Felsic melt (kg/m²) moved up by [`melt_felsic`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FelsicMelt {
    /// All of it.
    pub total: f64,
    /// From layers at the largest melt fraction.
    pub full: f64,
    /// From restite melting again.
    pub from_restite: f64,
    /// The inventories of the heat-producing elements it took along (#278; kg/m² of
    /// felsic-mass equivalents, see [`super::Layers::elements_of`]).
    pub elements: [f64; ELEMENTS],
    /// Change (K) of the lagged Moho temperature by its latent heat (#278,
    /// [`latent_moho_change`]); applied by [`founder`].
    pub latent: f64,
}

/// Melt fraction of mafic crust at `temperature` (°C, #267).
pub fn mafic_melt_fraction(params: &EclogiteParams, temperature: f64) -> f64 {
    if !params.basal_melting {
        return 0.0;
    }
    params.mafic_melt_fraction
        * ((temperature - params.mafic_solidus) / params.mafic_melting_range).clamp(0.0, 1.0)
}

/// Density (kg/m³) of the felsic end member: bulk continental crust
/// ([`crate::isostasy::CONTINENTAL_DENSITY`]) of [`CONTINENTAL_FELSIC`] with the rest at
/// [`MAFIC_DENSITY`], mixed by volume (~2719).
pub fn felsic_density() -> f64 {
    let continental = crate::isostasy::CONTINENTAL_DENSITY;
    CONTINENTAL_FELSIC / (1.0 / continental - (1.0 - CONTINENTAL_FELSIC) / MAFIC_DENSITY)
}

/// What the deep-crust pass of a step did to one sample: crystalline mass that foundered
/// (kg/m², the residue that left the crust), carbon of the altered crust that left with it
/// (mol/m²), felsic melt that rose from the lower layers into the top layer (and the part of it
/// from layers at the largest melt fraction), and tonalitic melt
/// of foundering eclogite that stayed in the crust as felsic material (kg/m², #267).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Foundered {
    pub mass: f64,
    pub altered: f64,
    pub felsic_melt: FelsicMelt,
    pub mafic_melt: f64,
    /// Basalt of the asthenosphere that replaced the residue, added to the column (#277).
    pub underplated: f64,
}

/// The deep-crust pass for one sample over `dt` Myr at the simulated time `time` (Myr), below
/// a mantle of potential temperature `mantle` (°C): (1) the Moho temperature relaxes towards
/// its steady value, (2) felsic melting moves felsic material up, (3) the eclogite below the
/// transition founders at the foundering rate, from each layer's mafic part, at a mafic density
/// (at least [`MAFIC_DENSITY`] and the column's), and of what founders, the mafic melt
/// fraction at the Moho temperature rises into the top layer as felsic material at the felsic
/// density ([`felsic_density`]); only the residue leaves. The felsic mass, metasediment and
/// marble stay; the altered crust's carbon leaves with the residue as a concentration.
///
/// With `melting` (#277), the asthenosphere that replaces the foundered residue melts by
/// decompression to the Moho and the melt underplates the column (in
/// [`Foundered::underplated`]).
pub(super) fn founder(
    params: &EclogiteParams,
    crust: &mut Crust,
    time: f64,
    dt: f64,
    mantle: f64,
    melting: Option<&mut Melting>,
) -> Foundered {
    if !params.enabled || dt <= 0.0 || crust.thickness <= 0.0 {
        return Foundered::default();
    }
    let steady = moho_temperature(params, crust, time, mantle);
    relax_moho_temperature(params, crust, steady, dt);
    let mut temperature = crust.moho_temperature;
    let felsic_melt = melt_felsic(params, crust, dt);
    // The latent heat of the melt moved up cools the lagged Moho (#278); without the lag the
    // column is in its steady state at once and the transient has no effect.
    if params.thermal_lag && felsic_melt.latent != 0.0 {
        crust.moho_temperature += felsic_melt.latent;
        temperature = crust.moho_temperature;
    }
    let depth = transition_depth(params, crust, temperature);
    let eclogite = mafic_below(crust, depth);
    let total: f64 = eclogite.iter().sum();
    if total <= 0.0 {
        return Foundered {
            felsic_melt,
            ..Foundered::default()
        };
    }
    let rate = foundering_rate(params, temperature, mantle, total);
    let fraction = -math::exp_m1(-rate * dt);
    if fraction <= 0.0 {
        return Foundered {
            felsic_melt,
            ..Foundered::default()
        };
    }
    let before = *crust;
    let removed = eclogite.map(|thickness| thickness * fraction);
    let foundered = crust.remove_mafic(&removed, MAFIC_DENSITY.max(crust.density));
    let melt = foundered * mafic_melt_fraction(params, temperature);
    crust.add_felsic_melt(melt, felsic_density());
    // The tonalitic melt formed in the sinking eclogite (heated by the mantle) and releases its
    // latent heat where it crystallises, in the top layer (#278).
    if params.thermal_lag && melt > 0.0 && crust.moho_temperature.is_finite() {
        let top = 0.5 * crust.layers.share(0) * crust.thickness;
        crust.moho_temperature +=
            latent_moho_change(params.latent_heat, melt, None, top, crust.thickness);
    }
    let mass = before.thickness * before.density - crust.thickness * crust.density;
    let mut underplated = 0.0;
    if let Some(melting) = melting {
        let moho = crust.thickness + crust.sediment.max(0.0);
        let lid = melting.lithosphere_base_of(crust, thermal_fraction(crust.strength_age(time)));
        // The residue fills at most the space of the foundered root (#274).
        let root = (foundered - melt) / MAFIC_DENSITY.max(before.density);
        let melt = melting.delamination_melt(
            foundered - melt,
            MAFIC_DENSITY.max(before.density),
            moho,
            lid,
        );
        underplated = melting.underplate(crust, melt);
        melting.added_delamination += underplated;
        melting.keel_delamination += melting.add_residue(crust, underplated, root);
    }
    Foundered {
        mass,
        altered: before.altered_carbon() - crust.altered_carbon(),
        felsic_melt,
        mafic_melt: melt,
        underplated,
    }
}

impl Simulation {
    /// The mantle potential temperature (°C) that the foundering sees: the simulated one
    /// (#208 phase 3).
    pub(super) fn eclogite_mantle_temperature(&self) -> f64 {
        self.mantle_temperature()
    }

    /// The eclogite parameters with the crust's radiogenic heat of the step: it decays with the
    /// run time (#208 phase 3), the felsic crust's by its composition and epoch (#268), and with
    /// the layers' heat (#278) each element's production per unit of inventory.
    pub fn eclogite_heat_params(&self) -> EclogiteParams {
        let factors = self.crust_heat_factors();
        let mut params = self.params.eclogite.clone();
        params.felsic_heat_production *= factors.felsic;
        params.mafic_heat_production *= factors.mafic;
        params.layer_heat = self.layer_heat().map(|heat| heat.production);
        params.keel = self.params.keel.heat_flow();
        params
    }

    /// Lets thick mafic crust founder for `dt` Myr (see the module documentation): every
    /// sample, hidden ones included. Records the mass in the ledger and the carbon of the
    /// altered crust with the subducted carbon.
    pub(super) fn founder_eclogite(&mut self, dt: f64) {
        // The layers' element inventories follow the epoch's enrichment (#278).
        self.rescale_elements();
        if !self.params.eclogite.enabled || dt <= 0.0 {
            return;
        }
        let time = self.time;
        let mantle = self.eclogite_mantle_temperature();
        let params = self.eclogite_heat_params();
        let layer_heat = self.layer_heat();
        // Weights of the elements' heat, for the melt's heat-producing inventory (diagnostic).
        let weights = layer_heat.map_or_else(
            || super::thermal::crust_element_factors(time),
            |heat| heat.production,
        );
        let weight: f64 = weights.iter().sum();
        let params = &params;
        let mut total = Foundered::default();
        let mut continental = 0.0;
        // The asthenosphere replacing foundered roots melts (#277).
        let mut melting = self.melting();
        for plate in &mut self.plates {
            for crust in plate.crust.iter_mut().flatten() {
                let origin = crust.is_continental_origin();
                let thickness = crust.thickness;
                let foundered = founder(params, crust, time, dt, mantle, melting.as_mut());
                if foundered.mass > 0.0 {
                    let bin = [40e3, 45e3, 50e3, 55e3, 65e3]
                        .iter()
                        .filter(|&&limit| thickness >= limit)
                        .count();
                    self.ledger.foundered_by_thickness[bin] += foundered.mass;
                }
                total.mass += foundered.mass;
                total.altered += foundered.altered;
                total.felsic_melt.total += foundered.felsic_melt.total;
                total.felsic_melt.full += foundered.felsic_melt.full;
                total.felsic_melt.from_restite += foundered.felsic_melt.from_restite;
                total.felsic_melt.latent += foundered.felsic_melt.latent;
                for (sum, element) in total
                    .felsic_melt
                    .elements
                    .iter_mut()
                    .zip(foundered.felsic_melt.elements)
                {
                    *sum += element;
                }
                total.mafic_melt += foundered.mafic_melt;
                if origin {
                    continental += foundered.mass;
                }
            }
        }
        if total.mass != 0.0 {
            self.ledger.record(Term::EclogiteFoundering, -total.mass);
            self.ledger.foundered_continental -= continental;
        }
        self.ledger.felsic_melt += total.felsic_melt.total;
        self.ledger.felsic_melt_full += total.felsic_melt.full;
        self.ledger.felsic_melt_restite += total.felsic_melt.from_restite;
        if weight > 0.0 {
            self.ledger.felsic_melt_heat += total
                .felsic_melt
                .elements
                .iter()
                .zip(weights)
                .map(|(element, w)| element * w)
                .sum::<f64>()
                / weight;
        }
        self.ledger.mafic_melt += total.mafic_melt;
        self.trench_sediment.altered_foundered += total.altered;
        if let Some(melting) = &melting {
            self.record_underplating(melting);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tectonics::crust::new_oceanic_crust;

    use crate::tectonics::crust::NO_REHEATING;
    use crate::tectonics::layers::LOWER_FELSIC;

    fn mafic_column(thickness: f64, time: f64) -> Crust {
        Crust {
            thickness,
            density: 2950.0,
            ..new_oceanic_crust(time - 200.0)
        }
    }

    /// The transition lies near 42 km at the reference temperature and deepens when hotter.
    #[test]
    fn transition_depth_follows_pressure_and_temperature() {
        let params = EclogiteParams::default();
        let crust = mafic_column(50e3, 1000.0);
        let reference = transition_depth(&params, &crust, params.reference_temperature);
        assert!((reference - 41.5e3).abs() < 1e3, "{reference}");
        assert!(transition_depth(&params, &crust, 1000.0) > reference + 5e3);
    }

    /// Hot, thick eclogite founders within a few Myr; cold crust stays metastable.
    #[test]
    fn foundering_is_fast_when_hot_and_slow_when_cold() {
        let params = EclogiteParams::default();
        let mantle = REFERENCE_MANTLE_TEMPERATURE;
        let hot = 1.0 / foundering_rate(&params, 850.0, mantle, 15e3);
        assert!(hot < 3.0, "{hot}");
        let cold = 1.0 / foundering_rate(&params, 550.0, mantle, 15e3);
        assert!(cold > 1000.0, "{cold}");
        // A hotter mantle: larger contrast, faster.
        assert!(
            foundering_rate(&params, 750.0, mantle + 200.0, 5e3)
                > foundering_rate(&params, 750.0, mantle, 5e3)
        );
        assert_eq!(foundering_rate(&params, 900.0, mantle, 0.0), 0.0);
    }

    /// Thicker crust has a hotter Moho; a plume-reheated young lithosphere too.
    #[test]
    fn moho_temperature_rises_with_thickness_and_heat_flow() {
        let params = EclogiteParams::default();
        let time = 1000.0;
        let mantle = REFERENCE_MANTLE_TEMPERATURE;
        let t40 = moho_temperature(&params, &mafic_column(40e3, time), time, mantle);
        let t60 = moho_temperature(&params, &mafic_column(60e3, time), time, mantle);
        assert!(t60 > t40 + 150.0, "{t40} {t60}");
        assert!((450.0..900.0).contains(&t40), "{t40}");
        let mut young = mafic_column(40e3, time);
        young.reheated = time - 5.0;
        assert!(moho_temperature(&params, &young, time, mantle) > t40 + 100.0);
        assert!(moho_temperature(&params, &mafic_column(200e3, time), time, mantle) <= mantle);
    }

    /// The felsic heat concentrated towards the top warms the Moho less than the same heat
    /// spread uniformly; continental crust (felsic upper, mafic lower part, #263) warms its
    /// Moho about as much as its bulk heat production decaying with 10 km depth would.
    #[test]
    fn felsic_heat_is_concentrated_towards_the_top() {
        let (production, thickness) = (1.3e-6, 25e3);
        let ratio = felsic_radiogenic_heating(production, thickness)
            / (production * thickness * thickness / 2.0);
        assert!((0.5..0.75).contains(&ratio), "{ratio}");
        assert_eq!(felsic_radiogenic_heating(production, 0.0), 0.0);
        let params = EclogiteParams::default();
        for h in [35e3, 50e3, 65e3] {
            let felsic = CONTINENTAL_FELSIC * h;
            let layered = felsic_radiogenic_heating(params.felsic_heat_production, felsic)
                + params.mafic_heat_production * (h * h - felsic * felsic) / 2.0;
            // Bulk 0.9 µW/m³ decaying with 10 km per 35 km of crust over the whole column.
            let decay = 10e3 / 35e3 * h;
            let x = h / decay;
            let surface = BULK_CONTINENTAL_HEAT_PRODUCTION * h / (decay * -math::exp_m1(-x));
            let bulk = surface * decay * decay * (1.0 - math::exp(-x) * (1.0 + x));
            assert!((layered / bulk - 1.0).abs() < 0.05, "{h}: {layered} {bulk}");
        }
    }

    /// The Moho temperature rises with the thickness at every age and with the mantle
    /// temperature, and falls with the age (#228 review).
    #[test]
    fn moho_temperature_is_monotonic() {
        let params = EclogiteParams::default();
        let time = 1000.0;
        let mantle = REFERENCE_MANTLE_TEMPERATURE;
        for age in [1.0, 5.0, 20.0, 60.0, 200.0, 1000.0] {
            let mut previous = f64::NEG_INFINITY;
            for thickness in (20..=75).map(|km| f64::from(km) * 1e3) {
                let crust = Crust {
                    reheated: NO_REHEATING,
                    ..mafic_column(thickness, time)
                };
                let crust = Crust {
                    birth: time - age,
                    ..crust
                };
                let t = moho_temperature(&params, &crust, time, mantle);
                assert!(t >= previous, "age {age}, {thickness}: {t} < {previous}");
                previous = t;
                let older = Crust {
                    birth: time - 2.0 * age,
                    ..crust
                };
                assert!(moho_temperature(&params, &older, time, mantle) <= t);
                assert!(moho_temperature(&params, &crust, time, mantle + 200.0) >= t);
            }
        }
    }

    /// Continental crust has a mafic lower part (#263): a thickened continental root on old,
    /// cold lithosphere founders down to the transition within Myr (deeper when hotter: ~54 km
    /// for 65 km), normal continental crust does not or only very slowly, and the felsic mass
    /// stays.
    #[test]
    fn thickened_continental_roots_founder() {
        let params = EclogiteParams {
            basal_melting: false,
            ..EclogiteParams::default()
        };
        let time = 1000.0;
        let mantle = REFERENCE_MANTLE_TEMPERATURE;
        let mut normal = continent(34e3, time);
        founder(&params, &mut normal, time, 100.0, mantle, None);
        assert!(normal.thickness > 34e3 - 10.0, "{}", normal.thickness);
        // Slightly thicker crust is inside the eclogite field at its cold Moho (~590 °C), but
        // the reaction is slow there (metastable granulite): little goes in 100 Myr.
        let mut cold = continent(38e3, time);
        founder(&params, &mut cold, time, 100.0, mantle, None);
        assert!(cold.thickness > 37.5e3, "{}", cold.thickness);
        // At its steady Moho temperature (unknown temperature: the steady value).
        let mut thick = continent(65e3, time);
        let before = thick;
        let foundered = founder(&params, &mut thick, time, 10.0, mantle, None);
        assert!(foundered.mass > 0.0);
        assert!(
            (40e3..58e3).contains(&thick.thickness),
            "{}",
            thick.thickness
        );
        assert!((thick.felsic_mass() / before.felsic_mass() - 1.0).abs() < 1e-12);
        assert!(thick.felsic() > CONTINENTAL_FELSIC);
        // Only the lower layer lost mass; the upper layer kept its composition.
        assert!((thick.layers.top_felsic() - crate::tectonics::layers::UPPER_FELSIC).abs() < 1e-12);
    }

    /// Continental crust of the start composition at `thickness` m, old and cold.
    fn continent(thickness: f64, time: f64) -> Crust {
        Crust {
            layers: Layers::continental(EclogiteParams::default().refractory_residue()),
            density: crate::isostasy::CONTINENTAL_DENSITY,
            floor_birth: crate::tectonics::crust::NO_SEA_FLOOR,
            reheated: NO_REHEATING,
            birth: -1000.0,
            ..mafic_column(thickness, time)
        }
    }

    /// The lithospheric geotherm of continental crust (#298): at the reference mantle 35 km of
    /// crust with today's heat over fertile lithosphere take ~31 mW/m² from the mantle (the
    /// basal heat flow of the geotherm it replaces), on a full keel ~14 mW/m²; thicker, more
    /// radiogenic crust takes less and is hotter; the Moho never exceeds the mantle.
    #[test]
    fn the_lithospheric_geotherm_fixes_the_base_temperature() {
        let params = EclogiteParams::default();
        assert!(params.lithospheric_geotherm);
        let time = 1000.0;
        let mantle = REFERENCE_MANTLE_TEMPERATURE;
        let fertile = continent(35e3, time);
        assert!(fertile.is_continental_origin());
        let reference = continental_geotherm(&params, &fertile, time, mantle).unwrap();
        assert!(
            (reference.mantle_heat_flow - 0.0309).abs() < 1e-3,
            "{reference:?}"
        );
        assert!(
            reference.moho > 500.0 && reference.moho < 620.0,
            "{reference:?}"
        );
        assert_eq!(
            moho_temperature(&params, &fertile, time, mantle),
            reference.moho
        );
        let keel = Crust {
            craton: 1.0,
            keel: crate::tectonics::keel::Keel::NONE,
            ..fertile
        };
        let cratonic = continental_geotherm(&params, &keel, time, mantle).unwrap();
        assert!(
            (cratonic.mantle_heat_flow - 0.0141).abs() < 1e-3,
            "{cratonic:?}"
        );
        assert!(cratonic.moho < reference.moho - 100.0);
        // Thicker crust: less heat from the mantle, a hotter Moho.
        let thick = continental_geotherm(&params, &continent(60e3, time), time, mantle).unwrap();
        assert!(thick.mantle_heat_flow < reference.mantle_heat_flow);
        assert!(thick.moho > reference.moho + 200.0);
        // More radiogenic heat: less heat from the mantle.
        let hot_params = EclogiteParams {
            felsic_heat_production: 2.0 * params.felsic_heat_production,
            ..params.clone()
        };
        let hot = continental_geotherm(&hot_params, &fertile, time, mantle).unwrap();
        assert!(hot.mantle_heat_flow < reference.mantle_heat_flow);
        assert!(hot.moho > reference.moho);
        for thickness in [20e3, 35e3, 80e3, 150e3] {
            for heat in [1.0, 5.0, 20.0] {
                let p = EclogiteParams {
                    felsic_heat_production: heat * params.felsic_heat_production,
                    ..params.clone()
                };
                let crust = continent(thickness, time);
                if let Some(g) = continental_geotherm(&p, &crust, time, mantle + 200.0) {
                    assert!(
                        g.moho <= mantle + 200.0 && g.mantle_heat_flow >= 0.0,
                        "{g:?}"
                    );
                }
            }
        }
        // Crust whose own heat exceeds the base temperature takes nothing from the mantle.
        let extreme = EclogiteParams {
            felsic_heat_production: 50.0 * params.felsic_heat_production,
            ..params.clone()
        };
        let clamped = continental_geotherm(&extreme, &continent(60e3, time), time, mantle).unwrap();
        assert_eq!(clamped.mantle_heat_flow, 0.0);
        assert_eq!(clamped.moho, mantle);
        // A hotter mantle: hotter base, more heat.
        let warm = continental_geotherm(&params, &fertile, time, mantle + 200.0).unwrap();
        assert!(warm.mantle_heat_flow > reference.mantle_heat_flow && warm.moho > reference.moho);
    }

    /// With `keel.heat_flow` (#274) the geotherm's lithosphere follows the carried keel: no
    /// keel (dry base above 110 km) gives fertile lithosphere's heat flow, a full one the
    /// cratonic; the Moho of 40 km of crust is cooler on a keel, and the off state reads the
    /// prescribed tracer.
    #[test]
    fn keels_lower_the_basal_heat_flow() {
        let time = 1000.0;
        let mantle = REFERENCE_MANTLE_TEMPERATURE;
        let off = EclogiteParams::default();
        let on = EclogiteParams {
            keel: true,
            ..off.clone()
        };
        let with = |keel: f64| Crust {
            keel: crate::tectonics::keel::Keel {
                thickness: keel,
                melt: 0.0,
                initial: 0.0,
            },
            ..continent(40e3, time)
        };
        let q = |params: &EclogiteParams, crust: &Crust| {
            continental_geotherm(params, crust, time, mantle).unwrap()
        };
        let fertile = q(&off, &continent(40e3, time));
        assert_eq!(q(&on, &with(60e3)), fertile);
        let keeled = q(&on, &with(210e3));
        let prescribed = q(
            &off,
            &Crust {
                craton: 1.0,
                ..continent(40e3, time)
            },
        );
        assert!((keeled.mantle_heat_flow - prescribed.mantle_heat_flow).abs() < 1e-12);
        assert!(keeled.mantle_heat_flow < 0.6 * fertile.mantle_heat_flow);
        assert!(keeled.moho < fertile.moho - 100.0);
        // Off, the residue is not read.
        assert_eq!(q(&off, &with(210e3)), fertile);
    }

    /// A plume or stretching (a young strength age) thins the mantle lithosphere: the Moho
    /// warms, about as much as the half-space solution of that age with fertile lithosphere,
    /// and more heat leaves the mantle (#298). Oceanic crust and the switch off keep main's
    /// geotherm.
    #[test]
    fn reheating_thins_the_lid_and_the_switch_restores_main() {
        let params = EclogiteParams::default();
        let off = EclogiteParams {
            lithospheric_geotherm: false,
            ..params.clone()
        };
        let time = 1000.0;
        let mantle = 1570.0;
        let old = continent(37e3, time);
        let mut reheated = old;
        reheated.reheat(time, 25.0);
        let cold = moho_temperature(&params, &old, time, mantle);
        let warm = moho_temperature(&params, &reheated, time, mantle);
        assert!(warm > cold + 100.0, "{cold} {warm}");
        assert!(warm <= moho_temperature(&off, &reheated, time, mantle) + 1.0);
        // The thinned lid carries more heat out of the mantle.
        let q = |crust: &Crust| {
            continental_geotherm(&params, crust, time, mantle)
                .unwrap()
                .mantle_heat_flow
        };
        assert!(q(&reheated) > q(&old));
        // Off: no geotherm, main's half-space and basal flux.
        assert!(continental_geotherm(&off, &old, time, mantle).is_none());
        let scale =
            (mantle - SURFACE_TEMPERATURE) / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_TEMPERATURE);
        let main = SURFACE_TEMPERATURE
            + scale * off.continental_basal_heat_flow * old.thickness / CRUST_CONDUCTIVITY
            + radiogenic_moment(&off, &old) / CRUST_CONDUCTIVITY;
        assert_eq!(moho_temperature(&off, &old, time, mantle), main.min(mantle));
        // Oceanic crust has no lithospheric geotherm.
        let ocean = mafic_column(7e3, time);
        assert!(continental_geotherm(&params, &ocean, time, mantle).is_none());
        assert_eq!(
            moho_temperature(&params, &ocean, time, mantle),
            moho_temperature(&off, &ocean, time, mantle)
        );
    }

    /// Thermal lag (#267): a column thickened from 35 to 65 km keeps its cold Moho at first,
    /// founders much less in 10 Myr than at its steady temperature, and warms towards the
    /// steady value over its time constant (~54 Myr).
    #[test]
    fn thickened_crust_warms_with_a_lag() {
        let params = EclogiteParams::default();
        let time = 1000.0;
        let mantle = REFERENCE_MANTLE_TEMPERATURE;
        assert!(
            (thermal_time(50e3) - 32.0).abs() < 1.0,
            "{}",
            thermal_time(50e3)
        );
        assert!((thermal_time(65e3) - 54.0).abs() < 1.5);
        let cold = moho_temperature(&params, &continent(35e3, time), time, mantle);
        let steady = moho_temperature(&params, &continent(65e3, time), time, mantle);
        assert!(steady > cold + 400.0, "{cold} {steady}");
        let mut lagged = Crust {
            moho_temperature: cold,
            ..continent(65e3, time)
        };
        let mut instant = continent(65e3, time);
        let slow = founder(&params, &mut lagged, time, 10.0, mantle, None);
        let fast = founder(&params, &mut instant, time, 10.0, mantle, None);
        assert!(slow.mass < 0.2 * fast.mass, "{} {}", slow.mass, fast.mass);
        let expected = steady + (cold - steady) * math::exp(-10.0 / thermal_time(65e3));
        assert!((lagged.moho_temperature - expected).abs() < 30.0);
        // Without the lag the same column takes the steady value at once.
        let mut off = Crust {
            moho_temperature: cold,
            ..continent(65e3, time)
        };
        let params_off = EclogiteParams {
            thermal_lag: false,
            ..params.clone()
        };
        founder(&params_off, &mut off, time, 10.0, mantle, None);
        assert!(off.moho_temperature > lagged.moho_temperature + 100.0);
    }

    /// Basal melting (#267): fertile felsic crust below the felsic solidus rises into the top
    /// layer (mass and felsic mass conserved), the residual lower crust does not melt, and of
    /// hot foundering eclogite a melt fraction stays as felsic crust.
    #[test]
    fn hot_bases_melt() {
        let params = EclogiteParams::default();
        let time = 1000.0;
        // A continent underthrust by another one: fertile upper crust at the base.
        let mut stacked = continent(35e3, time);
        stacked.add_crust_with(
            &crate::tectonics::crust::AddedCrust {
                thickness: 30e3,
                density: crate::isostasy::CONTINENTAL_DENSITY,
                layers: Layers::continental(EclogiteParams::default().refractory_residue()),
                metasediment: 0.0,
                carbon: CrustCarbon::NONE,
                moho_temperature: f64::NAN,
                placement: crate::tectonics::Placement::Bottom,
            },
            f64::INFINITY,
            4,
        );
        assert_eq!(stacked.layers.count(), 4);
        // The underthrust upper crust's middle (44 of 65 km) at ~820 °C.
        stacked.moho_temperature = 1200.0;
        let (mass, felsic) = (stacked.thickness * stacked.density, stacked.felsic_mass());
        let top = stacked.layers.top_felsic();
        let moved = melt_felsic(&params, &mut stacked, 1.0).total;
        assert!(moved > 0.0);
        assert!(stacked.layers.top_felsic() > top);
        assert!((stacked.thickness * stacked.density / mass - 1.0).abs() < 1e-12);
        assert!((stacked.felsic_mass() / felsic - 1.0).abs() < 1e-12);
        // Cold crust does not melt.
        stacked.moho_temperature = 650.0;
        assert_eq!(melt_felsic(&params, &mut stacked, 1.0).total, 0.0);
        // Hot foundering: a melt fraction of the eclogite stays as felsic crust.
        let mut hot = continent(65e3, time);
        let before = hot;
        let foundered = founder(
            &params,
            &mut hot,
            time,
            10.0,
            REFERENCE_MANTLE_TEMPERATURE,
            None,
        );
        assert!(foundered.mafic_melt > 0.0);
        assert!(
            (hot.felsic_mass() - before.felsic_mass() - foundered.mafic_melt).abs()
                < 1e-9 * foundered.mafic_melt
        );
        assert!(
            (before.thickness * before.density - hot.thickness * hot.density - foundered.mass)
                .abs()
                < 1e-6 * foundered.mass
        );
        assert!(mafic_melt_fraction(&params, 1000.0) > 0.39);
        assert_eq!(mafic_melt_fraction(&params, 840.0), 0.0);
    }

    /// The melt fraction of fertile felsic crust (#267, Sebastian 2026-12-11): none up to
    /// 800 °C, 10% just above, linear to 50% at 950 °C, constant above; off with basal melting.
    #[test]
    fn felsic_melt_fraction_curve() {
        let params = EclogiteParams::default();
        let f = |t| felsic_melt_fraction_at(&params, t);
        assert_eq!(f(f64::NAN), 0.0);
        assert_eq!(f(700.0), 0.0);
        assert_eq!(f(800.0), 0.0);
        assert!((f(800.0 + 1e-9) - 0.1).abs() < 1e-9);
        assert!((f(875.0) - 0.3).abs() < 1e-12);
        assert!((f(950.0) - 0.5).abs() < 1e-12);
        assert!((f(1200.0) - 0.5).abs() < 1e-12);
        let mut last = 0.0;
        for step in 0..=600 {
            let value = f(700.0 + f64::from(step));
            assert!(value >= last && value <= 0.5);
            last = value;
        }
        let off = EclogiteParams {
            basal_melting: false,
            ..params
        };
        assert_eq!(felsic_melt_fraction_at(&off, 900.0), 0.0);
    }

    /// A two-layer column of 40 km: fertile felsic crust of `felsic` in both halves.
    fn two_layers(felsic: f64, moho_temperature: f64) -> Crust {
        Crust {
            layers: Layers::from_parts(&[(0.5, felsic), (0.5, felsic)]),
            moho_temperature,
            ..continent(40e3, 1000.0)
        }
    }

    /// Mafic mass (kg/m²) of a column.
    fn mafic_mass(crust: &Crust) -> f64 {
        crust.thickness * crust.density - crust.felsic_mass()
    }

    /// Fertile felsic material, restite and the restite's extracted melt of the layer `index`
    /// (fractions of the column's mass).
    fn parts(crust: &Crust, index: usize) -> (f64, f64, f64) {
        let share = crust.layers.share(index);
        (
            share * crust.layers.fertile_of(index),
            share * crust.layers.restite_of(index),
            share * crust.layers.extracted_of(index),
        )
    }

    /// Partial melting (#267): a fertile layer hot enough for the largest melt fraction gives up
    /// exactly half of its fertile material over many steps and then nothing, and what is left
    /// is restite of degree 0.5 (with the layer's mafic part); mass, felsic and mafic mass are
    /// conserved, and the restite's source grows by exactly the fertile material processed.
    #[test]
    fn hot_layer_gives_up_its_melt_fraction_once() {
        let params = EclogiteParams::default();
        // The whole lower layer (from 20 km down) is above 950 °C.
        let mut crust = two_layers(0.9, 2000.0);
        let column = crust.thickness * crust.density;
        let (felsic, mafic) = (crust.felsic_mass(), mafic_mass(&crust));
        // Its fertile material: half the column, 0.9 of it.
        let fertile = 0.5 * 0.9;
        let mut total = 0.0;
        let mut last = 0.0;
        for _ in 0..60 {
            let (p, r, e) = parts(&crust, 1);
            let moved = melt_felsic(&params, &mut crust, 1.0);
            assert!((moved.total - moved.full).abs() <= 1e-9 * column.max(moved.total));
            last = moved.total;
            total += moved.total;
            assert!((crust.thickness * crust.density / column - 1.0).abs() < 1e-12);
            assert!((crust.felsic_mass() / felsic - 1.0).abs() < 1e-12);
            assert!((mafic_mass(&crust) / mafic - 1.0).abs() < 1e-9);
            // The restite's source grows by the fertile material processed.
            let (p2, r2, e2) = parts(&crust, 1);
            assert!(((r2 + e2) - (r + e) - (p - p2)).abs() < 1e-12);
            // The top layer receives fertile melt, no restite.
            assert_eq!(crust.layers.restite_of(0), 0.0);
        }
        assert!(
            (total / column - 0.5 * fertile).abs() < 1e-9,
            "{} {}",
            total / column,
            0.5 * fertile
        );
        assert!(last < 1e-12 * column, "still melting: {last}");
        // The residue: 0.275 of the column, its felsic part (0.225) all restite of degree 0.5,
        // 0.05 mafic.
        let layers = &crust.layers;
        assert!((layers.share(1) - 0.275).abs() < 1e-9);
        assert!((layers.bottom_felsic() - 0.225 / 0.275).abs() < 1e-9);
        assert!((layers.bottom_restite() - layers.bottom_felsic()).abs() < 1e-9);
        assert!(layers.fertile_of(1) < 1e-9);
        assert!((layers.bottom_depletion() - 0.5).abs() < 1e-9);
        assert_eq!(melt_felsic(&params, &mut crust, 1.0).total, 0.0);
    }

    /// No re-melting without further heating (#267): a layer that has given up the melt of its
    /// temperature gives nothing more there, nothing after cooling and re-heating to the same
    /// temperature, and the difference of the melt fractions times its source when it gets
    /// hotter; fresh fertile crust mixed in melts again.
    #[test]
    fn depleted_layers_do_not_melt_again() {
        let params = EclogiteParams::default();
        // The lower layer's middle (30 km of 40) at ~810 °C, deeper and hotter (~910 °C) as
        // it gives up its melt: partly molten.
        let mut crust = two_layers(0.9, 1080.0);
        let column = crust.thickness * crust.density;
        let (felsic, mafic) = (crust.felsic_mass(), mafic_mass(&crust));
        let source = |crust: &Crust| {
            let (p, r, e) = parts(crust, 1);
            p + r + e
        };
        let s0 = source(&crust);
        // The layer's middle temperature in the current geometry.
        let middle = |crust: &Crust| {
            let depth = (1.0 - 0.5 * crust.layers.share(1)) * crust.thickness;
            SURFACE_TEMPERATURE
                + (crust.moho_temperature - SURFACE_TEMPERATURE) * depth / crust.thickness
        };
        let mut total = 0.0;
        for _ in 0..200 {
            total += melt_felsic(&params, &mut crust, 1.0).total;
            assert!((crust.felsic_mass() / felsic - 1.0).abs() < 1e-12);
            assert!((mafic_mass(&crust) / mafic - 1.0).abs() < 1e-9);
            // The source before melting is conserved by extraction.
            assert!((source(&crust) / s0 - 1.0).abs() < 1e-12);
        }
        // It has given up the melt fraction at its (final) middle temperature, and stops.
        let fraction = felsic_melt_fraction_at(&params, middle(&crust));
        assert!(fraction > 0.1 && fraction < 0.5, "{fraction}");
        assert!(
            (total / column - fraction * s0).abs() < 1e-6 * s0,
            "{total}"
        );
        let depletion = crust.layers.bottom_depletion();
        assert!(
            (depletion - fraction).abs() < 1e-6,
            "{depletion} {fraction}"
        );
        assert!(crust.layers.fertile_of(1) < 1e-9);
        assert!(melt_felsic(&params, &mut crust, 1.0).total < 1e-9 * column);
        // Cooled below the solidus and re-heated to the same temperature: nothing.
        crust.moho_temperature = 700.0;
        assert_eq!(melt_felsic(&params, &mut crust, 1.0).total, 0.0);
        crust.moho_temperature = 1080.0;
        assert!(melt_felsic(&params, &mut crust, 1.0).total < 1e-9 * column);
        // Hotter: the restite gives up the difference of the melt fractions.
        crust.moho_temperature = 1120.0;
        let before = parts(&crust, 1).2;
        let mut more = 0.0;
        let mut from_restite = 0.0;
        for _ in 0..200 {
            let melt = melt_felsic(&params, &mut crust, 1.0);
            more += melt.total;
            from_restite += melt.from_restite;
        }
        let hotter = felsic_melt_fraction_at(&params, middle(&crust));
        assert!(hotter > fraction);
        assert!(
            (more / column - (hotter * s0 - before)).abs() < 1e-6 * s0,
            "{more} {hotter}"
        );
        assert!((from_restite / more - 1.0).abs() < 1e-12);
        // Fresh fertile crust mixed into the depleted column melts.
        let mut mixed = crust;
        let mass = mixed.thickness * mixed.density;
        mixed.layers.add(
            mass,
            mass,
            &Layers::from_parts(&[(0.5, 0.2), (0.5, 0.9)]),
            crate::tectonics::Placement::Mixed,
            4,
        );
        assert!(melt_felsic(&params, &mut mixed, 1.0).total > 1e-3 * mass);
    }

    /// Foundering and basalt create no melt (#267): a layer that has given up the melt of its
    /// temperature melts no more after mafic mass foundered from it or basalt was mixed into
    /// it; its fertile material, restite and extracted melt are unchanged (exact).
    #[test]
    fn foundering_and_basalt_do_not_refertilise() {
        let params = EclogiteParams::default();
        // A mafic-rich lower layer (0.4 felsic) entirely above 950 °C.
        let mut crust = Crust {
            layers: Layers::from_parts(&[(0.5, 0.9), (0.5, 0.4)]),
            moho_temperature: 2000.0,
            ..continent(40e3, 1000.0)
        };
        for _ in 0..60 {
            melt_felsic(&params, &mut crust, 1.0);
        }
        let column = crust.thickness * crust.density;
        assert!(melt_felsic(&params, &mut crust, 1.0).total < 1e-12 * column);
        let depletion = crust.layers.bottom_depletion();
        assert!((depletion - 0.5).abs() < 1e-9, "{depletion}");
        // Foundering takes most of the bottom layer's mafic mass.
        let mut foundered = crust;
        let mafic = foundered.layers.share(1) * (1.0 - foundered.layers.bottom_felsic());
        let mut thickness = [0.0; MAX_LAYERS];
        thickness[1] = 0.8 * mafic * foundered.thickness;
        let removed = foundered.remove_mafic(&thickness, foundered.density);
        assert!(removed > 0.0);
        assert!(foundered.layers.bottom_felsic() > crust.layers.bottom_felsic() + 0.1);
        let mass = foundered.thickness * foundered.density;
        let (p, r, e) = parts(&crust, 1);
        let (p2, r2, e2) = parts(&foundered, 1);
        for (a, b) in [(p, p2), (r, r2), (e, e2)] {
            assert!((a * column - b * mass).abs() < 1e-9 * column, "{a} {b}");
        }
        assert!((foundered.layers.bottom_depletion() - depletion).abs() < 1e-12);
        assert!(melt_felsic(&params, &mut foundered, 1.0).total < 1e-12 * mass);
        // Basalt mixed into the bottom layer.
        let mut basalt = crust;
        let mut added = Layers::from_parts(&[(0.5, 0.9), (0.5, 0.0)]);
        added.merge_to(2);
        basalt.layers.add(
            column,
            0.2 * column,
            &added,
            crate::tectonics::Placement::Mixed,
            2,
        );
        assert!((basalt.layers.bottom_depletion() - depletion).abs() < 1e-12);
        // The geometry is unchanged (both stacks split in halves), so only the composition
        // could make it melt; the fresh granite in the top layer does not melt.
        assert!(melt_felsic(&params, &mut basalt, 1.0).total < 1e-12 * column);
    }

    /// Below the solidus nothing melts, even fertile crust at the base of a column at 800 °C.
    #[test]
    fn no_felsic_melting_below_the_solidus() {
        let params = EclogiteParams::default();
        let mut crust = two_layers(0.9, 800.0);
        assert_eq!(melt_felsic(&params, &mut crust, 1.0), FelsicMelt::default());
        // The lower layer's middle at 30 of 40 km stays below 800 °C at a Moho of 1050 °C.
        crust.moho_temperature = 1050.0;
        assert_eq!(melt_felsic(&params, &mut crust, 1.0), FelsicMelt::default());
    }

    /// The refractory granulite of the start continents and of arc cumulates (#267) does not
    /// melt at any temperature on the default curve; with a larger melt fraction it does.
    #[test]
    fn refractory_granulite_does_not_melt() {
        let params = EclogiteParams::default();
        for layers in [
            Layers::continental(EclogiteParams::default().refractory_residue()),
            Layers::differentiated(0.4, EclogiteParams::default().refractory_residue()),
            Layers::differentiated(0.25, EclogiteParams::default().refractory_residue()),
        ] {
            assert_eq!(layers.count(), 2);
            // Only the lower layer is hot: the upper layer stays where it is.
            let mut crust = Crust {
                layers: Layers::from_parts_with_restite(&[
                    (layers.share(0), 0.0, 0.0, 0.0),
                    (
                        layers.share(1),
                        layers.felsic_of(1),
                        layers.restite_of(1),
                        layers.extracted_of(1),
                    ),
                ]),
                moho_temperature: 2000.0,
                ..continent(60e3, 1000.0)
            };
            assert!((crust.layers.bottom_restite() - LOWER_FELSIC).abs() < 1e-12);
            assert!((crust.layers.bottom_depletion() - REFRACTORY_DEGREE).abs() < 1e-12);
            let mut hot = crust;
            for _ in 0..20 {
                assert_eq!(melt_felsic(&params, &mut hot, 1.0).total, 0.0);
            }
            let more = EclogiteParams {
                felsic_melt_fraction: 0.6,
                ..params.clone()
            };
            assert!(melt_felsic(&more, &mut crust, 1.0).from_restite > 0.0);
        }
    }

    /// Foundering removes only mafic mass below the transition, keeps the felsic mass,
    /// metasediment and marble, and takes the altered carbon by concentration.
    #[test]
    fn foundering_removes_mafic_mass_only() {
        let params = EclogiteParams {
            basal_melting: false,
            ..EclogiteParams::default()
        };
        let time = 1000.0;
        let mut crust = Crust {
            layers: Layers::uniform(0.2),
            density: 2900.0,
            metasediment: 0.05,
            carbon: CrustCarbon {
                altered: 0.1,
                marble: 0.01,
            },
            ..mafic_column(70e3, time)
        };
        let before = crust;
        let foundered = founder(
            &params,
            &mut crust,
            time,
            1000.0,
            REFERENCE_MANTLE_TEMPERATURE,
            None,
        );
        assert!(foundered.mass > 0.0);
        let depth = transition_depth(
            &params,
            &before,
            moho_temperature(&params, &before, time, REFERENCE_MANTLE_TEMPERATURE),
        );
        assert!(
            crust.thickness >= depth - 1.0,
            "{} {depth}",
            crust.thickness
        );
        assert!((crust.felsic_mass() / before.felsic_mass() - 1.0).abs() < 1e-12);
        assert!((crust.metasediment_mass() / before.metasediment_mass() - 1.0).abs() < 1e-12);
        assert!((crust.marble_carbon() / before.marble_carbon() - 1.0).abs() < 1e-12);
        assert!((crust.carbon.altered - before.carbon.altered).abs() < 1e-12);
        assert!(
            (before.thickness * before.density - crust.thickness * crust.density - foundered.mass)
                .abs()
                < 1e-6 * foundered.mass
        );
        assert!(
            (before.altered_carbon() - crust.altered_carbon() - foundered.altered).abs()
                < 1e-9 * foundered.altered
        );
        assert_eq!(crust.floor_birth, before.floor_birth);
        // Removed at a mafic density: the column becomes lighter.
        assert!(crust.density < before.density);
        // Felsic crust does not founder.
        let mut felsic = Crust {
            layers: Layers::uniform(1.0),
            ..mafic_column(70e3, time)
        };
        assert_eq!(
            founder(
                &params,
                &mut felsic,
                time,
                10.0,
                REFERENCE_MANTLE_TEMPERATURE,
                None,
            ),
            Foundered::default()
        );
    }

    /// Partition (#278): HT values up to 900 °C, UHT values from 950 °C; the residue's share
    /// of the source's inventory is 1 before melting and falls with the degree; Th stays
    /// below 900 °C (share 1 − g), U and Th leave above 950 °C.
    #[test]
    fn the_residue_share_follows_the_partition() {
        let params = EclogiteParams::default();
        assert_eq!(partition_at(&params, 850.0), params.hpe_partition_ht);
        assert_eq!(partition_at(&params, 1000.0), params.hpe_partition_uht);
        let mid = partition_at(&params, 925.0);
        assert!((mid[1] - 0.55).abs() < 1e-12 && (mid[0] - 0.2).abs() < 1e-12);
        assert_eq!(degree_temperature(&params, 0.1), 800.0);
        assert_eq!(degree_temperature(&params, 0.5), 950.0);
        assert!((degree_temperature(&params, 0.3) - 875.0).abs() < 1e-9);
        assert_eq!(degree_temperature(&params, 0.0), 800.0);
        assert_eq!(residue_share(&params, 0.0), [1.0; ELEMENTS]);
        let ht = residue_share(&params, 0.3);
        assert!((ht[1] - 0.7).abs() < 1e-12);
        let mut last = [1.0; ELEMENTS];
        for step in 1..=100 {
            let share = residue_share(&params, f64::from(step) / 100.0);
            for j in 0..ELEMENTS {
                assert!(share[j] <= last[j] + 1e-15, "{step} {share:?}");
                assert!((0.0..=1.0).contains(&share[j]));
            }
            last = share;
        }
        let uht = residue_share(&params, 0.5);
        assert!((uht[0] - 0.5 * 0.1 / 0.55).abs() < 1e-12 && uht[0] == uht[1]);
    }

    /// The layers' heat (#278): for one felsic layer the same as #263's profile; moving the heat
    /// sources up into the top layer cools the Moho; a depleted base is cooler than a
    /// fertile one.
    #[test]
    fn the_layers_heat_cools_the_moho_when_it_moves_up() {
        let time = 100.0;
        let mantle = 1500.0;
        let mut params = EclogiteParams::default();
        let production = [0.5e-6, 0.4e-6, 0.4e-6];
        let total: f64 = production.iter().sum();
        let felsic = Crust {
            layers: Layers::uniform(1.0),
            density: 2700.0,
            reheated: NO_REHEATING,
            birth: -1000.0,
            ..mafic_column(35e3, time)
        };
        params.felsic_heat_production = total;
        let bulk = moho_temperature(&params, &felsic, time, mantle);
        params.layer_heat = Some(production);
        let layered = moho_temperature(&params, &felsic, time, mantle);
        assert!((bulk - layered).abs() < 1e-9, "{bulk} {layered}");
        // A continent: melting its lower crust at UHT moves U and Th up and cools the Moho.
        let mut crust = continent(45e3, time);
        crust.layers = Layers::from_parts(&[(0.5, 0.9), (0.5, 0.6)]);
        let before = moho_temperature(&params, &crust, time, mantle);
        let mut melted = crust;
        melted
            .layers
            .melt(1, 0.5, 1.0, &|g| residue_share(&params, g));
        let after = moho_temperature(&params, &melted, time, mantle);
        assert!(after < before - 5.0, "{before} {after}");
        // The same melting without partition (D = 1) moves less heat.
        let mut inert = crust;
        inert.layers.melt(1, 0.5, 1.0, &|g| [1.0 - g; ELEMENTS]);
        let inert = moho_temperature(&params, &inert, time, mantle);
        assert!(after < inert && inert < before, "{before} {inert} {after}");
        // The diagnostic per layer sums to the column's heat.
        let heat = felsic_heat_by_layer(&params, &melted);
        let column: f64 = (0..melted.layers.count())
            .map(|i| {
                melted.layers.share(i)
                    * melted.thickness
                    * melted.layers.heat_production_of(i, &production)
            })
            .sum();
        assert!((heat.iter().sum::<f64>() - column).abs() < 1e-12 * column);
        // Without the layers' heat, the bulk profile's parts sum to the felsic heat.
        params.layer_heat = None;
        let heat = felsic_heat_by_layer(&params, &melted);
        let bulk = total * melted.thickness * melted.felsic();
        assert!((heat.iter().sum::<f64>() - bulk).abs() < 1e-9 * bulk);
        assert!(heat[0] > heat[1]);
    }

    /// Latent heat (#278): melt that moves up cools the lagged Moho by the projection onto the
    /// slowest mode, nothing when it stays at its depth, and a release from below the crust
    /// warms it; without the lag the step's steady value wins.
    #[test]
    fn latent_heat_moves_up_with_the_melt() {
        let h = 35e3;
        assert_eq!(latent_moho_change(3e5, 100.0, Some(20e3), 20e3, h), 0.0);
        let up = latent_moho_change(3e5, 1e5, Some(25e3), 5e3, h);
        assert!(up < 0.0);
        // Energy: ρc h ΔT / 2 = L m (φ(top) − φ(source)).
        let phi = |z: f64| math::sin_cos(std::f64::consts::FRAC_PI_2 * z / h).0;
        let expected = 3e5 * 1e5 * (phi(5e3) - phi(25e3));
        assert!((CRUST_HEAT_CAPACITY * h * up / 2.0 - expected).abs() < 1e-6 * expected.abs());
        assert!(latent_moho_change(3e5, 1e5, None, 5e3, h) > 0.0);
        assert_eq!(latent_moho_change(0.0, 1e5, Some(25e3), 5e3, h), 0.0);
        // In a hot column the melt's latent heat cools the Moho against no latent heat.
        let time = 100.0;
        let mut params = EclogiteParams {
            enabled: true,
            ..EclogiteParams::default()
        };
        let mut hot = continent(60e3, time);
        hot.layers = Layers::from_parts(&[(0.4, 0.9), (0.3, 0.7), (0.3, 0.7)]);
        hot.moho_temperature = 1000.0;
        let mut with = hot;
        let melt = founder(&params, &mut with, time, 1.0, 1500.0, None);
        assert!(melt.felsic_melt.total > 0.0 && melt.felsic_melt.latent < 0.0);
        params.latent_heat = 0.0;
        let mut without = hot;
        founder(&params, &mut without, time, 1.0, 1500.0, None);
        assert!(
            with.moho_temperature < without.moho_temperature - 1.0,
            "{} {}",
            with.moho_temperature,
            without.moho_temperature
        );
        // Without the lag the transient has no effect on the state.
        params.latent_heat = 3e5;
        params.thermal_lag = false;
        let (mut a, mut b) = (hot, hot);
        founder(&params, &mut a, time, 1.0, 1500.0, None);
        params.latent_heat = 0.0;
        founder(&params, &mut b, time, 1.0, 1500.0, None);
        assert_eq!(a.moho_temperature, b.moho_temperature);
    }
}
