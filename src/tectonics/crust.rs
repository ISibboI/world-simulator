//! Crust samples: thickness, density, time of formation and sediment, and the elevation that
//! follows from isostasy and thermal subsidence.

use crate::isostasy::{
    self, CONTINENTAL_DENSITY, MANTLE_DENSITY, OCEANIC_DENSITY, SEDIMENT_ROCK_DENSITY,
    WATER_LOADING,
};
use crate::math;

use super::layers::{HeatMix, Layers, MAX_LAYERS, Placement};

/// Oceanic crust is thinner than this (m); thicker crust is transitional or continental.
const MAX_OCEANIC_THICKNESS: f64 = 12_000.0;

/// Oceanic crust is denser than this (kg/m³), between continental and oceanic density.
const MIN_OCEANIC_DENSITY: f64 = 2850.0;

/// Thickness of normal oceanic crust in metres: what ridges spreading faster than ~2 cm/yr
/// make over mantle of the reference temperature (see [`ridge_crust_thickness`]), and the
/// reference of the isostasy ([`COMPENSATION`]), the initial ocean and the carbon cycle.
pub const OCEANIC_THICKNESS: f64 = 7000.0;

/// Full spreading rate (cm/yr) on which the thinning of ridge crust at slow spreading acts
/// (see [`ridge_crust_thickness`]).
const RIDGE_RATE_SCALE: f64 = 1.0;

/// Thickening (m/K) of ridge crust per kelvin of mantle potential temperature above the
/// reference, near the reference: ~+1 km per 10–15 K (McKenzie & Bickle 1988). A provisional
/// slope for #208 phase 3, which supplies the excess temperature.
const RIDGE_MELT_PER_KELVIN: f64 = 80.0;

/// Thickness (m) of the crust a ridge makes at the full spreading rate `rate` (cm/yr) over
/// mantle `mantle_excess` K hotter than the reference (0 until #208 phase 3, #141).
///
/// The melt column gives [`OCEANIC_THICKNESS`] at the reference temperature, ~1 km more per
/// 10–15 K ([`RIDGE_MELT_PER_KELVIN`]). At slow spreading, conductive cooling from the surface
/// reaches into the upwelling mantle and cuts off the top of the melting column (Reid & Jackson
/// 1981): oceanic crust is ~6–7 km thick nearly independently of the rate above ~2 cm/yr and
/// thins below it (Bown & White 1994), to a few km at ultraslow ridges (< ~1.2 cm/yr; Dick, Lin
/// & Schouten 2003), where amagmatic segments expose peridotite: ~2–3 km on the Gakkel Ridge at
/// 0.6–1.3 cm/yr (Jokat et al. 2003), ~4–5 km on average on the Southwest Indian Ridge at
/// ~1.4 cm/yr. Here `1 − exp(−rate / 1 cm/yr)`: 6.7 km at 3 cm/yr, 6.1 km at 2 cm/yr, 4.4 km at
/// 1 cm/yr and 2.8 km at 0.5 cm/yr (the model's slowest spreading, `min_spreading_rate`). The
/// crust goes to zero (amagmatic sea floor) only as the rate does. A cell of ~110 km shows the
/// average of magmatic and amagmatic segments along strike.
pub fn ridge_crust_thickness(rate: f64, mantle_excess: f64) -> f64 {
    let melt = (OCEANIC_THICKNESS + RIDGE_MELT_PER_KELVIN * mantle_excess).max(0.0);
    melt * -math::exp_m1(-rate.max(0.0) / RIDGE_RATE_SCALE)
}

/// Crust whose crystalline layer alone would stand at least this high (dry, in metres) above its
/// compensation depth counts as continental: it is too buoyant to subduct. Normal oceanic crust
/// reaches ~850 m, continental crust ~5800 m, and arc crust becomes continental at ~22 km.
pub const CONTINENTAL_BUOYANCY: f64 = 3000.0;

/// Crust whose crystalline layer alone would stand at least this high (dry, in metres) resists
/// subduction: arc and continental crust thicker than ~13–15 km, basaltic plateaus thicker than
/// ~17 km (Cloos 1993). At trenches it is accreted to the overriding plate instead.
pub const SUBDUCTION_RESISTANCE_BUOYANCY: f64 = 2000.0;

/// Felsic mass fraction (see [`Crust::felsic`]) of bulk continental crust (#263). With felsic
/// material of upper-crust composition (66.6 wt% SiO₂) and mafic material of basalt (~50.5),
/// Rudnick & Gao's (2003) bulk crust (60.6) is 63% felsic: an upper crust that is all felsic,
/// a middle crust ~80% and a mafic granulite lower crust ~20% felsic. It is the composition of
/// the start continents and what arc crust becomes once its cumulate root has foundered
/// (Jagoutz & Schmidt 2013; see [`TectonicParams::oceanic_arc_felsic`](super::TectonicParams::oceanic_arc_felsic)).
pub const CONTINENTAL_FELSIC: f64 = 0.63;

/// Density (kg/m³) of the mafic end member of the composition: gabbro and mafic granulite of
/// the lower crust, plateau basalt (the plume crust's density), and the root that founders
/// as eclogite (#228). Bulk continental crust of [`CONTINENTAL_FELSIC`] at
/// [`CONTINENTAL_DENSITY`] then implies ~2720 kg/m³ for its felsic part (granite,
/// granodiorite, upper crust 2650–2750).
pub const MAFIC_DENSITY: f64 = 2950.0;

/// Crust deeper than this (m) densifies in thick orogens (granulite, partial eclogitisation).
const DENSE_LOWER_CRUST_DEPTH: f64 = 50_000.0;

/// Effective density (kg/m³) of densified lower crust, between granulite and eclogite. At the
/// mantle density or above, thickening would lower the surface, which would need delamination
/// dynamics; this value gives ~4.85 km for 70 km crust (Tibet ~5 km, Altiplano ~4 km).
const DENSE_LOWER_CRUST_DENSITY: f64 = 2950.0;

/// Crustal buoyancy (dry, m) of normal 35 km continental crust: the thermal uplift of the
/// lithosphere fades out between [`CONTINENTAL_BUOYANCY`] and this value.
const NORMAL_CONTINENTAL_BUOYANCY: f64 =
    35_000.0 * (MANTLE_DENSITY - CONTINENTAL_DENSITY) / MANTLE_DENSITY;

/// Depth of fully cooled oceanic lithosphere in metres.
const OLD_OCEAN_DEPTH: f64 = 5651.0;

/// Dry elevation that columns are compensated against, chosen such that old oceanic crust of
/// normal thickness lies at [`OLD_OCEAN_DEPTH`] below sea level.
const COMPENSATION: f64 = OCEANIC_THICKNESS * (MANTLE_DENSITY - OCEANIC_DENSITY) / MANTLE_DENSITY
    + OLD_OCEAN_DEPTH / WATER_LOADING;

/// A sample of crust carried by a plate.
#[derive(Clone, Copy, Debug)]
pub struct Crust {
    /// Thickness of the crystalline crust (bedrock) in metres.
    pub thickness: f64,
    /// Mean density of the crystalline crust in kg/m³.
    pub density: f64,
    /// Simulated time in Myr at which the lithosphere formed at a ridge (negative for
    /// lithosphere older than the simulation). Its age is the time since then (see
    /// [`Crust::age`]); continental lithosphere is old and fully cooled.
    pub birth: f64,
    /// Simulated time in Myr at which the sample's oceanic crust formed at a ridge, or
    /// [`NO_SEA_FLOOR`] for crust without any (continental crust): the age that sea-floor age
    /// maps show (see [`Crust::sea_floor_age`], #248). Unlike [`Crust::birth`], which is the
    /// thermal state of the lithosphere (old and fully cooled for continents, reset by
    /// stretching and heat-weighted where samples mix), it is the formation age of the crust
    /// itself: where samples are mixed, it is the mean of the contributors' times weighted by
    /// the mafic mass they give (felsic crust formed at no ridge, so a mixture with continental
    /// crust keeps the age of its oceanic part; equal to the thermal age only for crust that
    /// was never mixed). Crust of a lower plate stacked onto a sample mixes in the same way;
    /// other crust added on top (arcs, plateaus, metasediment, lateral crustal flow) leaves
    /// it unchanged. Nothing in the dynamics reads it.
    pub floor_birth: f64,
    /// Sediment on top of the bedrock as a rock-equivalent thickness in metres (mass /
    /// [`SEDIMENT_ROCK_DENSITY`]); its actual thickness depends on compaction (see
    /// [`isostasy::sediment_bulk_thickness`]).
    pub sediment: f64,
    /// The composition of the crystalline crust as a stack of layers, top first (#267): each
    /// layer's share of the column's mass and its felsic mass fraction (felsic material of
    /// continental, mature arc and metasedimentary crust rather than mafic oceanic crust, arc
    /// cumulates and lower crust). The bulk felsic fraction is [`Crust::felsic`].
    pub layers: Layers,
    /// Temperature (°C) at the base of the crystalline crust (#267): it follows the steady
    /// Moho temperature of the column with the conductive lag of the crust (see
    /// `eclogite::relax_moho_temperature`), so freshly thickened crust warms over tens of Myr
    /// instead of at once. NaN until it is first set (new crust, the start), which then takes
    /// the steady value. Mixed by mass where samples mix.
    pub moho_temperature: f64,
    /// Mass fraction of the crystalline crust that formed by burial metamorphism of sediment
    /// during the simulation (see `Simulation::metamorphose_sediment`); a tracer mixed by
    /// mass. Only the felsic part of the sediment counts (#267), so it never exceeds
    /// [`Crust::felsic`].
    pub metasediment: f64,
    /// Simulated time in Myr of the last orogeny that deformed this crust (continental
    /// collision, suturing, terrane accretion), or [`NO_OROGENY`]. Orogenic belts and sutures
    /// stay weak zones of the lithosphere long after the orogeny (see `weak_zones`). It is set
    /// and passed on in mixtures only as continental lithosphere (see [`Crust::mix_orogeny`]);
    /// the lithosphere keeps it when it is thinned later.
    pub orogeny: f64,
    /// Remaining orogenic weakening of the sample's lithosphere (0 to 1): 1 where a collision,
    /// suture or accretion marks the sample ([`Crust::orogeny`]); the crust-mass-weighted mean
    /// of the contributors where samples are merged or split (merging plates, stretching
    /// rifts, healing gaps), so that a mixing does not turn a little orogenic lithosphere into
    /// a whole sample of it; and decaying as the deformed lithosphere cools and re-thickens
    /// (see [`Crust::heal_orogenic`]). The decay is linear, so it commutes with the mixing by
    /// mass. Crust added on top or eroded off (arcs, stacked crust, sediment turned to rock)
    /// leaves it unchanged: the weakness is in the lithosphere. The lithosphere is weakened in
    /// proportion (see `weak_zones`).
    pub orogenic: f64,
    /// Remaining extension fabric of the sample's lithosphere (0 to 1), the counterpart of
    /// [`Crust::orogenic`] for stretching (#54): the faults and shear zones of a rift, softened
    /// by their strain, and the fabric of the stretched mantle lithosphere. It grows with the
    /// extensional strain of continental lithosphere (see [`Crust::mark_extension`]; full at a
    /// strain of 1), is mixed by mass like [`Crust::orogenic`] (only on continental
    /// lithosphere) and heals like it. Rifts that opened (rifted margins) and arms that did
    /// not (failed rifts, aulacogens) keep it as an inherited weak zone (see `weak_zones`).
    pub rifted: f64,
    /// Simulated time in Myr to which a plume last reset the thermal age of the lithosphere,
    /// or [`NO_REHEATING`]: a plume heats and thins the lithosphere above it as if it had
    /// formed at this time (thermal rejuvenation), and it cools again from there. Carried with
    /// the plate. It only affects the strength of the lithosphere (see
    /// [`Crust::strength_age`]), not the thermal subsidence or the sea-floor age, which follow
    /// [`Crust::birth`]. Where samples are mixed it takes the latest of the contributors (like
    /// `birth` in healed gaps); a sample receiving crust from a merging plate keeps its own.
    pub reheated: f64,
    /// Diagnostic tracers of the tracked cohort of continental cover (see
    /// `Simulation::start_cover_cohort` and [`Cohort`]). Nothing in the simulation reads them.
    pub cohort: Cohort,
    /// Carbon held in the crystalline crust (#234, see [`CrustCarbon`]).
    pub carbon: CrustCarbon,
}

/// Carbon held in the crystalline crust of a sample (#234), in mol C per kg of crystalline
/// crust (`thickness · density`): the carbonate that seafloor weathering put into the altered
/// oceanic crust (veins, breccias, amygdales). A tracer of the whole column: mixed by mass
/// where crystalline crust is added or mixed, kept as a concentration where crust is removed
/// (the carbon leaves with the mass), none in new crust. Marble (#233) follows the same rules.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CrustCarbon {
    /// Carbon of the altered oceanic crust (mol/kg).
    pub altered: f64,
    /// Carbonate carbon that became part of the crystalline crust (#233, mol/kg): marble of
    /// burial metamorphism and orogens and the carbonate of accretionary wedges. It weathers
    /// like limestone when eroded, decarbonates in later orogenies and subducts as carbonate.
    pub marble: f64,
}

impl CrustCarbon {
    /// No carbon (new crust).
    pub const NONE: Self = Self {
        altered: 0.0,
        marble: 0.0,
    };

    /// The mass-weighted mean of `a` in `mass_a` and `b` in `mass_b` (kg or kg/m²); `a` if both
    /// masses are zero.
    pub fn mix(mass_a: f64, a: Self, mass_b: f64, b: Self) -> Self {
        let total = mass_a + mass_b;
        if total > 0.0 {
            (a * mass_a + b * mass_b) * (1.0 / total)
        } else {
            a
        }
    }

    /// Whether every field is finite and not negative.
    #[cfg(test)]
    pub fn is_valid(self) -> bool {
        self.altered.is_finite()
            && self.altered >= 0.0
            && self.marble.is_finite()
            && self.marble >= 0.0
    }
}

impl std::ops::Add for CrustCarbon {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            altered: self.altered + other.altered,
            marble: self.marble + other.marble,
        }
    }
}

impl std::ops::AddAssign for CrustCarbon {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl std::ops::Mul<f64> for CrustCarbon {
    type Output = Self;
    fn mul(self, factor: f64) -> Self {
        Self {
            altered: self.altered * factor,
            marble: self.marble * factor,
        }
    }
}

/// Diagnostic tracers of the cover cohort (#34, #35): the mass fraction of a sample's sediment
/// that belongs to the tracked cohort of continental cover, under two assumptions about the order
/// in which a column loses its sediment. Both mix by mass where sediment is added or moved
/// sideways (a lateral share of a column is a vertical slice of it, so both keep their fraction),
/// and new deposits are new rock, which carries neither. They differ only where sediment is
/// removed from a column (erosion, subduction erosion, burial metamorphism, scraping at
/// trenches):
/// - [`Cohort::mixed`]: removal takes the cohort in proportion (a well-mixed column). The cohort
///   goes faster than in any layered column, so its preservation half-life is a **lower
///   bound**.
/// - [`Cohort::lifo`]: removal takes everything deposited after the cohort first (youngest
///   first, last in first out), and the cohort only once the column is stripped below it. The
///   cohort goes as late as the removed masses allow, so its half-life is an **upper bound**.
///   Burial metamorphism, which physically converts the bottom of a column, is youngest first
///   here as well, to keep it a bound.
///
/// Caveat of the lower bound: burial metamorphism converts the bottom of a column, which in a
/// layered column is the cohort, faster than in proportion. Where metamorphism removes much of
/// the cohort, the well-mixed half-life is therefore not strictly a lower bound (the cohort's
/// fate in the log shows the metamorphosed share).
///
/// The struct also carries the **carbonate** fraction of the sediment (#200, not a diagnostic:
/// the carbon cycle reads it), which travels through the same paths: it mixes by mass where
/// sediment is added or moved sideways and keeps its fraction where sediment is removed, like
/// [`Cohort::mixed`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Cohort {
    pub mixed: f64,
    pub lifo: f64,
    /// Mass fraction of the sediment that is carbonate (0 to 1).
    pub carbonate: f64,
    /// Mass fraction of the sediment that is mafic material (#267): eroded basalt, arc
    /// cumulates and lower crust. The rest (clastic sediment of felsic rock and carbonate)
    /// counts as felsic where sediment becomes crust. Mixed and removed like the carbonate.
    pub mafic: f64,
}

impl Cohort {
    /// Sediment outside the cohort (all new deposits).
    pub const NONE: Self = Self {
        mixed: 0.0,
        lifo: 0.0,
        carbonate: 0.0,
        mafic: 0.0,
    };

    /// New carbonate sediment: all carbonate, outside the cohort.
    pub const CARBONATE: Self = Self {
        mixed: 0.0,
        lifo: 0.0,
        carbonate: 1.0,
        mafic: 0.0,
    };

    /// Sediment that all belongs to the cohort.
    pub const ALL: Self = Self {
        mixed: 1.0,
        lifo: 1.0,
        carbonate: 0.0,
        mafic: 0.0,
    };

    /// Both fractions times `sediment`: the cohort's rock-equivalent thickness in a column of
    /// `sediment` metres, as `[mixed, lifo]`.
    pub fn amounts(self, sediment: f64) -> [f64; 2] {
        [sediment * self.mixed, sediment * self.lifo]
    }

    /// The carbonate (rock-equivalent m) in a column of `sediment` metres.
    pub fn carbonate_amount(self, sediment: f64) -> f64 {
        sediment * self.carbonate
    }
}

/// [`Crust::orogeny`] of crust that never went through an orogeny in the simulation.
pub const NO_OROGENY: f64 = f64::NEG_INFINITY;

/// [`Crust::reheated`] of lithosphere that no plume has heated in the simulation.
pub const NO_REHEATING: f64 = f64::NEG_INFINITY;

/// [`Crust::floor_birth`] of crust without oceanic crust formed at a ridge.
pub const NO_SEA_FLOOR: f64 = f64::NEG_INFINITY;

/// Accumulates the formation times of the oceanic crust of samples mixed together (see
/// [`Crust::floor_birth`]): their mean weighted by the mafic mass each gives.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct FloorMix {
    /// Mafic mass (kg/m²) of the contributions with oceanic crust.
    weight: f64,
    /// Their formation times times their mafic mass.
    sum: f64,
}

impl FloorMix {
    /// Adds `thickness` m of the crystalline crust of `crust`.
    pub(super) fn add(&mut self, crust: &Crust, thickness: f64) {
        self.add_parts(thickness, crust.density, crust.felsic(), crust.floor_birth);
    }

    /// Adds `thickness` m of crystalline crust of the density `density`, the felsic fraction
    /// `felsic` and the formation time `floor_birth` of its oceanic crust.
    pub(super) fn add_parts(
        &mut self,
        thickness: f64,
        density: f64,
        felsic: f64,
        floor_birth: f64,
    ) {
        if floor_birth.is_finite() {
            let mafic = thickness.max(0.0) * density * (1.0 - felsic).clamp(0.0, 1.0);
            self.weight += mafic;
            self.sum += mafic * floor_birth;
        }
    }

    /// Whether nothing with oceanic crust was added.
    pub(super) fn is_empty(&self) -> bool {
        self.weight <= 0.0
    }

    /// The formation time of the mixture's oceanic crust, or [`NO_SEA_FLOOR`] if no
    /// contribution had any.
    pub(super) fn birth(&self) -> f64 {
        if self.weight > 0.0 {
            self.sum / self.weight
        } else {
            NO_SEA_FLOOR
        }
    }
}

impl Crust {
    /// Age of the lithosphere in Myr at the simulated time `time` (Myr).
    pub fn age(&self, time: f64) -> f64 {
        time - self.birth
    }

    /// Age in Myr of the sample's oceanic crust at the simulated time `time` (see
    /// [`Crust::floor_birth`]), or `None` if it has none. This is the age of a sea floor, for
    /// statistics and maps; the lithosphere's thermal state follows [`Crust::age`].
    pub fn sea_floor_age(&self, time: f64) -> Option<f64> {
        self.floor_birth
            .is_finite()
            .then_some(time - self.floor_birth)
    }

    /// Thermal age in Myr that sets the strength of the lithosphere at the simulated time
    /// `time`: the age since its formation ([`Crust::age`]) or since a plume last reset it
    /// ([`Crust::reheated`]), whichever is younger.
    pub fn strength_age(&self, time: f64) -> f64 {
        time - self.birth.max(self.reheated)
    }

    /// Resets the thermal age that sets the strength (see [`Crust::reheated`]) to `age` Myr at
    /// the simulated time `time`, unless the lithosphere is already younger.
    pub(super) fn reheat(&mut self, time: f64, age: f64) {
        self.reheated = self.reheated.max(time - age);
    }

    /// Lets the orogenic weakening decay by `factor` (`exp(−dt / τ)`, see
    /// `weak_zones::OROGENIC_HEALING_TIME`).
    pub(super) fn heal_orogenic(&mut self, factor: f64) {
        self.orogenic *= factor;
        self.rifted *= factor;
    }

    /// Records an extensional strain `strain` (dilatation, > 0) of the sample's lithosphere in
    /// its extension fabric ([`Crust::rifted`]), at most 1: strain softening of faults and
    /// shear zones saturates over plastic strains of ~0.5–1.5 (Huismans & Beaumont 2003).
    pub(super) fn mark_extension(&mut self, strain: f64) {
        if strain > 0.0 && self.is_continental_origin() {
            self.rifted = (self.rifted + strain).min(1.0);
        }
    }

    /// Elevation of the surface relative to sea level in metres at the simulated time `time`
    /// (Myr) and the sea level `sea_level` (an offset of dry elevations, see
    /// [`crate::sea::sea_level`]), from Airy isostasy of crust and
    /// sediment plus the thermal uplift of young lithosphere.
    pub fn surface_elevation(&self, time: f64, sea_level: f64) -> f64 {
        isostasy::to_surface(self.dry_elevation(time) - sea_level)
    }

    /// Surface elevation at time `time` without the water load (see [`crate::isostasy`]).
    pub(super) fn dry_elevation(&self, time: f64) -> f64 {
        self.crustal_buoyancy()
            + isostasy::sediment_dry_elevation(self.sediment)
            + self.thermal_weight() * thermal_uplift(self.age(time))
            - COMPENSATION
    }

    /// Dry elevation contributed by the crystalline crust. In thick crust, the part deeper than
    /// [`DENSE_LOWER_CRUST_DEPTH`] densifies at constant mass: its volume shrinks by `ρ / ρd`
    /// and it is less buoyant.
    pub(super) fn crustal_buoyancy(&self) -> f64 {
        let normal = self.thickness.min(DENSE_LOWER_CRUST_DEPTH);
        let excess = self.thickness - normal;
        let dense_density = DENSE_LOWER_CRUST_DENSITY.max(self.density);
        normal * isostasy::dry_response(self.density)
            + excess * self.density / dense_density * isostasy::dry_response(dense_density)
    }

    /// How much of the oceanic thermal uplift applies: fully to oceanic and arc lithosphere
    /// (arcs and back-arcs are hot), fading out between the continental threshold and normal
    /// continental crust, whose lithosphere has its own, cold geotherm. The lithosphere is that
    /// of the basement: a filled oceanic basin subsides like the sea floor of its age.
    fn thermal_weight(&self) -> f64 {
        ((NORMAL_CONTINENTAL_BUOYANCY - self.basement().crustal_buoyancy())
            / (NORMAL_CONTINENTAL_BUOYANCY - CONTINENTAL_BUOYANCY))
            .clamp(0.0, 1.0)
    }

    /// The density with which [`isostasy::add_layer`] gives the same change of elevation as
    /// thinning this crust from the top: at the base of thick crust, the densified layer shrinks.
    pub fn removal_isostatic_density(&self) -> f64 {
        if self.thickness > DENSE_LOWER_CRUST_DEPTH {
            let dense_density = DENSE_LOWER_CRUST_DENSITY.max(self.density);
            let slope = self.density / dense_density * isostasy::dry_response(dense_density);
            MANTLE_DENSITY * (1.0 - slope)
        } else {
            self.density
        }
    }

    /// Thickness (m) of the densified lower crust: the part of the crust deeper than
    /// [`DENSE_LOWER_CRUST_DEPTH`]. Removing crust from the top shrinks this part first (with
    /// [`Crust::removal_isostatic_density`]), then the normal crust (with [`Crust::density`]).
    pub fn dense_crust_thickness(&self) -> f64 {
        (self.thickness - DENSE_LOWER_CRUST_DEPTH).max(0.0)
    }

    /// Areal mass (kg/m²) of the crust: crystalline crust plus the rock mass of its sediment.
    pub fn mass(&self) -> f64 {
        self.thickness * self.density + self.sediment * SEDIMENT_ROCK_DENSITY
    }

    /// Whether the crust is continental: thick and light (see [`CONTINENTAL_BUOYANCY`]).
    ///
    /// Like all classifications of a sample, this judges its basement (see
    /// [`Crust::basement`]): metasediment formed on oceanic, arc or thinned crust keeps the
    /// fate of the lithosphere it formed on (thick fills of oceanic basins still subduct below
    /// their accretionary wedge: Makran, Andaman, Cascadia). Crust becomes continental from
    /// sediment only by accretion onto an overriding plate and by collisions.
    pub fn is_continental(&self) -> bool {
        self.basement().crustal_buoyancy() >= CONTINENTAL_BUOYANCY
    }

    /// Whether the crust is too buoyant to subduct (see [`SUBDUCTION_RESISTANCE_BUOYANCY`]):
    /// continental crust, thick arcs and plateaus, and stretched continental margins whose
    /// sediment wedge makes up for the thinning. A margin arriving at a trench with a thick
    /// wedge jams it and is stacked into the orogen (Banda/Timor, Taiwan). Sediment counts only
    /// on continental (felsic, not oceanic) crust: thick fill on oceanic crust subducts below
    /// its accretionary wedge, pulled by the old mantle lithosphere (Makran, Cascadia), which
    /// this crustal criterion does not see. The sediment counts at its compacted grain density
    /// (metamorphosed at depth), not as porous bulk, and so does metasediment on such margins.
    /// Judged on the basement (see [`Crust::is_continental`]).
    pub fn resists_subduction(&self) -> bool {
        let basement = self.basement();
        basement.crust_resists_subduction()
            || (basement.continental_share() > 0.5
                && !basement.is_oceanic_column()
                && basement.crustal_buoyancy()
                    + self.sediment
                        * (1.0 - isostasy::SEDIMENT_POROSITY)
                        * isostasy::dry_response(isostasy::SEDIMENT_GRAIN_DENSITY)
                    + self.metasediment_thickness() * isostasy::dry_response(METASEDIMENT_DENSITY)
                    >= SUBDUCTION_RESISTANCE_BUOYANCY)
    }

    /// Whether the crystalline crust alone (as it is, metasediment included) is too buoyant to
    /// subduct.
    fn crust_resists_subduction(&self) -> bool {
        self.crustal_buoyancy() >= SUBDUCTION_RESISTANCE_BUOYANCY
    }

    /// Share of bulk continental crust in the composition of the crystalline crust:
    /// [`Crust::felsic`] over [`CONTINENTAL_FELSIC`], at most 1 (#263). Crust that is more than
    /// half continental crust by mass has more than 0.5; arc crust before its root founders
    /// has a third. Since the felsic material lies in the upper crust, it is also the felsic
    /// share of the exposed rock (see [`Crust::exposed_mafic`]).
    pub fn continental_share(&self) -> f64 {
        (self.felsic() / CONTINENTAL_FELSIC).clamp(0.0, 1.0)
    }

    /// Bulk felsic mass fraction of the crystalline crust: the mass-weighted mean of its
    /// layers ([`Crust::layers`]), the one number all classifications and budgets read (#267).
    pub fn felsic(&self) -> f64 {
        self.layers.felsic()
    }

    /// Mafic share of the rock exposed at the surface (weathering, regolith, colours): the
    /// felsic material lies in the upper crust, so continental crust exposes felsic rock
    /// although its lower crust is mafic, and oceanic crust exposes basalt (#263).
    pub fn exposed_mafic(&self) -> f64 {
        1.0 - self.continental_share()
    }

    /// Whether the crust is of continental origin: mostly continental crust by composition
    /// (see [`Crust::continental_share`]) and its crystalline crust too buoyant to subduct. Unlike [`Crust::is_continental`] this includes
    /// stretched continental margins, and it excludes thin intra-oceanic arcs. Judged on the
    /// basement (see [`Crust::is_continental`]).
    pub fn is_continental_origin(&self) -> bool {
        self.basement().is_continental_origin_column()
    }

    /// [`Crust::is_continental_origin`] for the whole crystalline column, metasediment
    /// included: for processes that depend on the rock that is there rather than on the
    /// lithosphere (crustal flow, rifting).
    pub fn is_continental_origin_column(&self) -> bool {
        self.continental_share() > 0.5 && self.crust_resists_subduction()
    }

    /// Takes over the orogeny mark `orogeny` of crust mixed into this sample (see
    /// [`Crust::orogeny`]): the latest of the two if the mixed sample is still continental
    /// lithosphere ([`Crust::is_continental_origin`]), and none otherwise. The weakness of
    /// orogenic belts lies in their deformed continental lithosphere (mantle fabric, faults); it
    /// is carried with that lithosphere, but oceanic or transitional crust made from a mixture
    /// starts unweakened.
    ///
    /// `orogenic` is the mass fraction of the mixture that stands on orogenic lithosphere (see
    /// [`Crust::orogenic`]).
    ///
    /// `rifted` is the mass-weighted extension fabric of the mixture ([`Crust::rifted`]),
    /// passed on in the same way.
    pub(super) fn mix_orogeny(&mut self, orogeny: f64, orogenic: f64, rifted: f64) {
        if self.is_continental_origin() {
            self.orogeny = self.orogeny.max(orogeny);
            self.orogenic = orogenic.clamp(0.0, 1.0);
            self.rifted = rifted.clamp(0.0, 1.0);
        } else {
            self.orogeny = NO_OROGENY;
            self.orogenic = 0.0;
            self.rifted = 0.0;
        }
    }

    /// Marks the sample as deformed in an orogeny at `time` (Myr).
    pub(super) fn mark_orogeny(&mut self, time: f64) {
        self.orogeny = time;
        self.orogenic = 1.0;
    }

    /// Whether this is normal oceanic crust: thin and dense. Crust that is neither oceanic nor
    /// continental is transitional (thickened arc crust, or thinned continental crust, whose age
    /// is not the age of a sea floor). Judged on the basement (see [`Crust::is_continental`]).
    pub fn is_oceanic(&self) -> bool {
        self.basement().is_oceanic_column()
    }

    /// [`Crust::is_oceanic`] for the whole crystalline column, metasediment included.
    pub fn is_oceanic_column(&self) -> bool {
        self.thickness < MAX_OCEANIC_THICKNESS && self.density > MIN_OCEANIC_DENSITY
    }

    /// Crust with higher buoyancy overrides crust with lower buoyancy at convergent boundaries:
    /// continental before oceanic, young (hot) oceanic before old oceanic.
    pub(super) fn buoyancy(&self, time: f64) -> f64 {
        self.dry_elevation(time)
    }

    /// Adds crust of the given thickness, density and uniform felsic and metasediment mass
    /// fractions on top of the column, mixing densities and tracers by mass. Crust that would
    /// take the column beyond `max_thickness` is removed from below; a column already thicker
    /// keeps its crust (#263).
    #[cfg(test)]
    pub(super) fn add_crust(
        &mut self,
        thickness: f64,
        density: f64,
        (felsic, metasediment): (f64, f64),
        max_thickness: f64,
    ) {
        self.add_crust_with(
            &AddedCrust {
                thickness,
                density,
                layers: Layers::uniform(felsic),
                metasediment,
                carbon: CrustCarbon::NONE,
                moho_temperature: f64::NAN,
                placement: Placement::Top,
            },
            max_thickness,
            MAX_LAYERS,
        );
    }

    /// Adds the crust `added` where its [`AddedCrust::placement`] puts it, mixing the density
    /// and the column's tracers by mass and keeping at most `k` layers (#267). Crust that would
    /// take the column beyond `max_thickness` is removed from below (with the bottom layer's
    /// composition); a column already thicker keeps its crust (#263).
    pub(super) fn add_crust_with(&mut self, added: &AddedCrust, max_thickness: f64, k: usize) {
        let before = self.thickness;
        let total = self.thickness + added.thickness.max(0.0);
        let (mass, added_mass) = (
            self.thickness * self.density,
            added.thickness.max(0.0) * added.density,
        );
        if added_mass > 0.0 {
            self.metasediment =
                (mass * self.metasediment + added_mass * added.metasediment) / (mass + added_mass);
            self.carbon = CrustCarbon::mix(mass, self.carbon, added_mass, added.carbon);
            if added.moho_temperature.is_finite() {
                let mut heat = HeatMix::default();
                heat.add(mass, self.moho_temperature);
                heat.add(added_mass, added.moho_temperature);
                self.moho_temperature = heat.temperature();
            }
            self.layers
                .add(mass, added_mass, &added.layers, added.placement, k);
        }
        if total > 0.0 {
            self.density = (mass + added_mass) / total;
        }
        self.thickness = total;
        self.thin_from_below(total.min(max_thickness.max(before)));
    }

    /// Thins the crystalline crust to `thickness` (not thicker than now) from the top, as
    /// erosion does: metasediment, which lies on its basement, goes first, and the composition
    /// is that of the top layers (#267). Returns the felsic mass removed (kg/m²).
    pub(super) fn thin_from_top(&mut self, thickness: f64) -> f64 {
        let thickness = thickness.clamp(0.0, self.thickness);
        let mass = self.thickness * self.density;
        let removed = (self.thickness - thickness) * self.density;
        if removed <= 0.0 {
            return 0.0;
        }
        let meta = (self.metasediment_mass() - removed).max(0.0);
        let felsic = mass * self.layers.remove_top(removed / mass);
        self.thickness = thickness;
        self.set_metasediment_mass(meta);
        felsic
    }

    /// Thins the crystalline crust to `thickness` (not thicker than now) from below (thickness
    /// caps, subduction erosion of the underside): the basement goes first, with the
    /// composition of the bottom layers (#267). Marble (#233), which lies in the upper crust,
    /// stays in the column (up to pure carbonate). Returns the felsic mass removed (kg/m²).
    pub(super) fn thin_from_below(&mut self, thickness: f64) -> f64 {
        let thickness = thickness.clamp(0.0, self.thickness);
        if thickness >= self.thickness {
            return 0.0;
        }
        let meta = self.metasediment_mass();
        let marble = self.marble_carbon();
        let mass = self.thickness * self.density;
        let felsic = mass * self.layers.remove_bottom(1.0 - thickness / self.thickness);
        self.thickness = thickness;
        self.set_metasediment_mass(meta);
        if marble > 0.0 {
            let mass = self.thickness * self.density;
            self.carbon.marble = if mass > 0.0 {
                (marble / mass).min(1.0 / crate::carbonate::CARBONATE_MOLAR_MASS)
            } else {
                0.0
            };
        }
        felsic
    }

    /// Removes mafic crust from the layers (#228 eclogite foundering, on the layers since #267):
    /// `thickness[i]` m of the layer `i`, at the density `density` (at least the column's), each
    /// at most the layer's mafic mass. The felsic mass, the metasediment and the marble stay;
    /// the altered crust's carbon leaves with the mass as a concentration; the column's density
    /// follows from the remaining mass and thickness. A column left without mafic mass has no
    /// sea floor any more. `residual` is the refractory felsic floor of the layers' depletion
    /// (see [`Layers::remove_mafic`]). Returns the mass removed (kg/m²).
    pub(super) fn remove_mafic(
        &mut self,
        thickness: &[f64; MAX_LAYERS],
        density: f64,
        residual: f64,
    ) -> f64 {
        let mut mass = self.thickness * self.density;
        if mass <= 0.0 {
            return 0.0;
        }
        let meta = self.metasediment_mass();
        let marble = self.marble_carbon();
        let mut removed_mass = 0.0;
        let mut removed_thickness = 0.0;
        // Per layer, top first: the layer indices stay valid as long as no layer empties; one
        // that does merges away, so walk from the bottom.
        for index in (0..self.layers.count()).rev() {
            let wanted = thickness[index].max(0.0);
            if wanted <= 0.0 {
                continue;
            }
            let share = self.layers.share(index);
            let mafic = share * (1.0 - self.layers.felsic_of(index)) * mass;
            let taken = (wanted * density.max(self.density)).min(mafic);
            if taken <= 0.0 {
                continue;
            }
            let fraction = self.layers.remove_mafic(index, taken / mass, residual);
            let taken = fraction * mass;
            removed_mass += taken;
            removed_thickness += taken / density.max(self.density);
            mass -= taken;
        }
        if removed_mass <= 0.0 {
            return 0.0;
        }
        self.thickness = (self.thickness - removed_thickness).max(0.0);
        if self.thickness > 0.0 && mass > 0.0 {
            self.density = mass / self.thickness;
            self.carbon.marble = (marble / mass).min(1.0 / crate::carbonate::CARBONATE_MOLAR_MASS);
        } else {
            self.thickness = 0.0;
            self.layers = Layers::uniform(0.0);
            self.carbon.marble = 0.0;
        }
        if self.felsic() >= 1.0 - 1e-12 {
            self.floor_birth = NO_SEA_FLOOR;
        }
        self.set_metasediment_mass(meta);
        removed_mass
    }

    /// Adds `mass` (kg/m²) of felsic melt to the top layer at the density `density` (#267:
    /// the melt of foundering eclogite rising into the crust). Tracers are diluted by mass.
    pub(super) fn add_felsic_melt(&mut self, mass: f64, density: f64) {
        let before = self.thickness * self.density;
        if mass <= 0.0 || before <= 0.0 {
            return;
        }
        let meta = self.metasediment_mass();
        let carbon = self.carbon;
        self.layers.add_felsic_on_top(mass / before);
        self.thickness += mass / density;
        self.density = (before + mass) / self.thickness;
        self.carbon = CrustCarbon::mix(before, carbon, mass, CrustCarbon::NONE);
        self.set_metasediment_mass(meta);
    }

    fn set_metasediment_mass(&mut self, meta: f64) {
        let mass = self.thickness * self.density;
        self.metasediment = if mass > 0.0 {
            (meta / mass).min(self.felsic()).clamp(0.0, 1.0)
        } else {
            0.0
        };
    }

    /// Adds `sediment` (rock-equivalent m) carrying the cohort fractions `cohort` (see
    /// [`Crust::cohort`]).
    pub(crate) fn add_sediment(&mut self, sediment: f64, cohort: Cohort) {
        let total = self.sediment + sediment;
        if total > 0.0 {
            self.cohort = Cohort {
                mixed: (self.sediment * self.cohort.mixed + sediment * cohort.mixed) / total,
                lifo: (self.sediment * self.cohort.lifo + sediment * cohort.lifo) / total,
                carbonate: ((self.sediment * self.cohort.carbonate + sediment * cohort.carbonate)
                    / total)
                    .clamp(0.0, 1.0),
                mafic: ((self.sediment * self.cohort.mafic + sediment * cohort.mafic) / total)
                    .clamp(0.0, 1.0),
            };
        }
        self.sediment = total;
    }

    /// Lowers the sediment to `sediment` (rock-equivalent m, not more than now) by removing it
    /// from the column, and updates the cohort tracers (see [`Cohort`]): the well-mixed one keeps
    /// its fraction, the youngest-first one loses the cohort only below the removed part.
    /// Returns the cohort amounts removed (rock-equivalent m, `[mixed, lifo]`).
    pub(crate) fn remove_sediment_to(&mut self, sediment: f64) -> [f64; 2] {
        let before = self.cohort.amounts(self.sediment);
        let tagged = before[1].min(sediment.max(0.0));
        self.sediment = sediment;
        self.cohort.lifo = if sediment > 0.0 {
            (tagged / sediment).clamp(0.0, 1.0)
        } else {
            0.0
        };
        let after = self.cohort.amounts(self.sediment.max(0.0));
        [before[0] - after[0], before[1] - after[1]]
    }

    /// Carbonate in the sediment (rock-equivalent m, see [`Cohort::carbonate`]).
    pub fn carbonate(&self) -> f64 {
        self.cohort.carbonate_amount(self.sediment)
    }

    /// Non-carbonate (clastic) sediment (rock-equivalent m).
    pub fn clastic(&self) -> f64 {
        (self.sediment - self.carbonate()).max(0.0)
    }

    /// Removes `amount` (rock-equivalent m, at most [`Crust::clastic`]) of non-carbonate
    /// sediment: the carbonate stays, the cohort tracers change as for any removal. Returns the
    /// amount removed.
    pub(crate) fn remove_clastic(&mut self, amount: f64) -> f64 {
        let amount = amount.clamp(0.0, self.clastic());
        if amount <= 0.0 {
            return 0.0;
        }
        let carbonate = self.carbonate();
        // The mafic sediment is clastic: it goes in proportion to the clastic sediment (#267).
        let mafic = self.sediment * self.cohort.mafic * (1.0 - amount / self.clastic());
        let sediment = self.sediment - amount;
        self.remove_sediment_to(sediment);
        self.cohort.carbonate = if sediment > 0.0 {
            (carbonate / sediment).clamp(0.0, 1.0)
        } else {
            0.0
        };
        self.cohort.mafic = if sediment > 0.0 {
            (mafic / sediment).clamp(0.0, 1.0 - self.cohort.carbonate)
        } else {
            0.0
        };
        amount
    }

    /// Carbon (mol/m², #234) of the altered oceanic crust held in the crystalline crust.
    pub fn altered_carbon(&self) -> f64 {
        self.thickness * self.density * self.carbon.altered
    }

    /// Carbon (mol/m², #233) of the marble held in the crystalline crust.
    pub fn marble_carbon(&self) -> f64 {
        self.thickness * self.density * self.carbon.marble
    }

    /// Areal mass (kg/m²) of the felsic part of the crystalline crust.
    pub fn felsic_mass(&self) -> f64 {
        self.thickness * self.density * self.felsic()
    }

    /// Areal mass (kg/m²) of the felsic clastic sediment (#267, rock mass): neither mafic nor
    /// carbonate. (Carbonate becomes felsic crust only when it is metamorphosed.)
    pub fn felsic_sediment_mass(&self) -> f64 {
        self.sediment
            * SEDIMENT_ROCK_DENSITY
            * (1.0 - self.cohort.mafic - self.cohort.carbonate).max(0.0)
    }

    /// Areal mass (kg/m²) of the metasediment in the crystalline crust (see
    /// [`Crust::metasediment`]).
    pub fn metasediment_mass(&self) -> f64 {
        self.thickness * self.density * self.metasediment
    }

    /// Thickness (m) of the metasediment in the crystalline crust.
    pub fn metasediment_thickness(&self) -> f64 {
        self.metasediment_mass() / METASEDIMENT_DENSITY
    }

    /// The crust without its metasediment: the basement it formed on, with the same sediment
    /// and age. Metasediment is felsic and lies on top, so it is taken from the felsic part of
    /// the top layers (#267).
    pub fn basement(&self) -> Crust {
        if self.metasediment <= 0.0 {
            return *self;
        }
        let mass = self.thickness * self.density;
        let meta = self.metasediment_mass().min(mass);
        let thickness = (self.thickness - meta / METASEDIMENT_DENSITY).max(0.0);
        let rest = mass - meta;
        if thickness <= 0.0 || rest <= 0.0 {
            // All metasediment: it formed on oceanic lithosphere, whose crust is gone.
            return Crust {
                thickness: 0.0,
                density: isostasy::OCEANIC_DENSITY,
                layers: Layers::uniform(0.0),
                metasediment: 0.0,
                ..*self
            };
        }
        let mut layers = self.layers;
        layers.remove_felsic_from_top(meta / mass);
        Crust {
            thickness,
            density: rest / thickness,
            layers,
            metasediment: 0.0,
            ..*self
        }
    }
}

/// Crust added to a sample (see [`Crust::add_crust_with`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct AddedCrust {
    /// Thickness (m) and density (kg/m³).
    pub thickness: f64,
    pub density: f64,
    /// Its composition.
    pub layers: Layers,
    /// Its metasediment mass fraction (see [`Crust::metasediment`]).
    pub metasediment: f64,
    /// Its carbon (#234, mol/kg).
    pub carbon: CrustCarbon,
    /// Its Moho temperature (°C) where it brings its own thermal state (underthrust or
    /// laterally flowing crust); NaN for crust that takes the receiver's (arcs, plume crust,
    /// metasediment: their magmatic heat is not modelled).
    pub moho_temperature: f64,
    /// Where it goes in the column.
    pub placement: Placement,
}

/// Density of metasediment (kg/m³): metamorphosed sediment, accreted wedges and stacked
/// sediment (greenschist to amphibolite facies pelites and greywackes).
pub(super) const METASEDIMENT_DENSITY: f64 = 2750.0;

/// Elevation of lithosphere of the given age above fully cooled lithosphere, without water load.
pub(super) fn thermal_uplift(age: f64) -> f64 {
    (oceanic_depth(age) + OLD_OCEAN_DEPTH) / WATER_LOADING
}

/// Thermal uplift of lithosphere of the given age as a fraction of that of new lithosphere at a
/// ridge (1 at age 0, falling to 0 as it cools).
pub(super) fn thermal_fraction(age: f64) -> f64 {
    thermal_uplift(age) / thermal_uplift(0.0)
}

/// The age (Myr) of lithosphere whose thermal uplift is the fraction `fraction` of that at a
/// ridge: the inverse of [`thermal_fraction`], in closed form for both GDH1 branches. Returns
/// `None` for fractions too close to 0 (fully cooled).
pub(super) fn age_for_thermal_fraction(fraction: f64) -> Option<f64> {
    // Depth below the fully cooled depth (m): 3051 at a ridge.
    let ridge = OLD_OCEAN_DEPTH - 2600.0;
    let anomaly = fraction.min(1.0) * ridge;
    // The branches meet at 20 Myr, where the anomaly is 2473 e^(−0.0278 · 20).
    if anomaly >= 2473.0 * math::exp(-0.0278f64 * 20.0) {
        Some(((ridge - anomaly) / 365.0).powi(2))
    } else if anomaly > 1e-3 {
        Some(-math::ln(anomaly / 2473.0) / 0.0278)
    } else {
        None
    }
}

/// Depth of oceanic crust depending on its age, after the GDH1 model (Stein & Stein, 1992):
/// half-space cooling for young crust, flattening towards the depth of a cooled plate. Both
/// branches meet at 20 Myr.
pub fn oceanic_depth(age: f64) -> f64 {
    let age = age.max(0.0);
    if age < 20.0 {
        -(2600.0 + 365.0 * age.sqrt())
    } else {
        -(OLD_OCEAN_DEPTH - 2473.0 * math::exp(-0.0278 * age))
    }
}

/// New oceanic crust of normal thickness ([`OCEANIC_THICKNESS`]) formed at the simulated time
/// `time` (Myr).
pub(super) fn new_oceanic_crust(time: f64) -> Crust {
    new_ridge_crust(time, OCEANIC_THICKNESS)
}

/// New oceanic crust `thickness` (m) thick formed at a ridge at the simulated time `time` (Myr)
/// (see [`ridge_crust_thickness`]).
pub(super) fn new_ridge_crust(time: f64, thickness: f64) -> Crust {
    Crust {
        carbon: CrustCarbon::NONE,
        thickness,
        density: OCEANIC_DENSITY,
        birth: time,
        floor_birth: time,
        sediment: 0.0,
        layers: Layers::uniform(0.0),
        moho_temperature: f64::NAN,
        metasediment: 0.0,
        orogeny: NO_OROGENY,
        orogenic: 0.0,
        rifted: 0.0,
        reheated: NO_REHEATING,
        cohort: Cohort::NONE,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Ridge crust (#141): normal above ~3 cm/yr, thinner at slow and ultraslow spreading,
    /// thicker over hotter mantle.
    #[test]
    fn ridge_crust_thins_at_slow_spreading() {
        let at = |rate: f64| ridge_crust_thickness(rate, 0.0);
        assert!((at(10.0) - OCEANIC_THICKNESS).abs() < 1.0);
        assert!(at(3.0) > 6500.0 && at(3.0) < OCEANIC_THICKNESS);
        assert!(at(2.0) > 5800.0 && at(2.0) < 6400.0, "{}", at(2.0));
        assert!(at(1.0) > 4000.0 && at(1.0) < 4800.0, "{}", at(1.0));
        assert!(at(0.5) > 2000.0 && at(0.5) < 3200.0, "{}", at(0.5));
        assert_eq!(at(0.0), 0.0);
        assert_eq!(at(-1.0), 0.0);
        assert!(ridge_crust_thickness(5.0, 100.0) > at(5.0) + 5000.0);
        assert_eq!(ridge_crust_thickness(5.0, -1000.0), 0.0);
        let crust = new_ridge_crust(3.0, at(1.0));
        assert_eq!(crust.thickness, at(1.0));
        assert!(crust.is_oceanic());
        // Thinner crust lies deeper (Airy isostasy).
        assert!(
            crust.surface_elevation(3.0, 0.0) < new_oceanic_crust(3.0).surface_elevation(3.0, 0.0)
        );
    }

    /// The carbonate (#200) mixes by mass where sediment is added, keeps its fraction where
    /// sediment is removed, and stays where clastic sediment is taken: its amount is conserved.
    #[test]
    fn carbonate_is_conserved_by_the_sediment_operations() {
        let mut crust = Crust {
            sediment: 100.0,
            cohort: Cohort {
                carbonate: 0.2,
                ..Cohort::NONE
            },
            ..new_oceanic_crust(0.0)
        };
        crust.add_sediment(50.0, Cohort::CARBONATE);
        assert!((crust.carbonate() - 70.0).abs() < 1e-12);
        crust.add_sediment(30.0, Cohort::NONE);
        assert!((crust.carbonate() - 70.0).abs() < 1e-12);
        assert!((crust.clastic() - 110.0).abs() < 1e-12);
        // Removal of a well-mixed slice takes carbonate in proportion.
        crust.remove_sediment_to(90.0);
        assert!((crust.carbonate() - 35.0).abs() < 1e-12);
        // Clastic removal leaves the carbonate, at most all the clastic sediment.
        assert!((crust.remove_clastic(20.0) - 20.0).abs() < 1e-12);
        assert!((crust.carbonate() - 35.0).abs() < 1e-12);
        assert!((crust.sediment - 70.0).abs() < 1e-12);
        assert!((crust.remove_clastic(1000.0) - 35.0).abs() < 1e-9);
        assert!((crust.sediment - 35.0).abs() < 1e-9);
        assert!((crust.cohort.carbonate - 1.0).abs() < 1e-12);
        assert_eq!(crust.remove_clastic(1.0), 0.0);
    }

    #[test]
    fn thermal_fraction_inverts() {
        for age in [0.0, 1.0, 10.0, 19.9, 20.0, 20.1, 50.0, 150.0] {
            let back = age_for_thermal_fraction(thermal_fraction(age)).unwrap();
            assert!((back - age).abs() < 1e-6 * (1.0 + age), "{age} → {back}");
        }
        assert!(age_for_thermal_fraction(0.0).is_none());
    }

    #[test]
    fn a_new_orogeny_deforms_the_whole_sample() {
        let mut crust = Crust {
            carbon: CrustCarbon::NONE,
            thickness: 35_000.0,
            density: CONTINENTAL_DENSITY,
            birth: -1000.0,
            floor_birth: NO_SEA_FLOOR,
            sediment: 0.0,
            layers: Layers::uniform(1.0),
            moho_temperature: f64::NAN,
            metasediment: 0.0,
            orogeny: NO_OROGENY,
            orogenic: 0.0,
            rifted: 0.0,
            reheated: NO_REHEATING,
            cohort: Cohort::NONE,
        };
        // A share of an old belt mixed in: the latest orogeny, a part of the lithosphere.
        crust.mix_orogeny(-500.0, 0.2, 0.0);
        assert_eq!((crust.orogeny, crust.orogenic), (-500.0, 0.2));
        // An older mark does not replace the time.
        crust.mix_orogeny(-800.0, 0.3, 0.0);
        assert_eq!((crust.orogeny, crust.orogenic), (-500.0, 0.3));
        // A collision at the sample deforms all of it.
        crust.mark_orogeny(-100.0);
        assert_eq!((crust.orogeny, crust.orogenic), (-100.0, 1.0));
        // Oceanic lithosphere carries no mark.
        let mut ocean = new_oceanic_crust(-50.0);
        ocean.mix_orogeny(-100.0, 0.5, 0.0);
        assert_eq!((ocean.orogeny, ocean.orogenic), (NO_OROGENY, 0.0));
    }

    /// The thresholds on the composition compare the share of bulk continental crust (#263):
    /// continental crust is all of it and exposes felsic rock, oceanic crust none.
    #[test]
    fn continental_share_scales_the_felsic_fraction() {
        let mut crust = new_oceanic_crust(0.0);
        assert_eq!(crust.continental_share(), 0.0);
        assert_eq!(crust.exposed_mafic(), 1.0);
        crust.layers = Layers::uniform(CONTINENTAL_FELSIC);
        assert!((crust.continental_share() - 1.0).abs() < 1e-12);
        assert!(crust.exposed_mafic().abs() < 1e-12);
        crust.layers = Layers::uniform(1.0);
        assert_eq!(crust.continental_share(), 1.0);
        crust.layers = Layers::uniform(0.5 * CONTINENTAL_FELSIC);
        assert!((crust.continental_share() - 0.5).abs() < 1e-12);
        assert_eq!(MAFIC_DENSITY, crate::tectonics::PLUME_CRUST_DENSITY);
    }

    #[test]
    fn felsic_mass_is_conserved_when_mixing() {
        let mut crust = new_oceanic_crust(0.0);
        let before = crust.felsic_mass();
        crust.add_crust(2000.0, CONTINENTAL_DENSITY, (1.0, 0.0), 75_000.0);
        let added = 2000.0 * CONTINENTAL_DENSITY;
        assert!((crust.felsic_mass() - (before + added)).abs() < 1e-6 * added);
        assert!((0.0..1.0).contains(&crust.felsic()));
    }

    #[test]
    fn metasediment_keeps_the_fate_of_its_lithosphere() {
        // 15 km of burial metasediment on 7 km oceanic crust: felsic and buoyant as a whole,
        // but classified, and cooling, by its oceanic basement.
        let mut filled = new_oceanic_crust(-100.0);
        filled.add_crust(15_000.0, METASEDIMENT_DENSITY, (1.0, 1.0), 75_000.0);
        assert!(filled.felsic() > 0.5 && filled.is_continental_origin_column());
        assert!(filled.is_oceanic() && !filled.is_continental_origin());
        assert!(!filled.is_continental() && !filled.resists_subduction());
        let basement = filled.basement();
        assert!((basement.thickness - OCEANIC_THICKNESS).abs() < 1e-6);
        assert!(basement.felsic().abs() < 1e-9);
        // It subsides with age like the sea floor (and stands higher by its metasediment).
        let young = filled.dry_elevation(-90.0);
        let old = filled.dry_elevation(0.0);
        let ocean = new_oceanic_crust(-100.0);
        let drop = young - old;
        assert!((drop - (ocean.dry_elevation(-90.0) - ocean.dry_elevation(0.0))).abs() < 1e-6);
        // Erosion takes the metasediment first (the eroded mass at the mean density, as the
        // erosion's mass budget counts it).
        let mut eroded = filled;
        eroded.thin_from_top(filled.thickness - 5000.0);
        let expected = filled.metasediment_mass() - 5000.0 * filled.density;
        assert!((eroded.metasediment_mass() - expected).abs() < 1e-6 * expected);
        assert!((eroded.basement().thickness - OCEANIC_THICKNESS).abs() < 200.0);
        // A thinned continental margin with a metasediment wedge still jams a trench.
        let mut margin = Crust {
            carbon: CrustCarbon::NONE,
            thickness: 9000.0,
            density: CONTINENTAL_DENSITY,
            birth: -1000.0,
            floor_birth: NO_SEA_FLOOR,
            sediment: 0.0,
            layers: Layers::uniform(1.0),
            moho_temperature: f64::NAN,
            metasediment: 0.0,
            orogeny: NO_OROGENY,
            orogenic: 0.0,
            rifted: 0.0,
            reheated: NO_REHEATING,
            cohort: Cohort::NONE,
        };
        assert!(!margin.resists_subduction());
        margin.add_crust(8000.0, METASEDIMENT_DENSITY, (1.0, 1.0), 75_000.0);
        assert!(!margin.is_continental_origin() && margin.resists_subduction());
        // Crust that is all metasediment is oceanic lithosphere.
        let pure = Crust {
            thickness: 5000.0,
            density: METASEDIMENT_DENSITY,
            layers: Layers::uniform(1.0),
            metasediment: 1.0,
            ..new_oceanic_crust(0.0)
        };
        assert!(pure.is_oceanic());
    }

    #[test]
    fn only_continental_lithosphere_keeps_the_orogeny_mark() {
        let belt = Crust {
            carbon: CrustCarbon::NONE,
            thickness: 35_000.0,
            density: CONTINENTAL_DENSITY,
            birth: -1000.0,
            floor_birth: NO_SEA_FLOOR,
            sediment: 0.0,
            layers: Layers::uniform(1.0),
            moho_temperature: f64::NAN,
            metasediment: 0.0,
            orogeny: 200.0,
            orogenic: 1.0,
            rifted: 0.0,
            reheated: NO_REHEATING,
            cohort: Cohort::NONE,
        };
        let mut mixed = belt;
        mixed.mix_orogeny(400.0, 0.3, 0.0);
        assert_eq!(mixed.orogeny, 400.0);
        assert_eq!(mixed.orogenic, 0.3);
        // A metamorphosed wedge on oceanic basement is felsic and buoyant as a whole, but its
        // lithosphere is oceanic: it does not carry the mark of a belt mixed into it.
        let mut wedge = new_oceanic_crust(-100.0);
        wedge.add_crust(15_000.0, METASEDIMENT_DENSITY, (1.0, 1.0), 75_000.0);
        assert!(wedge.is_continental_origin_column() && wedge.is_oceanic());
        wedge.mix_orogeny(400.0, 0.3, 0.0);
        assert_eq!(wedge.orogeny, NO_OROGENY);
        assert_eq!(wedge.orogenic, 0.0);
    }

    #[test]
    fn sediment_wedges_on_stretched_margins_resist_subduction() {
        let margin = Crust {
            carbon: CrustCarbon::NONE,
            thickness: 11_000.0,
            density: CONTINENTAL_DENSITY,
            birth: -1000.0,
            floor_birth: NO_SEA_FLOOR,
            sediment: 0.0,
            layers: Layers::uniform(1.0),
            moho_temperature: f64::NAN,
            metasediment: 0.0,
            orogeny: NO_OROGENY,
            orogenic: 0.0,
            rifted: 0.0,
            reheated: NO_REHEATING,
            cohort: Cohort::NONE,
        };
        assert!(!margin.resists_subduction() && !margin.is_continental_origin());
        let wedged = Crust {
            sediment: 8000.0,
            ..margin
        };
        assert!(wedged.resists_subduction());
        // Its crust stays what it is: not of continental origin.
        assert!(!wedged.is_continental_origin());
        // Thick fill on oceanic crust still subducts.
        let ocean = Crust {
            sediment: 8000.0,
            ..new_oceanic_crust(-100.0)
        };
        assert!(!ocean.resists_subduction());
    }
}
