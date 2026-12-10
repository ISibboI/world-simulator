//! How the plates respond to the mantle temperature (#208 phase 3 step 2, #271).
//!
//! The present-day plate dynamics is calibrated at the reference mantle
//! ([`REFERENCE_MANTLE_TEMPERATURE`], 1350 °C): slab pull and its neutral-buoyancy age, the
//! slab's sinking speed, the basal drag, the strength of the lithosphere, the arc crust per
//! subducted sample. A mantle of another potential temperature `T_p` changes them by factors and
//! differences relative to the reference, each exactly neutral there (see
//! `notes/issue-208/step2/plan.md`):
//!
//! - **Asthenosphere viscosity** ([`Coupling::viscosity`]): `exp(E/R (1/T_p − 1/T_ref))`, wet
//!   olivine (Hirth & Kohlstedt 2003). It scales the basal drag and the mantle's share of the
//!   slab resistance: the classical direction (hotter, faster plates).
//! - **The lid** ([`Coupling::lid`]): the lithosphere is the deeper of a fixed isotherm in the
//!   half-space solution (thinner in a hotter mantle) and the dehydrated residue of melting,
//!   which is ~2 orders of magnitude stiffer than wet mantle (Hirth & Kohlstedt 1996) and reaches
//!   as deep as melting starts (deeper in a hotter mantle; Korenaga 2003, 2006). Its thickness
//!   relative to the reference scales the strength and, cubed, the bending resistance at
//!   trenches (Conrad & Hager 1999): Korenaga's direction (hotter, stiffer, slower plates).
//! - **The slab's column** ([`Coupling::slab_column`], #271): the trench sample's own crust
//!   against the hot asthenosphere, the depletion buoyancy of the hot mantle's extra residue,
//!   the eclogite that the crust turns into at depth ([`Coupling::unreacted_length`], the
//!   transition of #228 with its kinetics), and the thermal contraction `ρ α ΔT`.
//! - **The subduct-or-resist decision** ([`SubductionCriterion`]): Cloos (1993)'s threshold is
//!   the thermal contraction of the fully cooled plate; it grows with `ρ α ΔT`, and the crust is
//!   judged against the hotter, lighter asthenosphere.
//! - **Arc throughput** ([`Coupling::arc_melt`]): the wedge's melt productivity `∝ T_p − T_sol`.

use super::crust::{
    Crust, OCEANIC_THICKNESS, SUBDUCTION_RESISTANCE_BUOYANCY, new_normal_ridge_crust,
};
use super::eclogite::{EclogiteParams, REFERENCE_MANTLE_TEMPERATURE};
use crate::isostasy::{MANTLE_DENSITY, OCEANIC_DENSITY};
use crate::math;

/// Gas constant (J/(mol K)).
const GAS_CONSTANT: f64 = 8.314;

/// 0 °C in K.
const ZERO_CELSIUS: f64 = 273.15;

/// Gravitational acceleration (m/s²).
const GRAVITY: f64 = 9.81;

/// Mean surface temperature (°C) of the conductive lithosphere.
const SURFACE_TEMPERATURE: f64 = 10.0;

/// Thermal diffusivity of the lithosphere (m²/s).
const THERMAL_DIFFUSIVITY: f64 = 1e-6;

const SECONDS_PER_MYR: f64 = 1e6 * 365.25 * 24.0 * 3600.0;

/// Activation energy (J/mol) of the asthenosphere's viscosity: wet olivine, ~300 kJ/mol
/// (Hirth & Kohlstedt 2003, *mem.*; the eclogite step's `creep_activation`).
const ASTHENOSPHERE_ACTIVATION: f64 = 300e3;

/// Dry solidus of peridotite at the surface (°C; Hirschmann 2000, *mem.*), as in the ridge
/// degassing ([`super::thermal`]): melting starts at a depth ∝ `T_p − T_sol`.
const SURFACE_SOLIDUS: f64 = 1120.0;

/// Depth (m) where the reference mantle starts to melt dry, ~2 GPa (Hirschmann 2000, *mem.*):
/// the base of its dehydrated residue (Hirth & Kohlstedt 1996: ~60–70 km under ridges;
/// Korenaga 2006: ~60 km today, about twice as deep in the Archean, *mem.*).
const REFERENCE_DRY_DEPTH: f64 = 62e3;

/// Isotherm (°C) that bounds the thermal lithosphere: ~0.9 of the reference mantle's
/// temperature contrast, the base of the conductive lid in the plate model.
const LID_ISOTHERM: f64 = 1200.0;

/// Thermal age (Myr) at which the lithosphere reaches its full (plate-model) thickness, as
/// `weak_zones::FULL_STRENGTH_AGE`.
const FULL_THICKNESS_AGE: f64 = 100.0;

/// Depletion buoyancy of melting residue: `Δρ/ρ ≈ β F` for a melt fraction `F`; at F = 0.2
/// the residue is 0.4–1.1% lighter (Schutt & Lesher 2006), β = 0.02–0.06; 0.04 in the middle
/// (Jordan 1979; Oxburgh & Parmentier 1977). Integrated over the residue column it is `β`
/// times the mass of the melt extracted.
const DEPLETION_BUOYANCY: f64 = 0.04;

/// Density (kg/m³) of olivine cumulate (as `crust::OLIVINE_DENSITY`): it stays olivine where
/// basalt turns into eclogite.
const OLIVINE_DENSITY: f64 = 3300.0;

/// Temperature (°C) of the subducted crust where it passes the eclogite transition at the
/// reference mantle: the slab top at 50–100 km is ~600–900 °C (Syracuse et al. 2010, *mem.*),
/// and the eclogite step's reference temperature (800 °C) is where its reaction time holds. It
/// warms with the mantle wedge, one to one.
const SLAB_CRUST_TEMPERATURE: f64 = 800.0;

/// Vertical speed (m/Myr) of the subducted crust: ~5 cm/yr of convergence at a dip of ~37°.
/// Unreacted basalt is carried this far deeper per reaction time (metastable crust in cold
/// slabs; Kirby et al. 1996; Hacker 1996).
const SLAB_DESCENT_RATE: f64 = 30e3;

/// Water-saturated solidus of the mantle wedge (°C): flux melting above the slab starts at
/// ~1000 °C at 1–3 GPa (Grove, Chatterjee, Parman & Médard 2006, *mem.*); the wedge's core is
/// near the mantle's potential temperature, so its melt productivity grows ∝ `T_p − T_wet`.
const WET_SOLIDUS: f64 = 1000.0;

/// Switches of the coupling (prefix `lithosphere.` in `--set`): all on by default; each can be
/// turned off for ablations.
#[derive(Clone, Debug)]
pub struct LithosphereParams {
    /// The asthenosphere's viscosity scales the basal drag and the slab's sinking resistance.
    pub viscosity: bool,
    /// The slab's buoyancy from the trench sample's column with eclogite, and the
    /// subduct-or-resist decision on the absolute column (#271). Off: phase 3's fixed crust
    /// term and the classification relative to normal ridge crust.
    pub column: bool,
    /// The lid's thickness (temperature and dehydration) scales the strength and the bending.
    pub lid: bool,
    /// The arc crust per subducted sample follows the wedge's melt productivity.
    pub arc_melt: bool,
    /// Exponent of the lid's thickness in the bending resistance: 3 at a fixed bending radius
    /// (Conrad & Hager 1999; Korenaga 2003); 1 if the radius scales with the thickness
    /// (Buffett 2006; Ribe 2010). A sensitivity parameter, not a calibration.
    pub bending_exponent: f64,
    /// Share of the slab resistance at the reference that is the bending of the plate into the
    /// trench, the rest being the mantle's viscous resistance to the sinking slab: bending can
    /// dissipate a large part of a slab's energy, ~40% in Conrad & Hager (1999)'s preferred
    /// models (*mem.*; less in Buffett 2006, more in Korenaga 2003's parameterisation, where
    /// the plates' speed is set by bending). A sensitivity parameter, not a calibration.
    pub bending_share: f64,
    /// Whether the basal drag follows the asthenosphere's viscosity (with
    /// [`LithosphereParams::viscosity`]); off, only the slab's sinking does. For the
    /// sensitivity of the result to the drag, which dominates it (see the results).
    pub drag_viscosity: bool,
}

impl Default for LithosphereParams {
    fn default() -> Self {
        Self {
            viscosity: true,
            column: true,
            lid: true,
            arc_melt: true,
            bending_exponent: 3.0,
            bending_share: 0.4,
            drag_viscosity: true,
        }
    }
}

impl LithosphereParams {
    /// Sets the switch `name` (without the `lithosphere.` prefix; off for 0).
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        let on = value != 0.0;
        match name {
            "viscosity" => self.viscosity = on,
            "column" => self.column = on,
            "lid" => self.lid = on,
            "arc_melt" => self.arc_melt = on,
            "bending_exponent" => self.bending_exponent = value,
            "bending_share" => self.bending_share = value.clamp(0.0, 1.0),
            "drag_viscosity" => self.drag_viscosity = on,
            _ => anyhow::bail!("unknown lithosphere parameter {name}"),
        }
        Ok(())
    }
}

/// `x` with `erf(x) = y` for `0 ≤ y < 1` (bisection on [`math::erfc`]; deterministic).
fn inverse_erf(y: f64) -> f64 {
    let target = 1.0 - y.clamp(0.0, 1.0 - 1e-12);
    let (mut low, mut high) = (0.0f64, 6.0f64);
    for _ in 0..60 {
        let mid = 0.5 * (low + high);
        if math::erfc(mid) > target {
            low = mid;
        } else {
            high = mid;
        }
    }
    0.5 * (low + high)
}

/// `exp(E/R (1/T − 1/T_ref))` for the temperatures `temperature` and `reference` (°C).
fn arrhenius(activation: f64, temperature: f64, reference: f64) -> f64 {
    let t = temperature + ZERO_CELSIUS;
    let r = reference + ZERO_CELSIUS;
    math::exp((activation / GAS_CONSTANT * (1.0 / t - 1.0 / r)).min(200.0))
}

/// The lid's thickness over a mantle: the factor of the isotherm's depth (`erf⁻¹`) and the
/// dehydrated depth (m).
#[derive(Clone, Copy, Debug, PartialEq)]
struct LidShape {
    isotherm: f64,
    dry: f64,
}

impl LidShape {
    fn of(mantle_temperature: f64) -> Self {
        let contrast = (mantle_temperature - SURFACE_TEMPERATURE).max(1.0);
        let fraction = ((LID_ISOTHERM - SURFACE_TEMPERATURE) / contrast).min(0.999);
        Self {
            isotherm: inverse_erf(fraction),
            dry: REFERENCE_DRY_DEPTH * (mantle_temperature - SURFACE_SOLIDUS).max(0.0)
                / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_SOLIDUS),
        }
    }

    /// Thickness (m) of the thermal lid (the isotherm's depth) at the thermal age `age` (Myr).
    fn thermal(&self, age: f64) -> f64 {
        let age = age.clamp(0.0, FULL_THICKNESS_AGE) * SECONDS_PER_MYR;
        2.0 * (THERMAL_DIFFUSIVITY * age).sqrt() * self.isotherm
    }

    /// Thickness (m) of the stiff lid for bending: the thermal lid or the dehydrated residue,
    /// whichever is deeper (Korenaga 2003).
    fn bending(&self, age: f64) -> f64 {
        self.thermal(age).max(self.dry)
    }
}

/// The lithosphere's thickness relative to that over the reference mantle (see [`Coupling::lid`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lid {
    shape: LidShape,
    reference: LidShape,
    enabled: bool,
}

impl Lid {
    /// No change (the reference mantle, or the coupling off).
    pub const REFERENCE: Self = Self {
        shape: LidShape {
            isotherm: 1.0,
            dry: 0.0,
        },
        reference: LidShape {
            isotherm: 1.0,
            dry: 0.0,
        },
        enabled: false,
    };

    fn new(mantle_temperature: f64, enabled: bool) -> Self {
        if !enabled || mantle_temperature == REFERENCE_MANTLE_TEMPERATURE {
            return Self::REFERENCE;
        }
        Self {
            shape: LidShape::of(mantle_temperature),
            reference: LidShape::of(REFERENCE_MANTLE_TEMPERATURE),
            enabled: true,
        }
    }

    /// Thickness of the thermal lid relative to that over the reference mantle (the depth of
    /// [`LID_ISOTHERM`] in the half-space solution, independent of the age): the factor on the
    /// lithosphere's strength, which its cold top carries; exactly 1 at the reference.
    pub fn strength_factor(&self) -> f64 {
        if !self.enabled {
            return 1.0;
        }
        self.shape.isotherm / self.reference.isotherm
    }

    /// Thickness of the stiff lid of thermal age `age` (Myr) for bending, relative to that over
    /// the reference mantle: `max(h_th, h_dry) / max(h_th,ref, h_dry,ref)`; exactly 1 at the
    /// reference. The dehydrated residue is ~2 orders of magnitude more viscous than wet mantle
    /// at the same temperature (Hirth & Kohlstedt 1996): it resists viscous bending (Korenaga
    /// 2003, 2006), but not the plastic yield of the cold top that sets the strength.
    pub fn bending_factor(&self, age: f64) -> f64 {
        if !self.enabled {
            return 1.0;
        }
        self.shape.bending(age) / self.reference.bending(age).max(1.0)
    }
}

/// The subduct-or-resist decision of a crust sample (see [`Crust::resists_subduction`], #271).
///
/// Cloos (1993)'s criterion, [`SUBDUCTION_RESISTANCE_BUOYANCY`] (2000 m dry at today's mantle,
/// ~17 km plateaus; the fully cooled GDH1 plate contracts by 2103 m dry), is about crust that
/// stands out above the plate it rides on: a plateau or arc decouples from its slab and is
/// accreted when its extra buoyancy over the shallow slab exceeds what the slab can pull. The
/// subduction of normal sea floor of any mantle temperature is decided by the slab's force
/// balance instead ([`Coupling::slab_column`], `Simulation::trench_slab_buoyancy`): crust
/// resists where its column's buoyancy (crust and the extra residue of a hot mantle's melt)
/// exceeds that of the normal ridge crust of the step's mantle by today's margin (2000 m less
/// normal crust's 848 m), scaled with the pull of a full slab of normal crust relative to
/// today's. Felsic-dominated (continental) crust does not turn into dense eclogite and stays
/// buoyant at depth (it rides on no "normal" plate of its own): it resists by Cloos's criterion
/// on its absolute column, the fully cooled plate's contraction, 2000 m × the thermal
/// contraction ([`SubductionCriterion::felsic_threshold`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SubductionCriterion {
    /// Judge the column relative to normal ridge crust of its time (phase 3's
    /// [`Crust::relative_buoyancy`]; the coupling off).
    pub relative: bool,
    /// Count the extra residue's depletion buoyancy ([`depletion_buoyancy`]).
    pub residue: bool,
    /// Threshold (dry m) for mafic crust.
    pub threshold: f64,
    /// Threshold (dry m) for felsic-dominated crust (felsic mass fraction above one half).
    pub felsic_threshold: f64,
}

impl SubductionCriterion {
    /// Today's criterion (at the reference mantle; no crust has extra melt there).
    pub const REFERENCE: Self = Self {
        relative: false,
        residue: false,
        threshold: SUBDUCTION_RESISTANCE_BUOYANCY,
        felsic_threshold: SUBDUCTION_RESISTANCE_BUOYANCY,
    };

    /// The threshold for the crystalline column `crust` (its felsic fraction decides).
    pub fn threshold_for(&self, crust: &Crust) -> f64 {
        if crust.felsic > 0.5 {
            self.felsic_threshold
        } else {
            self.threshold
        }
    }

    /// The buoyancy (dry m, at the reference mantle density) that the criterion judges for the
    /// crystalline column `crust`.
    pub fn buoyancy(&self, crust: &Crust) -> f64 {
        if self.relative {
            crust.relative_buoyancy()
        } else if self.residue {
            crust.crustal_buoyancy() + depletion_buoyancy(crust) / MANTLE_DENSITY
        } else {
            crust.crustal_buoyancy()
        }
    }
}

/// The slab terms of a trench in units of the thermal pull per area of a 100 Myr slab at the
/// reference (see [`Coupling::slab_column`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlabColumn {
    /// Buoyancy of the unreacted (shallow) column: crust and extra residue.
    pub shallow: f64,
    /// Pull of the eclogitised (deep) column beyond the reference crust's.
    pub deep: f64,
}

/// The slab's parameters that the coupling needs (from [`super::TectonicParams`]).
#[derive(Clone, Copy, Debug)]
pub struct SlabShape {
    /// `θ(a_n)`: the reference crust's buoyancy in units of the thermal pull of a slab of
    /// the reference age.
    pub theta_neutral: f64,
    /// Share of the full slab length that is shallow (unreacted) at the reference.
    pub shallow_share: f64,
}

/// The coupling of the plates to the mantle at its current temperature, computed once per step
/// (see the module documentation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Coupling {
    /// Mantle potential temperature (°C).
    pub mantle_temperature: f64,
    /// Asthenosphere viscosity relative to the reference (1 with the switch off).
    pub viscosity: f64,
    /// The basal drag's factor: the viscosity, or 1 with `drag_viscosity` off.
    pub drag: f64,
    /// Thermal contraction of the lithosphere relative to the reference, `α ΔT` (1 with the
    /// column off): slab pull, ridge push and the slabs' mass for the mantle flow.
    pub thermal: f64,
    /// Length of the shallow slab whose crust has not yet turned into eclogite, relative to the
    /// reference (`self_sustaining_slab_length` there).
    pub unreacted_length: f64,
    /// The lid's thickness (see [`Lid`]).
    pub lid: Lid,
    /// Exponent of the lid's thickness in the bending resistance.
    pub bending_exponent: f64,
    /// Share of the slab resistance that is bending (see [`LithosphereParams::bending_share`]).
    pub bending_share: f64,
    /// Arc crust per subducted sample relative to the reference.
    pub arc_melt: f64,
    /// The subduct-or-resist decision.
    pub criterion: SubductionCriterion,
    /// Cloos's threshold applied to the absolute column and the fully cooled plate (2000 m ×
    /// the thermal contraction): the decision that would flip all normal sea floor at once
    /// (for the diagnostics).
    pub absolute_threshold: f64,
    /// Whether the slab's buoyancy follows the trench's column.
    pub column: bool,
    /// The deep column of the slab (kg/m², see [`Coupling::slab_column`]).
    deep: f64,
}

impl Coupling {
    /// The coupling at the mantle potential temperature `mantle_temperature` (°C).
    pub fn new(
        mantle_temperature: f64,
        params: &LithosphereParams,
        eclogite: &EclogiteParams,
        slab: SlabShape,
    ) -> Self {
        let reference = mantle_temperature == REFERENCE_MANTLE_TEMPERATURE;
        let viscosity = if params.viscosity && !reference {
            arrhenius(
                ASTHENOSPHERE_ACTIVATION,
                mantle_temperature,
                REFERENCE_MANTLE_TEMPERATURE,
            )
        } else {
            1.0
        };
        let arc_melt = if params.arc_melt && !reference {
            ((mantle_temperature - WET_SOLIDUS) / (REFERENCE_MANTLE_TEMPERATURE - WET_SOLIDUS))
                .max(0.0)
        } else {
            1.0
        };
        let mut coupling = Self {
            mantle_temperature,
            viscosity,
            drag: if params.drag_viscosity {
                viscosity
            } else {
                1.0
            },
            thermal: 1.0,
            unreacted_length: 1.0,
            lid: Lid::new(mantle_temperature, params.lid),
            bending_exponent: params.bending_exponent,
            bending_share: params.bending_share,
            arc_melt,
            criterion: SubductionCriterion::REFERENCE,
            absolute_threshold: SUBDUCTION_RESISTANCE_BUOYANCY,
            column: params.column,
            deep: 0.0,
        };
        if !params.column {
            coupling.criterion.relative = true;
            return coupling;
        }
        if reference {
            return coupling;
        }
        coupling.thermal = (mantle_temperature - SURFACE_TEMPERATURE).max(0.0)
            / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_TEMPERATURE);
        coupling.unreacted_length = eclogite_depth(eclogite, mantle_temperature)
            / eclogite_depth(eclogite, REFERENCE_MANTLE_TEMPERATURE);
        let excess = mantle_temperature - REFERENCE_MANTLE_TEMPERATURE;
        let normal = new_normal_ridge_crust(0.0, excess);
        let unit = unit(slab.theta_neutral);
        let shallow = column_shallow(&normal) / unit;
        coupling.deep = column_deep(&normal, eclogite);
        // Pull of a full slab of normal crust at the reference age, relative to today's.
        let unreacted = (slab.shallow_share * coupling.unreacted_length).min(1.0);
        let pull =
            coupling.thermal - shallow * unreacted + coupling.deep / unit * (1.0 - unreacted);
        let reference_pull = 1.0 - slab.theta_neutral * slab.shallow_share;
        let criterion = SubductionCriterion {
            relative: false,
            residue: true,
            threshold: 0.0,
            felsic_threshold: SUBDUCTION_RESISTANCE_BUOYANCY * coupling.thermal,
        };
        let normal_buoyancy = criterion.buoyancy(&normal);
        let reference_buoyancy = new_oceanic_reference().crustal_buoyancy();
        coupling.criterion = SubductionCriterion {
            threshold: normal_buoyancy
                + (SUBDUCTION_RESISTANCE_BUOYANCY - reference_buoyancy) * pull / reference_pull,
            ..criterion
        };
        coupling.absolute_threshold = SUBDUCTION_RESISTANCE_BUOYANCY * coupling.thermal;
        coupling
    }

    /// Slab resistance relative to the reference for a slab of age `slab_age` (Myr): the
    /// mantle's share (`1 −` [`Coupling::bending_share`]) × the viscosity, the bending × the stiff lid's
    /// thickness to the [`Coupling::bending_exponent`] (3: bending ∝ η h³ at a fixed bending
    /// radius, Conrad & Hager 1999; 1 if the radius scales with the thickness, Buffett 2006).
    pub fn slab_resistance(&self, slab_age: f64) -> f64 {
        if self.viscosity == 1.0 && !self.lid.enabled {
            return 1.0;
        }
        (1.0 - self.bending_share) * self.viscosity
            + self.bending_share
                * math::powf(self.lid.bending_factor(slab_age), self.bending_exponent)
    }

    /// The slab terms of a trench whose arriving crust sample is `crust`, in units of the
    /// thermal pull per area of a slab of the reference age ([`Coupling::unit`]):
    ///
    /// - shallow, from the arriving sample: its unreacted crust's deficit against the mantle,
    ///   `h (ρ₀ − ρ_c)` (compositional, at a common temperature: the thermal contraction is
    ///   all in [`Coupling::thermal`]), and the extra residue's depletion buoyancy
    ///   ([`depletion_buoyancy`]);
    /// - deep, from the normal ridge crust of the step's mantle (the deep slab is what
    ///   subducted over the last ~10 Myr, not the arriving sample): its mafic crust as eclogite
    ///   (the eclogite step's density for basalt, mixed by the crust's density towards
    ///   [`OLIVINE_DENSITY`] for olivine cumulates) less the extra residue, minus the reference
    ///   crust's eclogite pull (in the calibrated slab pull).
    ///
    /// The reference crust at today's mantle gives `(θ(a_n), 0)`, with `theta_neutral` =
    /// `θ(a_n)` (see [`SlabShape`]).
    pub fn slab_column(&self, crust: &Crust, theta_neutral: f64) -> SlabColumn {
        let unit = unit(theta_neutral);
        SlabColumn {
            shallow: column_shallow(crust) / unit,
            deep: self.deep / unit,
        }
    }
}

/// The unit of [`SlabColumn`] (kg/m²): `U = D₀ / θ(a_n)`, the thermal pull per area of a slab
/// of the reference age, from the reference crust's deficit `D₀` (7 km × (3300 − 2900) kg/m³;
/// the half-space contraction `ρ α ΔT · 2√(κ t/π)` of 100 Myr lithosphere is 8.5 × 10⁶ kg/m²,
/// close to its 8.85).
fn unit(theta_neutral: f64) -> f64 {
    OCEANIC_THICKNESS * (MANTLE_DENSITY - OCEANIC_DENSITY) / theta_neutral.max(1e-9)
}

/// A reference ridge crust sample (7 km of 2900 kg/m³).
fn new_oceanic_reference() -> Crust {
    new_normal_ridge_crust(0.0, 0.0)
}

/// Buoyancy (kg/m²) of the unreacted column of `crust` (see [`Coupling::slab_column`]).
fn column_shallow(crust: &Crust) -> f64 {
    crust.thickness.max(0.0) * (MANTLE_DENSITY - crust.density) + depletion_buoyancy(crust)
}

/// Pull (kg/m²) of the eclogitised column of `crust` beyond the reference crust's (see
/// [`Coupling::slab_column`]); felsic crust at its own density.
fn column_deep(crust: &Crust, eclogite: &EclogiteParams) -> f64 {
    let h = crust.thickness.max(0.0);
    let felsic = crust.felsic.clamp(0.0, 1.0);
    // Olivine share of the mafic crust by its density (2900 basalt, 3300 olivine).
    let olivine =
        ((crust.density - OCEANIC_DENSITY) / (OLIVINE_DENSITY - OCEANIC_DENSITY)).clamp(0.0, 1.0);
    let eclogite_density =
        eclogite.eclogite_density + olivine * (OLIVINE_DENSITY - eclogite.eclogite_density);
    let deep = h * (1.0 - felsic) * (eclogite_density - MANTLE_DENSITY)
        + h * felsic * (crust.density - MANTLE_DENSITY)
        - depletion_buoyancy(crust);
    deep - OCEANIC_THICKNESS * (eclogite.eclogite_density - MANTLE_DENSITY)
}

/// Extra depletion buoyancy (kg/m²) of the residue of the hot mantle's extra melt in `crust`:
/// [`DEPLETION_BUOYANCY`] × [`Crust::excess_melt_mass`].
pub fn depletion_buoyancy(crust: &Crust) -> f64 {
    DEPLETION_BUOYANCY * crust.excess_melt_mass().max(0.0)
}

/// Depth (m) at which the subducted crust has turned into eclogite over a mantle of potential
/// temperature `mantle_temperature` (°C): the transition pressure of #228's rule
/// ([`EclogiteParams::transition_pressure_at`]) at the slab crust's temperature
/// ([`SLAB_CRUST_TEMPERATURE`], warmed with the wedge), under the mantle wedge, plus the
/// reaction's kinetic delay `w τ(T)` ([`SLAB_DESCENT_RATE`], the reaction time of #228), the
/// integral of the unreacted fraction `exp(−t/τ)` below the transition. A fixed `w` (not the
/// local convergence) keeps the reference exact; in hot slabs the delay vanishes anyway.
pub fn eclogite_depth(params: &EclogiteParams, mantle_temperature: f64) -> f64 {
    let temperature = SLAB_CRUST_TEMPERATURE + (mantle_temperature - REFERENCE_MANTLE_TEMPERATURE);
    let transition = params.transition_pressure_at(temperature) / (GRAVITY * MANTLE_DENSITY);
    let reaction = params.reaction_time
        * arrhenius(
            params.reaction_activation,
            temperature,
            params.reference_temperature,
        );
    transition + SLAB_DESCENT_RATE * reaction
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tectonics::crust::new_oceanic_crust;

    fn slab() -> SlabShape {
        SlabShape {
            theta_neutral: (0.1f64).sqrt(),
            shallow_share: 0.25,
        }
    }

    fn at(mantle_temperature: f64) -> Coupling {
        Coupling::new(
            mantle_temperature,
            &LithosphereParams::default(),
            &EclogiteParams::default(),
            slab(),
        )
    }

    #[test]
    fn the_reference_changes_nothing() {
        let reference = at(REFERENCE_MANTLE_TEMPERATURE);
        assert_eq!(reference.viscosity, 1.0);
        assert_eq!(reference.thermal, 1.0);
        assert_eq!(reference.unreacted_length, 1.0);
        assert_eq!(reference.arc_melt, 1.0);
        assert_eq!(reference.slab_resistance(20.0), 1.0);
        assert_eq!(reference.lid.strength_factor(), 1.0);
        assert_eq!(reference.criterion, SubductionCriterion::REFERENCE);
        let column = reference.slab_column(&new_oceanic_crust(0.0), (0.1f64).sqrt());
        assert!(
            (column.shallow - (0.1f64).sqrt()).abs() < 1e-12,
            "{column:?}"
        );
        assert_eq!(column.deep, 0.0);
    }

    #[test]
    fn inverse_erf_inverts() {
        for y in [0.1, 0.5, 0.888, 0.99] {
            let x = inverse_erf(y);
            assert!((1.0 - math::erfc(x) - y).abs() < 1e-12, "{y} {x}");
        }
    }

    #[test]
    fn a_hotter_mantle_is_less_viscous_and_contracts_more() {
        let hot = at(1550.0);
        assert!((hot.viscosity - 0.087).abs() < 0.005, "{}", hot.viscosity);
        assert!((hot.thermal - 1540.0 / 1340.0).abs() < 1e-12);
        assert!((hot.arc_melt - 550.0 / 350.0).abs() < 1e-9);
        assert!(at(1450.0).viscosity > hot.viscosity);
    }

    #[test]
    fn normal_crust_subducts_by_the_force_balance_and_plateaus_resist() {
        for temperature in [1450.0, 1550.0, 1650.0] {
            let coupling = at(temperature);
            let excess = temperature - REFERENCE_MANTLE_TEMPERATURE;
            let normal = new_normal_ridge_crust(0.0, excess);
            assert!(
                !normal.resists_subduction(coupling.criterion),
                "{temperature}"
            );
            // Continental crust and a thinned margin resist.
            let margin = Crust {
                felsic: 1.0,
                density: 2800.0,
                thickness: 22e3,
                excess_melt: 0.0,
                ..normal
            };
            assert!(
                margin.resists_subduction(coupling.criterion),
                "{temperature}"
            );
            // 15 km of plateau or arc crust on top resists.
            let mut plateau = normal;
            plateau.add_crust(15_000.0, 2950.0, (0.0, 0.0), 100_000.0);
            assert!(
                plateau.resists_subduction(coupling.criterion),
                "{temperature}"
            );
        }
        // The absolute criterion would let normal crust jam near 1550 °C (with the residue).
        let hot = at(1550.0);
        let normal = new_normal_ridge_crust(0.0, 200.0);
        let buoyancy = hot.criterion.buoyancy(&normal);
        assert!(buoyancy > 0.9 * hot.absolute_threshold, "{buoyancy}");
    }

    #[test]
    fn hot_slabs_eclogitise_shallower() {
        let params = EclogiteParams::default();
        let reference = eclogite_depth(&params, 1350.0);
        assert!((60e3..80e3).contains(&reference), "{reference}");
        let hot = at(1550.0);
        assert!(
            (0.55..0.75).contains(&hot.unreacted_length),
            "{}",
            hot.unreacted_length
        );
    }

    #[test]
    fn the_hot_lid_is_thinner_but_stiffer_in_bending_when_young() {
        let hot = at(1550.0);
        let strength = hot.lid.strength_factor();
        assert!((0.7..0.8).contains(&strength), "{strength}");
        assert!(hot.lid.bending_factor(10.0) > 1.6);
        assert!(hot.lid.bending_factor(100.0) < 1.0);
        // Young slabs resist more, old ones less.
        assert!(hot.slab_resistance(20.0) > 2.0);
        assert!(hot.slab_resistance(100.0) < 0.5);
    }

    #[test]
    fn hot_crust_is_buoyant_shallow_and_normal_deep_slabs_pull() {
        let hot = at(1550.0);
        let column = hot.slab_column(&new_normal_ridge_crust(0.0, 200.0), (0.1f64).sqrt());
        // ~3× the reference crust's shallow buoyancy (crust and residue).
        assert!((0.95..1.2).contains(&column.shallow), "{column:?}");
        assert!(column.deep.abs() < 0.1, "{column:?}");
        // Felsic crust arriving is more buoyant still.
        let felsic = Crust {
            felsic: 1.0,
            density: 2800.0,
            thickness: 35e3,
            ..new_oceanic_crust(0.0)
        };
        assert!(hot.slab_column(&felsic, (0.1f64).sqrt()).shallow > 1.5);
    }
}
