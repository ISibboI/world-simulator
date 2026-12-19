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
    Crust, Isostasy, OCEANIC_THICKNESS, RidgeMelt, SUBDUCTION_RESISTANCE_BUOYANCY, SURFACE_SOLIDUS,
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

/// Depth (m) where the reference mantle starts to melt dry, ~2 GPa (Hirschmann 2000, *mem.*):
/// the base of its dehydrated residue (Hirth & Kohlstedt 1996: ~60–70 km under ridges;
/// Korenaga 2006: ~60 km today, about twice as deep in the Archean, *mem.*).
const REFERENCE_DRY_DEPTH: f64 = 62e3;

/// Depth (m) of the wet (water-undersaturated) solidus below the dry one: upwelling mantle with
/// ~100–200 ppm water starts to melt and dehydrate this much deeper (Hirth & Kohlstedt 1996:
/// ~115 km against 60–70 km under ridges today; Korenaga 2003; Korenaga 2006, Fig. 4: "wet
/// solidus is placed 50 km below dry solidus"). The base of the wet-to-dry transition, which
/// Korenaga's plate thickness follows in a hotter mantle.
const WET_SOLIDUS_OFFSET: f64 = 50e3;

/// Thickness (m) at which small-scale convection caps the thermal plate at subduction today
/// (Parsons & McKenzie 1978; Korenaga & Jordan 2002, 2003; Korenaga 2006 takes 100 km for the
/// present-day plate; plate models 95–125 km: Stein & Stein 1992, Parsons & Sclater 1977).
const BENDING_THICKNESS_CAP: f64 = 100e3;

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

/// Adiabatic gradient (K/m) of the upper mantle below the plates, for the temperature of the
/// derived basal drag's column (0.3–0.5 K/km; Turcotte & Schubert 2014; Katsura et al. 2010).
const ADIABAT: f64 = 0.4e-3;

/// Base (m) of the column whose shear sets the derived basal drag: the top of the transition
/// zone. Deeper layers add little (the pressure term stiffens them; 300–660 km give the factor
/// at 1550 °C within ±3%).
const DRAG_COLUMN_BASE: f64 = 410e3;

/// Depth step (m) of the derived drag's integral (midpoint rule).
const DRAG_COLUMN_STEP: f64 = 2e3;

/// Age (Myr) at which the present-day area–age distribution of the sea floor reaches zero:
/// area ∝ `1 − t/180 Myr` (Parsons 1982; Sclater, Jaupart & Galson 1980), mean 60 Myr.
const DRAG_OLDEST_AGE: f64 = 180.0;

/// Ages over which the derived drag is averaged (midpoints of equal age bins).
const DRAG_AGE_BINS: usize = 18;

/// Density (kg/m³) of the upper mantle for the pressure in the drag's column.
const DRAG_COLUMN_DENSITY: f64 = 3300.0;

/// Water-saturated solidus of the mantle wedge (°C): flux melting above the slab starts at
/// ~1000 °C at 1–3 GPa (Grove, Chatterjee, Parman & Médard 2006, *mem.*); the wedge's core is
/// near the mantle's potential temperature, so its melt productivity grows ∝ `T_p − T_wet`.
const WET_SOLIDUS: f64 = 1000.0;

/// Switches of the coupling (prefix `lithosphere.` in `--set`): on by default except
/// [`LithosphereParams::drag_viscosity`], [`LithosphereParams::lid_continents`] and the
/// sensitivity switches (Sebastian's decision on #275, 2026-12-12); each can be toggled for
/// ablations.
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
    /// [`LithosphereParams::viscosity`]); off (the default), only the slab's sinking does and
    /// the drag keeps today's value at every mantle temperature. A bracket, not one of
    /// Korenaga's mechanisms as such: off stands in for a dry residue under the plates that
    /// offsets the asthenosphere's softening, on is the classical limit. The physical
    /// replacement, a basal drag from the dry residue and the asthenosphere, is #279.
    pub drag_viscosity: bool,
    /// The basal drag derived from the column under the plate (#279,
    /// `notes/issue-279/plan.md`): the inverse of the column's integrated fluidity,
    /// `c ∝ 1/∫ dz/η(T, P, water)`, relative to that over today's mantle (see [`column_drag`]).
    /// The cold top and the dehydrated residue of melting move with the plate; the shear sits in
    /// the hot, wet asthenosphere below, which follows Arrhenius with the mantle temperature and
    /// stiffens with pressure. Needs [`LithosphereParams::viscosity`];
    /// [`LithosphereParams::drag_viscosity`] overrides it.
    pub drag_derived: bool,
    /// Activation volume V* (m³/mol) of the asthenosphere's viscosity in the derived drag:
    /// poorly constrained for diffusion creep, ~4–6 cm³/mol (0–10), ~11 for wet dislocation
    /// creep (Hirth & Kohlstedt 2003, *mem.*). A sensitivity parameter.
    pub drag_activation_volume: f64,
    /// Activation energy E (J/mol) of the asthenosphere's viscosity in the derived drag only
    /// (the slab resistance keeps [`ASTHENOSPHERE_ACTIVATION`]): 300 kJ/mol as the model's
    /// asthenosphere (wet diffusion creep 335 ± 75, Hirth & Kohlstedt 2003, *mem.*); a
    /// linearised dislocation creep gives ~140 at a fixed strain rate and 480 at a fixed
    /// stress. The dominant lever of the derived drag; a sensitivity parameter.
    pub drag_activation: f64,
    /// Wet/dry fluidity ratio W of olivine at today's mantle water content (the derived drag):
    /// the MORB source is 500 ± 300 times less viscous than dry olivine, water lowers the
    /// viscosity ×140 at 300 MPa (Hirth & Kohlstedt 1996); "two orders of magnitude" (Korenaga
    /// 2006); less in Fei et al. (2013). 100; the drag hardly depends on it above ~10.
    pub drag_water_weakening: f64,
    /// Water content of the asthenosphere relative to today's MORB source (50–200 ppm), at
    /// every mantle temperature (the derived drag; its calibration stays today's mantle with
    /// today's water). 1: the model has no mantle water budget (#235); a drier early mantle
    /// (Korenaga 2008) would be < 1. A sensitivity parameter.
    pub asthenosphere_water: f64,
    /// With [`LithosphereParams::drag_derived`]: the plumes' flow under the plates is
    /// buoyancy-driven, so it is as much faster as the asthenosphere is weaker, and its traction
    /// on the plates (drag coefficient × flow speed) keeps today's value
    /// ([`Coupling::plume_speed`]). The slabs' return flow is not scaled: its speed follows the
    /// subduction rate by mass balance, and the slabs' weight already acts on the plates as slab
    /// pull. Off (the default): the plumes' flow keeps the speed of their flux. On, the plates
    /// ride the 10–16× faster plume flow almost unresisted in a hot mantle (23–28 cm/yr within
    /// 5 Myr at 1600 °C, then a runaway; `notes/issue-279/results.md`): the plumes' prescribed
    /// flux is a kinematic flow like the slabs', so its speed is not ∝ 1/η. A rejected variant,
    /// kept for the record.
    pub plume_traction: bool,
    /// A (#208 step 2, plan-abc): the bending resists the convergence at the trench,
    /// `(v_p − v_q)·n`, as a force pair on both plates (Conrad & Hager 1999; Korenaga 2003,
    /// 2006). Off: it resists the subducting plate's motion against the mantle, as the mantle's
    /// part of the slab resistance does.
    pub bending_convergence: bool,
    /// B: the bending follows the absolute thickness of the plate at the trench, cubed:
    /// `max(min(h_th, 100 km), z_wd)` against today's (see [`Coupling::bending_resistance`]). Off: the
    /// stiff lid relative to today's lid of the same age ([`Lid::bending_factor`]).
    pub bending_absolute: bool,
    /// With [`LithosphereParams::bending_absolute`]: the plate at the trench is only as thick as
    /// its thermal boundary layer has grown, at most the dry layer (`min(h_th, max(100 km,
    /// z_wd))`; Korenaga 2006 §2.5.3). A sensitivity switch.
    pub bending_thermal_limit: bool,
    /// C: factor on the bending part of the slab resistance at every mantle temperature, from
    /// the present-day calibration (plan-abc §C). 1: step 2's calibration.
    pub bending_scale: f64,
    /// C: factor on the mantle's dissipation, the basal drag (and the mantle flow's traction,
    /// the same coefficient) and the mantle's part of the slab resistance, from the present-day
    /// calibration (plan-abc §C). 1: step 2's calibration.
    pub mantle_scale: f64,
    /// Whether the lid's strength factor ([`Lid::strength_factor`]) also applies to continental
    /// lithosphere (cratons included). Off (the default): continental-origin lithosphere keeps
    /// today's strength at every mantle temperature, standing in for depleted keels that thin
    /// less than the oceanic lid; craton roots that form during the run are #274.
    pub lid_continents: bool,
    /// With [`LithosphereParams::bending_convergence`]: the mantle's part of the slab
    /// resistance also acts on the convergence at the trench instead of the subducting plate's
    /// motion against the mantle flow (which is partly driven by the slabs themselves). A
    /// sensitivity switch (plan-abc, review S4).
    pub slab_mantle_convergence: bool,
    /// With [`LithosphereParams::bending_convergence`]: the force pair of the bending across
    /// the trench is limited by what the plate interface (the megathrust) can transmit,
    /// [`LithosphereParams::megathrust_strength`] per metre of trench; the rest of the bending
    /// resists the subducting plate's motion against the mantle, as without A
    /// (`notes/issue-208/step2/plan-megathrust.md`). On by default. Off: the whole pair is
    /// transmitted (A as first implemented).
    pub megathrust: bool,
    /// Trench-normal force (N per metre of trench) the megathrust can transmit: its mean shear
    /// stress (~10–40 MPa; Lamb 2006; Gao & Wang 2014) over its down-dip width (~50–150 km;
    /// Hyndman & Wang 1993; Heuret et al. 2011): 20 MPa × 100 km, not tuned.
    pub megathrust_strength: f64,
    /// Whether the thermal uplift of oceanic and arc lithosphere scales with the mantle's
    /// thermal contraction factor (#208 piece A, see [`Isostasy`]). Off: GDH1 as at today's
    /// mantle, bit for bit.
    pub elevation_thermal: bool,
    /// Whether the extra residue of a hotter (or the smaller residue of a cooler) mantle's
    /// melt sets the elevation of oceanic and arc lithosphere (#208 piece A, see [`Isostasy`],
    /// [`depletion_column`]). Needs the melting column (`thermal.melt_column`): with the linear
    /// law the term would jump at zero crust. Off: bit for bit without.
    pub elevation_residue: bool,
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
            drag_viscosity: false,
            drag_derived: false,
            drag_activation_volume: DRAG_ACTIVATION_VOLUME,
            drag_activation: ASTHENOSPHERE_ACTIVATION,
            drag_water_weakening: DRAG_WATER_WEAKENING,
            asthenosphere_water: 1.0,
            plume_traction: false,
            bending_convergence: true,
            bending_absolute: true,
            bending_thermal_limit: false,
            bending_scale: CENTRAL_BENDING_SCALE,
            mantle_scale: CENTRAL_MANTLE_SCALE,
            lid_continents: false,
            slab_mantle_convergence: false,
            megathrust: true,
            megathrust_strength: MEGATHRUST_STRENGTH,
            elevation_thermal: true,
            elevation_residue: true,
        }
    }
}

/// See [`LithosphereParams::drag_activation_volume`] (m³/mol).
pub const DRAG_ACTIVATION_VOLUME: f64 = 5e-6;

/// See [`LithosphereParams::drag_water_weakening`].
pub const DRAG_WATER_WEAKENING: f64 = 100.0;

/// See [`LithosphereParams::megathrust_strength`]: 20 MPa × 100 km (N/m).
pub const MEGATHRUST_STRENGTH: f64 = 2e12;

/// The central present-day calibration of C: with A and B, bending is 40% of the mantle's and
/// the bending's resisting power at 1350 °C (Conrad & Hager 2001's "up to 40%"), with the
/// plates' speed, the sea-floor age and the oceanic heat loss within 5% of step 2's (4 seeds ×
/// 200 Myr at a fixed 1350 °C; `notes/issue-208/step2/results-abc.md`). Fitted at 1350 °C
/// only.
pub const CENTRAL_BENDING_SCALE: f64 = 2.1;

/// See [`CENTRAL_BENDING_SCALE`]: the basal drag (and the mantle flow's traction) and the
/// mantle's part of the slab resistance × 0.75.
pub const CENTRAL_MANTLE_SCALE: f64 = 0.75;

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
            "drag_derived" => self.drag_derived = on,
            "drag_activation_volume" => self.drag_activation_volume = value.max(0.0),
            "drag_activation" => self.drag_activation = value.max(0.0),
            "drag_water_weakening" => self.drag_water_weakening = value.max(1.0),
            "asthenosphere_water" => self.asthenosphere_water = value.max(0.0),
            "plume_traction" => self.plume_traction = on,
            "bending_convergence" => self.bending_convergence = on,
            "bending_absolute" => self.bending_absolute = on,
            "bending_thermal_limit" => self.bending_thermal_limit = on,
            "bending_scale" => self.bending_scale = value.max(0.0),
            "mantle_scale" => self.mantle_scale = value.max(0.0),
            "lid_continents" => self.lid_continents = on,
            "slab_mantle_convergence" => self.slab_mantle_convergence = on,
            "megathrust" => self.megathrust = on,
            "megathrust_strength" => self.megathrust_strength = value.max(0.0),
            "elevation_thermal" => self.elevation_thermal = on,
            "elevation_residue" => self.elevation_residue = on,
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

/// Thickness (m) of the slab in [`free_sinking_speed`]: fully cooled lithosphere of the plate
/// model (as the plume swell's lithosphere in [`super::sheet`]).
const SINKING_SLAB_THICKNESS: f64 = 100e3;

/// Viscosity (Pa·s) of today's asthenosphere in [`free_sinking_speed`]: today's basal drag
/// coefficient (10¹⁵ Pa·s/m, `TectonicParams::basal_drag`) times the asthenosphere's thickness,
/// 200 km (100–300 km in `MantleParams::viscosity_layers`); within the 10¹⁹–10²¹ Pa·s of
/// post-glacial rebound and geoid models (*mem.*).
const ASTHENOSPHERE_VISCOSITY: f64 = 1e15 * 200e3;

/// Thermal expansivity (1/K) of the slab in [`free_sinking_speed`]: the mantle's at the
/// surface (`MantleParams::expansivity`).
const SLAB_EXPANSIVITY: f64 = 3.1e-5;

/// The speed (cm/yr) at which a slab could sink through the asthenosphere at the mantle
/// potential temperature `mantle_temperature` (°C) if nothing but the asthenosphere resisted
/// it, an upper bound on the speed of plates and of their material (#302): `v = Δρ g h² /
/// (2 η)`, a slab of thickness `h` sinking along its length with the shear of both faces over
/// `h` resisting its full thermal excess density `Δρ = ρ α (T_p − T_s)` (no bending, no basal
/// drag, no anchoring in the stiffer mantle below 300 km; slab pull is what drives plates
/// fastest, and a plate cannot outrun its sinking slab). The asthenosphere's viscosity `η`
/// follows Arrhenius with [`ASTHENOSPHERE_ACTIVATION`], as the model's slab resistance does.
/// ~106 cm/yr at today's mantle (1350 °C; Earth's fastest plates: 15–25 cm/yr), ~1400 at
/// 1550 °C, ~4200 at 1650 °C.
pub fn free_sinking_speed(mantle_temperature: f64) -> f64 {
    let excess = MANTLE_DENSITY * SLAB_EXPANSIVITY * (mantle_temperature - SURFACE_TEMPERATURE);
    let viscosity = ASTHENOSPHERE_VISCOSITY
        * arrhenius(
            ASTHENOSPHERE_ACTIVATION,
            mantle_temperature,
            REFERENCE_MANTLE_TEMPERATURE,
        );
    let metres_per_second =
        excess * GRAVITY * SINKING_SLAB_THICKNESS * SINKING_SLAB_THICKNESS / (2.0 * viscosity);
    metres_per_second * 100.0 * SECONDS_PER_MYR / 1e6
}

/// The parameters of the derived basal drag's column (see [`column_drag`]).
#[derive(Clone, Copy, Debug, PartialEq)]
struct DragColumn {
    /// Activation energy (J/mol).
    activation: f64,
    /// Activation volume (m³/mol).
    volume: f64,
    /// Wet/dry fluidity ratio at today's water content.
    water_weakening: f64,
    /// The asthenosphere's water content relative to today's.
    water: f64,
    /// Adiabatic gradient (K/m).
    adiabat: f64,
    /// Whether the residue of melting is dehydrated (off: wet throughout, for the tests).
    residue: bool,
}

impl DragColumn {
    fn of(params: &LithosphereParams) -> Self {
        Self {
            activation: params.drag_activation,
            volume: params.drag_activation_volume,
            water_weakening: params.drag_water_weakening,
            water: params.asthenosphere_water,
            adiabat: ADIABAT,
            residue: true,
        }
    }
}

/// The basal drag coefficient (arbitrary units: only ratios are used) of sea floor of thermal
/// age `age` (Myr) over a mantle of potential temperature `mantle_temperature` (°C): the shear
/// stress is the same at every depth of a column in simple shear, so the velocity difference
/// across it is `τ ∫ dz/η` and the coefficient `1/∫ dz/η` (Couette layers in series; the
/// weakest layer takes the shear). Newtonian olivine, `η ∝ exp((E + P V*)/(R T)) / f_w`, over
/// the half-space geotherm of the plate's age down to the adiabat `T_p + γ z`; the water factor
/// `f_w = 1 + (W − 1) w` with the water content `w` zero in the dehydrated residue above the
/// dry solidus ([`LidShape::dry`]), recovering linearly to the asthenosphere's at the wet
/// solidus [`WET_SOLIDUS_OFFSET`] deeper (Hirth & Kohlstedt 1996; Korenaga 2006).
fn column_drag_at_age(column: &DragColumn, mantle_temperature: f64, age: f64) -> f64 {
    let dry = LidShape::of(mantle_temperature).dry;
    let diffusion_length = 2.0 * (THERMAL_DIFFUSIVITY * age.max(1e-3) * SECONDS_PER_MYR).sqrt();
    let steps = (DRAG_COLUMN_BASE / DRAG_COLUMN_STEP).round() as usize;
    let mut fluidity = 0.0;
    for step in 0..steps {
        let depth = (step as f64 + 0.5) * DRAG_COLUMN_STEP;
        let adiabat = mantle_temperature + column.adiabat * depth;
        let temperature = SURFACE_TEMPERATURE
            + (adiabat - SURFACE_TEMPERATURE) * (1.0 - math::erfc(depth / diffusion_length));
        let pressure = DRAG_COLUMN_DENSITY * GRAVITY * depth;
        let water = if !column.residue || depth >= dry + WET_SOLIDUS_OFFSET {
            1.0
        } else if depth <= dry {
            0.0
        } else {
            (depth - dry) / WET_SOLIDUS_OFFSET
        } * column.water;
        let exponent = -(column.activation + pressure * column.volume)
            / (GAS_CONSTANT * (temperature + ZERO_CELSIUS));
        // The exponent is ≥ −10⁵ or so in the cold lid: exp underflows to 0 there, as it should.
        fluidity += math::exp(exponent) * (1.0 + (column.water_weakening - 1.0) * water);
    }
    1.0 / (fluidity * DRAG_COLUMN_STEP).max(f64::MIN_POSITIVE)
}

/// The derived basal drag coefficient over a mantle of potential temperature
/// `mantle_temperature` (°C; arbitrary units, see [`column_drag_at_age`]): the area mean over
/// the present-day age distribution of the sea floor, area ∝ `1 − t/180 Myr`
/// ([`DRAG_OLDEST_AGE`]; the drag of a plate is the sum of its cells' coefficients).
fn column_drag(column: &DragColumn, mantle_temperature: f64) -> f64 {
    let width = DRAG_OLDEST_AGE / DRAG_AGE_BINS as f64;
    let (mut sum, mut weights) = (0.0, 0.0);
    for bin in 0..DRAG_AGE_BINS {
        let age = (bin as f64 + 0.5) * width;
        let weight = 1.0 - age / DRAG_OLDEST_AGE;
        sum += weight * column_drag_at_age(column, mantle_temperature, age);
        weights += weight;
    }
    sum / weights
}

/// The derived drag relative to today's mantle (exactly 1 there; see
/// [`LithosphereParams::drag_derived`]).
/// The reference is today's mantle with today's water content (the present-day calibration).
fn derived_drag(params: &LithosphereParams, mantle_temperature: f64) -> f64 {
    let column = DragColumn::of(params);
    if mantle_temperature == REFERENCE_MANTLE_TEMPERATURE && column.water == 1.0 {
        return 1.0;
    }
    let today = DragColumn {
        water: 1.0,
        ..column
    };
    column_drag(&column, mantle_temperature) / column_drag(&today, REFERENCE_MANTLE_TEMPERATURE)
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

    /// Depth (m) of the wet-to-dry transition: where the upwelling mantle crosses the wet
    /// solidus and starts to dehydrate, [`WET_SOLIDUS_OFFSET`] below the dry solidus.
    fn wet_to_dry(&self) -> f64 {
        self.dry + WET_SOLIDUS_OFFSET
    }

    /// Absolute thickness (m) of the plate at the trench for bending, for a slab of thermal age
    /// `age` (Myr; B of plan-abc): the thermal lid capped by small-scale convection at
    /// [`BENDING_THICKNESS_CAP`], or the dehydrated layer down to the wet-to-dry transition,
    /// whichever is deeper (Korenaga 2003, 2006). With `thermal_limit`, the thermal lid only
    /// grows down to that depth: `min(h_th, max(cap, z_wd))`.
    fn absolute_bending(&self, age: f64, thermal_limit: bool) -> f64 {
        let dry = self.wet_to_dry();
        if thermal_limit {
            self.thermal(age).min(BENDING_THICKNESS_CAP.max(dry))
        } else {
            self.thermal(age).min(BENDING_THICKNESS_CAP).max(dry)
        }
    }

    /// The reference thickness (m) of the absolute bending law: the thickest plate over this
    /// mantle, `max(cap, z_wd)` (112 km over today's mantle).
    fn absolute_reference(&self) -> f64 {
        BENDING_THICKNESS_CAP.max(self.wet_to_dry())
    }
}

/// The lithosphere's thickness relative to that over the reference mantle (see [`Coupling::lid`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lid {
    shape: LidShape,
    reference: LidShape,
    enabled: bool,
    /// Whether the strength factor applies to continental lithosphere too
    /// ([`LithosphereParams::lid_continents`]).
    continents: bool,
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
        continents: true,
    };

    fn new(mantle_temperature: f64, enabled: bool, continents: bool) -> Self {
        if !enabled || mantle_temperature == REFERENCE_MANTLE_TEMPERATURE {
            return Self::REFERENCE;
        }
        Self {
            shape: LidShape::of(mantle_temperature),
            reference: LidShape::of(REFERENCE_MANTLE_TEMPERATURE),
            enabled: true,
            continents,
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

    /// [`Lid::strength_factor`] for lithosphere that is continental (`continental`) or not: 1
    /// for continental lithosphere with [`LithosphereParams::lid_continents`] off.
    pub fn strength_factor_for(&self, continental: bool) -> f64 {
        if continental && !self.continents {
            1.0
        } else {
            self.strength_factor()
        }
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
    /// Threshold (dry m) for continental crust (more than half bulk continental crust by mass,
    /// [`Crust::continental_share`]).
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

    /// The threshold for the crystalline column `crust` (its continental share decides).
    pub fn threshold_for(&self, crust: &Crust) -> f64 {
        if crust.continental_share() > 0.5 {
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

/// The bending law of [`Coupling`] (B and C of plan-abc).
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bending {
    /// Absolute thickness (B).
    absolute: bool,
    /// The thermal limit of the absolute thickness.
    thermal_limit: bool,
    /// Factor on the bending (C).
    scale: f64,
    /// Factor on the mantle's dissipation (C).
    mantle_scale: f64,
    /// The lid over the step's mantle (today's with the lid switch off).
    shape: LidShape,
    /// The lid over today's mantle.
    reference: LidShape,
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
    /// The basal drag's factor (× the mantle scale): the viscosity with `drag_viscosity`, the
    /// column's ([`LithosphereParams::drag_derived`]), or 1.
    pub drag: f64,
    /// Factor on the speed of the plumes' flow under the plates (see
    /// [`LithosphereParams::plume_traction`]): the inverse of the derived drag relative to
    /// today's, so that the plumes' traction does not depend on the asthenosphere's viscosity;
    /// 1 otherwise.
    pub plume_speed: f64,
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
    /// Whether the bending resists the convergence at the trench (A; see
    /// [`LithosphereParams::bending_convergence`]).
    pub bending_convergence: bool,
    /// Whether the mantle's part of the slab resistance acts on the convergence too (see
    /// [`LithosphereParams::slab_mantle_convergence`]).
    pub slab_mantle_convergence: bool,
    /// The megathrust's strength (N/m) that limits the bending's force pair, with A and
    /// [`LithosphereParams::megathrust`] (None: unlimited).
    pub megathrust_strength: Option<f64>,
    /// The bending law (B and C; see [`Coupling::bending_resistance`]).
    bending: Bending,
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
    /// The ridge's melt law (#208, `thermal.melt_column`): the step's new sea floor and the
    /// normal crust of the deep slab.
    pub ridge_melt: RidgeMelt,
    /// How the elevation of oceanic and arc lithosphere follows the mantle (#208 piece A).
    /// Independent of [`LithosphereParams::column`]: its contraction factor is computed from
    /// the mantle temperature, not taken from [`Coupling::thermal`] (1 without the column).
    pub isostasy: Isostasy,
}

impl Coupling {
    /// The coupling at the mantle potential temperature `mantle_temperature` (°C), with the
    /// ridge melt law `ridge_melt`.
    pub fn new(
        mantle_temperature: f64,
        params: &LithosphereParams,
        eclogite: &EclogiteParams,
        slab: SlabShape,
        ridge_melt: RidgeMelt,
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
        let derived = !params.drag_viscosity && params.drag_derived && params.viscosity;
        let drag = if params.drag_viscosity {
            viscosity
        } else if derived {
            derived_drag(params, mantle_temperature)
        } else {
            1.0
        };
        let plume_speed = if derived && params.plume_traction {
            1.0 / drag
        } else {
            1.0
        };
        let mut coupling = Self {
            mantle_temperature,
            viscosity,
            drag: if params.mantle_scale == 1.0 {
                drag
            } else {
                drag * params.mantle_scale
            },
            plume_speed,
            thermal: 1.0,
            unreacted_length: 1.0,
            lid: Lid::new(mantle_temperature, params.lid, params.lid_continents),
            bending_exponent: params.bending_exponent,
            bending_share: params.bending_share,
            bending_convergence: params.bending_convergence,
            slab_mantle_convergence: params.slab_mantle_convergence,
            megathrust_strength: (params.bending_convergence && params.megathrust)
                .then_some(params.megathrust_strength),
            bending: Bending {
                absolute: params.bending_absolute,
                thermal_limit: params.bending_thermal_limit,
                scale: params.bending_scale,
                mantle_scale: params.mantle_scale,
                shape: LidShape::of(if params.lid {
                    mantle_temperature
                } else {
                    REFERENCE_MANTLE_TEMPERATURE
                }),
                reference: LidShape::of(REFERENCE_MANTLE_TEMPERATURE),
            },
            arc_melt,
            criterion: SubductionCriterion::REFERENCE,
            absolute_threshold: SUBDUCTION_RESISTANCE_BUOYANCY,
            column: params.column,
            deep: 0.0,
            ridge_melt,
            isostasy: Isostasy {
                thermal: if params.elevation_thermal && !reference {
                    (mantle_temperature - SURFACE_TEMPERATURE).max(0.0)
                        / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_TEMPERATURE)
                } else {
                    1.0
                },
                residue: params.elevation_residue && ridge_melt.column,
            },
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
        let normal = ridge_melt.new_normal_crust(0.0, excess);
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

    /// Slab resistance relative to the reference for a slab of age `slab_age` (Myr), mantle
    /// and bending together: [`Coupling::mantle_resistance`] + [`Coupling::bending_resistance`].
    /// With both scales 1 and the relative bending law, exactly step 2's
    /// `(1 − s) η + s λⁿ` (1 at the reference).
    pub fn slab_resistance(&self, slab_age: f64) -> f64 {
        let bending = &self.bending;
        if !bending.absolute && bending.scale == 1.0 && bending.mantle_scale == 1.0 {
            if self.viscosity == 1.0 && !self.lid.enabled {
                return 1.0;
            }
            return (1.0 - self.bending_share) * self.viscosity
                + self.bending_share
                    * math::powf(self.lid.bending_factor(slab_age), self.bending_exponent);
        }
        self.mantle_resistance() + self.bending_resistance(slab_age)
    }

    /// The mantle's part of the slab resistance relative to the reference total: its share
    /// (`1 −` [`Coupling::bending_share`]) × the viscosity × the mantle scale (C). It resists
    /// the subducting plate's motion through the mantle.
    pub fn mantle_resistance(&self) -> f64 {
        (1.0 - self.bending_share) * self.viscosity * self.bending.mantle_scale
    }

    /// The bending part of the slab resistance for a slab of age `slab_age` (Myr), relative to
    /// the reference total: [`Coupling::bending_share`] × the bending scale (C) × the plate's
    /// thickness factor to the [`Coupling::bending_exponent`] (3: bending ∝ η_L (h/R)³ at a
    /// fixed bending radius R ≈ 200 km, Conrad & Hager 1999, Korenaga 2006; 1 if the radius
    /// scales with the thickness, Buffett 2006). The thickness factor is absolute (B):
    /// `h(a, T_p) / h_ref` with `h = max(min(h_th, 100 km), z_wd)` and `h_ref` = 112 km, today's
    /// thickest plate (1 for every slab age over today's mantle); or relative
    /// ([`Lid::bending_factor`]) with the switch off.
    pub fn bending_resistance(&self, slab_age: f64) -> f64 {
        let bending = &self.bending;
        let thickness = if bending.absolute {
            bending
                .shape
                .absolute_bending(slab_age, bending.thermal_limit)
                / bending.reference.absolute_reference()
        } else {
            self.lid.bending_factor(slab_age)
        };
        let factor = if thickness == 1.0 {
            1.0
        } else {
            math::powf(thickness, self.bending_exponent)
        };
        self.bending_share * bending.scale * factor
    }

    /// The slab terms of a trench whose arriving crust sample is `crust`, in units of the
    /// thermal pull per area of a slab of the reference age ([`unit()`]):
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
    RidgeMelt::LINEAR.new_normal_crust(0.0, 0.0)
}

/// Buoyancy (kg/m²) of the unreacted column of `crust` (see [`Coupling::slab_column`]).
fn column_shallow(crust: &Crust) -> f64 {
    crust.thickness.max(0.0) * (MANTLE_DENSITY - crust.density) + depletion_buoyancy(crust)
}

/// Pull (kg/m²) of the eclogitised column of `crust` beyond the reference crust's (see
/// [`Coupling::slab_column`]); continental crust ([`Crust::continental_share`]) at its own
/// density.
fn column_deep(crust: &Crust, eclogite: &EclogiteParams) -> f64 {
    let h = crust.thickness.max(0.0);
    let felsic = crust.continental_share();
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
/// [`depletion_column`], not below 0 (the slab column and the subduct-or-resist decision).
pub fn depletion_buoyancy(crust: &Crust) -> f64 {
    depletion_column(crust).max(0.0)
}

/// Depletion buoyancy (kg/m²) of the residue of the extra melt in `crust`, signed:
/// [`DEPLETION_BUOYANCY`] × [`Crust::excess_melt_mass`]; negative for the crust of a mantle
/// cooler than the reference, which left less residue than the reference crust. For crust of
/// (nearly) zero mass made by a mantle at or below the solidus the extra melt's mass is the
/// tracer at 1 kg/m² (see [`super::crust::RidgeMelt::excess_melt`]), so that the term goes
/// smoothly to `−β H₀ρ₀` where ridges stop melting. The sea floor's elevation uses it signed
/// (#208 piece A, [`Isostasy`]).
pub fn depletion_column(crust: &Crust) -> f64 {
    let mass = if crust.excess_melt < 0.0 {
        crust.excess_melt
            * (crust.thickness.max(0.0) * crust.density).max(1.0)
            * (1.0 - crust.felsic())
    } else {
        crust.excess_melt_mass()
    };
    DEPLETION_BUOYANCY * mass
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
    use crate::tectonics::crust::{CONTINENTAL_FELSIC, new_oceanic_crust};
    use crate::tectonics::layers::Layers;

    fn slab() -> SlabShape {
        SlabShape {
            theta_neutral: (0.1f64).sqrt(),
            shallow_share: 0.25,
        }
    }

    /// The coupling with A and B (the defaults) but without C's calibration scales.
    fn at(mantle_temperature: f64) -> Coupling {
        with(&unscaled(), mantle_temperature)
    }

    fn unscaled() -> LithosphereParams {
        LithosphereParams {
            bending_scale: 1.0,
            mantle_scale: 1.0,
            ..LithosphereParams::default()
        }
    }

    fn with(params: &LithosphereParams, mantle_temperature: f64) -> Coupling {
        Coupling::new(
            mantle_temperature,
            params,
            &EclogiteParams::default(),
            slab(),
            RidgeMelt::LINEAR,
        )
    }

    /// The sea floor's isostasy (#208 piece A) is neutral at the reference, follows the
    /// mantle temperature also without the slab column (whose `thermal` is then 1), and the
    /// residue term needs the melting column; the clamped depletion buoyancy is the signed one's
    /// positive part.
    #[test]
    fn the_isostasy_follows_the_mantle() {
        let params = LithosphereParams::default();
        let at = |temperature: f64, params: &LithosphereParams, melt: RidgeMelt| {
            Coupling::new(
                temperature,
                params,
                &EclogiteParams::default(),
                slab(),
                melt,
            )
            .isostasy
        };
        let reference = at(1350.0, &params, RidgeMelt::COLUMN);
        assert_eq!(reference.thermal, 1.0);
        assert!(reference.residue);
        let hot = at(1550.0, &params, RidgeMelt::COLUMN);
        assert!((hot.thermal - 1540.0 / 1340.0).abs() < 1e-12);
        let no_column = LithosphereParams {
            column: false,
            ..LithosphereParams::default()
        };
        let coupling = Coupling::new(
            1550.0,
            &no_column,
            &EclogiteParams::default(),
            slab(),
            RidgeMelt::COLUMN,
        );
        assert_eq!(coupling.thermal, 1.0);
        assert_eq!(coupling.isostasy, hot);
        assert!(!at(1550.0, &params, RidgeMelt::LINEAR).residue);
        let off = LithosphereParams {
            elevation_thermal: false,
            elevation_residue: false,
            ..LithosphereParams::default()
        };
        assert_eq!(at(1550.0, &off, RidgeMelt::COLUMN), Isostasy::REFERENCE);
        for excess in [-300.0, -230.0, -100.0, 0.0, 100.0, 225.0] {
            for melt in [RidgeMelt::LINEAR, RidgeMelt::COLUMN] {
                let crust = melt.new_normal_crust(0.0, excess);
                assert_eq!(
                    depletion_buoyancy(&crust),
                    depletion_column(&crust).max(0.0)
                );
                assert_eq!(
                    depletion_buoyancy(&crust),
                    DEPLETION_BUOYANCY * crust.excess_melt_mass().max(0.0)
                );
            }
        }
    }

    /// The coupling of a mantle below the reference (#208 cold-mantle audit, 1100–1300 °C) with
    /// the melting column: finite, a stiffer asthenosphere and less arc melt, a thinner dry lid,
    /// bending factors finite (the thermal lid of a cold mantle is thicker, its dry lid thinner).
    #[test]
    fn the_coupling_of_a_cold_mantle_is_finite() {
        let params = LithosphereParams::default();
        let mut last_viscosity = f64::INFINITY;
        for temperature in [1100.0, 1150.0, 1250.0, 1300.0] {
            let coupling = Coupling::new(
                temperature,
                &params,
                &EclogiteParams::default(),
                slab(),
                RidgeMelt::COLUMN,
            );
            assert!(coupling.viscosity > 1.0 && coupling.viscosity.is_finite());
            assert!(coupling.viscosity < last_viscosity);
            last_viscosity = coupling.viscosity;
            assert!(coupling.drag.is_finite() && coupling.drag > 0.0);
            assert!(coupling.arc_melt < 1.0 && coupling.arc_melt >= 0.0);
            assert!(coupling.thermal < 1.0 && coupling.thermal > 0.0);
            assert!(coupling.criterion.threshold.is_finite());
            assert!(
                coupling
                    .slab_column(&new_oceanic_reference(), 0.3)
                    .deep
                    .is_finite()
            );
            let lid = LidShape::of(temperature);
            assert!(lid.dry >= 0.0 && lid.dry < LidShape::of(1350.0).dry);
            for age in [1.0, 10.0, 50.0, 100.0, 200.0] {
                let resistance = coupling.slab_resistance(age);
                assert!(
                    resistance.is_finite() && resistance > 0.0,
                    "{temperature} {age}"
                );
                let factor = coupling.lid.bending_factor(age);
                assert!(factor.is_finite() && factor > 0.0, "{temperature} {age}");
            }
        }
        assert_eq!(LidShape::of(1100.0).dry, 0.0);
    }

    /// Step 2's bending law, calibration and defaults (A, B and C off; the drag following the
    /// viscosity and the lid's strength factor on continents too).
    fn step2() -> LithosphereParams {
        LithosphereParams {
            bending_convergence: false,
            bending_absolute: false,
            bending_scale: 1.0,
            mantle_scale: 1.0,
            drag_viscosity: true,
            lid_continents: true,
            ..LithosphereParams::default()
        }
    }

    /// Step 2's slab resistance, as it was written there.
    fn step2_slab_resistance(coupling: &Coupling, slab_age: f64) -> f64 {
        if coupling.viscosity == 1.0 && !coupling.lid.enabled {
            return 1.0;
        }
        (1.0 - coupling.bending_share) * coupling.viscosity
            + coupling.bending_share
                * math::powf(
                    coupling.lid.bending_factor(slab_age),
                    coupling.bending_exponent,
                )
    }

    #[test]
    fn the_old_switches_reproduce_step_2() {
        for temperature in [1250.0, 1350.0, 1450.0, 1550.0, 1650.0] {
            let coupling = with(&step2(), temperature);
            for age in [0.0, 5.0, 20.0, 60.0, 100.0, 150.0] {
                assert_eq!(
                    coupling.slab_resistance(age),
                    step2_slab_resistance(&coupling, age),
                    "{temperature} {age}"
                );
            }
            assert_eq!(coupling.drag, coupling.viscosity);
            assert!(!coupling.bending_convergence);
        }
    }

    #[test]
    fn the_absolute_plate_is_korenagas() {
        let reference = LidShape::of(REFERENCE_MANTLE_TEMPERATURE);
        // Today's wet-to-dry transition, 50 km below the dry solidus (62 km): 112 km, deeper
        // than the convective cap, so every slab bends as a 112 km plate today.
        assert!((reference.absolute_reference() - 112e3).abs() < 1e3);
        let today = at(REFERENCE_MANTLE_TEMPERATURE);
        for age in [0.0, 5.0, 20.0, 60.0, 100.0, 150.0] {
            assert_eq!(today.bending_resistance(age), today.bending_share, "{age}");
        }
        // 166 km at 1550 °C for every slab age: (166/112)³ ≈ 3.26 (Korenaga ~×3.4).
        let hot = at(1550.0);
        for age in [5.0, 20.0, 60.0, 100.0] {
            let factor = hot.bending_resistance(age) / hot.bending_share;
            assert!((3.1..3.4).contains(&factor), "{age} {factor}");
        }
        let warm = at(1450.0).bending_resistance(50.0) / today.bending_share;
        assert!((1.8..2.0).contains(&warm), "{warm}");
        // A cool mantle (1250 °C): the dry layer (85 km) is above the cap, so old slabs bend
        // as the capped thermal plate, 100 km, young ones as the dry layer.
        let cool = at(1250.0);
        let old = cool.bending_resistance(100.0) / cool.bending_share;
        let expected = math::powf(100e3 / reference.absolute_reference(), 3.0);
        assert!((old - expected).abs() < 1e-9, "{old} {expected}");
        assert!(cool.bending_resistance(5.0) < cool.bending_resistance(100.0));
    }

    #[test]
    fn the_thermal_limit_makes_young_slabs_thin() {
        let params = LithosphereParams {
            bending_thermal_limit: true,
            ..unscaled()
        };
        let today = with(&params, REFERENCE_MANTLE_TEMPERATURE);
        // A 10 Myr plate is ~40 km thick: (40/112)³ ≈ 0.05.
        let young = today.bending_resistance(10.0) / today.bending_share;
        assert!((0.03..0.08).contains(&young), "{young}");
        // Plates older than ~80 Myr reach the 112 km of the dry layer.
        assert_eq!(today.bending_resistance(100.0), today.bending_share);
        // The hot mantle's thinner thermal lid is thinner still when young; old slabs reach
        // the deeper dry layer only if they have cooled that far.
        let hot = with(&params, 1550.0);
        assert!(hot.bending_resistance(10.0) < today.bending_resistance(10.0));
    }

    #[test]
    fn the_present_day_total_is_unchanged_by_a_and_b() {
        // A and B without C: the slab coefficient at 1350 °C is today's, split into the
        // mantle's part and the bending.
        let today = with(&unscaled(), REFERENCE_MANTLE_TEMPERATURE);
        assert!(today.bending_convergence);
        for age in [5.0, 50.0, 120.0] {
            assert!((today.slab_resistance(age) - 1.0).abs() < 1e-15, "{age}");
            assert!((today.mantle_resistance() - 0.6).abs() < 1e-15);
        }
        assert_eq!(today.drag, 1.0);
    }

    #[test]
    fn the_calibration_moves_resistance_from_the_mantle_into_bending() {
        let params = LithosphereParams {
            bending_scale: 2.0,
            mantle_scale: 0.5,
            ..LithosphereParams::default()
        };
        for temperature in [REFERENCE_MANTLE_TEMPERATURE, 1550.0] {
            let scaled = with(&params, temperature);
            let unscaled = with(
                &LithosphereParams {
                    bending_scale: 1.0,
                    mantle_scale: 1.0,
                    ..params.clone()
                },
                temperature,
            );
            assert!((scaled.drag - 0.5 * unscaled.drag).abs() < 1e-15);
            assert!(
                (scaled.mantle_resistance() - 0.5 * unscaled.mantle_resistance()).abs() < 1e-15
            );
            assert!(
                (scaled.bending_resistance(30.0) - 2.0 * unscaled.bending_resistance(30.0)).abs()
                    < 1e-12
            );
        }
        // At the reference: bending 2 × 0.4, mantle 0.5 × 0.6, drag 0.5.
        let today = with(&params, REFERENCE_MANTLE_TEMPERATURE);
        assert!((today.slab_resistance(40.0) - (0.8 + 0.3)).abs() < 1e-15);
        // The defaults carry the central calibration.
        let central = with(&LithosphereParams::default(), REFERENCE_MANTLE_TEMPERATURE);
        assert_eq!(central.drag, CENTRAL_MANTLE_SCALE);
        // The drag keeps today's value in a hot mantle by default (`drag_viscosity` off, #279).
        let hot = with(&LithosphereParams::default(), 1550.0);
        assert_eq!(hot.drag, CENTRAL_MANTLE_SCALE);
        assert!(hot.viscosity < 0.5);
        assert!(
            (central.slab_resistance(40.0)
                - (0.6 * CENTRAL_MANTLE_SCALE + 0.4 * CENTRAL_BENDING_SCALE))
                .abs()
                < 1e-15
        );
    }

    fn derived() -> LithosphereParams {
        LithosphereParams {
            drag_derived: true,
            mantle_scale: 1.0,
            ..LithosphereParams::default()
        }
    }

    #[test]
    fn derived_drag_is_neutral_today_and_falls_in_a_hot_mantle() {
        let params = derived();
        assert_eq!(with(&params, REFERENCE_MANTLE_TEMPERATURE).drag, 1.0);
        // Falling with the mantle temperature, finite and positive over the whole range (the
        // plates never decouple completely).
        let mut previous = f64::INFINITY;
        for t in (1000..=2000).step_by(50) {
            let drag = with(&params, t as f64).drag;
            assert!(drag.is_finite() && drag > 0.0, "{t} °C: {drag}");
            assert!(drag < previous, "{t} °C: {drag} ≥ {previous}");
            previous = drag;
        }
        // At 1550 °C between the classical bracket (Arrhenius of the asthenosphere) and today's
        // value, near the classical one: the dry residue offsets little (plan §2).
        let hot = with(&params, 1550.0);
        assert!(hot.drag > hot.viscosity && hot.drag < 2.0 * hot.viscosity);
        assert!((hot.drag - 0.098).abs() < 0.01, "{}", hot.drag);
        // `drag_viscosity` overrides it; without the viscosity switch it is off.
        let classical = LithosphereParams {
            drag_viscosity: true,
            ..derived()
        };
        assert_eq!(with(&classical, 1550.0).drag, hot.viscosity);
        let off = LithosphereParams {
            viscosity: false,
            ..derived()
        };
        assert_eq!(with(&off, 1550.0).drag, 1.0);
        // A drier asthenosphere (relative to today's calibration) drags more.
        let drier = LithosphereParams {
            asthenosphere_water: 0.3,
            ..derived()
        };
        assert!(with(&drier, 1550.0).drag > 2.0 * hot.drag);
        assert!(with(&drier, REFERENCE_MANTLE_TEMPERATURE).drag > 1.0);
        // The mantle scale multiplies it.
        let scaled = with(
            &LithosphereParams {
                drag_derived: true,
                ..LithosphereParams::default()
            },
            1550.0,
        );
        assert!((scaled.drag - CENTRAL_MANTLE_SCALE * hot.drag).abs() < 1e-12);
        // The plumes' flow keeps its speed by default; with `plume_traction` it speeds up as
        // the drag falls, so that their traction stays today's.
        assert_eq!(hot.plume_speed, 1.0);
        let traction = with(
            &LithosphereParams {
                plume_traction: true,
                ..derived()
            },
            1550.0,
        );
        assert!((traction.plume_speed * traction.drag - 1.0).abs() < 1e-12);
        assert_eq!(with(&classical, 1550.0).plume_speed, 1.0);
        assert_eq!(with(&LithosphereParams::default(), 1550.0).plume_speed, 1.0);
    }

    #[test]
    fn derived_drag_follows_the_column() {
        let base = DragColumn::of(&derived());
        let ratio = |column: &DragColumn, t: f64| {
            column_drag(column, t)
                / column_drag(
                    &DragColumn {
                        water: 1.0,
                        ..*column
                    },
                    REFERENCE_MANTLE_TEMPERATURE,
                )
        };
        let hot = ratio(&base, 1550.0);
        // Without the residue, pressure and adiabat, the column is the asthenosphere's
        // Arrhenius factor (the cold lid only adds a near-constant offset).
        let plain = DragColumn {
            volume: 0.0,
            adiabat: 0.0,
            residue: false,
            ..base
        };
        let arrhenius_factor = arrhenius(
            ASTHENOSPHERE_ACTIVATION,
            1550.0,
            REFERENCE_MANTLE_TEMPERATURE,
        );
        assert!(
            (ratio(&plain, 1550.0) / arrhenius_factor - 1.0).abs() < 0.05,
            "{} against {arrhenius_factor}",
            ratio(&plain, 1550.0)
        );
        // The dry residue stiffens the hot mantle's column a little (it pushes the shear
        // deeper), whatever the wet/dry contrast above ~10.
        let wet = DragColumn {
            residue: false,
            ..base
        };
        assert!(hot > ratio(&wet, 1550.0));
        for weakening in [10.0, 500.0] {
            let other = DragColumn {
                water_weakening: weakening,
                ..base
            };
            assert!((ratio(&other, 1550.0) / hot - 1.0).abs() < 0.05);
        }
        // A drier asthenosphere is stiffer.
        let dry = DragColumn { water: 0.2, ..base };
        assert!(ratio(&dry, 1550.0) > 3.0 * hot);
        let bone_dry = DragColumn { water: 0.0, ..base };
        assert!(ratio(&bone_dry, 1550.0).is_finite() && ratio(&bone_dry, 1550.0) > hot);
        // Continuous where the dry residue vanishes (the dry solidus at the surface).
        let (below, above) = (ratio(&base, 1119.0), ratio(&base, 1121.0));
        assert!(below > above && below / above < 1.05);
        // Old sea floor drags more than young (its cold lid pushes the shear deeper).
        assert!(
            column_drag_at_age(&base, REFERENCE_MANTLE_TEMPERATURE, 100.0)
                > column_drag_at_age(&base, REFERENCE_MANTLE_TEMPERATURE, 5.0)
        );
    }

    #[test]
    fn continents_can_keep_todays_strength() {
        // The default: continental lithosphere keeps today's strength.
        let hot = with(&LithosphereParams::default(), 1550.0);
        assert_eq!(hot.lid.strength_factor_for(true), 1.0);
        assert!(hot.lid.strength_factor_for(false) < 0.8);
        // With `lid_continents`, it weakens like the oceanic lid.
        let params = LithosphereParams {
            lid_continents: true,
            ..LithosphereParams::default()
        };
        let old = with(&params, 1550.0);
        assert_eq!(old.lid.strength_factor_for(true), old.lid.strength_factor());
        assert!(old.lid.strength_factor_for(true) < 0.8);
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
            let normal = RidgeMelt::LINEAR.new_normal_crust(0.0, excess);
            assert!(
                !normal.resists_subduction(coupling.criterion),
                "{temperature}"
            );
            // Continental crust and a thinned margin resist.
            let margin = Crust {
                layers: Layers::uniform(CONTINENTAL_FELSIC),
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
        let normal = RidgeMelt::LINEAR.new_normal_crust(0.0, 200.0);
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
        let hot = with(&step2(), 1550.0);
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
        let column = hot.slab_column(
            &RidgeMelt::LINEAR.new_normal_crust(0.0, 200.0),
            (0.1f64).sqrt(),
        );
        // ~3× the reference crust's shallow buoyancy (crust and residue).
        assert!((0.95..1.2).contains(&column.shallow), "{column:?}");
        assert!(column.deep.abs() < 0.1, "{column:?}");
        // Felsic crust arriving is more buoyant still.
        let felsic = Crust {
            layers: Layers::uniform(CONTINENTAL_FELSIC),
            density: 2800.0,
            thickness: 35e3,
            ..new_oceanic_crust(0.0)
        };
        assert!(hot.slab_column(&felsic, (0.1f64).sqrt()).shallow > 1.5);
    }
}
