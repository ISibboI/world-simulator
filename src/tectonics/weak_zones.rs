//! The strength of the lithosphere, and where plates break along its weakest parts.
//!
//! [`lithosphere_strength`] combines the strength history of the lithosphere: its thermal age
//! (sea-floor age, stretching, plume heating), the thermotectonic state of continental
//! lithosphere (mobile belts, sutures and young belts of the start re-thickening towards
//! cratons, #214), the weakening by thick crust, and the extension fabric of rifted margins
//! and failed rifts (#54). The breakup of plates by their stress
//! ([`super::breakup`]) and the collision bands use it (the deforming plates, [`super::sheet`],
//! keep their own recipe on the same state, see `Simulation::sheet_strength`); so does the split
//! of a plate where old lithosphere starts to subduct: the plate breaks into two parts that the
//! driving forces pull apart. Far from the break they move as rigid blocks; the break forms
//! where separating them takes the least force: the line of least integrated lithospheric
//! strength between them, from plate boundary to plate boundary (a minimum cut). It follows weak
//! zones: young sea floor, rifted margins, young arcs and accreted belts (sutures) rather than
//! old cratons and old ocean (rifts follow mobile belts around cratons: Vauchez et al. 1998;
//! Tommasi & Vauchez 2001; Wilson-cycle reactivation of sutures: Buiter & Torsvik 2014). The
//! rigid blocks are the parts of the plate farther than [`BAND_WIDTH`] from the split's
//! reference great circle (along the margin), which stands in for the stress field: the break
//! may wander from it within that band.
//!
//! Above a plume the lithosphere is heated and thinned (see [`plume_heating_age`]), carried with
//! the plate, and while the plume supplies magma its lithosphere opens more easily (see
//! [`magma_weakening`], in the mantle's frame). Plume rifts are breakups by the plates' own stress
//! (#51), which these weaknesses and the swell's push help.

use std::collections::VecDeque;

use glam::DVec3;

use super::mantle::Plume;
use super::*;

/// Thickness (m) of normal continental crust: thicker crust is also weakened by its hot lower
/// crust (see [`continental_strength`]).
pub(super) const REFERENCE_CONTINENTAL_THICKNESS: f64 = 35e3;

/// Thermal age (Myr) at which lithosphere reaches its full thickness (plate model).
const FULL_STRENGTH_AGE: f64 = 100.0;

/// Thickness (m) of the hot, thin thermal lithosphere right after a thermotectonic event
/// (collision, suturing, accretion, the young belts of the start): young mobile belts and
/// former back-arcs, where collisions concentrate, have lithosphere 50–60 km thick (Hyndman,
/// Currie & Mazzotti 2005; Currie & Hyndman 2006).
const HOT_LITHOSPHERE_THICKNESS: f64 = 60e3;

/// Thickness (m) of cratonic lithosphere, towards which continental lithosphere on a depleted
/// keel ([`Crust::craton`]) re-thickens by conduction after a thermotectonic event (cratons:
/// 200–250 km, Hyndman, Currie & Mazzotti 2005); it also sets [`OROGENIC_HEALING_TIME`].
const CRATONIC_LITHOSPHERE_THICKNESS: f64 = 250e3;

/// Thickness (m) of the thermal plate of old sea floor (plate model: 95 km, Stein & Stein 1992;
/// 125 km, Parsons & Sclater 1977). Its elastic thickness is the reference of the strength
/// scale (100 Myr old ocean has strength 1), and fertile (not depleted) continental lithosphere
/// re-thickens only to it: below it small-scale convection removes the cold boundary layer of
/// any mantle that is not chemically buoyant (Parsons & McKenzie 1978; Jordan 1978).
const PLATE_THICKNESS: f64 = 110e3;

/// Temperature (°C) at the base of the thermal lithosphere (as in the plate model of the sea
/// floor; McKenzie, Jackson & Priestley 2005 use 1315 °C).
pub(super) const LITHOSPHERE_BASE_TEMPERATURE: f64 = 1330.0;

/// Temperature (°C) down to which quartz–feldspar crust is competent at plate-tectonic strain
/// rates (Burov & Diament 1995: ~350–400 °C).
const CRUST_COMPETENT_TEMPERATURE: f64 = 400.0;

/// Temperature (°C) down to which the olivine mantle lid is competent (Burov & Diament 1995:
/// ~700–750 °C).
const MANTLE_COMPETENT_TEMPERATURE: f64 = 700.0;

/// Strength of lithosphere with a full extension fabric ([`Crust::rifted`], #54) relative to
/// unfaulted lithosphere of the same thermal state and thickness: the mechanical part of a
/// rift's inherited weakness (its thermal part, the heating by stretching, is a separate
/// term). Faults and shear zones soften with strain to a fraction of their initial
/// friction and cohesion (Huismans & Beaumont 2003 use a reduction of the friction angle from
/// 15° to 2° in the brittle layer), and the stretched mantle lithosphere keeps a fabric that
/// weakens it for deformation along the rift (Tommasi & Vauchez 2001); the depth-integrated
/// strength, carried mostly by the ductile parts, falls less. Rifted margins and failed rifts
/// (aulacogens) are reactivated in later breakups and inverted in compression (Benue Trough,
/// Dniepr–Donets; Buiter & Torsvik 2014; Manatschal et al. 2015). Heals with
/// [`OROGENIC_HEALING_TIME`].
const RIFT_FABRIC_WEAKENING: f64 = 0.5;

/// Time constant (Myr) with which the thermotectonic deficit ([`Crust::orogenic`]) decays: the
/// first mode of conductive re-thickening of continental lithosphere towards
/// [`CRATONIC_LITHOSPHERE_THICKNESS`],
/// `L² / (π² κ)` with κ = 10⁻⁶ m²/s. Former back-arcs and mobile belts lose most of their
/// thermal anomaly and become strong within ~300 Myr (Currie & Hyndman 2006; the Appalachians,
/// last deformed ~300 Ma, are now nearly as cool as the adjacent craton). Slower than the
/// recovery of the thermal boundary layer after stretching or plume heating
/// ([`FULL_STRENGTH_AGE`]), which rebuilds only the plate-model thickness.
pub(super) const OROGENIC_HEALING_TIME: f64 = 200.0;

/// Thermotectonic age (Myr) of the oldest continental lithosphere at the start: the planet is
/// ~0.5 Gyr old at epoch 0 (~4.0 Ga), and its oldest crust formed ~4.4 Ga (Jack Hills zircons,
/// Wilde et al. 2001; the oldest rocks are ~4.0 Ga, Bowring & Williams 1999), so no continental
/// lithosphere can be older; cratons were only beginning to stabilise.
const INITIAL_MAX_THERMOTECTONIC_AGE: f64 = 400.0;

/// The thermotectonic deficit ([`Crust::orogenic`]) of initial continental lithosphere whose
/// cell has the craton term `craton` (0 to 1, see `generation::continents`): its thermotectonic
/// age grows with the craton term up to [`INITIAL_MAX_THERMOTECTONIC_AGE`] at the centres of the
/// craton seeds, and the deficit has decayed since then (`exp(−age/τ)`,
/// [`OROGENIC_HEALING_TIME`]). The old nuclei are nearly cratonic (~0.86 of full strength),
/// their edges half healed, and the seams between them, peninsulas and microcontinents are
/// young, hot mobile belts and accreted terranes (~0.2).
pub(super) fn initial_thermotectonic_deficit(craton: f64) -> f64 {
    let age = INITIAL_MAX_THERMOTECTONIC_AGE * craton.clamp(0.0, 1.0);
    math::exp(-age / OROGENIC_HEALING_TIME)
}

/// Thermal age (Myr) to which a plume reheats the lithosphere at its centre: the
/// thermal-rejuvenation model of hotspot swells (Detrick & Crough 1978; Crough 1983). Heat-flow
/// data suggest oceanic swells are reheated less (Von Herzen et al. 1989); continental plume
/// heads such as Afar clearly thin the lithosphere.
const PLUME_HEAD_THERMAL_AGE: f64 = 25.0;

/// Radius (rad, ~1000 km) of a plume head flattened below the lithosphere, ~2000 km across
/// (Campbell & Griffiths 1990; White & McKenzie 1989).
pub(super) const PLUME_HEAD_RADIUS: f64 = 0.157;

/// Radius (rad, ~500 km) heated by a plume's tail after its head stage: hotspot swells such as
/// Hawaii's are ~1000–1200 km wide (Crough 1983; Wessel 1993).
const PLUME_TAIL_RADIUS: f64 = 0.0785;

/// Age (Myr) of a plume up to which its head heats the lithosphere over [`PLUME_HEAD_RADIUS`]:
/// the head arrives over 10 Myr ([`Plume::head_growth`]) and spreads; its flood basalts erupt
/// within a few Myr (Courtillot & Renne 2003), and the ponded head is sheared off by the moving
/// plate. Afterwards only the tail heats ([`PLUME_TAIL_RADIUS`]); the lithosphere the head
/// heated keeps the reset where the plate carries it and cools from there (see
/// [`Crust::reheated`]).
const PLUME_HEAD_STAGE: f64 = 20.0;

/// Age (Myr) of a plume at which its head has arrived below the lithosphere
/// ([`Plume::head_growth`] reaches 1; its large igneous province erupts then,
/// `VolcanismParams::lip_age`).
const HEAD_ARRIVAL_AGE: f64 = 10.0;

/// Weakest lithosphere (the axis of a spreading ridge) relative to old lithosphere.
pub const MIN_STRENGTH: f64 = 0.05;

/// Half-width (rad, ~2200 km) of the band around the reference great circle in which a break may
/// form; the plate beyond it on either side moves as a rigid block.
const BAND_WIDTH: f64 = 0.35;

/// Capacity of links that cannot break (inside crust that is not cut, and to the blocks).
pub(super) const UNBREAKABLE: f64 = 1e12;

/// Strength of the lithosphere under `crust` relative to 100 Myr old sea floor, ∝ its
/// mechanical (elastic) thickness. The product of:
/// - the thermal term ([`thermal_strength`]): lithosphere thickens with the square root of its
///   thermal age (half-space cooling, saturating like the plate model), which is the sea-floor
///   age for oceanic crust, the time since formation for arcs and accreted belts, and the time
///   since the last stretching for continental crust (see `boundaries::stretch_rift`), or the
///   time since a plume last heated it, if younger ([`Crust::strength_age`]);
/// - for continental lithosphere, the continental term ([`continental_strength`], #214): its
///   elastic thickness from its thermotectonic state and keel on the same scale. Mobile belts,
///   sutures and accreted terranes are hot and thin (0.31, as weak as ~10 Myr old sea floor),
///   fertile continental lithosphere heals to ~0.63, and lithosphere on a cratonic keel to full
///   strength. Thick crust weakens it further; thin (stretched) crust only through its thermal
///   age and rift fabric, not lastingly (passive margins, once cool, are strong);
/// - the rift fabric ([`fabric_strength`]).
///
/// Cratons and old ocean are equally strong; non-cratonic continental lithosphere is about as
/// weak as young sea floor (quartz-rich crust over a thin mantle lid; Burov 2011; Jackson 2002;
/// Audet & Bürgmann 2011); rifted margins, lithosphere above and behind plumes, young arcs and
/// young sea floor are weak.
///
/// This is the one place where the strength history of the lithosphere is combined; code that
/// needs the strength of a sample (the breakup, splits, collision bands) should call it; the
/// deforming plates keep the recipe on which their viscosities are calibrated
/// (`Simulation::sheet_strength`).
///
/// This is the strength of the lithosphere's carried state, without the melt of a plume head
/// below it now ([`melt_strength`], #216), which depends on the position:
/// [`Simulation::lithosphere_strength`] and the breakup include it.
///
/// `lid` is the lithosphere's thickness relative to that over today's mantle (#208 step 2): a
/// hotter mantle thins the thermal lid and thickens the stiff dehydrated one (see [`Lid`]); it
/// scales the thermal term (see [`lid_strength`]).
///
/// `keel` (`keel.strength`, #274): the keel is the carried residue
/// ([`super::keel::carried_craton`]) instead of [`Crust::craton`].
pub(super) fn lithosphere_strength(crust: &Crust, time: f64, lid: Lid, keel: bool) -> f64 {
    let terms = StrengthTerms::of(crust, time, lid, keel);
    combine_strength(terms.thermal, terms.continental, crust.rifted, terms.melt)
}

/// The terms of [`lithosphere_strength`] that depend on more than [`Crust::rifted`], for the
/// view (see [`Simulation::lithosphere_strength_terms`]); [`combine_strength`] combines them.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct StrengthTerms {
    /// Relative thickness of the thermal boundary layer, from the thermal age
    /// ([`Crust::strength_age`], see [`thermal_strength`]), 0 to 1.
    pub thermal: f64,
    /// The continental term ([`continental_strength`]), 0 to 1 (1 for lithosphere not of
    /// continental origin).
    pub continental: f64,
    /// The melt term ([`melt_strength`]): the weakening by the pervasive melt of a plume head
    /// below the lithosphere now, 0 to 1 (1 without).
    pub melt: f64,
}

impl StrengthTerms {
    /// The terms without melt (see [`Simulation::lithosphere_strength_terms`] for those with).
    fn of(crust: &Crust, time: f64, lid: Lid, keel: bool) -> Self {
        let continental = if crust.is_continental_origin() {
            continental_strength(
                crust.orogenic,
                super::keel::effective_craton(crust, keel),
                crust.thickness,
            )
        } else {
            1.0
        };
        Self {
            thermal: lid_strength(crust.strength_age(time), lid, crust.is_continental_origin()),
            continental,
            melt: 1.0,
        }
    }
}

/// The thermal term of [`lithosphere_strength`] for lithosphere of thermal age `age` (Myr):
/// `√(age / FULL_STRENGTH_AGE)`, at most 1.
pub fn thermal_strength(age: f64) -> f64 {
    (age.max(0.0) / FULL_STRENGTH_AGE).sqrt().min(1.0)
}

/// [`thermal_strength`] over a mantle whose lithosphere is `lid` times as thick as over
/// today's (see [`Lid::strength_factor`]), at most 1; `continental` for continental-origin
/// lithosphere (see [`Lid::strength_factor_for`]).
pub(super) fn lid_strength(age: f64, lid: Lid, continental: bool) -> f64 {
    let strength = thermal_strength(age);
    if lid == Lid::REFERENCE {
        strength
    } else {
        (strength * lid.strength_factor_for(continental)).min(1.0)
    }
}

/// Effective elastic thickness (m) of lithosphere with a thermal thickness `lithosphere` (m) and
/// crust `crust` m thick: competent crust down to the [`CRUST_COMPETENT_TEMPERATURE`] isotherm
/// and a competent mantle lid from the Moho down to the [`MANTLE_COMPETENT_TEMPERATURE`]
/// isotherm, decoupled by the weak lower crust, so that `Te = (h_c³ + h_m³)^{1/3}` (Burov &
/// Diament 1995), with a conductive geotherm across the lithosphere. Crustal heat production
/// changes the ratio of two such thicknesses by less than 0.03 (`notes/issue-214/te.py`).
fn elastic_thickness(lithosphere: f64, crust: f64) -> f64 {
    let depth = |temperature: f64| lithosphere * temperature / LITHOSPHERE_BASE_TEMPERATURE;
    let competent_crust = depth(CRUST_COMPETENT_TEMPERATURE).min(crust);
    let mantle = (depth(MANTLE_COMPETENT_TEMPERATURE) - crust).max(0.0);
    math::cbrt(competent_crust.powi(3) + mantle.powi(3))
}

/// The continental term of [`lithosphere_strength`] for continental lithosphere with the
/// thermotectonic deficit `orogenic` ([`Crust::orogenic`], 0 to 1), the cratonic keel `craton`
/// ([`Crust::craton`], 0 to 1) and crust `thickness` m thick: its elastic thickness
/// ([`elastic_thickness`]) relative to that of old sea floor ([`PLATE_THICKNESS`], no crust),
/// at most 1, times `(h₀/h)²` for crust thicker than the reference.
///
/// The lithosphere is `L = L_ss − (L_ss − L₀)·orogenic` thick: [`HOT_LITHOSPHERE_THICKNESS`] L₀
/// right after a thermotectonic event, re-thickening by conduction (the deficit decays as
/// `exp(−t/τ)`, the first mode, [`OROGENIC_HEALING_TIME`]) towards `L_ss`, which is the plate
/// thickness for fertile lithosphere and [`CRATONIC_LITHOSPHERE_THICKNESS`] on a full keel
/// (linear in between). A fresh belt has no competent mantle lid (0.31; elastic thickness
/// < 20–30 km in Phanerozoic belts against 60–100 km under cratons, Audet & Bürgmann 2011);
/// fertile lithosphere heals to 0.63, cratonic to 1 within ~150 Myr.
///
/// The deficit is a proxy of thermotectonic reworking rather than a pure thermal anomaly: it is
/// set by collisions, sutures, accretion and the shortening of deforming plates, whose
/// lithosphere is also hydrated, metasomatised and carries shear zones and mantle fabric that
/// keep belts weak (Tommasi & Vauchez 2001; Heron, Pysklywec & Stephenson 2016). It heals with
/// one time constant, that of re-thickening to cratonic lithosphere, also where fertile
/// lithosphere would re-equilibrate thermally faster (~40 Myr for the plate thickness).
///
/// Thickened crust is weaker still: its radiogenic lower crust heats up within tens of Myr
/// after thickening (England & Thompson 1984) and replaces the strong mantle lid; the steady
/// geotherm of [`elastic_thickness`] does not capture this, so the term `(h₀/h)²` stands for it
/// (as the deforming plates use). Thin crust gets no extra term: over a cooled
/// mantle lid it is, if anything, stronger (capped at 1).
pub fn continental_strength(orogenic: f64, craton: f64, thickness: f64) -> f64 {
    let lithosphere = continental_lithosphere_thickness(orogenic, craton);
    let thickness = thickness.max(1.0);
    let reference = PLATE_THICKNESS * MANTLE_COMPETENT_TEMPERATURE / LITHOSPHERE_BASE_TEMPERATURE;
    let elastic = (elastic_thickness(lithosphere, thickness) / reference).min(1.0);
    if thickness > REFERENCE_CONTINENTAL_THICKNESS {
        elastic * (REFERENCE_CONTINENTAL_THICKNESS / thickness).powi(2)
    } else {
        elastic
    }
}

/// Thickness (m) of continental lithosphere with the thermotectonic deficit `orogenic` and the
/// cratonic keel `craton` (see [`continental_strength`]).
pub(super) fn continental_lithosphere_thickness(orogenic: f64, craton: f64) -> f64 {
    let steady = PLATE_THICKNESS
        + (CRATONIC_LITHOSPHERE_THICKNESS - PLATE_THICKNESS) * craton.clamp(0.0, 1.0);
    steady - (steady - HOT_LITHOSPHERE_THICKNESS) * orogenic.clamp(0.0, 1.0)
}

/// Thickness (m) of the lithosphere under `crust` at `time` that a plume finds when it
/// arrives, on the scale of the strength terms: the plate thickness ([`PLATE_THICKNESS`]), or
/// that of continental lithosphere from its thermotectonic state and keel
/// ([`continental_lithosphere_thickness`]), times the thermal term of its age since formation
/// or stretching ([`Crust::age`], [`thermal_strength`]) — not of the plume's own reheating,
/// which the head applies above itself before the breakup sees it.
fn unheated_lithosphere_thickness(crust: &Crust, time: f64, keel: bool) -> f64 {
    let steady = if crust.is_continental_origin() {
        continental_lithosphere_thickness(
            crust.orogenic,
            super::keel::effective_craton(crust, keel),
        )
    } else {
        PLATE_THICKNESS
    };
    steady * thermal_strength(crust.age(time))
}

/// How much of the lithosphere above the plume heads `plumes` is pervaded by melt at `r` now
/// (mantle frame), 0 to 1 (#216): 1 at the centre of a head at the peak of its magmatism.
///
/// Melt reaches the melt connectivity transition (~7 %) through a whole lithospheric column only
/// where large volumes cross it: below a plume head, whose large igneous province delivers
/// 10⁶–10⁷ km³, mostly as intrusions (underplate, sills), within a few Myr (Courtillot & Renne
/// 2003; Bryan & Ernst 2008). Tails move their melt through focused conduits: the lithosphere
/// below Hawaii keeps the elastic thickness of an unheated plate (Watts & ten Brink 1989; Watts
/// 2001), so tails pervade nothing (they still feed dykes, see [`magma_weakening`]).
///
/// The supply is a pulse centred on the head's arrival ([`HEAD_ARRIVAL_AGE`], when its large
/// igneous province erupts), `exp(−|age − 10 Myr| / τ)` with `τ = head_melt_time`
/// ([`TectonicParams::head_melt_time`]), and tapers like the head's flattened shape over
/// [`PLUME_HEAD_RADIUS`]. It is evaluated where the head is now and not carried with the
/// plate: melt bodies of 5–10 km freeze by conduction within `h²/(π²κ)` ≈ 0.3–1 Myr (latent heat
/// included), about one step, while the plate moves less than half a cell; lithosphere that
/// leaves the head, or a head whose magmatism ends, loses its melt within the step. The
/// lasting effect of the head, its heat, is carried ([`plume_heating_age`]). The largest supply
/// of all plumes counts.
pub(super) fn melt_supply(plumes: &[Plume], r: DVec3, head_melt_time: f64) -> f64 {
    let mut supply = 0.0f64;
    for plume in plumes {
        if plume.age >= PLUME_HEAD_STAGE
            || plume.peak_flux <= 0.0
            || r.dot(plume.position) <= math::cos(PLUME_HEAD_RADIUS)
        {
            continue;
        }
        let from_arrival = (plume.age - HEAD_ARRIVAL_AGE).abs();
        let pulse = if head_melt_time > 0.0 {
            math::exp(-from_arrival / head_melt_time)
        } else {
            0.0
        };
        let x = math::angle_between(r, plume.position) / PLUME_HEAD_RADIUS;
        supply = supply.max((1.0 - x * x).max(0.0) * pulse);
    }
    supply
}

/// The melt term of the lithosphere strength (#216): the factor (`pervaded` to 1) on the
/// depth-integrated strength of the lithosphere under `crust` at `time`, in sliding and closing
/// as in opening, where the plume heads pervade it with melt by `supply`
/// ([`melt_supply`]); `pervaded` is the strength of fully pervaded lithosphere
/// ([`TectonicParams::pervasive_melt_strength`]): `1 − supply · g · (1 − pervaded)`.
///
/// Partially molten rock loses most of its strength once its melt is interconnected
/// (Rosenberg & Handy 2005; Mei et al. 2002; Hirth & Kohlstedt 2003), and segregates melt into
/// bands that localise shear (Holtzman et al. 2003); melt at near-lithostatic pressure in the
/// fractures of the brittle lid lowers the effective normal stress on faults of every
/// orientation — the magmatic weakening that plume-induced subduction initiation needs (Ueda,
/// Gerya & Sobolev 2008; Gerya et al. 2015). Opening gains more: there dykes take up the
/// extension ([`magma_weakening`]).
///
/// `g` is the share of the head's melting the lithosphere allows: decompression melting stops
/// where the lithosphere is thicker than the melting depth `melting_depth` (m,
/// `VolcanismParams::melting_depth`), so that plume melt is channelled to thinner lithosphere
/// around cratonic keels (Thompson & Gibson 1991; Sleep 1997). `g = (Z − L)/(Z − L_plate)`,
/// from 1 for lithosphere no thicker than old sea floor ([`PLATE_THICKNESS`]: ocean, fertile
/// continents, belts) to 0 for a keel of the melting depth
/// ([`unheated_lithosphere_thickness`]; the carried keel with `keel`, #274). The volcanism
/// (`volcanism::lid_factor`) uses a fixed continental lid of its own, and the keel's only with
/// `keel.melting`.
pub fn melt_strength(
    crust: &Crust,
    time: f64,
    supply: f64,
    pervaded: f64,
    melting_depth: f64,
    keel: bool,
) -> f64 {
    if supply <= 0.0 || pervaded >= 1.0 {
        return 1.0;
    }
    let lithosphere = unheated_lithosphere_thickness(crust, time, keel);
    let gate = if melting_depth > PLATE_THICKNESS {
        ((melting_depth - lithosphere) / (melting_depth - PLATE_THICKNESS)).clamp(0.0, 1.0)
    } else if lithosphere < melting_depth {
        1.0
    } else {
        0.0
    };
    1.0 - supply.min(1.0) * gate * (1.0 - pervaded.max(0.0))
}

/// The extension-fabric term of [`lithosphere_strength`] for an extension fabric `rifted`
/// ([`Crust::rifted`], 0 to 1): 1 for unfaulted lithosphere, [`RIFT_FABRIC_WEAKENING`] for a
/// fresh rift.
pub fn fabric_strength(rifted: f64) -> f64 {
    1.0 - (1.0 - RIFT_FABRIC_WEAKENING) * rifted
}

/// [`lithosphere_strength`] from its terms (see [`StrengthTerms`]) and the extension fabric
/// ([`Crust::rifted`]): their product, at least [`MIN_STRENGTH`].
pub fn combine_strength(thermal: f64, continental: f64, rifted: f64, melt: f64) -> f64 {
    (thermal * continental * fabric_strength(rifted) * melt).max(MIN_STRENGTH)
}

/// The thermal age (Myr) to which `plume` reheats the lithosphere at `r` now, or `None` outside
/// its reach: a head heats and thins the lithosphere above it to the thickness of
/// [`PLUME_HEAD_THERMAL_AGE`] old lithosphere at its centre, tapering with the head's flattened
/// shape, `1 − (d/R)²`, back to the unaffected thickness at its edge ([`PLUME_HEAD_RADIUS`];
/// [`PLUME_TAIL_RADIUS`] after the head stage), in proportion to the plume's flux relative to
/// its peak (the head arriving, the plume fading at the end of its life). The age is the one
/// whose strength, `√(age / FULL_STRENGTH_AGE)`, is that relative thickness.
pub(super) fn plume_heating_age(plume: &Plume, r: DVec3) -> Option<f64> {
    let radius = if plume.age < PLUME_HEAD_STAGE {
        PLUME_HEAD_RADIUS
    } else {
        PLUME_TAIL_RADIUS
    };
    if r.dot(plume.position) <= math::cos(radius) || plume.peak_flux <= 0.0 {
        return None;
    }
    let x = math::angle_between(r, plume.position) / radius;
    let intensity = (plume.flux() / plume.peak_flux).clamp(0.0, 1.0);
    let centre = (PLUME_HEAD_THERMAL_AGE / FULL_STRENGTH_AGE).sqrt();
    let thickness = 1.0 - (1.0 - centre) * (1.0 - x * x).max(0.0) * intensity;
    (thickness < 1.0).then_some(FULL_STRENGTH_AGE * thickness * thickness)
}

/// The factor (`magma` to 1) on the depth-integrated strength for opening of the lithosphere
/// at `r` that the plumes `plumes` supply with magma now: dykes fed by a plume take up the
/// extension of the strong upper lithosphere, so that rifting needs only a fraction `magma`
/// ([`TectonicParams::magma_weakening`]) of the force of amagmatic rifting (Buck 2004, 2006;
/// Bialas, Buck & Qin 2010; dyking in the Afar and Main Ethiopian rifts: Kendall et al. 2005).
/// The melt comes from the plume head while it spreads below the lithosphere
/// ([`PLUME_HEAD_RADIUS`] during the head stage), later from the tail
/// ([`PLUME_TAIL_RADIUS`]); its supply tapers like the head's flattened shape and scales with
/// the plume's flux relative to its peak, as the heating does ([`plume_heating_age`]). Unlike
/// the heating it is not carried with the plate: it is where the melt is now (the mantle
/// frame). The weakest factor of all plumes counts.
pub(super) fn magma_weakening(plumes: &[Plume], r: DVec3, magma: f64) -> f64 {
    if magma >= 1.0 {
        return 1.0;
    }
    let mut factor = 1.0f64;
    for plume in plumes {
        let radius = magma_radius(plume);
        if r.dot(plume.position) <= math::cos(radius) || plume.peak_flux <= 0.0 {
            continue;
        }
        let x = math::angle_between(r, plume.position) / radius;
        let supply = (1.0 - x * x).max(0.0) * magma_intensity(plume);
        factor = factor.min(1.0 - (1.0 - magma.max(0.0)) * supply);
    }
    factor
}

/// The radius (rad) of the region that `plume` supplies with magma now (see
/// [`magma_weakening`]): its head during the head stage, its tail later.
pub(super) fn magma_radius(plume: &Plume) -> f64 {
    if plume.age < PLUME_HEAD_STAGE {
        PLUME_HEAD_RADIUS
    } else {
        PLUME_TAIL_RADIUS
    }
}

/// The plume's magma supply relative to its peak (the head arriving, the plume fading), 0 to 1.
fn magma_intensity(plume: &Plume) -> f64 {
    if plume.peak_flux <= 0.0 {
        return 0.0;
    }
    (plume.flux() / plume.peak_flux).clamp(0.0, 1.0)
}

/// The magma weakening ([`magma_weakening`]) of the strength in opening of a rift that `plume`
/// feeds with magma along its length (#51): the factor at the plume's centre, `magma` at full
/// supply.
pub(super) fn plume_rift_magma(plume: &Plume, magma: f64) -> f64 {
    if magma >= 1.0 {
        return 1.0;
    }
    1.0 - (1.0 - magma.max(0.0)) * magma_intensity(plume)
}

impl Simulation {
    /// The magma weakening ([`magma_weakening`]) at the world position `r` now.
    pub(super) fn magma_weakening_at(&self, r: DVec3) -> f64 {
        magma_weakening(self.mantle.plumes(), r, self.params.magma_weakening)
    }

    /// Plumes heat the lithosphere above them: the thermal age that sets its strength is reset
    /// on the crust samples at the surface (see [`plume_heating_age`], [`Crust::reheated`]),
    /// which carry it along with the plate and cool from there. Runs once per step,
    /// immediately before the plate events, so that splits see the heating of the plumes'
    /// current positions.
    pub(super) fn reheat_above_plumes(&mut self) {
        let time = self.time;
        for plume in self.mantle.plumes() {
            for cell in 0..self.mesh.len() as u32 {
                if let Some(age) = plume_heating_age(plume, self.mesh.vertex(cell)) {
                    let owner = self.owners[cell as usize];
                    if let Some(crust) =
                        self.plates[owner.plate as usize].crust[owner.local as usize].as_mut()
                    {
                        crust.reheat(time, age);
                    }
                }
            }
        }
    }

    /// The orogenic weakening of all crust samples (hidden ones too) decays over `dt` Myr (see
    /// [`OROGENIC_HEALING_TIME`]).
    pub(super) fn heal_orogenic_weakening(&mut self, dt: f64) {
        let factor = math::exp(-dt / OROGENIC_HEALING_TIME);
        for plate in &mut self.plates {
            for crust in plate.crust.iter_mut().flatten() {
                crust.heal_orogenic(factor);
            }
        }
    }

    /// The melt term ([`melt_strength`]) of the lithosphere under `crust` at the world
    /// position `r` now.
    pub(super) fn melt_strength_at(&self, crust: &Crust, r: DVec3) -> f64 {
        let params = &self.params;
        if params.pervasive_melt_strength >= 1.0 {
            return 1.0;
        }
        let supply = melt_supply(self.mantle.plumes(), r, params.head_melt_time);
        melt_strength(
            crust,
            self.time,
            supply,
            params.pervasive_melt_strength,
            params.volcanism.melting_depth,
            params.keel.strength(),
        )
    }

    /// Relative strength of the lithosphere at a world cell (see [`lithosphere_strength`]),
    /// with the melt of the plume heads below it now ([`melt_strength`]).
    pub fn lithosphere_strength(&self, cell: u32) -> f64 {
        let terms = self.lithosphere_strength_terms(cell);
        let crust = self.surface_crust(cell);
        combine_strength(terms.thermal, terms.continental, crust.rifted, terms.melt)
    }

    /// The terms of the strength of the lithosphere at a world cell that the view cannot
    /// rebuild from what it shows (see [`StrengthTerms`]), the melt term included.
    pub fn lithosphere_strength_terms(&self, cell: u32) -> StrengthTerms {
        let crust = self.surface_crust(cell);
        StrengthTerms {
            melt: self.melt_strength_at(&crust, self.mesh.vertex(cell)),
            ..StrengthTerms::of(
                &crust,
                self.time,
                self.coupling().lid,
                self.params.keel.strength(),
            )
        }
    }
}

/// The reference geometry of a break, standing in for the stress field.
#[derive(Clone, Copy, Debug)]
pub(super) enum Break {
    /// A great circle with the given normal; the positive part is on the side the normal points
    /// to.
    Circle { normal: DVec3 },
}

impl Break {
    /// The side of the break a point is on (true: positive) and its angular distance from it.
    pub(super) fn place(&self, r: DVec3) -> (bool, f64) {
        match *self {
            Break::Circle { normal } => {
                let offset = math::asin(r.dot(normal).clamp(-1.0, 1.0));
                (offset > 0.0, offset.abs())
            }
        }
    }
}

/// A flow network for the minimum cut (Dinic's algorithm).
pub(super) struct Network {
    /// Per edge: target node, residual capacity; edge `e ^ 1` is the reverse of edge `e`.
    to: Vec<u32>,
    capacity: Vec<f64>,
    /// Outgoing edges per node.
    edges: Vec<Vec<u32>>,
}

impl Network {
    pub(super) fn new(nodes: usize) -> Self {
        Self {
            to: Vec::new(),
            capacity: Vec::new(),
            edges: vec![Vec::new(); nodes],
        }
    }

    /// A link that can carry `capacity` in both directions.
    pub(super) fn link(&mut self, a: usize, b: usize, capacity: f64) {
        self.edges[a].push(self.to.len() as u32);
        self.to.push(b as u32);
        self.capacity.push(capacity);
        self.edges[b].push(self.to.len() as u32);
        self.to.push(a as u32);
        self.capacity.push(capacity);
    }

    /// Breadth-first levels from `source` in the residual network.
    fn levels(&self, source: usize) -> Vec<u32> {
        let mut level = vec![u32::MAX; self.edges.len()];
        level[source] = 0;
        let mut queue = VecDeque::from([source]);
        while let Some(node) = queue.pop_front() {
            for &edge in &self.edges[node] {
                let next = self.to[edge as usize] as usize;
                if self.capacity[edge as usize] > 0.0 && level[next] == u32::MAX {
                    level[next] = level[node] + 1;
                    queue.push_back(next);
                }
            }
        }
        level
    }

    /// Maximum flow from `source` to `sink`; afterwards, the nodes reachable from `source` in
    /// the residual network are its side of a minimum cut.
    pub(super) fn max_flow(&mut self, source: usize, sink: usize) -> f64 {
        let mut total = 0.0;
        loop {
            let level = self.levels(source);
            if level[sink] == u32::MAX {
                return total;
            }
            let mut next_edge = vec![0usize; self.edges.len()];
            loop {
                // One augmenting path along increasing levels (iterative depth-first search).
                let mut path: Vec<u32> = Vec::new();
                let mut node = source;
                while node != sink {
                    let mut advanced = false;
                    while next_edge[node] < self.edges[node].len() {
                        let edge = self.edges[node][next_edge[node]] as usize;
                        let target = self.to[edge] as usize;
                        if self.capacity[edge] > 0.0 && level[target] == level[node] + 1 {
                            path.push(edge as u32);
                            node = target;
                            advanced = true;
                            break;
                        }
                        next_edge[node] += 1;
                    }
                    if !advanced {
                        // Dead end: retreat.
                        let Some(edge) = path.pop() else {
                            break;
                        };
                        node = self.to[edge as usize ^ 1] as usize;
                        next_edge[node] += 1;
                    }
                }
                if node != sink {
                    break;
                }
                let flow = path
                    .iter()
                    .map(|&edge| self.capacity[edge as usize])
                    .fold(f64::INFINITY, f64::min);
                for &edge in &path {
                    self.capacity[edge as usize] -= flow;
                    self.capacity[edge as usize ^ 1] += flow;
                }
                total += flow;
            }
        }
    }

    /// Nodes reachable from `source` in the residual network.
    pub(super) fn reachable(&self, source: usize) -> Vec<bool> {
        self.levels(source)
            .into_iter()
            .map(|level| level != u32::MAX)
            .collect()
    }
}

impl Simulation {
    /// Whether `cell` touches a cell of another plate.
    pub(super) fn at_plate_boundary(&self, cell: u32) -> bool {
        let plate = self.owners[cell as usize].plate;
        self.mesh
            .neighbors(cell)
            .iter()
            .any(|&neighbor| self.owners[neighbor as usize].plate != plate)
    }

    /// The two parts of `plate` along its weakest lithosphere (see the module documentation):
    /// `Some((side, cost))` with `side[cell]` true on the positive part of `geometry`, for every
    /// cell of the plate, and the integrated strength of the break. The rigid blocks reach to
    /// `scale` (positive, negative side) times the usual distance from the reference break.
    /// `forced` cells are on the given side; cells with the same `rigid` id (other than
    /// `u32::MAX`) stay together. `None` if there is no consistent division.
    pub(super) fn weak_zone_cut(
        &self,
        plate: u32,
        geometry: &Break,
        scale: [f64; 2],
        forced: &[(u32, bool)],
        rigid: &[u32],
    ) -> Option<(Vec<bool>, f64)> {
        let cell_count = self.mesh.len();
        let cells: Vec<u32> = (0..cell_count as u32)
            .filter(|&cell| self.owners[cell as usize].plate == plate)
            .collect();
        let mut node = vec![u32::MAX; cell_count];
        for (index, &cell) in cells.iter().enumerate() {
            node[cell as usize] = index as u32;
        }
        // The rigid blocks beyond the band on either side (closer for a plate that does not
        // reach that far).
        let placed: Vec<(bool, f64)> = cells
            .iter()
            .map(|&cell| geometry.place(self.mesh.vertex(cell)))
            .collect();
        let reach = |positive: bool| {
            let farthest = placed
                .iter()
                .filter(|(side, _)| *side == positive)
                .map(|&(_, distance)| distance)
                .fold(0.0, f64::max);
            BAND_WIDTH.min(0.5 * farthest) * scale[usize::from(!positive)]
        };
        let (reach_positive, reach_negative) = (reach(true), reach(false));
        let mut seed: Vec<Option<bool>> = placed
            .iter()
            .map(|&(side, distance)| {
                let reach = if side { reach_positive } else { reach_negative };
                (reach > 0.0 && distance >= reach).then_some(side)
            })
            .collect();
        // Rigid crust reaching into both blocks is not a block (it would join them).
        let mut signs: HashMap<u32, (bool, bool)> = HashMap::default();
        for (index, &cell) in cells.iter().enumerate() {
            let id = rigid[cell as usize];
            if id != u32::MAX
                && let Some(side) = seed[index]
            {
                let entry = signs.entry(id).or_default();
                if side {
                    entry.0 = true;
                } else {
                    entry.1 = true;
                }
            }
        }
        for (index, &cell) in cells.iter().enumerate() {
            let id = rigid[cell as usize];
            if id != u32::MAX && signs.get(&id).is_some_and(|&(a, b)| a && b) {
                seed[index] = None;
            }
        }
        let mut forced_rigid: HashMap<u32, bool> = HashMap::default();
        for &(cell, side) in forced {
            let index = node[cell as usize];
            if index == u32::MAX {
                continue;
            }
            seed[index as usize] = Some(side);
            let id = rigid[cell as usize];
            if id != u32::MAX && *forced_rigid.entry(id).or_insert(side) != side {
                return None;
            }
        }
        // Blocks of rigid crust forced to one side.
        for (index, &cell) in cells.iter().enumerate() {
            if let Some(&side) = forced_rigid.get(&rigid[cell as usize]) {
                seed[index] = Some(side);
            }
        }
        if !seed.contains(&Some(true)) || !seed.contains(&Some(false)) {
            return None;
        }
        let strength: Vec<f64> = cells
            .iter()
            .map(|&cell| self.lithosphere_strength(cell))
            .collect();
        let (source, sink) = (cells.len(), cells.len() + 1);
        let mut network = Network::new(cells.len() + 2);
        for (index, &cell) in cells.iter().enumerate() {
            match seed[index] {
                Some(true) => network.link(source, index, UNBREAKABLE),
                Some(false) => network.link(index, sink, UNBREAKABLE),
                None => {}
            }
            let r = self.mesh.vertex(cell);
            for &neighbor in self.mesh.neighbors(cell) {
                let other = node[neighbor as usize];
                // Each link once.
                if other == u32::MAX || neighbor < cell {
                    continue;
                }
                let capacity = if rigid[cell as usize] != u32::MAX
                    && rigid[cell as usize] == rigid[neighbor as usize]
                {
                    UNBREAKABLE
                } else {
                    math::angle_between(r, self.mesh.vertex(neighbor))
                        * 0.5
                        * (strength[index] + strength[other as usize])
                };
                network.link(index, other as usize, capacity);
            }
        }
        let cost = network.max_flow(source, sink);
        if cost >= 0.5 * UNBREAKABLE {
            return None;
        }
        let reachable = network.reachable(source);
        let mut side = vec![false; cell_count];
        for (index, &cell) in cells.iter().enumerate() {
            side[cell as usize] = reachable[index];
        }
        Some((side, cost))
    }
}

#[cfg(test)]
mod tests {
    /// Today's mantle (1350 °C, fixed): these tests check the present-day mechanics, which
    /// the mantle coupling of #208 step 2 leaves unchanged there.
    fn reference_params() -> TectonicParams {
        let mut params = TectonicParams::default();
        params.thermal.start_temperature = 1350.0;
        params.thermal.evolve = false;
        params
    }

    use super::*;

    /// Plate 0 of old ocean with a young band along the meridian at azimuth `band` (radians)
    /// and its antipode, plate 1 a cap around −z (so that plate 0 has a boundary).
    fn banded_ocean(band: f64) -> Simulation {
        let mut simulation = Simulation::new(SphereMesh::icosphere(4), 1, reference_params(), 0);
        let band_normal = DVec3::new(-math::sin(band), math::cos(band), 0.0);
        for (local, crust) in simulation.plates[0].crust.iter_mut().enumerate() {
            let r = simulation.mesh.vertex(local as u32);
            let age = if r.dot(band_normal).abs() < 0.05 {
                1.0
            } else {
                250.0
            };
            *crust = Some(new_oceanic_crust(-age));
        }
        let cap: Vec<u32> = (0..simulation.mesh.len() as u32)
            .filter(|&cell| simulation.mesh.vertex(cell).z < -0.7)
            .collect();
        simulation.split_plate_cells(0, &cap).unwrap();
        simulation
    }

    fn equator_cell(simulation: &Simulation, azimuth: f64) -> u32 {
        let azimuth = azimuth.to_radians();
        simulation
            .mesh
            .nearest(DVec3::new(math::cos(azimuth), math::sin(azimuth), 0.0))
    }

    #[test]
    fn cuts_follow_young_lithosphere_not_the_great_circle() {
        // The reference great circle runs through the poles at azimuth 90°/270°; the young
        // band 15° off it, at 75°/255°.
        let simulation = banded_ocean(75f64.to_radians());
        let free = vec![u32::MAX; simulation.mesh.len()];
        let circle = Break::Circle { normal: DVec3::X };
        let side = simulation
            .weak_zone_cut(0, &circle, [1.0, 1.0], &[], &free)
            .map(|(side, _)| side)
            .expect("the plate can be divided");
        // Between the band and the great circle, the cut follows the band.
        for (before, after) in [(68.0, 84.0), (248.0, 264.0)] {
            assert_ne!(
                side[equator_cell(&simulation, before) as usize],
                side[equator_cell(&simulation, after) as usize],
                "{before}° and {after}° lie on different sides of the band"
            );
        }
        // Far from both, the sides are those of the reference circle's normal.
        assert!(side[equator_cell(&simulation, 0.0) as usize]);
        assert!(!side[equator_cell(&simulation, 180.0) as usize]);
        // Without the band, the cut follows the great circle.
        let mut uniform = banded_ocean(75f64.to_radians());
        for crust in uniform.plates[0].crust.iter_mut().flatten() {
            crust.birth = -250.0;
        }
        let side = uniform
            .weak_zone_cut(0, &circle, [1.0, 1.0], &[], &free)
            .map(|(side, _)| side)
            .unwrap();
        for azimuth in [10.0, 60.0, 80.0, 100.0, 120.0, 170.0] {
            let cell = equator_cell(&uniform, azimuth);
            assert_eq!(
                side[cell as usize],
                uniform.mesh.vertex(cell).x > 0.0,
                "{azimuth}°"
            );
        }
    }

    #[test]
    fn breaks_through_a_belt_are_cheaper_than_through_its_diluted_remains() {
        // An old continent with an orogenic belt a few cells wide along the meridian at azimuth
        // 75°, freshly deformed: a break along the belt costs little more than a quarter of one
        // through the craton. The same reworked lithosphere spread over a band three times as
        // wide (a third in each sample) saves little or nothing (a cratonic keel re-thickens a
        // third-reworked lithosphere to nearly full strength): it attracts breaks over much
        // shorter detours than a belt.
        let continent = |half_width: f64, orogenic: f64| {
            let mut simulation = banded_ocean(75f64.to_radians());
            // The prescribed keel of the fixture (#256), not the carried one (#274).
            simulation.params.keel.enabled = false;
            let band_normal = DVec3::new(
                -math::sin(75f64.to_radians()),
                math::cos(75f64.to_radians()),
                0.0,
            );
            for plate in 0..simulation.plates.len() {
                for local in 0..simulation.mesh.len() {
                    let r = simulation.mesh.vertex(local as u32);
                    let Some(crust) = simulation.plates[plate].crust[local].as_mut() else {
                        continue;
                    };
                    let belt = r.dot(band_normal).abs() < half_width;
                    *crust = Crust {
                        carbon: CrustCarbon::NONE,
                        thickness: 35_000.0,
                        density: crate::isostasy::CONTINENTAL_DENSITY,
                        birth: -1000.0,
                        floor_birth: NO_SEA_FLOOR,
                        excess_melt: 0.0,
                        sediment: 0.0,
                        layers: Layers::uniform(1.0),
                        moho_temperature: f64::NAN,
                        metasediment: 0.0,
                        orogeny: if belt { -400.0 } else { NO_OROGENY },
                        orogenic: if belt { orogenic } else { 0.0 },
                        craton: 1.0,
                        keel: crate::tectonics::keel::Keel::NONE,
                        rifted: 0.0,
                        reheated: NO_REHEATING,
                        cohort: Cohort::NONE,
                    };
                }
            }
            simulation
        };
        let circle = Break::Circle { normal: DVec3::X };
        let cost = |simulation: &Simulation| {
            let free = vec![u32::MAX; simulation.mesh.len()];
            simulation
                .weak_zone_cut(0, &circle, [1.0, 1.0], &[], &free)
                .map(|(_, cost)| cost)
                .expect("the plate can be divided")
        };
        let craton = cost(&continent(0.1, 0.0));
        let belt = cost(&continent(0.1, 1.0));
        let diluted = cost(&continent(0.3, 1.0 / 3.0));
        assert!(belt < 0.35 * craton, "{belt} / {craton}");
        assert!(diluted > 0.75 * craton, "{diluted} / {craton}");
        assert!(diluted <= craton, "{diluted} / {craton}");
    }

    #[test]
    fn rigid_crust_stays_whole_and_forced_cells_keep_their_side() {
        let simulation = banded_ocean(75f64.to_radians());
        // A block straddling the reference circle at the equator.
        let block = |r: DVec3| r.y > 0.9;
        let rigid: Vec<u32> = (0..simulation.mesh.len() as u32)
            .map(|cell| {
                if block(simulation.mesh.vertex(cell)) {
                    0
                } else {
                    u32::MAX
                }
            })
            .collect();
        let anchor = simulation.mesh.nearest(DVec3::Y);
        let circle = Break::Circle { normal: DVec3::X };
        let side = simulation
            .weak_zone_cut(0, &circle, [1.0, 1.0], &[(anchor, false)], &rigid)
            .map(|(side, _)| side)
            .unwrap();
        for cell in 0..simulation.mesh.len() as u32 {
            if block(simulation.mesh.vertex(cell)) {
                assert!(!side[cell as usize]);
            }
        }
        // Forced cells on both sides of one rigid block cannot be divided.
        let other = simulation
            .mesh
            .nearest(DVec3::new(0.1, 0.99, 0.0).normalize());
        assert!(
            simulation
                .weak_zone_cut(
                    0,
                    &circle,
                    [1.0, 1.0],
                    &[(anchor, false), (other, true)],
                    &rigid
                )
                .is_none()
        );
    }

    #[test]
    fn the_start_has_old_nuclei_and_young_belts() {
        // Craton nuclei: 400 Myr old, nearly healed; seams between them: fresh belts.
        let nucleus = initial_thermotectonic_deficit(1.0);
        assert!((nucleus - math::exp(-2.0f64)).abs() < 1e-12);
        assert_eq!(initial_thermotectonic_deficit(0.0), 1.0);
        assert!(initial_thermotectonic_deficit(0.5) > nucleus);
        // A new planet keeps both: some continental lithosphere is fresh and some old.
        let simulation = Simulation::new(SphereMesh::icosphere(4), 8, TectonicParams::default(), 1);
        let continental: Vec<Crust> = simulation
            .plates
            .iter()
            .flat_map(|plate| plate.crust.iter().flatten())
            .filter(|crust| crust.is_continental_origin())
            .copied()
            .collect();
        assert!(continental.iter().any(|crust| crust.orogenic > 0.9));
        assert!(
            continental
                .iter()
                .any(|crust| crust.orogenic < 0.3 && crust.craton > 0.6)
        );
        assert!(continental.iter().all(|crust| crust.orogeny == NO_OROGENY));
    }

    #[test]
    fn young_and_reworked_lithosphere_is_weak_and_cratons_are_not() {
        let old_ocean = new_oceanic_crust(-250.0);
        let young_ocean = new_oceanic_crust(-4.0);
        let craton = Crust {
            carbon: CrustCarbon::NONE,
            thickness: 35e3,
            density: crate::isostasy::CONTINENTAL_DENSITY,
            birth: -1000.0,
            floor_birth: NO_SEA_FLOOR,
            excess_melt: 0.0,
            sediment: 0.0,
            layers: Layers::uniform(1.0),
            moho_temperature: f64::NAN,
            metasediment: 0.0,
            orogeny: NO_OROGENY,
            orogenic: 0.0,
            craton: 1.0,
            keel: crate::tectonics::keel::Keel::NONE,
            rifted: 0.0,
            reheated: NO_REHEATING,
            cohort: Cohort::NONE,
        };
        let rifted = Crust {
            thickness: 20e3,
            birth: -4.0,
            floor_birth: -4.0,
            excess_melt: 0.0,
            ..craton
        };
        assert_eq!(
            lithosphere_strength(&old_ocean, 0.0, Lid::REFERENCE, false),
            1.0
        );
        assert_eq!(
            lithosphere_strength(&craton, 0.0, Lid::REFERENCE, false),
            1.0
        );
        assert!(lithosphere_strength(&young_ocean, 0.0, Lid::REFERENCE, false) < 0.25);
        assert!(lithosphere_strength(&rifted, 0.0, Lid::REFERENCE, false) < 0.25);
        // Thin crust is not weak once its lithosphere has cooled.
        let margin = Crust {
            thickness: 22e3,
            ..craton
        };
        assert_eq!(
            lithosphere_strength(&margin, 0.0, Lid::REFERENCE, false),
            1.0
        );
        // Fresh sutures have no competent mantle lid: as weak as ~10 Myr old sea floor, even
        // on a craton.
        let suture = Crust {
            orogeny: -400.0,
            orogenic: 1.0,
            thickness: 35e3,
            ..craton
        };
        let fresh = lithosphere_strength(&suture, 0.0, Lid::REFERENCE, false);
        assert!((0.28..0.34).contains(&fresh), "{fresh}");
        // Fertile lithosphere without a keel heals only to the strength of the plate
        // thickness: weaker than old sea floor.
        let fertile = Crust {
            craton: 0.0,
            keel: crate::tectonics::keel::Keel::NONE,
            ..craton
        };
        let healed = lithosphere_strength(&fertile, 0.0, Lid::REFERENCE, false);
        assert!((0.55..0.7).contains(&healed), "{healed}");
        // Thick crust is weaker.
        let thick = Crust {
            thickness: 50e3,
            ..fertile
        };
        assert!(lithosphere_strength(&thick, 0.0, Lid::REFERENCE, false) < 0.5 * healed);
    }

    #[test]
    fn orogenic_lithosphere_is_weak_in_proportion_to_its_share() {
        let craton = |orogenic: f64| Crust {
            carbon: CrustCarbon::NONE,
            thickness: 35_000.0,
            density: crate::isostasy::CONTINENTAL_DENSITY,
            birth: -1000.0,
            floor_birth: NO_SEA_FLOOR,
            excess_melt: 0.0,
            sediment: 0.0,
            layers: Layers::uniform(1.0),
            moho_temperature: f64::NAN,
            metasediment: 0.0,
            orogeny: if orogenic > 0.0 { -400.0 } else { NO_OROGENY },
            orogenic,
            craton: 1.0,
            keel: crate::tectonics::keel::Keel::NONE,
            rifted: 0.0,
            reheated: NO_REHEATING,
            cohort: Cohort::NONE,
        };
        let strength =
            |orogenic: f64| lithosphere_strength(&craton(orogenic), 0.0, Lid::REFERENCE, false);
        assert_eq!(strength(0.0), 1.0);
        assert!(strength(1.0) < 0.35);
        // The strength grows monotonically as the belt heals; a sample that received a tenth
        // of a belt is barely weakened, not like the belt.
        for step in 1..=10 {
            let orogenic = f64::from(step) / 10.0;
            assert!(strength(orogenic) <= strength(orogenic - 0.1));
        }
        assert!(strength(0.1) > 0.95);
    }

    #[test]
    fn plume_heads_thin_the_lithosphere_above_them() {
        let plume = |age: f64| Plume {
            position: DVec3::Z,
            age,
            lifetime: 200.0,
            peak_flux: 5e-3,
        };
        let at = |angle: f64| DVec3::new(math::sin(angle), 0.0, math::cos(angle));
        let strength = |plume: &Plume, r: DVec3| {
            plume_heating_age(plume, r).map_or(1.0, |age| (age / FULL_STRENGTH_AGE).sqrt())
        };
        let head = plume(15.0);
        // As thick as 25 Myr old lithosphere at the centre, unaffected from the head's edge on.
        assert!(
            (plume_heating_age(&head, DVec3::Z).unwrap() - PLUME_HEAD_THERMAL_AGE).abs() < 1e-9
        );
        let centre = strength(&head, DVec3::Z);
        assert!((centre - 0.5).abs() < 1e-9);
        assert_eq!(plume_heating_age(&head, at(PLUME_HEAD_RADIUS)), None);
        assert_eq!(plume_heating_age(&head, at(0.5)), None);
        let middle = strength(&head, at(0.5 * PLUME_HEAD_RADIUS));
        assert!(centre < middle && middle < 1.0);
        // A head that is still arriving heats less.
        assert!((strength(&plume(5.0), DVec3::Z) - 0.75).abs() < 1e-9);
        // After the head stage only the tail's narrower swell is heated, as strongly.
        let tail = plume(50.0);
        assert!((strength(&tail, DVec3::Z) - 0.5).abs() < 1e-9);
        assert_eq!(plume_heating_age(&tail, at(0.6 * PLUME_HEAD_RADIUS)), None);
        assert!(plume_heating_age(&tail, at(0.4 * PLUME_HEAD_RADIUS)).is_some());
        // A fading plume heats less.
        assert!(strength(&plume(190.0), DVec3::Z) > 0.5);
        // Reheating resets the strength age of old lithosphere; young lithosphere does not
        // become stronger, and a reset is never undone by a weaker heating.
        let mut old_ocean = new_oceanic_crust(-250.0);
        old_ocean.reheat(0.0, PLUME_HEAD_THERMAL_AGE);
        assert!((lithosphere_strength(&old_ocean, 0.0, Lid::REFERENCE, false) - 0.5).abs() < 1e-9);
        old_ocean.reheat(0.0, 80.0);
        assert!((lithosphere_strength(&old_ocean, 0.0, Lid::REFERENCE, false) - 0.5).abs() < 1e-9);
        let young_ocean = new_oceanic_crust(-4.0);
        let mut heated = young_ocean;
        heated.reheat(0.0, PLUME_HEAD_THERMAL_AGE);
        assert_eq!(
            lithosphere_strength(&heated, 0.0, Lid::REFERENCE, false),
            lithosphere_strength(&young_ocean, 0.0, Lid::REFERENCE, false)
        );
        // The heated lithosphere cools again: full strength 75 Myr later.
        assert!(lithosphere_strength(&old_ocean, 40.0, Lid::REFERENCE, false) < 1.0);
        assert_eq!(
            lithosphere_strength(&old_ocean, 75.0, Lid::REFERENCE, false),
            1.0
        );
    }

    #[test]
    fn plume_magma_weakens_the_head_while_the_plume_is_strong() {
        let plume = |age: f64| Plume {
            position: DVec3::Z,
            age,
            lifetime: 200.0,
            peak_flux: 5e-3,
        };
        let at = |angle: f64| DVec3::new(math::sin(angle), 0.0, math::cos(angle));
        let head = [plume(15.0)];
        // A tenth of the strength at the centre of a full head, none beyond it.
        assert!((magma_weakening(&head, DVec3::Z, 0.1) - 0.1).abs() < 1e-9);
        let middle = magma_weakening(&head, at(0.5 * PLUME_HEAD_RADIUS), 0.1);
        assert!(middle > 0.1 && middle < 1.0, "{middle}");
        assert_eq!(
            magma_weakening(&head, at(1.01 * PLUME_HEAD_RADIUS), 0.1),
            1.0
        );
        // Switched off.
        assert_eq!(magma_weakening(&head, DVec3::Z, 1.0), 1.0);
        // The tail feeds a narrower zone; an arriving head and a fading plume less magma.
        let tail = [plume(50.0)];
        assert!((magma_weakening(&tail, DVec3::Z, 0.1) - 0.1).abs() < 1e-9);
        assert_eq!(
            magma_weakening(&tail, at(0.6 * PLUME_HEAD_RADIUS), 0.1),
            1.0
        );
        assert!(magma_weakening(&[plume(5.0)], DVec3::Z, 0.1) > 0.5);
        assert!(magma_weakening(&[plume(195.0)], DVec3::Z, 0.1) > 0.5);
        // The weakest of several plumes counts.
        let both = [plume(15.0), plume(5.0)];
        assert!((magma_weakening(&both, DVec3::Z, 0.1) - 0.1).abs() < 1e-9);
    }

    #[test]
    fn plume_head_melt_pervades_thin_lithosphere_in_a_pulse_around_its_arrival() {
        let plume = |age: f64| Plume {
            position: DVec3::Z,
            age,
            lifetime: 200.0,
            peak_flux: 5e-3,
        };
        let at = |angle: f64| DVec3::new(math::sin(angle), 0.0, math::cos(angle));
        let tau = TectonicParams::default().head_melt_time;
        let supply = |age: f64, r: DVec3| melt_supply(&[plume(age)], r, tau);
        // Full at the centre when the head arrives, tapering to nothing at its edge.
        assert!((supply(HEAD_ARRIVAL_AGE, DVec3::Z) - 1.0).abs() < 1e-12);
        let middle = supply(HEAD_ARRIVAL_AGE, at(0.5 * PLUME_HEAD_RADIUS));
        assert!((middle - 0.75).abs() < 1e-9, "{middle}");
        assert_eq!(supply(HEAD_ARRIVAL_AGE, at(1.01 * PLUME_HEAD_RADIUS)), 0.0);
        // A pulse: e-folding with τ before and after the arrival, nothing from tails.
        let later = supply(HEAD_ARRIVAL_AGE + tau, DVec3::Z);
        assert!((later - math::exp(-1.0f64)).abs() < 1e-9, "{later}");
        assert!((supply(HEAD_ARRIVAL_AGE - tau, DVec3::Z) - later).abs() < 1e-9);
        assert!(supply(19.0, DVec3::Z) < 0.05);
        assert_eq!(supply(50.0, DVec3::Z), 0.0);
        // The strength factor: 0.3 for old ocean, fertile continent and belts at full supply,
        // none for a full keel thicker than the melting depth, none without supply.
        let params = TectonicParams::default();
        let factor = |crust: &Crust, supply: f64| {
            melt_strength(
                crust,
                0.0,
                supply,
                params.pervasive_melt_strength,
                params.volcanism.melting_depth,
                false,
            )
        };
        let old_ocean = new_oceanic_crust(-250.0);
        assert!((factor(&old_ocean, 1.0) - 0.3).abs() < 1e-12);
        assert!((factor(&old_ocean, 0.5) - 0.65).abs() < 1e-12);
        assert_eq!(factor(&old_ocean, 0.0), 1.0);
        let craton = Crust {
            carbon: CrustCarbon::NONE,
            thickness: 35e3,
            density: crate::isostasy::CONTINENTAL_DENSITY,
            birth: -1000.0,
            floor_birth: NO_SEA_FLOOR,
            sediment: 0.0,
            layers: Layers::uniform(1.0),
            moho_temperature: f64::NAN,
            metasediment: 0.0,
            orogeny: NO_OROGENY,
            orogenic: 0.0,
            craton: 1.0,
            keel: crate::tectonics::keel::Keel::NONE,
            rifted: 0.0,
            reheated: NO_REHEATING,
            cohort: Cohort::NONE,
            excess_melt: 0.0,
        };
        assert_eq!(factor(&craton, 1.0), 1.0);
        // The plume's own reheating does not open the keel to its melt.
        let mut heated = craton;
        heated.reheat(0.0, PLUME_HEAD_THERMAL_AGE);
        assert_eq!(factor(&heated, 1.0), 1.0);
        let fertile = Crust {
            craton: 0.0,
            keel: crate::tectonics::keel::Keel::NONE,
            ..craton
        };
        assert!((factor(&fertile, 1.0) - 0.3).abs() < 1e-12);
        // A half keel (180 km) is at the melting depth.
        let half = Crust {
            craton: 0.5,
            keel: crate::tectonics::keel::Keel::NONE,
            ..craton
        };
        assert!(factor(&half, 1.0) > 0.999);
        let belt = Crust {
            orogenic: 1.0,
            ..craton
        };
        assert!((factor(&belt, 1.0) - 0.3).abs() < 1e-12);
        // Switched off.
        assert_eq!(
            melt_strength(
                &old_ocean,
                0.0,
                1.0,
                1.0,
                params.volcanism.melting_depth,
                false
            ),
            1.0
        );
    }

    #[test]
    fn extension_fabric_weakens_heals_and_mixes_like_orogenic_weakening() {
        let craton = Crust {
            carbon: CrustCarbon::NONE,
            thickness: 35_000.0,
            density: crate::isostasy::CONTINENTAL_DENSITY,
            birth: -1000.0,
            floor_birth: NO_SEA_FLOOR,
            excess_melt: 0.0,
            sediment: 0.0,
            layers: Layers::uniform(1.0),
            moho_temperature: f64::NAN,
            metasediment: 0.0,
            orogeny: NO_OROGENY,
            orogenic: 0.0,
            craton: 1.0,
            keel: crate::tectonics::keel::Keel::NONE,
            rifted: 0.0,
            reheated: NO_REHEATING,
            cohort: Cohort::NONE,
        };
        let mut rift = craton;
        rift.mark_extension(0.4);
        assert!((rift.rifted - 0.4).abs() < 1e-12);
        rift.mark_extension(2.0);
        assert_eq!(rift.rifted, 1.0);
        assert_eq!(
            lithosphere_strength(&rift, 0.0, Lid::REFERENCE, false),
            RIFT_FABRIC_WEAKENING
        );
        // Oceanic crust carries none.
        let mut ocean = new_oceanic_crust(-50.0);
        ocean.mark_extension(1.0);
        assert_eq!(ocean.rifted, 0.0);
        ocean.mix_orogeny(NO_OROGENY, 0.0, 0.7, 0.0);
        assert_eq!(ocean.rifted, 0.0);
        // Mixed by mass on continental lithosphere.
        let mut mixed = craton;
        mixed.mix_orogeny(NO_OROGENY, 0.0, 0.3, 0.0);
        assert_eq!(mixed.rifted, 0.3);
        // Heals with the orogenic weakening.
        rift.heal_orogenic(math::exp(-1.0f64));
        assert!((rift.rifted - math::exp(-1.0f64)).abs() < 1e-12);
        let healed = lithosphere_strength(&rift, 0.0, Lid::REFERENCE, false);
        assert!(healed > RIFT_FABRIC_WEAKENING && healed < 1.0, "{healed}");
    }

    #[test]
    fn orogenic_weakening_heals_and_commutes_with_mixing() {
        let mut simulation = Simulation::new(SphereMesh::icosphere(3), 1, reference_params(), 0);
        for crust in simulation.plates[0].crust.iter_mut().flatten() {
            crust.orogenic = 1.0;
        }
        for _ in 0..200 {
            simulation.heal_orogenic_weakening(1.0);
        }
        for crust in simulation.plates[0].crust.iter().flatten() {
            assert!((crust.orogenic - math::exp(-1.0f64)).abs() < 1e-9);
        }
        // A belt 200 Myr after its orogeny: fertile lithosphere is still weak, lithosphere on a
        // cratonic keel has regained its full strength.
        let belt = Crust {
            carbon: CrustCarbon::NONE,
            thickness: 35e3,
            density: crate::isostasy::CONTINENTAL_DENSITY,
            birth: -1000.0,
            floor_birth: NO_SEA_FLOOR,
            excess_melt: 0.0,
            sediment: 0.0,
            layers: Layers::uniform(1.0),
            moho_temperature: f64::NAN,
            metasediment: 0.0,
            orogeny: -200.0,
            orogenic: math::exp(-1.0f64),
            craton: 0.0,
            keel: crate::tectonics::keel::Keel::NONE,
            rifted: 0.0,
            reheated: NO_REHEATING,
            cohort: Cohort::NONE,
        };
        let healed = lithosphere_strength(&belt, 0.0, Lid::REFERENCE, false);
        assert!(healed > 0.45 && healed < 0.55, "{healed}");
        let cratonic = lithosphere_strength(
            &Crust {
                craton: 1.0,
                keel: crate::tectonics::keel::Keel::NONE,
                ..belt
            },
            0.0,
            Lid::REFERENCE,
            false,
        );
        assert_eq!(cratonic, 1.0);
        // The decay is linear, so the orogenic mass decays exactly: the mixing by mass
        // (which conserves it) commutes with the healing.
        let mass = |simulation: &Simulation| -> f64 {
            simulation.plates[0]
                .crust
                .iter()
                .flatten()
                .map(|crust| crust.thickness * crust.density * crust.orogenic)
                .sum()
        };
        let before = mass(&simulation);
        simulation.heal_orogenic_weakening(37.0);
        let expected = before * math::exp(-37.0 / OROGENIC_HEALING_TIME);
        assert!((mass(&simulation) / expected - 1.0).abs() < 1e-12);
    }

    #[test]
    fn splits_see_only_the_heating_carried_by_the_crust() {
        // A plume above old ocean: before the reheating ran, the lithosphere above it is not
        // weakened (there is no field in the mantle frame any more); afterwards it is.
        let mut simulation = banded_ocean(75f64.to_radians());
        // Without the head's melt (#216; see `plume_head_melt_*`), which is in the mantle frame.
        simulation.params.pervasive_melt_strength = 1.0;
        let position = DVec3::new(0.0, 1.0, 0.0);
        simulation.mantle.insert_plume(Plume {
            position,
            age: 15.0,
            lifetime: 200.0,
            peak_flux: 5e-3,
        });
        let cell = simulation.mesh.nearest(position);
        assert_eq!(simulation.lithosphere_strength(cell), 1.0);
        simulation.reheat_above_plumes();
        assert!((simulation.lithosphere_strength(cell) - 0.5).abs() < 0.05);
        // The plume dies: the lithosphere keeps the reset and cools.
        simulation.mantle = mantle::MantleFlow::new(simulation.params.mantle.clone());
        simulation.time += 30.0;
        simulation.reheat_above_plumes();
        let strength = simulation.lithosphere_strength(cell);
        assert!(strength > 0.5 && strength < 1.0, "{strength}");
    }

    #[test]
    fn steps_carry_plume_heating_with_the_plate() {
        let mut params = reference_params();
        // No new plumes, so that every reset after the plume died was carried by the crust.
        params.mantle.plume_interval = 1e12;
        let mut simulation = Simulation::new(SphereMesh::icosphere(4), 4, params, 1);
        let position = DVec3::new(0.3, 0.2, 0.9).normalize();
        simulation.mantle.insert_plume(Plume {
            position,
            age: 12.0,
            lifetime: 200.0,
            peak_flux: 5e-3,
        });
        for _ in 0..5 {
            simulation.step(1.0);
        }
        // The lithosphere above the plume was heated by this step's reheating.
        let above = simulation.surface_crust(simulation.mesh.nearest(position));
        assert!(above.reheated > NO_REHEATING);
        // The plume dies; the heated samples keep their reset (a field in the mantle frame
        // would leave nothing), move with their plates and cool: none is weakened by it 80 Myr
        // later.
        simulation.mantle = mantle::MantleFlow::new(simulation.params.mantle.clone());
        for _ in 0..20 {
            simulation.step(1.0);
        }
        let heated: Vec<Crust> = simulation
            .plates
            .iter()
            .flat_map(|plate| plate.crust.iter().flatten().copied())
            .filter(|crust| crust.reheated > NO_REHEATING)
            .collect();
        assert!(heated.len() >= 10, "{}", heated.len());
        assert!(
            heated
                .iter()
                .any(|crust| crust.strength_age(simulation.time) < FULL_STRENGTH_AGE)
        );
        let later = simulation.time + 80.0;
        assert!(heated.iter().all(|crust| {
            crust.strength_age(later) >= FULL_STRENGTH_AGE || crust.age(later) < FULL_STRENGTH_AGE
        }));
    }
}
