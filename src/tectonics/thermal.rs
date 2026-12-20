//! The thermal state of the mantle (#208 phase 3): radiogenic heat production as a
//! time-dependent input, and the mantle's potential temperature as simulated state.
//!
//! **Radiogenic heat.** U, Th and K decay with their half-lives ([`radiogenic_factor`]): the
//! heat production of a bulk-silicate-Earth composition (McDonough & Sun 1995: U 20 ppb, Th/U
//! 3.9, K/U 12 400; ~19.5 TW today) was 3.70× today's at epoch 0 (4.0 Ga), 2.35× at 3.0 Ga.
//! The mantle produces [`ThermalParams::mantle_heat_production`] today (13 TW: the bulk
//! silicate Earth's 20 TW less the continental crust's ~7 TW, which the model's crust holds at
//! every epoch, Korenaga's crust of #208 phase 1). The mafic crust's heat production (the
//! eclogite step's) decays with the same factor.
//!
//! **Crust heat by composition and epoch (#268).** Felsic crust holds today's heat-producing
//! elements only after ~4 Gyr of enrichment; the felsic crust of the Archean was dominated by
//! sodic, K-poor TTG and produced about half as much per mass (Reimink & Smye 2024: felsic
//! Archean rocks, > 60 wt% SiO₂, median 1.28 µW/m³ at 2.8 Ga; granitic heat production rises
//! nearly monotonically from 4.0 to 2.0 Ga, Hasterok et al. 2019). The felsic heat production is
//! therefore today's times an enrichment ([`felsic_enrichment`]: 0.47 up to 2.8 Ga, rising to 1
//! at 2.0 Ga) times the decay of the crust's own isotopes ([`crust_radiogenic_factor`]: Th/U
//! 4.3, K/U 11 600 of bulk continental crust; 3.54 at 4.0 Ga). What the felsic crust does not
//! hold yet stays in the mantle, which produces its heat ([`HeatFlow::withheld`]): the planet's
//! inventory of each isotope is that of the model with today's crust.
//! `thermal.crust_heat_composition=0` restores #269's single factor bit for bit.
//!
//! **Heat sources in the layers (#278).** The felsic heat comes from the element inventories of
//! the crust's layers ([`super::Layers::elements_of`]: U, Th and K in felsic-mass equivalents
//! of new felsic crust), each decayed by its own isotopes ([`crust_element_factors`]); melt
//! carries them up by their partition ([`super::eclogite::residue_share`]), so a column that
//! has melted holds its heat sources higher and its lower crust cools. The inventories refer to
//! the enrichment of new felsic crust of a reference epoch, rescaled when the epoch's enrichment
//! changes ([`Simulation::rescale_elements`]): each layer keeps the enrichment of its time (old
//! Archean crust stays poor, new crust gets the new one). The mantle holds the complement
//! against today's composition per element, so the planet's inventory is as above.
//! `thermal.crust_heat_layers=0` gives the bulk felsic heat with #263's profile.
//!
//! **Heat sources in the sediment (#285).** Sediment carries the elements of the crust it
//! eroded from ([`super::Cohort::elements`]): erosion moves them into it, transport, deposition
//! and every sediment path carry them, and the crust made from sediment (burial metamorphism,
//! collision stacking, accretionary wedges) takes them along; subducted sediment returns them
//! to the mantle. The sediment's heat is part of the crust's radiogenic heat at the surface (not
//! of the Moho temperature: the sediment lies above the crystalline crust). Its felsic mass
//! counts in the planet's inventory like felsic crust (`thermal.sediment_in_inventory`), so the
//! sediment cycle moves elements without changing the planet's inventory.
//! `thermal.sediment_elements=0` gives #278's model bit for bit (sediment holds none; crust made
//! from it gets the epoch's composition).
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
//! **Ridge melt.** The step's new sea floor is made by the mantle of the step: its thickness
//! follows the melting column, `7 km × ((T_p − 1120 °C) / 230 K)²` ([`RidgeMelt`], #208 piece B;
//! `thermal.melt_column=0` gives phase 3's provisional line), its density the MgO of the
//! primary melt, and its CO₂ the height of the column ([`ridge_carbon_per_melt`]). Ridges stop
//! melting only at the dry solidus, 1120 °C.
//!
//! The surface heat flow ([`Simulation::heat_flow`]) is the mantle's loss plus the crust's
//! radiogenic heat: the black-box energy input of the interior to the surface (#265).

use super::crust::{RidgeMelt, SURFACE_SOLIDUS, ridge_crust_density};
use super::eclogite::REFERENCE_MANTLE_TEMPERATURE;
use super::layers::{ELEMENTS, Merging};
use super::*;

const SECONDS_PER_MYR: f64 = 1e6 * 365.25 * 24.0 * 3600.0;

/// Mean surface temperature (°C) of the conductive cooling.
const SURFACE_TEMPERATURE: f64 = 10.0;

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

/// The radiogenic isotopes of bulk continental crust: heat production today as a share of
/// its total, with the same decay constants as [`ISOTOPES`] (Huang et al. 2013's reference
/// model: U 1.31 ppm, Th 5.61 ppm, K 1.52 wt%, i.e. Th/U 4.3 and K/U 11 600, within the
/// range of Rudnick & Gao 2003 and the other models they compare; ~0.89 µW/m³ at 2700 kg/m³).
/// Th-richer and K-poorer than the bulk silicate Earth, so its heat decays a little less into
/// the past: 3.54× today's at 4.0 Ga (3.70 for the bulk silicate Earth).
const CRUST_ISOTOPES: [(f64, f64); 4] = [
    (0.3746, 0.155_125e-3), // ²³⁸U
    (0.0163, 0.984_85e-3),  // ²³⁵U
    (0.4509, 0.049_475e-3), // ²³²Th
    (0.1581, 0.5543e-3),    // ⁴⁰K
];

/// Age (Myr before today) up to which the felsic crust has the Archean enrichment
/// ([`ThermalParams::archean_felsic_enrichment`]): Reimink & Smye's (2024) reference age of
/// Archean felsic crust before the late-Archean granite bloom.
const ARCHEAN_FELSIC_AGE: f64 = 2800.0;

/// Age (Myr before today) from which the felsic crust has today's enrichment: granitic heat
/// production rises up to ~2.0 Ga and stays high after (Hasterok et al. 2019).
const MODERN_FELSIC_AGE: f64 = 2000.0;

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
    /// Whether the felsic crust's heat production follows its composition and epoch (#268,
    /// see the module documentation; `thermal.crust_heat_composition=0` gives #269's single
    /// bulk-silicate factor for all crust, bit for bit).
    pub crust_heat_composition: bool,
    /// Heat production of Archean felsic crust relative to today's felsic crust at the same
    /// age (present-day-equivalent concentrations of U, Th and K): 0.465. Felsic Archean
    /// rocks (> 60 wt% SiO₂, TTG-dominated) produced a median 1.28 µW/m³ at 2.8 Ga (Reimink &
    /// Smye 2024, n = 2433; 75th percentile 2.2), 0.61 µW/m³ today with the crust's isotope
    /// ratios ([`CRUST_ISOTOPES`], ×2.10 at 2.8 Ga), against the model's 1.31 µW/m³ of
    /// today's felsic crust ([`super::eclogite::EclogiteParams::felsic_heat_production`]).
    pub archean_felsic_enrichment: f64,
    /// Whether the heat-producing elements that the felsic crust does not hold yet are in the
    /// mantle and heat it (`thermal.crust_deficit_to_mantle=0` drops them, for ablations).
    pub crust_deficit_to_mantle: bool,
    /// Whether the felsic crust's heat comes from the element inventories of its layers (#278,
    /// see the module documentation; needs `crust_heat_decay` and `crust_heat_composition`).
    /// `thermal.crust_heat_layers=0` gives #268's bulk felsic heat (the inventories are still
    /// carried, but nothing reads them).
    pub crust_heat_layers: bool,
    /// Whether sediment carries the heat-producing elements of the crust it eroded from (#285,
    /// see the module documentation; needs the layers' heat, `crust_heat_layers`).
    /// `thermal.sediment_elements=0` gives #278's model bit for bit, in which sediment holds
    /// none and crust made from sediment gets the epoch's composition.
    pub sediment_elements: bool,
    /// Whether the felsic sediment counts in the planet's inventory of heat-producing elements
    /// like felsic crust (#285; only with `sediment_elements`): the mantle's complement then
    /// covers it too, so the planet's inventory does not depend on how much felsic material is
    /// sediment. `thermal.sediment_in_inventory=0` keeps #268's reference (felsic crust only),
    /// so the planet's inventory falls with the sediment stock, as in main.
    pub sediment_in_inventory: bool,
    /// Whether layer merges also compare the layers' heat production per unit mass, so
    /// element-rich and depleted layers of similar composition stay apart (#284, see
    /// [`super::layers::Merging`]; only with `crust_heat_layers`). `thermal.heat_aware_merges=0`
    /// gives #282's merges by composition, bit for bit.
    pub heat_aware_merges: bool,
    /// Whether the ridge crust follows the melting column, quadratic in `T_p − T_s0` (#208
    /// piece B, see [`RidgeMelt`]); `thermal.melt_column=0` gives #208 phase 3's provisional
    /// linear law bit for bit.
    pub melt_column: bool,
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
            crust_heat_composition: true,
            archean_felsic_enrichment: 0.465,
            crust_deficit_to_mantle: true,
            crust_heat_layers: true,
            sediment_elements: true,
            sediment_in_inventory: true,
            heat_aware_merges: true,
            melt_column: true,
        }
    }
}

impl ThermalParams {
    /// Whether the felsic crust's heat comes from its layers' element inventories (#278).
    pub fn layer_heat_active(&self) -> bool {
        self.crust_heat_layers && self.crust_heat_decay && self.crust_heat_composition
    }

    /// The ridge's melt law (`melt_column`).
    pub fn ridge_melt(&self) -> RidgeMelt {
        if self.melt_column {
            RidgeMelt::COLUMN
        } else {
            RidgeMelt::LINEAR
        }
    }

    /// Whether sediment carries its heat-producing elements (#285): only with the layers'
    /// heat.
    pub fn sediment_elements_active(&self) -> bool {
        self.sediment_elements && self.layer_heat_active()
    }

    /// Sets the parameter `name` (without the `thermal.` prefix).
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        match name {
            "evolve" => self.evolve = value != 0.0,
            "start_temperature" => self.start_temperature = value,
            "mantle_heat_production" => self.mantle_heat_production = value.max(0.0),
            "core_heat_flow" => self.core_heat_flow = value,
            "heat_capacity" => self.heat_capacity = value.max(1.0),
            "crust_heat_decay" => self.crust_heat_decay = value != 0.0,
            "crust_heat_composition" => self.crust_heat_composition = value != 0.0,
            "archean_felsic_enrichment" => self.archean_felsic_enrichment = value.max(0.0),
            "crust_deficit_to_mantle" => self.crust_deficit_to_mantle = value != 0.0,
            "crust_heat_layers" => self.crust_heat_layers = value != 0.0,
            "sediment_elements" => self.sediment_elements = value != 0.0,
            "sediment_in_inventory" => self.sediment_in_inventory = value != 0.0,
            "heat_aware_merges" => self.heat_aware_merges = value != 0.0,
            "melt_column" => self.melt_column = value != 0.0,
            _ => anyhow::bail!("unknown thermal parameter {name}"),
        }
        Ok(())
    }
}

/// Radiogenic heat production `time` Myr into the run (epoch 0 = 4.0 Ga) relative to today's:
/// `Σ sᵢ exp(λᵢ a)` over the isotopes ([`ISOTOPES`]) at the age `a` = 4000 Myr − `time` (negative
/// after today: the decay goes on). 3.70 at the start, 1 today.
pub fn radiogenic_factor(time: f64) -> f64 {
    isotope_factor(&ISOTOPES, time)
}

/// Radiogenic heat production of bulk continental crust `time` Myr into the run relative to
/// today's, by its own isotopes ([`CRUST_ISOTOPES`]): 3.54 at the start, 1 today.
pub fn crust_radiogenic_factor(time: f64) -> f64 {
    isotope_factor(&CRUST_ISOTOPES, time)
}

/// Radiogenic heat production of the elements U, Th and K of bulk continental crust `time`
/// Myr into the run relative to the crust's total today (#278): the [`CRUST_ISOTOPES`] of
/// each element decayed to the age; they sum to [`crust_radiogenic_factor`].
pub fn crust_element_factors(time: f64) -> [f64; ELEMENTS] {
    let age = START_AGE - time;
    let isotope = |i: usize| CRUST_ISOTOPES[i].0 * math::exp(CRUST_ISOTOPES[i].1 * age);
    [isotope(0) + isotope(1), isotope(2), isotope(3)]
}

/// `Σ sᵢ exp(λᵢ a)` over `isotopes` at the age `a` = 4000 Myr − `time`.
fn isotope_factor(isotopes: &[(f64, f64); 4], time: f64) -> f64 {
    let age = START_AGE - time;
    isotopes
        .iter()
        .map(|&(share, decay)| share * math::exp(decay * age))
        .sum()
}

/// Enrichment of felsic crust in heat-producing elements `time` Myr into the run, relative to
/// today's felsic crust (present-day-equivalent concentrations): `archean` up to
/// [`ARCHEAN_FELSIC_AGE`], rising linearly to 1 at [`MODERN_FELSIC_AGE`] and 1 after. One
/// value for all felsic crust of the epoch (no memory of the age of each layer: within the
/// first 1.2 Gyr of a run, the Archean, it is the same for all of it).
pub fn felsic_enrichment(archean: f64, time: f64) -> f64 {
    let age = START_AGE - time;
    let modern =
        ((ARCHEAN_FELSIC_AGE - age) / (ARCHEAN_FELSIC_AGE - MODERN_FELSIC_AGE)).clamp(0.0, 1.0);
    archean + (1.0 - archean) * modern
}

/// The felsic crust's heat from the element inventories of its layers in a step (#278).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LayerHeat {
    /// Heat production (W/m³) per unit of each element's inventory
    /// ([`super::Layers::elements_of`]): today's felsic heat production × the reference
    /// enrichment × the element's decayed share ([`crust_element_factors`]).
    pub production: [f64; ELEMENTS],
    /// The same for crust of today's composition (enrichment 1): the planet's inventory per
    /// unit of felsic mass, against which the mantle holds the complement.
    pub complete: [f64; ELEMENTS],
    /// Whether the complement heats the mantle (`thermal.crust_deficit_to_mantle`).
    pub deficit_to_mantle: bool,
    /// Whether sediment carries its heat-producing elements (#285,
    /// `thermal.sediment_elements`): its heat, and its felsic mass in the planet's inventory.
    pub sediment: bool,
    /// Whether the felsic sediment counts in the planet's inventory
    /// (`thermal.sediment_in_inventory`).
    pub sediment_in_inventory: bool,
}

/// Mass per unit volume (kg/m³) at which the sediment's element inventories produce heat
/// (#285): that of continental crust, for which today's felsic heat production is defined, so
/// that a unit of inventory produces the same heat in sediment as in normal continental crust
/// (the crust's layers produce theirs at the column's density, 2800–2950 kg/m³).
pub const SEDIMENT_HEAT_DENSITY: f64 = crate::isostasy::CONTINENTAL_DENSITY;

/// Factors on today's radiogenic heat production of the crust in a step (#268).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CrustHeatFactors {
    /// On today's felsic heat production
    /// ([`super::eclogite::EclogiteParams::felsic_heat_production`]).
    pub felsic: f64,
    /// On today's mafic heat production.
    pub mafic: f64,
    /// On today's felsic heat production for the heat-producing elements that felsic crust of
    /// today's composition would hold but the crust of the epoch leaves in the mantle (0
    /// without composition).
    pub withheld: f64,
}

/// The radiogenic heat (W/m²) of sediment with the felsic mass `felsic` (kg/m²: neither mafic
/// nor carbonate) and the element inventories `elements` (felsic-mass equivalents, kg/m²) at
/// the layers' heat production `heat`, and the complement the mantle holds for it (#285): the
/// felsic sediment counts in the planet's inventory like felsic crust, so moving felsic mass
/// with its elements from the crust into sediment and back leaves the mantle's share alone.
/// Both 0 without the sediment's element state.
fn sediment_heat(heat: &LayerHeat, felsic: f64, elements: [f64; ELEMENTS]) -> (f64, f64) {
    if !heat.sediment {
        return (0.0, 0.0);
    }
    let produced: f64 = (0..ELEMENTS)
        .map(|j| heat.production[j] * elements[j])
        .sum::<f64>()
        / SEDIMENT_HEAT_DENSITY;
    let withheld = if heat.deficit_to_mantle && heat.sediment_in_inventory {
        (0..ELEMENTS)
            .map(|j| heat.complete[j] * felsic.max(0.0))
            .sum::<f64>()
            / SEDIMENT_HEAT_DENSITY
            - produced
    } else if heat.deficit_to_mantle {
        // Without the felsic sediment in the reference, its elements are the crust's: the
        // complement still loses what the sediment holds.
        -produced
    } else {
        0.0
    };
    (produced, withheld)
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
    /// Radiogenic heat of the crust (with its sediment's, #285).
    pub crust: f64,
    /// Part of [`HeatFlow::crust`]: the radiogenic heat of the sediment (#285; 0 without its
    /// element state).
    pub sediment: f64,
    /// Radiogenic heat of the mantle (without that of the mafic crust extracted from it, with
    /// [`HeatFlow::withheld`]).
    pub mantle_production: f64,
    /// Part of [`HeatFlow::mantle_production`]: the heat of the elements that the felsic crust
    /// of the epoch leaves in the mantle (#268).
    pub withheld: f64,
    /// Part of [`HeatFlow::withheld`]: the complement held for the felsic sediment and the
    /// material in transit (#285; negative where the sediment is richer than the epoch's new
    /// crust; 0 without the sediment's element state).
    pub withheld_sediment: f64,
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
    /// Enrichment of new felsic crust ([`felsic_enrichment`]) to which the layers' element
    /// inventories refer (#278): when the epoch's enrichment changes, the inventories are
    /// rescaled so that old crust keeps its heat production ([`Simulation::rescale_elements`]).
    pub element_enrichment: f64,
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
            element_enrichment: felsic_enrichment(params.thermal.archean_felsic_enrichment, 0.0),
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
/// mass ([`RidgeMelt::normal_thickness`] of the law `melt` × [`ridge_crust_density`]). 1 at
/// the reference. Per area of new sea floor ×1.87 at 200 K with both laws; per kg of melt 0.56
/// with the line, 0.52 with the melting column (#208 piece B), whose crust grows with the
/// square of the column.
pub fn ridge_carbon_per_melt(melt: RidgeMelt, excess: f64) -> f64 {
    if excess == 0.0 {
        return 1.0;
    }
    let column = ((REFERENCE_MANTLE_TEMPERATURE + excess - SURFACE_SOLIDUS)
        / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_SOLIDUS))
        .max(0.0);
    column * melt.normal_thickness(0.0) * ridge_crust_density(0.0)
        / (melt.normal_thickness(excess) * ridge_crust_density(excess)).max(1.0)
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
        params.thermal.ridge_melt(),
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

    /// The ridge's melt law (#208, `thermal.melt_column`).
    pub(super) fn ridge_melt(&self) -> RidgeMelt {
        self.thermal.coupling.ridge_melt
    }

    /// How the elevation of oceanic and arc lithosphere follows the step's mantle (#208 piece
    /// A, see [`super::Isostasy`]).
    pub fn isostasy(&self) -> super::Isostasy {
        self.thermal.coupling.isostasy
    }

    /// The heat flows of the interior in the last step (see [`HeatFlow`]): the surface heat
    /// flow for the energy budget of the surface (#265).
    pub fn heat_flow(&self) -> HeatFlow {
        self.thermal.heat_flow
    }

    /// Radiogenic heat production of the crust relative to today's (all 1 with
    /// `thermal.crust_heat_decay=0`): with `thermal.crust_heat_composition` the felsic crust's
    /// by its enrichment and its own isotopes, and what it leaves in the mantle (#268);
    /// without, the bulk silicate Earth's factor for all crust (#269).
    pub fn crust_heat_factors(&self) -> CrustHeatFactors {
        let thermal = &self.params.thermal;
        if !thermal.crust_heat_decay {
            return CrustHeatFactors {
                felsic: 1.0,
                mafic: 1.0,
                withheld: 0.0,
            };
        }
        let bulk = radiogenic_factor(self.time);
        if !thermal.crust_heat_composition {
            return CrustHeatFactors {
                felsic: bulk,
                mafic: bulk,
                withheld: 0.0,
            };
        }
        let crust = crust_radiogenic_factor(self.time);
        let enrichment = felsic_enrichment(thermal.archean_felsic_enrichment, self.time);
        CrustHeatFactors {
            felsic: enrichment * crust,
            mafic: bulk,
            withheld: if thermal.crust_deficit_to_mantle {
                (1.0 - enrichment) * crust
            } else {
                0.0
            },
        }
    }

    /// The felsic crust's heat from its layers' element inventories (#278), or `None` with the
    /// bulk felsic heat of #268 (`thermal.crust_heat_layers=0`, or without the decay or the
    /// composition).
    pub fn layer_heat(&self) -> Option<LayerHeat> {
        let thermal = &self.params.thermal;
        if !thermal.layer_heat_active() {
            return None;
        }
        let today = self.params.eclogite.felsic_heat_production;
        let complete = crust_element_factors(self.time).map(|factor| today * factor);
        let enrichment = self.thermal.element_enrichment;
        Some(LayerHeat {
            production: complete.map(|rate| enrichment * rate),
            complete,
            deficit_to_mantle: thermal.crust_deficit_to_mantle,
            sediment: thermal.sediment_elements,
            sediment_in_inventory: thermal.sediment_in_inventory,
        })
    }

    /// The radiogenic heat (W/m²) of the sediment of `crust` (#285; 0 without the sediment's
    /// element state).
    pub fn sediment_heat(&self, crust: &Crust) -> f64 {
        self.layer_heat().map_or(0.0, |heat| {
            sediment_heat(
                &heat,
                crust.felsic_sediment_mass(),
                crust.sediment_elements(),
            )
            .0
        })
    }

    /// The heat (W) that the element inventories `elements` (felsic-mass equivalents, kg)
    /// produce at the layers' heat production of the step (#285; 0 without it).
    pub fn element_heat(&self, elements: [f64; ELEMENTS]) -> f64 {
        self.layer_heat().map_or(0.0, |heat| {
            (0..ELEMENTS)
                .map(|j| heat.production[j] * elements[j])
                .sum::<f64>()
                / SEDIMENT_HEAT_DENSITY
        })
    }

    /// How crust layers merge (#284): to at most [`TectonicParams::crust_layers`], comparing
    /// the heat production per unit mass with each element's present share of the heat of new
    /// felsic crust (its decay to the run time, [`crust_element_factors`]) when the layers carry
    /// the heat (`thermal.heat_aware_merges` and [`Simulation::layer_heat`]), else the
    /// composition only (#282).
    pub fn layer_merging(&self) -> Merging {
        let k = self.params.crust_layers;
        if !self.params.thermal.heat_aware_merges || self.layer_heat().is_none() {
            return Merging::composition(k);
        }
        let factors = crust_element_factors(self.time);
        let total: f64 = factors.iter().sum();
        Merging {
            k,
            heat_weights: Some(factors.map(|factor| factor / total)),
        }
    }

    /// Rescales the element inventories of every sample when the epoch's enrichment of new
    /// felsic crust has changed since the last call (#278; only at 2.8–2.0 Ga): the
    /// inventories refer to the new enrichment, and old crust keeps its heat production while
    /// new crust (inventory = its felsic fraction) gets the new one. Only with the layers'
    /// heat.
    pub(super) fn rescale_elements(&mut self) {
        if self.layer_heat().is_none() {
            return;
        }
        let now = felsic_enrichment(self.params.thermal.archean_felsic_enrichment, self.time);
        let before = self.thermal.element_enrichment;
        if now == before || now <= 0.0 {
            return;
        }
        let factor = before / now;
        for plate in &mut self.plates {
            for crust in plate.crust.iter_mut().flatten() {
                crust.layers.scale_elements(factor);
                // The sediment's too (#285), and so it keeps its heat production.
                crust.cohort.elements = crust.cohort.elements.map(|e| e * factor);
            }
        }
        self.scale_sediment_element_books(factor);
        self.thermal.element_enrichment = now;
    }

    /// The eclogite parameters with the crust's heat of the step when continental lithosphere
    /// has the lithospheric geotherm (#298), for its mantle heat flow; `None` without it.
    fn geotherm_params(&self) -> Option<super::eclogite::EclogiteParams> {
        self.params
            .eclogite
            .lithospheric_geotherm
            .then(|| self.eclogite_heat_params())
    }

    /// Heat flow through the surface of every world cell (W/m²) over the last `dt` Myr: the
    /// mantle's heat through oceanic and continental lithosphere and the crust's radiogenic
    /// heat (see [`Simulation::compute_heat_flow`]).
    pub fn surface_heat_flows(&self, dt: f64) -> Vec<f64> {
        let factors = self.crust_heat_factors();
        let layers = self.layer_heat();
        let geotherm = self.geotherm_params();
        (0..self.mesh.len() as u32)
            .map(|cell| {
                let [oceanic, continental, felsic, mafic, _, sediment, _] =
                    self.cell_heat_flow(cell, dt, factors, layers.as_ref(), geotherm.as_ref());
                oceanic + continental + felsic + mafic + sediment
            })
            .collect()
    }

    /// The heat flows (W/m²) of the world cell `cell` over the last `dt` Myr: through oceanic
    /// lithosphere, through thick continental lithosphere, and from the radiogenic heat of the
    /// felsic and of the mafic crust; and (not part of the surface heat flow) the heat of what
    /// the felsic crust leaves in the mantle (#268), all with the crust's `factors`; with
    /// `layers`, the felsic heat from the layers' element inventories and the mantle's share the
    /// complement of the inventories against today's composition (#278); and the radiogenic
    /// heat of the sediment and the complement held for it (#285, with `layers` and the
    /// sediment's element state; part of the withheld heat).
    fn cell_heat_flow(
        &self,
        cell: u32,
        dt: f64,
        factors: CrustHeatFactors,
        layers: Option<&LayerHeat>,
        geotherm: Option<&super::eclogite::EclogiteParams>,
    ) -> [f64; 7] {
        let crust = self.surface_crust(cell);
        let scale = (self.thermal.temperature - SURFACE_TEMPERATURE).max(0.0)
            / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_TEMPERATURE);
        let weight = crust.thermal_weight();
        let oceanic = weight * scale * oceanic_heat_flow(crust.age(self.time), dt);
        // With the lithospheric geotherm (#298), continental lithosphere takes the mantle heat
        // flow of the same geotherm that sets its Moho temperature.
        let geotherm = geotherm.and_then(|params| {
            super::eclogite::continental_geotherm(
                params,
                &crust,
                self.time,
                self.thermal.temperature,
            )
        });
        let continental = match geotherm {
            Some(geotherm) => (1.0 - weight) * geotherm.mantle_heat_flow,
            None => (1.0 - weight) * scale * self.params.eclogite.continental_basal_heat_flow,
        };
        let eclogite = &self.params.eclogite;
        let thickness = crust.thickness.max(0.0);
        let felsic = thickness * crust.felsic();
        let mafic = factors.mafic * eclogite.mafic_heat_production * (thickness - felsic);
        if let Some(heat) = layers {
            let column = &crust.layers;
            let crust_heat: f64 = (0..column.count())
                .map(|i| {
                    thickness * column.share(i) * column.heat_production_of(i, &heat.production)
                })
                .sum();
            let mut withheld = if heat.deficit_to_mantle {
                let elements = column.elements();
                (0..ELEMENTS)
                    .map(|j| {
                        thickness
                            * (heat.complete[j] * crust.felsic() - heat.production[j] * elements[j])
                    })
                    .sum()
            } else {
                0.0
            };
            let (sediment_heat, sediment_withheld) = sediment_heat(
                heat,
                crust.felsic_sediment_mass(),
                crust.sediment_elements(),
            );
            withheld += sediment_withheld;
            return [
                oceanic,
                continental,
                crust_heat,
                mafic,
                withheld,
                sediment_heat,
                sediment_withheld,
            ];
        }
        [
            oceanic,
            continental,
            factors.felsic * eclogite.felsic_heat_production * felsic,
            mafic,
            factors.withheld * eclogite.felsic_heat_production * felsic,
            0.0,
            0.0,
        ]
    }

    /// The heat flows of the interior over the last `dt` Myr (W): every world cell's (see
    /// [`Simulation::surface_heat_flows`]) times its area, and the mantle's and the core's
    /// heat input. The plumes' heat (carried up from the core) is not added to the loss. The
    /// mafic crust's heat producers came out of the mantle with its melt, so its radiogenic
    /// heat is taken from the mantle's share (the planet's heat production stays the bulk
    /// silicate Earth's); what the felsic crust of the epoch does not hold is added to it
    /// (#268).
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
        let factors = self.crust_heat_factors();
        let layers = self.layer_heat();
        let geotherm = self.geotherm_params();
        for cell in 0..self.mesh.len() as u32 {
            let [
                oceanic,
                continental,
                felsic,
                mafic,
                withheld,
                sediment,
                withheld_sediment,
            ] = self.cell_heat_flow(cell, dt, factors, layers.as_ref(), geotherm.as_ref());
            flow.withheld_sediment += withheld_sediment * cell_area;
            flow.oceanic += oceanic * cell_area;
            flow.continental += continental * cell_area;
            flow.crust += (felsic + mafic + sediment) * cell_area;
            flow.sediment += sediment * cell_area;
            flow.mantle_production -= mafic * cell_area;
            flow.withheld += withheld * cell_area;
        }
        // The material in transit (#285): eroded, not deposited yet, at no cell.
        if let Some(heat) = layers.as_ref() {
            let (transit, withheld) = sediment_heat(
                heat,
                self.sediment_transit_felsic(),
                self.sediment_transit_elements(),
            );
            flow.crust += transit * cell_area;
            flow.sediment += transit * cell_area;
            flow.withheld += withheld * cell_area;
            flow.withheld_sediment += withheld * cell_area;
        }
        if flow.withheld != 0.0 {
            flow.mantle_production += flow.withheld;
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
                * (ridge_carbon_per_melt(thermal.coupling.ridge_melt, excess) - 1.0);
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

    /// Each isotope decays with its own half-life: the crust's mix, Th-richer and K-poorer
    /// than the bulk silicate Earth's, decays a little less into the past (#268).
    #[test]
    fn each_isotope_decays_with_its_half_life() {
        let shares: f64 = CRUST_ISOTOPES.iter().map(|&(share, _)| share).sum();
        assert!((shares - 1.0).abs() < 1e-3, "{shares}");
        for (index, half_life) in [(0, 4468.0), (1, 704.0), (2, 14_000.0), (3, 1250.0)] {
            let mut one = [(0.0, 0.0); 4];
            one[index] = (1.0, ISOTOPES[index].1);
            assert_eq!(ISOTOPES[index].1, CRUST_ISOTOPES[index].1);
            // A half-life before today the isotope produced twice today's heat.
            let factor = isotope_factor(&one, START_AGE - half_life);
            assert!((factor - 2.0).abs() < 0.01, "{index}: {factor}");
        }
        assert!((crust_radiogenic_factor(START_AGE) - shares).abs() < 1e-12);
        let start = crust_radiogenic_factor(0.0);
        assert!((start - 3.54).abs() < 0.01, "{start}");
        assert!(start < radiogenic_factor(0.0));
        assert!((crust_radiogenic_factor(1200.0) - 2.10).abs() < 0.01);
    }

    /// Archean felsic crust holds about half of today's heat-producing elements, today's
    /// felsic crust all of them; the enrichment rises from 2.8 to 2.0 Ga (#268).
    #[test]
    fn felsic_enrichment_rises_from_the_archean_to_today() {
        let archean = ThermalParams::default().archean_felsic_enrichment;
        assert_eq!(felsic_enrichment(archean, 0.0), archean);
        assert_eq!(felsic_enrichment(archean, 1200.0), archean);
        assert!((felsic_enrichment(archean, 1600.0) - (1.0 + archean) / 2.0).abs() < 1e-12);
        assert_eq!(felsic_enrichment(archean, 2000.0), 1.0);
        assert_eq!(felsic_enrichment(archean, START_AGE), 1.0);
        assert_eq!(felsic_enrichment(archean, 5000.0), 1.0);
        let mut last = 0.0;
        for time in (0..5000).step_by(50) {
            let enrichment = felsic_enrichment(archean, f64::from(time));
            assert!(enrichment >= last);
            last = enrichment;
        }
        // The anchor: Reimink & Smye's median 1.28 µW/m³ at 2.8 Ga for the model's 1.31 µW/m³
        // of today's felsic crust.
        let anchor = 1.28 / crust_radiogenic_factor(1200.0) / 1.31;
        assert!((archean - anchor).abs() < 0.005, "{anchor}");
    }

    /// The crust's factors: today's heat production today, #269's single factor without the
    /// composition, and with it the felsic crust and the mantle share the crust's inventory.
    /// Heat-aware merges (#284) weigh each element by its present share of new felsic crust's
    /// heat, and only when the switch is on and the layers carry the heat.
    #[test]
    fn layer_merging_follows_the_switches() {
        let mesh = crate::sphere::SphereMesh::icosphere(3);
        let mut simulation = Simulation::new(mesh, 6, TectonicParams::default(), 3);
        for time in [0.0, 1000.0, START_AGE] {
            simulation.time = time;
            let merging = simulation.layer_merging();
            assert_eq!(merging.k, simulation.params.crust_layers);
            let weights = merging.heat_weights.expect("heat-aware by default");
            let factors = crust_element_factors(time);
            let total: f64 = factors.iter().sum();
            for (weight, factor) in weights.iter().zip(factors) {
                assert!((weight - factor / total).abs() < 1e-15);
            }
            assert!((weights.iter().sum::<f64>() - 1.0).abs() < 1e-12);
        }
        // At 4.0 Ga U and K carry most of the heat, today Th does.
        simulation.time = 0.0;
        let start = simulation.layer_merging().heat_weights.unwrap();
        assert!((start[0] - 0.434).abs() < 0.005 && (start[2] - 0.41).abs() < 0.005);
        simulation.params.thermal.heat_aware_merges = false;
        assert_eq!(simulation.layer_merging(), Merging::composition(4));
        simulation.params.thermal.heat_aware_merges = true;
        simulation.params.thermal.crust_heat_layers = false;
        assert_eq!(simulation.layer_merging().heat_weights, None);
    }

    #[test]
    fn crust_heat_factors_conserve_the_inventory() {
        let mesh = crate::sphere::SphereMesh::icosphere(3);
        let mut simulation = Simulation::new(mesh, 6, TectonicParams::default(), 3);
        for time in [0.0, 500.0, 1200.0, 1600.0, 2000.0, 3000.0, START_AGE] {
            simulation.time = time;
            let factors = simulation.crust_heat_factors();
            let crust = crust_radiogenic_factor(time);
            assert!((factors.felsic + factors.withheld - crust).abs() < 1e-12);
            assert_eq!(factors.mafic, radiogenic_factor(time));
            assert!(factors.felsic <= crust);
        }
        simulation.time = START_AGE;
        let today = simulation.crust_heat_factors();
        // Up to the rounding of the isotope shares (1e-4).
        assert!((today.felsic - 1.0).abs() < 1e-3 && today.withheld.abs() < 1e-12);
        assert!((today.mafic - 1.0).abs() < 1e-3);
        simulation.time = 0.0;
        let start = simulation.crust_heat_factors();
        assert!((start.felsic - 0.465 * 3.538).abs() < 0.01, "{start:?}");
        simulation.params.thermal.crust_heat_composition = false;
        let bulk = radiogenic_factor(0.0);
        assert_eq!(
            simulation.crust_heat_factors(),
            CrustHeatFactors {
                felsic: bulk,
                mafic: bulk,
                withheld: 0.0
            }
        );
        simulation.params.thermal.crust_heat_decay = false;
        assert_eq!(
            simulation.crust_heat_factors(),
            CrustHeatFactors {
                felsic: 1.0,
                mafic: 1.0,
                withheld: 0.0
            }
        );
    }

    /// The heat budget: what the felsic crust does not hold heats the mantle, so crust and
    /// mantle together produce what they would with felsic crust of today's composition and
    /// the crust's isotopes; the surface heat flow of the cells is the crust's heat (#268).
    #[test]
    fn the_heat_budget_is_conserved() {
        let mesh = crate::sphere::SphereMesh::icosphere(4);
        let simulation = Simulation::new(mesh, 8, TectonicParams::default(), 3);
        let flow = simulation.compute_heat_flow(1.0);
        let eclogite = &simulation.params.eclogite;
        let cell_area = flow.area / simulation.mesh.len() as f64;
        let (mut felsic, mut mafic) = (0.0, 0.0);
        for cell in 0..simulation.mesh.len() as u32 {
            let crust = simulation.surface_crust(cell);
            let thickness = crust.thickness.max(0.0);
            felsic += eclogite.felsic_heat_production * thickness * crust.felsic() * cell_area;
            mafic += eclogite.mafic_heat_production
                * (thickness - thickness * crust.felsic())
                * cell_area;
        }
        let factors = simulation.crust_heat_factors();
        let bulk = radiogenic_factor(0.0);
        let relative = |a: f64, b: f64| (a / b - 1.0).abs();
        assert!(relative(flow.crust, factors.felsic * felsic + bulk * mafic) < 1e-9);
        assert!(relative(flow.withheld, factors.withheld * felsic) < 1e-9);
        assert!(
            relative(
                flow.crust + flow.mantle_production,
                crust_radiogenic_factor(0.0) * felsic + 13e12 * bulk
            ) < 1e-9
        );
        // The felsic crust of the start holds less than half of #269's.
        assert!(factors.felsic * felsic < 0.5 * bulk * felsic);
        let surface: f64 = simulation.surface_heat_flows(1.0).iter().sum::<f64>() * cell_area;
        assert!(relative(surface, flow.surface()) < 1e-9);

        // Without the composition the mantle has only its own share (#269).
        let mut params = TectonicParams::default();
        params.thermal.crust_heat_composition = false;
        let old = Simulation::new(crate::sphere::SphereMesh::icosphere(4), 8, params, 3);
        let old_flow = old.compute_heat_flow(1.0);
        assert_eq!(old_flow.withheld, 0.0);
        assert!(relative(old_flow.crust, bulk * (felsic + mafic)) < 1e-9);
        assert!(relative(old_flow.mantle_production, 13e12 * bulk - bulk * mafic) < 1e-9);
        assert!(old_flow.mantle_production < flow.mantle_production);
    }

    /// The elements' decayed shares sum to the crust's factor; U and K decay faster into the
    /// past than Th (#278).
    #[test]
    fn element_factors_sum_to_the_crust_factor() {
        for time in [0.0, 600.0, 1200.0, START_AGE] {
            let factors = crust_element_factors(time);
            let sum: f64 = factors.iter().sum();
            assert!((sum - crust_radiogenic_factor(time)).abs() < 1e-12);
        }
        let start = crust_element_factors(0.0);
        let today = crust_element_factors(START_AGE);
        assert!(start[2] / today[2] > start[0] / today[0]);
        assert!(start[0] / today[0] > start[1] / today[1]);
    }

    /// With the layers' heat (#278) the crust and the mantle still hold the planet's inventory
    /// of each element: crust heat + withheld = today's composition × the felsic volume,
    /// whatever melting did to the layers; with untouched new crust the budget is #268's; a new
    /// reference epoch keeps the crust's heat.
    #[test]
    fn the_layer_heat_budget_is_conserved() {
        let mesh = crate::sphere::SphereMesh::icosphere(4);
        let mut simulation = Simulation::new(mesh, 8, TectonicParams::default(), 3);
        let heat = simulation.layer_heat().expect("on by default");
        let flow = simulation.compute_heat_flow(1.0);
        let cell_area = flow.area / simulation.mesh.len() as f64;
        let felsic_volume = |simulation: &Simulation| -> f64 {
            (0..simulation.mesh.len() as u32)
                .map(|cell| {
                    let crust = simulation.surface_crust(cell);
                    crust.thickness.max(0.0) * crust.felsic() * cell_area
                })
                .sum()
        };
        let complete: f64 = heat.complete.iter().sum();
        let relative = |a: f64, b: f64| (a / b - 1.0).abs();
        let factors = simulation.crust_heat_factors();
        let volume = felsic_volume(&simulation);
        let bulk = radiogenic_factor(0.0);
        let mafic_heat = flow.crust
            - factors.felsic * simulation.params.eclogite.felsic_heat_production * volume;
        assert!(
            relative(
                flow.withheld,
                factors.withheld * simulation.params.eclogite.felsic_heat_production * volume
            ) < 1e-9
        );
        assert!(mafic_heat > 0.0 && mafic_heat < bulk * 1e14);
        // Melt the lower layers of every sample at UHT: the heat moves, the budget stays.
        let params = simulation.params.eclogite.clone();
        for plate in &mut simulation.plates {
            for crust in plate.crust.iter_mut().flatten() {
                for index in 1..crust.layers.count() {
                    crust.layers.melt(index, 0.5, 1.0, &|g| {
                        super::super::eclogite::residue_share(&params, g)
                    });
                }
            }
        }
        let after = simulation.compute_heat_flow(1.0);
        let felsic_crust = after.crust - mafic_heat;
        assert!(relative(felsic_crust + after.withheld, complete * volume) < 1e-9);
        assert!(relative(after.crust, flow.crust) < 1e-9);
        // A new reference epoch: inventories rescaled, the crust's heat unchanged.
        simulation.time = 1600.0;
        let before = simulation.layer_heat().unwrap();
        let heat_before: f64 = (0..simulation.mesh.len() as u32)
            .map(|cell| {
                let crust = simulation.surface_crust(cell);
                (0..crust.layers.count())
                    .map(|i| {
                        crust.thickness
                            * crust.layers.share(i)
                            * crust.layers.heat_production_of(i, &before.production)
                    })
                    .sum::<f64>()
            })
            .sum();
        simulation.rescale_elements();
        let now = simulation.layer_heat().unwrap();
        assert!(now.production[0] > before.production[0]);
        let heat_now: f64 = (0..simulation.mesh.len() as u32)
            .map(|cell| {
                let crust = simulation.surface_crust(cell);
                (0..crust.layers.count())
                    .map(|i| {
                        crust.thickness
                            * crust.layers.share(i)
                            * crust.layers.heat_production_of(i, &now.production)
                    })
                    .sum::<f64>()
            })
            .sum();
        assert!(relative(heat_now, heat_before) < 1e-12);
        // Off: #268's bulk heat.
        simulation.params.thermal.crust_heat_layers = false;
        assert!(simulation.layer_heat().is_none());
    }

    /// The sediment's heat (#285): `P s m / ρ` per m², part of the crust's heat; with the felsic
    /// sediment in the inventory, its complement makes the total `C F_s / ρ`, so moving elements
    /// between crust and sediment leaves the planet's inventory; without it, the total is the
    /// crust's alone (the sediment's heat comes out of the complement). A new reference epoch
    /// keeps the sediment's heat; off, the sediment produces nothing.
    #[test]
    fn sediment_heat_and_its_complement() {
        let mesh = crate::sphere::SphereMesh::icosphere(4);
        let mut simulation = Simulation::new(mesh, 8, TectonicParams::default(), 3);
        let flow = simulation.compute_heat_flow(1.0);
        assert_eq!(flow.sediment, 0.0);
        let cell_area = flow.area / simulation.mesh.len() as f64;
        // 1 km of felsic sediment as rich as new crust (s = 1) on every sample.
        for plate in &mut simulation.plates {
            for crust in plate.crust.iter_mut().flatten() {
                crust.sediment = 1000.0;
                crust.cohort = Cohort {
                    elements: [1.0; ELEMENTS],
                    ..Cohort::NONE
                };
            }
        }
        let heat = simulation.layer_heat().unwrap();
        let mass = 1000.0 * crate::isostasy::SEDIMENT_ROCK_DENSITY;
        let cells = simulation.mesh.len() as f64;
        let produced: f64 = heat.production.iter().sum::<f64>() * mass / SEDIMENT_HEAT_DENSITY;
        let complete: f64 = heat.complete.iter().sum::<f64>() * mass / SEDIMENT_HEAT_DENSITY;
        let relative = |a: f64, b: f64| (a / b - 1.0).abs();
        let with = simulation.compute_heat_flow(1.0);
        assert!(relative(with.sediment, produced * cells * cell_area) < 1e-9);
        assert!(relative(with.crust - flow.crust, with.sediment) < 1e-9);
        assert!(
            relative(
                with.withheld_sediment,
                (complete - produced) * cells * cell_area
            ) < 1e-9
        );
        assert!(relative(with.withheld - flow.withheld, with.withheld_sediment) < 1e-9);
        // Outside the inventory: the complement gives up what the sediment produces.
        simulation.params.thermal.sediment_in_inventory = false;
        let outside = simulation.compute_heat_flow(1.0);
        assert!(relative(outside.withheld_sediment, -outside.sediment) < 1e-9);
        assert!(relative(outside.crust + outside.withheld, flow.crust + flow.withheld) < 1e-9);
        simulation.params.thermal.sediment_in_inventory = true;
        // A new reference epoch keeps the sediment's heat.
        simulation.time = 1600.0;
        let before = simulation.compute_heat_flow(1.0).sediment;
        simulation.rescale_elements();
        let after = simulation.compute_heat_flow(1.0).sediment;
        assert!(relative(after, before) < 1e-12, "{before} {after}");
        // Off: none.
        simulation.params.thermal.sediment_elements = false;
        assert_eq!(simulation.compute_heat_flow(1.0).sediment, 0.0);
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
        assert_eq!(ridge_carbon_per_melt(RidgeMelt::LINEAR, 0.0), 1.0);
        let per_melt = ridge_carbon_per_melt(RidgeMelt::LINEAR, 200.0);
        assert!((per_melt - 0.555).abs() < 0.01, "{per_melt}");
        // Per area the ridge degasses more (the melting column is taller).
        let per_area =
            per_melt * RidgeMelt::LINEAR.normal_thickness(200.0) * ridge_crust_density(200.0)
                / (RidgeMelt::LINEAR.normal_thickness(0.0) * ridge_crust_density(0.0));
        // The CO₂ per area of new sea floor is the column's for both laws (#208 piece B).
        for melt in [RidgeMelt::LINEAR, RidgeMelt::COLUMN] {
            for excess in [-200.0, -100.0, -50.0, 50.0, 100.0, 200.0, 250.0] {
                let column = (REFERENCE_MANTLE_TEMPERATURE + excess - SURFACE_SOLIDUS)
                    / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_SOLIDUS);
                let mass = melt.normal_thickness(excess) * ridge_crust_density(excess);
                if mass < 1.0 {
                    continue;
                }
                let per_area = ridge_carbon_per_melt(melt, excess) * mass
                    / (RidgeMelt::LINEAR.normal_thickness(0.0) * ridge_crust_density(0.0));
                assert!(
                    (per_area - column).abs() < 1e-12,
                    "{melt:?} {excess}: {per_area}"
                );
            }
            assert!(ridge_carbon_per_melt(melt, -300.0).is_finite());
        }
        assert!((per_area - 430.0 / 230.0).abs() < 1e-9, "{per_area}");
    }

    /// With the lithospheric geotherm (#298) continental lithosphere loses the mantle heat flow
    /// of the geotherm that sets its Moho, with the step's crustal heat; off, main's basal flux.
    #[test]
    fn continental_heat_flow_follows_the_geotherm() {
        let params = TectonicParams::default();
        assert!(params.eclogite.lithospheric_geotherm);
        let simulation = Simulation::new(crate::sphere::SphereMesh::icosphere(4), 8, params, 3);
        let heat = simulation.eclogite_heat_params();
        let factors = simulation.crust_heat_factors();
        let layers = simulation.layer_heat();
        let geotherm = simulation.geotherm_params();
        let mut continents = 0;
        for cell in 0..simulation.mesh.len() as u32 {
            let crust = simulation.surface_crust(cell);
            let [_, continental, ..] =
                simulation.cell_heat_flow(cell, 1.0, factors, layers.as_ref(), geotherm.as_ref());
            if let Some(g) = super::super::eclogite::continental_geotherm(
                &heat,
                &crust,
                simulation.time,
                simulation.mantle_temperature(),
            ) {
                continents += 1;
                let expected = (1.0 - crust.thermal_weight()) * g.mantle_heat_flow;
                assert_eq!(continental, expected);
            }
        }
        assert!(continents > 0);
        let mut params = TectonicParams::default();
        params.eclogite.lithospheric_geotherm = false;
        let off = Simulation::new(crate::sphere::SphereMesh::icosphere(4), 8, params, 3);
        assert!(off.geotherm_params().is_none());
        let scale = (off.mantle_temperature() - SURFACE_TEMPERATURE)
            / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_TEMPERATURE);
        for cell in 0..off.mesh.len() as u32 {
            let crust = off.surface_crust(cell);
            let [_, continental, ..] =
                off.cell_heat_flow(cell, 1.0, off.crust_heat_factors(), None, None);
            assert_eq!(
                continental,
                (1.0 - crust.thermal_weight())
                    * scale
                    * off.params.eclogite.continental_basal_heat_flow
            );
        }
    }

    #[test]
    fn the_heat_flows_add_up() {
        let flow = HeatFlow {
            oceanic: 30.0,
            continental: 6.0,
            crust: 7.0,
            mantle_production: 13.0,
            withheld: 2.0,
            core: 10.0,
            area: 43.0,
            ..HeatFlow::default()
        };
        assert_eq!(flow.mantle_loss(), 36.0);
        assert_eq!(flow.surface(), 43.0);
        assert_eq!(flow.mean_surface(), 1.0);
        assert!((flow.urey_ratio() - 13.0 / 36.0).abs() < 1e-12);
    }

    /// A cold mantle (#208 cold-mantle audit): the simulation steps with a fixed mantle at
    /// 1250 and 1100 °C. With the melting column the ridges still make crust at 1250 °C and none
    /// at 1100 °C; the state stays finite and the crust mass ledger closes. Main's linear law
    /// (zero crust below 1262.5 °C) runs too.
    #[test]
    fn a_cold_mantle_runs() {
        for (temperature, column) in [(1250.0, true), (1100.0, true), (1250.0, false)] {
            let mut params = TectonicParams::default();
            params.thermal.start_temperature = temperature;
            params.thermal.evolve = false;
            params.thermal.melt_column = column;
            // #306's speed limit is the free-sinking speed of a slab at the mantle's
            // temperature: 2 cm/yr at 1100 °C, which the start's plates exceed at once. Off for
            // this test of the ridge melt (the check for non-finite speeds stays).
            params.speed_limit = 0.0;
            let mut simulation =
                Simulation::new(crate::sphere::SphereMesh::icosphere(4), 8, params, 3);
            let total = simulation.total_mass();
            for _ in 0..20 {
                simulation.step(1.0);
            }
            let residual = simulation.ledger.checked(simulation.total_mass()).residual;
            assert!(residual.abs() < 1e-9 * total, "{temperature}: {residual}");
            let new = simulation
                .ridge_melt()
                .new_normal_crust(0.0, simulation.mantle_excess());
            if column && temperature > 1120.0 {
                assert!(new.thickness > 2000.0, "{new:?}");
            } else {
                assert_eq!(new.thickness, 0.0);
            }
            for cell in 0..simulation.mesh.len() as u32 {
                let crust = simulation.surface_crust(cell);
                assert!(crust.thickness.is_finite() && crust.excess_melt.is_finite());
                assert!(
                    simulation.surface_elevation(cell).is_finite(),
                    "{temperature}"
                );
            }
            let flow = simulation.heat_flow();
            assert!(
                flow.mantle_loss().is_finite() && flow.oceanic > 0.0,
                "{flow:?}"
            );
            assert!(simulation.thermal.ridge_carbon_extra.is_finite());
        }
    }

    /// The sea floor's isostasy (#208 piece A) over an evolving hot mantle: the sea-level
    /// budget closes (the change of the isostasy within a step is in its tectonics term) and the
    /// crust mass ledger closes as with the switches off.
    #[test]
    fn the_isostasy_keeps_the_budgets() {
        let mut runs = Vec::new();
        for on in [true, false] {
            let mut params = TectonicParams::default();
            params.lithosphere.elevation_residue = on;
            params.lithosphere.elevation_thermal = on;
            let mut simulation =
                Simulation::new(crate::sphere::SphereMesh::icosphere(4), 8, params, 3);
            let total = simulation.total_mass();
            for _ in 0..20 {
                simulation.step(1.0);
            }
            assert_eq!(simulation.isostasy().residue, on);
            assert!(simulation.isostasy().thermal > 1.0 || !on);
            let (_, remainder) = simulation.sea_level_budget();
            assert!(remainder.abs() < 1e-6, "{on}: {remainder}");
            let residual = simulation.ledger.checked(simulation.total_mass()).residual;
            assert!(residual.abs() < 1e-9 * total, "{on}: {residual}");
            runs.push(simulation.sea_level);
        }
        // The hot mantle's shallower sea floor raises the sea against the dry elevations.
        assert!(runs[0] > runs[1] + 100.0, "{runs:?}");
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
        // The melting column at 1550 °C: 7 km × (430/230)².
        assert!((ocean.thickness - 24_466.9).abs() < 1.0, "{ocean:?}");
        let flow = simulation.heat_flow();
        assert!(flow.oceanic > 25e12 && flow.oceanic < 60e12, "{flow:?}");
        assert!(
            flow.continental > 2e12 && flow.continental < 10e12,
            "{flow:?}"
        );
        // The mantle's share less the heat of the mafic crust extracted from it, plus what the
        // felsic crust leaves in it (#268).
        let own = flow.mantle_production - flow.withheld;
        assert!(flow.withheld > 0.0);
        assert!(own < 13e12 * radiogenic_factor(0.0));
        assert!(own > 0.8 * 13e12 * radiogenic_factor(0.0));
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
