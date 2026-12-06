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
//! The mantle temperature is a parameter ([`EclogiteParams::mantle_temperature`], read in one
//! place, [`Simulation::eclogite_mantle_temperature`]): #208 phase 3 will make it simulated
//! state and pass it through the same arguments.
//!
//! Simplifications: reaction and foundering are one stage, so eclogite that has not foundered
//! yet still counts at crust density in the isostasy (on Earth eclogitisation first lowers the
//! surface and the removal then lifts it; here only the end state is right). Continental
//! crust has a mafic lower part ([`super::crust::CONTINENTAL_FELSIC`], #263), so thickened
//! continental roots founder too (Tibet, Puna, Sierra Nevada); felsic crust never does. The
//! transient warming of freshly thickened crust (~h²/κ, tens of Myr) is left out.
//! See `notes/issue-228/`.

use super::crust::{CONTINENTAL_FELSIC, Crust, MAFIC_DENSITY};
use super::ledger::Term;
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
    /// Mantle potential temperature (°C). The reference keeps today's plate model: the
    /// oceanic heat flow (GDH1) and the continental basal heat flow apply as they are. #208
    /// phase 3 will set it from the simulated mantle; a hotter mantle raises the basal heat
    /// flow, lowers the mantle density (larger contrast) and caps the Moho temperature higher.
    pub mantle_temperature: f64,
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
            mantle_temperature: REFERENCE_MANTLE_TEMPERATURE,
            continental_basal_heat_flow: 0.030,
            felsic_heat_production: (BULK_CONTINENTAL_HEAT_PRODUCTION
                - (1.0 - CONTINENTAL_FELSIC) * MAFIC_HEAT_PRODUCTION)
                / CONTINENTAL_FELSIC,
            mafic_heat_production: MAFIC_HEAT_PRODUCTION,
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
            "mantle_temperature" => self.mantle_temperature = value,
            "continental_basal_heat_flow" => self.continental_basal_heat_flow = value.max(0.0),
            "felsic_heat_production" => self.felsic_heat_production = value.max(0.0),
            "mafic_heat_production" => self.mafic_heat_production = value.max(0.0),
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
/// thickness and the mantle temperature and falls with the age. The transient warming of
/// freshly thickened crust (~h²/κ, tens of Myr) is left out.
pub fn moho_temperature(
    params: &EclogiteParams,
    crust: &Crust,
    time: f64,
    mantle_temperature: f64,
) -> f64 {
    let excess = (mantle_temperature - SURFACE_TEMPERATURE).max(0.0);
    let scale = excess / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_TEMPERATURE);
    let h = crust.thickness.max(0.0);
    let steady = scale * params.continental_basal_heat_flow * h / CRUST_CONDUCTIVITY;
    let age = crust.strength_age(time).max(1.0) * SECONDS_PER_MYR;
    let cooling = excess * (1.0 - math::erfc(h / (2.0 * (THERMAL_DIFFUSIVITY * age).sqrt())));
    let felsic = h * crust.felsic.clamp(0.0, 1.0);
    let radiogenic = (felsic_radiogenic_heating(params.felsic_heat_production, felsic)
        + params.mafic_heat_production * (h * h - felsic * felsic) / 2.0)
        / CRUST_CONDUCTIVITY;
    (SURFACE_TEMPERATURE + steady.max(cooling) + radiogenic).min(mantle_temperature)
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

/// Depth (m below the top of the crystalline crust) of the eclogite transition in `crust` at
/// the Moho temperature `temperature` (°C): where the overburden of sediment and crust reaches
/// the transition pressure (the water above is left out).
pub fn transition_depth(params: &EclogiteParams, crust: &Crust, temperature: f64) -> f64 {
    let pressure = params.transition_pressure_at(temperature);
    let density = crust.density.max(1.0);
    ((pressure / GRAVITY - crust.sediment.max(0.0) * SEDIMENT_ROCK_DENSITY) / density).max(0.0)
}

/// Thickness (m) of the mafic crust of `crust` deeper than `depth` (m below the top of the
/// crystalline crust), with the mafic crust as the lower part of the column.
pub fn mafic_below(crust: &Crust, depth: f64) -> f64 {
    let mafic = crust.thickness.max(0.0) * (1.0 - crust.felsic.clamp(0.0, 1.0));
    mafic.min((crust.thickness - depth).max(0.0))
}

/// What the foundering of a step took from one sample: crystalline mass (kg/m²) and carbon of
/// the altered crust (mol/m²).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Foundered {
    pub mass: f64,
    pub altered: f64,
}

/// Removes the mafic crust of `crust` below the eclogite transition at the foundering rate
/// for `dt` Myr at the simulated time `time` (Myr), below a mantle of potential temperature
/// `mantle` (°C), from the base of the column: the mass leaves at a mafic density (at least
/// [`MAFIC_DENSITY`], the densest of the model's mafic crust, and at least the
/// column's), all of it mafic (the felsic mass, metasediment and marble stay; the column's
/// density follows); the altered crust's carbon leaves with the mass as a concentration, and
/// the sea-floor age (mafic-mass weighted) is unchanged.
pub(super) fn founder(
    params: &EclogiteParams,
    crust: &mut Crust,
    time: f64,
    dt: f64,
    mantle: f64,
) -> Foundered {
    if !params.enabled || dt <= 0.0 || crust.felsic >= 1.0 || crust.thickness <= 0.0 {
        return Foundered::default();
    }
    let temperature = moho_temperature(params, crust, time, mantle);
    let depth = transition_depth(params, crust, temperature);
    let eclogite = mafic_below(crust, depth);
    if eclogite <= 0.0 {
        return Foundered::default();
    }
    let rate = foundering_rate(params, temperature, mantle, eclogite);
    let removed = eclogite * -math::exp_m1(-rate * dt);
    if removed <= 0.0 {
        return Foundered::default();
    }
    let before = *crust;
    crust.remove_mafic_from_below(removed, MAFIC_DENSITY.max(crust.density));
    Foundered {
        mass: before.thickness * before.density - crust.thickness * crust.density,
        altered: before.altered_carbon() - crust.altered_carbon(),
    }
}

impl Simulation {
    /// The mantle potential temperature (°C) that the foundering sees: the parameter until
    /// #208 phase 3 simulates it.
    pub(super) fn eclogite_mantle_temperature(&self) -> f64 {
        self.params.eclogite.mantle_temperature
    }

    /// Lets thick mafic crust founder for `dt` Myr (see the module documentation): every
    /// sample, hidden ones included. Records the mass in the ledger and the carbon of the
    /// altered crust with the subducted carbon.
    pub(super) fn founder_eclogite(&mut self, dt: f64) {
        if !self.params.eclogite.enabled || dt <= 0.0 {
            return;
        }
        let time = self.time;
        let mantle = self.eclogite_mantle_temperature();
        let params = &self.params.eclogite;
        let mut total = Foundered::default();
        let mut continental = 0.0;
        for plate in &mut self.plates {
            for crust in plate.crust.iter_mut().flatten() {
                let origin = crust.is_continental_origin();
                let foundered = founder(params, crust, time, dt, mantle);
                total.mass += foundered.mass;
                total.altered += foundered.altered;
                if origin {
                    continental += foundered.mass;
                }
            }
        }
        if total.mass > 0.0 {
            self.ledger.record(Term::EclogiteFoundering, -total.mass);
            self.ledger.foundered_continental -= continental;
        }
        self.trench_sediment.altered_foundered += total.altered;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tectonics::crust::new_oceanic_crust;

    use crate::tectonics::crust::NO_REHEATING;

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
        let mantle = params.mantle_temperature;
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
        let mantle = params.mantle_temperature;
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
        let mantle = params.mantle_temperature;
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
        let params = EclogiteParams::default();
        let time = 1000.0;
        let mantle = params.mantle_temperature;
        let continent = |thickness| Crust {
            felsic: CONTINENTAL_FELSIC,
            density: crate::isostasy::CONTINENTAL_DENSITY,
            floor_birth: crate::tectonics::crust::NO_SEA_FLOOR,
            reheated: NO_REHEATING,
            birth: -1000.0,
            ..mafic_column(thickness, time)
        };
        let mut normal = continent(34e3);
        founder(&params, &mut normal, time, 100.0, mantle);
        assert!(normal.thickness > 34e3 - 10.0, "{}", normal.thickness);
        // Slightly thicker crust is inside the eclogite field at its cold Moho (~590 °C), but
        // the reaction is slow there (metastable granulite): little goes in 100 Myr.
        let mut cold = continent(38e3);
        founder(&params, &mut cold, time, 100.0, mantle);
        assert!(cold.thickness > 37.5e3, "{}", cold.thickness);
        let mut thick = continent(65e3);
        let before = thick;
        let foundered = founder(&params, &mut thick, time, 10.0, mantle);
        assert!(foundered.mass > 0.0);
        assert!(
            (40e3..56e3).contains(&thick.thickness),
            "{}",
            thick.thickness
        );
        assert!((thick.felsic_mass() / before.felsic_mass() - 1.0).abs() < 1e-12);
        assert!(thick.felsic > CONTINENTAL_FELSIC);
    }

    /// Foundering removes only mafic mass below the transition, keeps the felsic mass,
    /// metasediment and marble, and takes the altered carbon by concentration.
    #[test]
    fn foundering_removes_mafic_mass_only() {
        let params = EclogiteParams::default();
        let time = 1000.0;
        let mut crust = Crust {
            felsic: 0.2,
            density: 2900.0,
            metasediment: 0.05,
            carbon: CrustCarbon {
                altered: 0.1,
                marble: 0.01,
            },
            ..mafic_column(70e3, time)
        };
        let before = crust;
        let foundered = founder(&params, &mut crust, time, 1000.0, params.mantle_temperature);
        assert!(foundered.mass > 0.0);
        let depth = transition_depth(
            &params,
            &before,
            moho_temperature(&params, &before, time, params.mantle_temperature),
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
            felsic: 1.0,
            ..mafic_column(70e3, time)
        };
        assert_eq!(
            founder(&params, &mut felsic, time, 10.0, params.mantle_temperature),
            Foundered::default()
        );
    }
}
