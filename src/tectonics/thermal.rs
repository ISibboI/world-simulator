//! The thermal state of the mantle (#208 phase 3): radiogenic heat production as a
//! time-dependent input, and the mantle's potential temperature as simulated state.
//!
//! **Radiogenic heat.** U, Th and K decay with their half-lives ([`radiogenic_factor`]): the
//! heat production of a bulk-silicate-Earth composition (McDonough & Sun 1995: U 20 ppb, Th/U
//! 3.9, K/U 12 400; ~19.5 TW today) was 3.70× today's at epoch 0 (4.0 Ga), 2.35× at 3.0 Ga.
//! The mantle produces [`ThermalParams::mantle_heat_production`] today (13 TW: the bulk
//! silicate Earth's 20 TW less the continental crust's ~7 TW, which the model's crust holds at
//! every epoch, Korenaga's crust of #208 phase 1); the crust's heat production (the eclogite
//! step's) decays with the same factor.
//!
//! **Mantle temperature.** `C dT_p/dt = H_m(t) + Q_core − Q_loss`, once per step, with the heat
//! loss from the model's own plates ([`Simulation::compute_heat_flow`]): the GDH1 plate model's
//! heat flow of the sea floor's thermal ages (Stein & Stein 1992; the model's bathymetry uses
//! the same plate model) and the basal heat flow of thick continental lithosphere, both
//! scaled with the mantle's temperature contrast to the surface (conductive cooling is linear
//! in it). Faster plates and more ridge mean younger sea floor and more heat loss; with the
//! plates' speed independent of the mantle temperature the loss is linear in the contrast
//! (`Q ∝ ΔT^(1+β)`, β = 0): between classical boundary-layer convection (β ≈ 1/3, which run
//! backwards gives a molten Archean mantle: the "thermal catastrophe") and Korenaga's (2006)
//! sluggish hot plates (β < 0). From the start's 1550 °C the reference history warms to a peak
//! of ~1590 °C at ~3.3 Ga and cools to 1350 °C today (Herzberg et al. 2010: 1500–1600 °C in
//! the Archean). See `notes/issue-208/phase3/`.
//!
//! The surface heat flow ([`Simulation::heat_flow`]) is the mantle's loss plus the crust's
//! radiogenic heat: the black-box energy input of the interior to the surface (#265).

use super::crust::{normal_ridge_thickness, ridge_crust_density};
use super::eclogite::REFERENCE_MANTLE_TEMPERATURE;
use super::*;

const SECONDS_PER_MYR: f64 = 1e6 * 365.25 * 24.0 * 3600.0;

/// Mean surface temperature (°C) of the conductive cooling.
const SURFACE_TEMPERATURE: f64 = 10.0;

/// Dry solidus of peridotite at the surface (°C; Hirschmann 2000, *mem.*): mantle of potential
/// temperature `T_p` starts to melt at a depth roughly proportional to `T_p` minus it (~2 GPa
/// at 1350 °C, ~3.7 GPa at 1550 °C).
const SURFACE_SOLIDUS: f64 = 1120.0;

/// The run's epoch 0 in Myr before today (see [`crate::sun`]).
const START_AGE: f64 = 4000.0;

/// The radiogenic isotopes: heat production today as a share of the bulk silicate Earth's
/// (McDonough & Sun 1995: U 20 ppb, Th/U 3.9, K/U 12 400, with the heat productions per kg of
/// isotope of Turcotte & Schubert, *mem.*: ²³⁸U 9.46e-5, ²³⁵U 5.69e-4, ²³²Th 2.64e-5, ⁴⁰K
/// 2.92e-5 W/kg; natural ²³⁵U 0.72%, ⁴⁰K 0.0117%), and decay constant (1/Myr).
const ISOTOPES: [(f64, f64); 4] = [
    (0.3860, 0.155_125e-3), // ²³⁸U, half-life 4.468 Gyr
    (0.0168, 0.984_85e-3),  // ²³⁵U, 0.704 Gyr
    (0.4231, 0.049_475e-3), // ²³²Th, 14.0 Gyr
    (0.1741, 0.5543e-3),    // ⁴⁰K, 1.25 Gyr
];

/// Parameters of the mantle's thermal state (prefix `thermal.` in `--set`).
#[derive(Clone, Debug)]
pub struct ThermalParams {
    /// Whether the mantle temperature evolves (`thermal.evolve=0` keeps the start's).
    pub evolve: bool,
    /// Mantle potential temperature (°C) at the start (epoch 0, 4.0 Ga): 1550 °C, the start of
    /// the reference thermal history that reaches 1350 °C today (1558 °C), inside the
    /// 1500–1600 °C of Archean non-arc basalts (Herzberg et al. 2010, *mem.*).
    pub start_temperature: f64,
    /// Radiogenic heat production of the mantle today (W): 13 TW (bulk silicate Earth 20 TW
    /// less the crust's 7 TW; 10–16 TW in the literature, *mem.*).
    pub mantle_heat_production: f64,
    /// Heat flow from the core into the mantle (W): 5–15 TW (Lay et al. 2008, *mem.*).
    pub core_heat_flow: f64,
    /// Heat capacity of the mantle (J/K): 4.0e24 kg × 1250 J/(kg K).
    pub heat_capacity: f64,
    /// Whether the crust's radiogenic heat production (the eclogite step's Moho temperature
    /// and the surface heat flow) decays with the run time like the mantle's
    /// (`thermal.crust_heat_decay=0` keeps today's, for ablations).
    pub crust_heat_decay: bool,
}

impl Default for ThermalParams {
    fn default() -> Self {
        Self {
            evolve: true,
            start_temperature: 1550.0,
            mantle_heat_production: 13e12,
            core_heat_flow: 10e12,
            heat_capacity: 5.0e27,
            crust_heat_decay: true,
        }
    }
}

impl ThermalParams {
    /// Sets the parameter `name` (without the `thermal.` prefix).
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        match name {
            "evolve" => self.evolve = value != 0.0,
            "start_temperature" => self.start_temperature = value,
            "mantle_heat_production" => self.mantle_heat_production = value.max(0.0),
            "core_heat_flow" => self.core_heat_flow = value,
            "heat_capacity" => self.heat_capacity = value.max(1.0),
            "crust_heat_decay" => self.crust_heat_decay = value != 0.0,
            _ => anyhow::bail!("unknown thermal parameter {name}"),
        }
        Ok(())
    }
}

/// Radiogenic heat production `time` Myr into the run (epoch 0 = 4.0 Ga) relative to today's:
/// `Σ sᵢ exp(λᵢ a)` over the isotopes ([`ISOTOPES`]) at the age `a` = 4000 Myr − `time` (negative
/// after today: the decay goes on). 3.70 at the start, 1 today.
pub fn radiogenic_factor(time: f64) -> f64 {
    let age = START_AGE - time;
    ISOTOPES
        .iter()
        .map(|&(share, decay)| share * math::exp(decay * age))
        .sum()
}

/// Cumulative heat (mW/m² × Myr) lost by oceanic lithosphere from its formation to the age
/// `age` (Myr), at the reference mantle temperature: the integral of the GDH1 heat flow (Stein
/// & Stein 1992), `q = 510 t^(−1/2)` mW/m² up to 55 Myr and `48 + 96 e^(−0.0278 t)` after.
fn cumulative_oceanic_heat(age: f64) -> f64 {
    const BRANCH: f64 = 55.0;
    let age = age.max(0.0);
    if age <= BRANCH {
        1020.0 * age.sqrt()
    } else {
        1020.0 * BRANCH.sqrt()
            + 48.0 * (age - BRANCH)
            + 96.0 / 0.0278 * (math::exp(-0.0278 * BRANCH) - math::exp(-0.0278 * age))
    }
}

/// Mean heat flow (W/m²) of oceanic lithosphere of the age `age` (Myr) over the last `dt` Myr,
/// at the reference mantle temperature: `(E(t) − E(t − dt)) / dt` with the cumulative heat
/// [`cumulative_oceanic_heat`], which stays finite at ridges (a cell younger than the step
/// gives its heat since its formation over the step).
pub fn oceanic_heat_flow(age: f64, dt: f64) -> f64 {
    let dt = dt.max(1e-6);
    let age = age.max(0.0);
    1e-3 * (cumulative_oceanic_heat(age) - cumulative_oceanic_heat(age - dt)) / dt
}

/// Heat flows of the interior (W) in a step.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HeatFlow {
    /// The mantle's heat loss through oceanic (and thin, hot) lithosphere.
    pub oceanic: f64,
    /// The mantle's heat loss through thick continental lithosphere (basal heat flow).
    pub continental: f64,
    /// Radiogenic heat of the crust.
    pub crust: f64,
    /// Radiogenic heat of the mantle (without that of the mafic crust extracted from it).
    pub mantle_production: f64,
    /// Heat flow from the core into the mantle.
    pub core: f64,
    /// Surface area (m²).
    pub area: f64,
}

impl HeatFlow {
    /// The mantle's heat loss (W).
    pub fn mantle_loss(&self) -> f64 {
        self.oceanic + self.continental
    }

    /// Heat flow through the surface (W): the mantle's loss and the crust's radiogenic heat.
    pub fn surface(&self) -> f64 {
        self.mantle_loss() + self.crust
    }

    /// Mean surface heat flow (W/m²).
    pub fn mean_surface(&self) -> f64 {
        if self.area > 0.0 {
            self.surface() / self.area
        } else {
            0.0
        }
    }

    /// Urey ratio of the mantle: its radiogenic heat over its heat loss.
    pub fn urey_ratio(&self) -> f64 {
        if self.mantle_loss() > 0.0 {
            self.mantle_production / self.mantle_loss()
        } else {
            0.0
        }
    }
}

/// The mantle's thermal state (see the module documentation).
#[derive(Clone, Debug)]
pub(super) struct MantleThermal {
    /// Potential temperature (°C).
    pub temperature: f64,
    /// The heat flows of the last step.
    pub heat_flow: HeatFlow,
    /// Cumulative correction of the carbon cycle's ridge driver for the degassing per melt
    /// (areal mass summed over cells, like the ledger's): the ridge's new crust counts at the
    /// CO₂ of its mantle per kg of melt ([`ridge_carbon_per_melt`]).
    pub ridge_carbon_extra: f64,
    /// The ledger's new crust at the end of the last step.
    last_new_sea_floor: f64,
    /// How the plates respond to the mantle temperature of the step (#208 step 2).
    pub coupling: super::lithosphere::Coupling,
}

impl MantleThermal {
    pub(super) fn new(params: &TectonicParams) -> Self {
        let temperature = params.thermal.start_temperature;
        Self {
            temperature,
            heat_flow: HeatFlow::default(),
            ridge_carbon_extra: 0.0,
            last_new_sea_floor: 0.0,
            coupling: coupling_at(params, temperature),
        }
    }

    /// Excess (K) of the potential temperature over [`REFERENCE_MANTLE_TEMPERATURE`].
    pub(super) fn excess(&self) -> f64 {
        self.temperature - REFERENCE_MANTLE_TEMPERATURE
    }
}

/// CO₂ of the ridge's melt per kg relative to the reference mantle's, at the mantle excess
/// `excess` (K): CO₂ is incompatible and leaves the mantle at small melt fractions, so the CO₂
/// per area of new sea floor follows the mantle processed, the height of the melting column
/// `∝ T_p − T_sol` ([`SURFACE_SOLIDUS`]), while the melt per area follows the crust's
/// mass ([`normal_ridge_thickness`] × [`ridge_crust_density`]). 1 at the reference; 0.56 at
/// 200 K (×1.87 per area).
pub fn ridge_carbon_per_melt(excess: f64) -> f64 {
    if excess == 0.0 {
        return 1.0;
    }
    let column = ((REFERENCE_MANTLE_TEMPERATURE + excess - SURFACE_SOLIDUS)
        / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_SOLIDUS))
        .max(0.0);
    column * normal_ridge_thickness(0.0) * ridge_crust_density(0.0)
        / (normal_ridge_thickness(excess) * ridge_crust_density(excess)).max(1.0)
}

/// How the plates respond to a mantle of potential temperature `mantle_temperature` (°C;
/// #208 step 2, see [`super::lithosphere`]).
fn coupling_at(params: &TectonicParams, mantle_temperature: f64) -> super::lithosphere::Coupling {
    super::lithosphere::Coupling::new(
        mantle_temperature,
        &params.lithosphere,
        &params.eclogite,
        super::lithosphere::SlabShape {
            theta_neutral: (params.neutral_buoyancy_age.max(0.0) / params.slab_pull_reference_age)
                .sqrt(),
            shallow_share: (params.self_sustaining_slab_length / params.max_slab_length)
                .clamp(0.0, 1.0),
        },
    )
}

impl Simulation {
    /// The mantle potential temperature (°C, #208 phase 3).
    pub fn mantle_temperature(&self) -> f64 {
        self.thermal.temperature
    }

    /// How the plates respond to the mantle temperature of the step (#208 step 2).
    pub(super) fn coupling(&self) -> &super::lithosphere::Coupling {
        &self.thermal.coupling
    }

    /// The subduct-or-resist decision at the mantle temperature of the step (#271).
    pub(super) fn criterion(&self) -> super::lithosphere::SubductionCriterion {
        self.thermal.coupling.criterion
    }

    /// The mantle's excess potential temperature (K) over the reference (1350 °C).
    pub(super) fn mantle_excess(&self) -> f64 {
        self.thermal.excess()
    }

    /// The heat flows of the interior in the last step (see [`HeatFlow`]): the surface heat
    /// flow for the energy budget of the surface (#265).
    pub fn heat_flow(&self) -> HeatFlow {
        self.thermal.heat_flow
    }

    /// Radiogenic heat production of the crust relative to today's (1 with
    /// `thermal.crust_heat_decay=0`).
    pub(super) fn crust_heat_factor(&self) -> f64 {
        if self.params.thermal.crust_heat_decay {
            radiogenic_factor(self.time)
        } else {
            1.0
        }
    }

    /// Heat flow through the surface of every world cell (W/m²) over the last `dt` Myr: the
    /// mantle's heat through oceanic and continental lithosphere and the crust's radiogenic
    /// heat (see [`Simulation::compute_heat_flow`]).
    pub fn surface_heat_flows(&self, dt: f64) -> Vec<f64> {
        (0..self.mesh.len() as u32)
            .map(|cell| {
                let [oceanic, continental, felsic, mafic] = self.cell_heat_flow(cell, dt);
                oceanic + continental + felsic + mafic
            })
            .collect()
    }

    /// The heat flows (W/m²) of the world cell `cell` over the last `dt` Myr: through oceanic
    /// lithosphere, through thick continental lithosphere, and from the radiogenic heat of the
    /// felsic and of the mafic crust.
    fn cell_heat_flow(&self, cell: u32, dt: f64) -> [f64; 4] {
        let crust = self.surface_crust(cell);
        let scale = (self.thermal.temperature - SURFACE_TEMPERATURE).max(0.0)
            / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_TEMPERATURE);
        let weight = crust.thermal_weight();
        let oceanic = weight * scale * oceanic_heat_flow(crust.age(self.time), dt);
        let continental = (1.0 - weight) * scale * self.params.eclogite.continental_basal_heat_flow;
        let eclogite = &self.params.eclogite;
        let thickness = crust.thickness.max(0.0);
        let felsic = thickness * crust.felsic.clamp(0.0, 1.0);
        let factor = self.crust_heat_factor();
        [
            oceanic,
            continental,
            factor * eclogite.felsic_heat_production * felsic,
            factor * eclogite.mafic_heat_production * (thickness - felsic),
        ]
    }

    /// The heat flows of the interior over the last `dt` Myr (W): every world cell's (see
    /// [`Simulation::surface_heat_flows`]) times its area, and the mantle's and the core's
    /// heat input. The plumes' heat (carried up from the core) is not added to the loss. The
    /// mafic crust's heat producers came out of the mantle with its melt, so its radiogenic
    /// heat is taken from the mantle's share (the planet's heat production stays the bulk
    /// silicate Earth's).
    pub(super) fn compute_heat_flow(&self, dt: f64) -> HeatFlow {
        let radius = self.params.planet_radius;
        let area = 4.0 * std::f64::consts::PI * radius * radius;
        let cell_area = area / self.mesh.len() as f64;
        let mut flow = HeatFlow {
            area,
            mantle_production: self.params.thermal.mantle_heat_production
                * radiogenic_factor(self.time),
            core: self.params.thermal.core_heat_flow,
            ..HeatFlow::default()
        };
        for cell in 0..self.mesh.len() as u32 {
            let [oceanic, continental, felsic, mafic] = self.cell_heat_flow(cell, dt);
            flow.oceanic += oceanic * cell_area;
            flow.continental += continental * cell_area;
            flow.crust += (felsic + mafic) * cell_area;
            flow.mantle_production -= mafic * cell_area;
        }
        flow.mantle_production = flow.mantle_production.max(0.0);
        flow
    }

    /// Computes the heat flows of the step of `dt` Myr and lets the mantle temperature
    /// evolve by them (explicit Euler: the mantle's time constant is ~Gyr), and accumulates
    /// the degassing correction of the step's new crust at the step's mantle temperature (see
    /// [`MantleThermal::ridge_carbon_extra`]).
    pub(super) fn evolve_mantle(&mut self, dt: f64) {
        let excess = self.mantle_excess();
        let new_sea_floor = self.ledger.new_sea_floor;
        let thermal = &mut self.thermal;
        if excess != 0.0 {
            thermal.ridge_carbon_extra += (new_sea_floor - thermal.last_new_sea_floor)
                * (ridge_carbon_per_melt(excess) - 1.0);
        }
        thermal.last_new_sea_floor = new_sea_floor;

        let flow = self.compute_heat_flow(dt);
        self.thermal.heat_flow = flow;
        if self.params.thermal.evolve && dt > 0.0 {
            let net = flow.mantle_production + flow.core - flow.mantle_loss();
            self.thermal.temperature +=
                net * dt * SECONDS_PER_MYR / self.params.thermal.heat_capacity;
            self.thermal.coupling = coupling_at(&self.params, self.thermal.temperature);
        }
        self.polarities.criterion = self.thermal.coupling.criterion;
    }

    /// Starts the thermal state's bookkeeping at the planet's first state (the heat flows
    /// of the start, with a 1 Myr window, and the ledger's starting values).
    pub(super) fn start_thermal(&mut self) {
        self.thermal.last_new_sea_floor = self.ledger.new_sea_floor;
        self.thermal.heat_flow = self.compute_heat_flow(1.0);
        self.polarities.criterion = self.thermal.coupling.criterion;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn radiogenic_heat_decays_from_the_start_to_today() {
        let shares: f64 = ISOTOPES.iter().map(|&(share, _)| share).sum();
        assert!((shares - 1.0).abs() < 1e-3, "{shares}");
        assert!((radiogenic_factor(4000.0) - shares).abs() < 1e-12);
        assert!(
            (radiogenic_factor(0.0) - 3.70).abs() < 0.01,
            "{}",
            radiogenic_factor(0.0)
        );
        assert!((radiogenic_factor(1000.0) - 2.35).abs() < 0.01);
        let mut last = f64::INFINITY;
        for time in (0..6000).step_by(100) {
            let factor = radiogenic_factor(f64::from(time));
            assert!(factor < last);
            last = factor;
        }
    }

    #[test]
    fn the_oceanic_heat_flow_follows_gdh1() {
        // Continuous at the branch point.
        let below = cumulative_oceanic_heat(55.0 - 1e-9);
        let above = cumulative_oceanic_heat(55.0 + 1e-9);
        assert!((below - above).abs() < 1e-5);
        // Old crust: the step mean is the flow at mid-step.
        let q = oceanic_heat_flow(100.5, 1.0);
        let expected = 1e-3 * (48.0 + 96.0 * math::exp(-0.0278 * 100.0));
        assert!((q / expected - 1.0).abs() < 1e-3, "{q} {expected}");
        // Young crust: 510 t^(−1/2).
        let q = oceanic_heat_flow(25.0, 0.01);
        assert!((q / 0.102 - 1.0).abs() < 1e-3, "{q}");
        // Crust born during the step: its heat since its formation, finite.
        let q = oceanic_heat_flow(0.25, 1.0);
        assert!((q - 1e-3 * 1020.0 * 0.5).abs() < 1e-12, "{q}");
    }

    #[test]
    fn degassing_per_melt_is_neutral_at_the_reference() {
        assert_eq!(ridge_carbon_per_melt(0.0), 1.0);
        let per_melt = ridge_carbon_per_melt(200.0);
        assert!((per_melt - 0.555).abs() < 0.01, "{per_melt}");
        // Per area the ridge degasses more (the melting column is taller).
        let per_area = per_melt * normal_ridge_thickness(200.0) * ridge_crust_density(200.0)
            / (normal_ridge_thickness(0.0) * ridge_crust_density(0.0));
        assert!((per_area - 430.0 / 230.0).abs() < 1e-9, "{per_area}");
    }

    #[test]
    fn the_heat_flows_add_up() {
        let flow = HeatFlow {
            oceanic: 30.0,
            continental: 6.0,
            crust: 7.0,
            mantle_production: 13.0,
            core: 10.0,
            area: 43.0,
        };
        assert_eq!(flow.mantle_loss(), 36.0);
        assert_eq!(flow.surface(), 43.0);
        assert_eq!(flow.mean_surface(), 1.0);
        assert!((flow.urey_ratio() - 13.0 / 36.0).abs() < 1e-12);
    }

    #[test]
    fn the_mantle_temperature_follows_its_heat_budget() {
        let params = TectonicParams::default();
        let mut simulation = Simulation::new(crate::sphere::SphereMesh::icosphere(4), 8, params, 3);
        // The start's sea floor formed over the start's mantle.
        let start = simulation.mantle_temperature();
        assert_eq!(start, 1550.0);
        let ocean = (0..simulation.mesh.len() as u32)
            .map(|cell| simulation.surface_crust(cell))
            .find(|crust| crust.is_oceanic())
            .expect("the start has sea floor");
        assert!((ocean.thickness - 23_000.0).abs() < 1.0, "{ocean:?}");
        let flow = simulation.heat_flow();
        assert!(flow.oceanic > 25e12 && flow.oceanic < 60e12, "{flow:?}");
        assert!(
            flow.continental > 2e12 && flow.continental < 10e12,
            "{flow:?}"
        );
        // The mantle's share less the heat of the mafic crust extracted from it.
        assert!(flow.mantle_production < 13e12 * radiogenic_factor(0.0));
        assert!(flow.mantle_production > 0.8 * 13e12 * radiogenic_factor(0.0));
        simulation.step(1.0);
        let flow = simulation.heat_flow();
        let expected = start
            + (flow.mantle_production + flow.core - flow.mantle_loss()) * SECONDS_PER_MYR
                / simulation.params.thermal.heat_capacity;
        assert!((simulation.mantle_temperature() - expected).abs() < 1e-9);
        // Kept with `evolve = 0`.
        let mut params = TectonicParams::default();
        params.thermal.evolve = false;
        let mut fixed = Simulation::new(crate::sphere::SphereMesh::icosphere(4), 8, params, 3);
        fixed.step(1.0);
        assert_eq!(fixed.mantle_temperature(), 1550.0);
    }
}
