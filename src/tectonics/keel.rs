//! Cratonic keels that form during the run (#274): the residue of mantle melting that every
//! crust sample carries in its lithospheric mantle.
//!
//! Mantle that melts by decompression leaves a dry, depleted residue: under a ridge the column
//! from the depth where melting starts ([`melting_depth`]) to the Moho, less the melt that
//! became the crust. A sample carries the thickness of that residue below its Moho and the
//! melt mass taken from it ([`Keel`]), formed by the model's own melting law (ridges, plumes,
//! rifts, the asthenosphere that replaces foundered roots), thickened and thinned with the
//! lithosphere (the thin sheet's transport, diffuse shortening, rift stretching), kept by
//! whole samples that change plate and lost with subducted samples. The residue belongs to the
//! lithosphere, not to the crust: crust added on top, eroded or foundered leaves it alone.
//!
//! Damp, fertile mantle below a plate is held at the plate thickness by small-scale
//! convection; dry residue is not (Jordan 1978; Korenaga 2003; Lee, Luffi & Chin 2011).
//! Continental lithosphere whose dry layer (crust and residue) reaches deeper than a normal
//! plate ([`PLATE_THICKNESS`]) can cool to that depth, up to the observed limit of cratonic
//! lithosphere ([`CRATONIC_LITHOSPHERE_THICKNESS`]): a keel. The keel replaces the prescribed
//! [`Crust::craton`] of #256 in the strength, the geotherm and the melting under the lid (each
//! with a switch, [`KeelParams`]). A hot mantle's residue (~100 km at 1575 °C) doubled by
//! shortening is a keel; today's (~56 km) is not, so keels are Archean because of the mantle
//! temperature, not because of a rule. Plan and physics: `notes/issue-274/`.

use crate::isostasy::MANTLE_DENSITY;

use super::Simulation;
use super::crust::{Crust, normal_ridge_thickness, ridge_crust_density};
use super::eclogite::REFERENCE_MANTLE_TEMPERATURE;
use super::underplating::melting_depth;
use super::weak_zones;

/// Thickness (m) of the thermal plate of old sea floor and of fertile continental lithosphere
/// (`weak_zones`).
pub const PLATE_THICKNESS: f64 = 110e3;

/// Thickness (m) of cratonic lithosphere (`weak_zones`): the observed limit of keels
/// (200–250 km; mantle tractions and convective erosion bound roots at ~225–300 km, which the
/// model does not resolve). Residue below it is eroded ([`Simulation::cap_keels`]).
pub const CRATONIC_LITHOSPHERE_THICKNESS: f64 = 250e3;

/// Crust thickness (m) with which the log and the evaluation judge whether the residue of the
/// start alone makes a keel ([`Keel::initial`] ≥ 115 km: a nucleus of #256).
pub const NUCLEUS_CRUST: f64 = 35e3;

/// The residue of mantle melting in the sample's lithospheric mantle (#274). Per unit area of
/// the sample, like [`Crust::thickness`]: a share `s` of a column carries `keel * s`; two
/// columns stacked on one area add.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Keel {
    /// Thickness (m) of dry residue mantle below the sample's Moho. The dry layer's base lies
    /// at `crust.thickness + keel.thickness`.
    pub thickness: f64,
    /// Melt mass (kg/m²) extracted from it: `ρ_m ∫ F dz`, the conserved quantity (melt out =
    /// residue in). Only the log and the view read it.
    pub melt: f64,
    /// The part of `thickness` (m) that was there at the start of the run. A diagnostic: moved
    /// and lost by the same rules, read by nothing but the log and the dump.
    pub initial: f64,
}

impl Keel {
    /// No residue.
    pub const NONE: Self = Self {
        thickness: 0.0,
        melt: 0.0,
        initial: 0.0,
    };

    /// The residue of a ridge whose crust has the mass `melt` kg/m², over mantle of potential
    /// temperature `potential` (°C): the melting column from [`melting_depth`] up, less the melt
    /// that left it, `z_s − m/ρ_m` (at least 0), depleted by exactly that melt. 55.6 km under
    /// normal crust of today's mantle, 99.6 km at 1575 °C. Slow ridges make less crust (the top
    /// of the column does not melt), so their residue is slightly thicker.
    pub fn ridge(melt: f64, potential: f64) -> Self {
        let melt = melt.max(0.0);
        Self {
            thickness: (melting_depth(potential) - melt / MANTLE_DENSITY).max(0.0),
            melt,
            initial: 0.0,
        }
    }

    /// The residue left by `melt` kg/m² of decompression melt of asthenosphere (plumes, rifts,
    /// the mantle replacing foundered roots) over mantle of `potential` °C: at the ridge column's
    /// mean depletion ([`mean_melt_fraction`]), `m (1 − F̄) / (ρ_m F̄)`. A lower bound: the
    /// melting zone's geometry gives more, and plumes start to melt deeper.
    pub fn of_melt(melt: f64, potential: f64) -> Self {
        let fraction = mean_melt_fraction(potential);
        if melt <= 0.0 || fraction <= 0.0 {
            return Self::NONE;
        }
        Self {
            thickness: melt * (1.0 - fraction) / (MANTLE_DENSITY * fraction),
            melt,
            initial: 0.0,
        }
    }

    /// The residue under the initial continents: at least a ridge's of the start's mantle,
    /// and a full keel (dry base at [`CRATONIC_LITHOSPHERE_THICKNESS`]) on the nuclei of #256,
    /// linear in their craton term `craton` in between, under crust `crust` m thick. All of it
    /// counts as [`Keel::initial`].
    pub fn initial_continent(crust: f64, craton: f64, potential: f64) -> Self {
        let fraction = mean_melt_fraction(potential);
        let ridge = Self::ridge(ridge_melt(potential), potential).thickness;
        let full = (CRATONIC_LITHOSPHERE_THICKNESS - crust.max(0.0)).max(ridge);
        let thickness = ridge + (full - ridge) * craton.clamp(0.0, 1.0);
        Self {
            thickness,
            melt: if fraction < 1.0 {
                MANTLE_DENSITY * thickness * fraction / (1.0 - fraction)
            } else {
                0.0
            },
            initial: thickness,
        }
    }

    /// Mean melt fraction of the original column, `melt / (melt + ρ_m thickness)`: 0.10 for
    /// today's ridges, 0.19 at 1575 °C; 0 without residue.
    pub fn melt_fraction(&self) -> f64 {
        let total = self.melt + MANTLE_DENSITY * self.thickness;
        if total > 0.0 { self.melt / total } else { 0.0 }
    }

    /// Whether every field is finite and not negative, and the initial part is at most the
    /// whole (to rounding).
    #[cfg(test)]
    pub fn is_valid(&self) -> bool {
        self.thickness.is_finite()
            && self.melt.is_finite()
            && self.initial.is_finite()
            && self.thickness >= 0.0
            && self.melt >= 0.0
            && self.initial >= 0.0
            && self.initial <= self.thickness * (1.0 + 1e-9) + 1e-9
    }
}

impl std::ops::Add for Keel {
    type Output = Self;
    fn add(self, other: Self) -> Self {
        Self {
            thickness: self.thickness + other.thickness,
            melt: self.melt + other.melt,
            initial: self.initial + other.initial,
        }
    }
}

impl std::ops::AddAssign for Keel {
    fn add_assign(&mut self, other: Self) {
        *self = *self + other;
    }
}

impl std::ops::Sub for Keel {
    type Output = Self;
    fn sub(self, other: Self) -> Self {
        Self {
            thickness: self.thickness - other.thickness,
            melt: self.melt - other.melt,
            initial: self.initial - other.initial,
        }
    }
}

impl std::ops::SubAssign for Keel {
    fn sub_assign(&mut self, other: Self) {
        *self = *self - other;
    }
}

impl std::ops::Mul<f64> for Keel {
    type Output = Self;
    fn mul(self, factor: f64) -> Self {
        Self {
            thickness: self.thickness * factor,
            melt: self.melt * factor,
            initial: self.initial * factor,
        }
    }
}

/// Melt mass (kg/m²) of a ridge spreading faster than a few cm/yr over mantle of `potential`
/// °C: `h_r ρ_r`.
fn ridge_melt(potential: f64) -> f64 {
    let excess = potential - REFERENCE_MANTLE_TEMPERATURE;
    normal_ridge_thickness(excess) * ridge_crust_density(excess)
}

/// Mean melt fraction of the melting column under a ridge over mantle of `potential` °C,
/// `h_r ρ_r / (z_s ρ_m)`: 0.10 today, 0.19 at 1575 °C (0 below the solidus, at most 1).
pub fn mean_melt_fraction(potential: f64) -> f64 {
    let depth = melting_depth(potential);
    if depth <= 0.0 {
        return 0.0;
    }
    (ridge_melt(potential) / (depth * MANTLE_DENSITY)).clamp(0.0, 1.0)
}

/// Depth (m) of the base of the dry layer of `crust`: crust and residue.
pub fn dry_base(crust: &Crust) -> f64 {
    crust.thickness.max(0.0) + crust.keel.thickness
}

/// The steady thickness (m) of the lithosphere under `crust` that its keel allows:
/// `clamp(crust + residue, PLATE_THICKNESS, CRATONIC_LITHOSPHERE_THICKNESS)` (`L_ss`).
pub fn steady_lithosphere(crust: &Crust) -> f64 {
    dry_base(crust).clamp(PLATE_THICKNESS, CRATONIC_LITHOSPHERE_THICKNESS)
}

/// The keel of `crust` on the scale of [`Crust::craton`] (0 to 1): `(L_ss − 110 km) / 140 km`.
pub fn carried_craton(crust: &Crust) -> f64 {
    (steady_lithosphere(crust) - PLATE_THICKNESS)
        / (CRATONIC_LITHOSPHERE_THICKNESS - PLATE_THICKNESS)
}

/// The current thickness (m) of the continental lithosphere under `crust` with its keel and
/// its thermotectonic deficit (`L = L_ss − (L_ss − 60 km)·orogenic`).
pub fn lithosphere(crust: &Crust) -> f64 {
    weak_zones::continental_lithosphere_thickness(crust.orogenic, carried_craton(crust))
}

/// Parameters of the keels (prefix `keel.` in `--set`; 0 is off).
#[derive(Clone, Debug, PartialEq)]
pub struct KeelParams {
    /// Whether samples carry the residue (`keel.enabled=0`: main as before #274, bit for bit;
    /// [`Crust::craton`] is read). The couplings need it; with all of them off the residue is
    /// carried and logged but read by nothing (the passive state: main's dynamics).
    pub enabled: bool,
    /// The keel sets the strength (breakup proxy, collision bands, splits, plume melt gate)
    /// instead of [`Crust::craton`].
    pub strength: bool,
    /// With `strength`: the thin sheet's strength gains the keel's elastic thickness too (off by
    /// default: it stiffened fresh collision belts, #274).
    pub sheet: bool,
    /// The keel sets the thickness of the continental lithosphere of the geotherm (#298):
    /// heat flow out of the mantle and the Moho temperature.
    pub heat_flow: bool,
    /// Plumes, rifts and the asthenosphere replacing foundered roots melt below the keel's lid
    /// where it is thicker than the fixed continental lid.
    pub melting: bool,
    /// In collisions and merges without a free vertex, the lower plate's residue is thrust
    /// under the upper plate instead of subducting (a bracket of the unresolved ambiguity).
    pub underthrust: bool,
}

impl Default for KeelParams {
    fn default() -> Self {
        // The evaluation of #274 (`notes/issue-274/results.md`): with shortening alone few
        // keels form (the census), so the lower plate's residue is thrust under the upper one;
        // the sheet's gain stiffened fresh belts by 12 points, so it is off.
        Self {
            enabled: true,
            strength: true,
            sheet: false,
            heat_flow: true,
            melting: true,
            underthrust: true,
        }
    }
}

impl KeelParams {
    /// Sets the parameter `name` (without the `keel.` prefix; off for 0).
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        let on = value != 0.0;
        match name {
            "enabled" => self.enabled = on,
            "strength" => self.strength = on,
            "sheet" => self.sheet = on,
            "heat_flow" => self.heat_flow = on,
            "melting" => self.melting = on,
            "underthrust" => self.underthrust = on,
            _ => anyhow::bail!("unknown keel parameter {name}"),
        }
        Ok(())
    }

    /// Whether the keel sets the strength.
    pub fn strength(&self) -> bool {
        self.enabled && self.strength
    }

    /// Whether the keel strengthens the thin sheet.
    pub fn sheet(&self) -> bool {
        self.strength() && self.sheet
    }

    /// Whether the keel sets the geotherm's lithosphere.
    pub fn heat_flow(&self) -> bool {
        self.enabled && self.heat_flow
    }

    /// Whether melting sees the keel's lid.
    pub fn melting(&self) -> bool {
        self.enabled && self.melting
    }

    /// Whether collisions and merges thrust the lower residue under the upper plate.
    pub fn underthrust(&self) -> bool {
        self.enabled && self.underthrust
    }
}

/// The craton term that the strength, the geotherm and the melting read for `crust`: the
/// carried keel ([`carried_craton`]) with `keel`, else the prescribed [`Crust::craton`].
pub fn effective_craton(crust: &Crust, keel: bool) -> f64 {
    if keel {
        carried_craton(crust)
    } else {
        crust.craton
    }
}

/// The books of the residue (#274), summed over samples (m and kg/m² summed over samples;
/// each sample stands for about one cell): inventory = initial + sources − sinks, with the
/// transfers booked on both sides so that a dropped or doubled share shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct KeelFlows {
    /// At the start (initial continents and sea floor).
    pub initial: Keel,
    /// Sources: new sea floor, plume crust, rift melt, melt of the asthenosphere replacing
    /// foundered roots.
    pub ridge: Keel,
    pub plume: Keel,
    pub rift: Keel,
    pub delamination: Keel,
    /// Sinks: subducted samples, collisions (the lower plate's lithosphere subducts), merges
    /// (without `underthrust`, or without a free vertex), removed and replaced samples, and the
    /// erosion of residue below the cratonic limit.
    pub subducted: Keel,
    pub collision_lost: Keel,
    pub merge_lost: Keel,
    pub removed: Keel,
    pub capped: Keel,
    /// Transfers: consumed with the lower sample of diffuse shortening (and of collisions and
    /// merges with `underthrust`), and received by the samples the crust went to.
    pub consumed: Keel,
    pub received: Keel,
    /// For information only (already in `consumed − received`, so not in
    /// [`KeelFlows::expected`]): the consumed residue that found no receiver (additions
    /// without a receiver, rounding, underthrust merges without a free vertex).
    pub transfer_lost: Keel,
}

impl KeelFlows {
    /// The inventory these books expect.
    pub fn expected(&self) -> Keel {
        self.initial + self.ridge + self.plume + self.rift + self.delamination
            - self.subducted
            - self.collision_lost
            - self.merge_lost
            - self.removed
            - self.capped
            - self.consumed
            + self.received
    }
}

impl Simulation {
    /// The residue in all samples of all plates, hidden ones included (m and kg/m² summed over
    /// samples), and of the continental-origin samples.
    pub fn keel_inventory(&self) -> (Keel, Keel) {
        let mut all = Keel::NONE;
        let mut continental = Keel::NONE;
        for crust in self.plates.iter().flat_map(|p| p.crust.iter().flatten()) {
            all += crust.keel;
            if crust.is_continental_origin() {
                continental += crust.keel;
            }
        }
        (all, continental)
    }

    /// The books of the residue so far.
    #[cfg(test)]
    pub fn keel_flows(&self) -> KeelFlows {
        self.keel_flows
    }

    /// Whether samples carry the residue.
    pub(super) fn keel_enabled(&self) -> bool {
        self.params.keel.enabled
    }

    /// Sets the initial residue of every sample (the start): sea floor gets its ridge's (of the
    /// start's mantle), continents the residue of [`Keel::initial_continent`]. Only the
    /// continents' counts as [`Keel::initial`]: the diagnostic separates the continental
    /// lithosphere of the start from what forms during the run, and arcs built on the start's
    /// sea floor form during the run. Nothing without [`KeelParams::enabled`].
    pub(super) fn set_initial_keels(&mut self) {
        if !self.keel_enabled() {
            return;
        }
        let potential = self.params.thermal.start_temperature;
        let mut total = Keel::NONE;
        for crust in self
            .plates
            .iter_mut()
            .flat_map(|p| p.crust.iter_mut().flatten())
        {
            crust.keel = if crust.is_continental_origin() {
                Keel::initial_continent(crust.thickness, crust.craton, potential)
            } else {
                Keel::ridge(crust.mass(), potential)
            };
            total += crust.keel;
        }
        self.keel_flows.initial = total;
    }

    /// Erodes the residue below the cratonic limit: where the dry base lies deeper than
    /// [`CRATONIC_LITHOSPHERE_THICKNESS`], all three numbers are scaled so that it is at the
    /// limit, and the rest is booked as capped. Once per step.
    pub(super) fn cap_keels(&mut self) {
        if !self.keel_enabled() {
            return;
        }
        let mut capped = Keel::NONE;
        for crust in self
            .plates
            .iter_mut()
            .flat_map(|p| p.crust.iter_mut().flatten())
        {
            let room = (CRATONIC_LITHOSPHERE_THICKNESS - crust.thickness.max(0.0)).max(0.0);
            if crust.keel.thickness > room {
                let kept = crust.keel * (room / crust.keel.thickness);
                capped += crust.keel - kept;
                crust.keel = kept;
            }
        }
        self.keel_flows.capped += capped;
    }

    /// Books residue added by a source.
    pub(super) fn book_keel(&mut self, source: KeelSource, keel: Keel) {
        let flows = &mut self.keel_flows;
        match source {
            KeelSource::Plume => flows.plume += keel,
            KeelSource::Rift => flows.rift += keel,
            KeelSource::Delamination => flows.delamination += keel,
        }
    }

    /// The log line of the keels (#274): coverage of the continental crust by the steady and
    /// current lithosphere, for all residue and for residue formed during the run, the mean
    /// melt fraction of continental keels, the oceanic residue and the books.
    ///
    /// `None` without [`KeelParams::enabled`].
    pub fn keel_summary(&self) -> Option<String> {
        if !self.keel_enabled() {
            return None;
        }
        let mut continental = 0.0f64;
        let (mut steady150, mut steady200, mut now150, mut now200) = (0.0, 0.0, 0.0, 0.0);
        let (mut formed150, mut formed_now150, mut nucleus) = (0.0, 0.0, 0.0);
        let (mut fraction, mut keeled) = (0.0, 0.0f64);
        let (mut oceanic, mut oceanic_count) = (0.0, 0.0f64);
        for cell in 0..self.mesh.len() as u32 {
            let crust = self.surface_crust(cell);
            if !crust.is_continental_origin() {
                oceanic += crust.keel.thickness;
                oceanic_count += 1.0;
                continue;
            }
            continental += 1.0;
            let steady = steady_lithosphere(&crust);
            let now = lithosphere(&crust);
            // Whether the continental residue of the start alone reaches 150 km under crust of
            // the reference thickness (a nucleus).
            let initial = NUCLEUS_CRUST + crust.keel.initial >= 150e3;
            if steady >= 150e3 {
                steady150 += 1.0;
                fraction += crust.keel.melt_fraction();
                keeled += 1.0;
                if initial {
                    nucleus += 1.0;
                } else {
                    formed150 += 1.0;
                }
            }
            if steady >= 200e3 {
                steady200 += 1.0;
            }
            if now >= 150e3 {
                now150 += 1.0;
                if !initial {
                    formed_now150 += 1.0;
                }
            }
            if now >= 200e3 {
                now200 += 1.0;
            }
        }
        let share = |n: f64| 100.0 * n / continental.max(1.0);
        let (inventory, continental_inventory) = self.keel_inventory();
        let flows = &self.keel_flows;
        let residual = inventory - flows.expected();
        let km = |keel: Keel| keel.thickness / 1e3;
        Some(format!(
            "keels: of the continental crust L_ss >= 150 km {:.1}% (nuclei {:.1}%, formed {:.1}%), \
             >= 200 km {:.1}%; L >= 150 km {:.1}% (formed {:.1}%), >= 200 km {:.1}%; melt \
             fraction of keels {:.3}; oceanic residue {:.1} km; inventory {:.4e} km \
             (continental {:.4e}); sources ridge {:.4e} plume {:.3e} rift {:.3e} delamination \
             {:.3e}; sinks subducted {:.4e} collision {:.3e} merge {:.3e} removed {:.3e} \
             capped {:.3e}; moved {:.3e} -> {:.3e} (unplaced {:.3e}); residual {:.2e} \
             (thickness), {:.2e} (melt)",
            share(steady150),
            share(nucleus),
            share(formed150),
            share(steady200),
            share(now150),
            share(formed_now150),
            share(now200),
            if keeled > 0.0 { fraction / keeled } else { 0.0 },
            if oceanic_count > 0.0 {
                oceanic / oceanic_count / 1e3
            } else {
                0.0
            },
            km(inventory),
            km(continental_inventory),
            km(flows.ridge),
            km(flows.plume),
            km(flows.rift),
            km(flows.delamination),
            km(flows.subducted),
            km(flows.collision_lost),
            km(flows.merge_lost),
            km(flows.removed),
            km(flows.capped),
            km(flows.consumed),
            km(flows.received),
            km(flows.transfer_lost),
            residual.thickness / inventory.thickness.max(1.0),
            residual.melt / inventory.melt.max(1.0),
        ))
    }

    /// The craton term (0 to 1) that the strength reads for `crust`: the carried keel with
    /// `keel.strength`, else [`Crust::craton`] (#274).
    pub fn effective_craton(&self, crust: &Crust) -> f64 {
        effective_craton(crust, self.params.keel.strength())
    }

    /// The relative strength of the thin sheet at the world cell `cell` (see
    /// `Simulation::sheet_strength`).
    pub fn sheet_strength_at(&self, cell: u32) -> f64 {
        self.sheet_strength(&self.surface_crust(cell))
    }
}

/// Gives new ridge crust `crust` the residue of its melting column over mantle of `potential`
/// °C and books it, if `enabled`.
pub(super) fn set_ridge_keel(
    crust: &mut Crust,
    enabled: bool,
    potential: f64,
    flows: &mut KeelFlows,
) {
    if enabled {
        crust.keel = Keel::ridge(crust.mass(), potential);
        flows.ridge += crust.keel;
    }
}

/// A source of residue other than ridges.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeelSource {
    Plume,
    Rift,
    Delamination,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keel_of_a_ridge_is_its_melting_column() {
        for (potential, thickness, fraction) in [(1350.0, 55.6e3, 0.10), (1575.0, 99.6e3, 0.19)] {
            let melt = ridge_melt(potential);
            let keel = Keel::ridge(melt, potential);
            assert!(
                (keel.thickness - thickness).abs() < 0.5e3,
                "{potential}: {keel:?}"
            );
            assert_eq!(keel.melt, melt);
            assert!(
                (keel.melt_fraction() - fraction).abs() < 0.01,
                "{potential}: {}",
                keel.melt_fraction()
            );
            assert!((mean_melt_fraction(potential) - fraction).abs() < 0.01);
            // A slow ridge makes less crust: thicker, less depleted residue.
            let slow = Keel::ridge(0.5 * melt, potential);
            assert!(slow.thickness > keel.thickness);
            assert!(slow.melt_fraction() < keel.melt_fraction());
        }
        // Plume and rift melt leave residue at the ridge column's depletion.
        let potential = 1575.0;
        let of_melt = Keel::of_melt(ridge_melt(potential), potential);
        assert!((of_melt.melt_fraction() - mean_melt_fraction(potential)).abs() < 1e-12);
        assert_eq!(Keel::of_melt(0.0, potential), Keel::NONE);
        assert_eq!(Keel::of_melt(1e5, 1000.0), Keel::NONE);
    }

    #[test]
    fn keel_ops_scale_and_add() {
        let a = Keel {
            thickness: 100e3,
            melt: 6e7,
            initial: 40e3,
        };
        let b = Keel {
            thickness: 50e3,
            melt: 1e7,
            initial: 0.0,
        };
        assert_eq!(a + b - b, a);
        let half = a * 0.5;
        assert_eq!(half.thickness, 50e3);
        assert_eq!(half.initial, 20e3);
        assert_eq!(half + half, a);
        let mut c = a;
        c += b;
        c -= a;
        assert_eq!(c, b);
        assert!(a.is_valid() && b.is_valid());
        assert!(
            !Keel {
                initial: 2.0 * a.thickness,
                ..a
            }
            .is_valid()
        );
    }

    #[test]
    fn initial_continents_have_at_least_a_ridges_residue() {
        let potential = 1575.0;
        let ridge = Keel::ridge(ridge_melt(potential), potential);
        let fertile = Keel::initial_continent(35e3, 0.0, potential);
        assert!((fertile.thickness - ridge.thickness).abs() < 1e-6);
        assert_eq!(fertile.initial, fertile.thickness);
        assert!((fertile.melt_fraction() - mean_melt_fraction(potential)).abs() < 1e-9);
        let nucleus = Keel::initial_continent(35e3, 1.0, potential);
        assert!((nucleus.thickness + 35e3 - CRATONIC_LITHOSPHERE_THICKNESS).abs() < 1e-6);
    }

    fn continent(thickness: f64, keel: f64, orogenic: f64) -> Crust {
        let mut crust = super::super::crust::new_oceanic_crust(0.0);
        crust.thickness = thickness;
        crust.density = crate::isostasy::CONTINENTAL_DENSITY;
        crust.layers = super::super::layers::Layers::continental([0.5; 3]);
        crust.orogenic = orogenic;
        crust.keel = Keel {
            thickness: keel,
            melt: 0.0,
            initial: 0.0,
        };
        crust
    }

    #[test]
    fn effective_craton_follows_the_dry_base() {
        let at = |base: f64| carried_craton(&continent(35e3, base - 35e3, 0.0));
        assert_eq!(at(100e3), 0.0);
        assert_eq!(at(110e3), 0.0);
        assert!((at(180e3) - 0.5).abs() < 1e-12);
        assert_eq!(at(250e3), 1.0);
        assert_eq!(at(300e3), 1.0);
        // Thicker crust on the same residue deepens the dry base.
        let thin = continent(35e3, 100e3, 0.0);
        let thick = continent(70e3, 100e3, 0.0);
        assert!(carried_craton(&thick) > carried_craton(&thin));
        // Without the keel the prescribed tracer is read.
        let mut crust = continent(35e3, 215e3, 0.0);
        crust.craton = 0.3;
        assert_eq!(effective_craton(&crust, false), 0.3);
        assert_eq!(effective_craton(&crust, true), 1.0);
        // The current lithosphere thins with the deficit.
        assert_eq!(lithosphere(&continent(35e3, 215e3, 0.0)), 250e3);
        assert_eq!(lithosphere(&continent(35e3, 215e3, 1.0)), 60e3);
    }

    fn simulation(seed: u64, keel: &[(&str, f64)]) -> Simulation {
        let mut params = super::super::TectonicParams::default();
        for &(name, value) in keel {
            params.set(name, value).unwrap();
        }
        Simulation::new(crate::sphere::SphereMesh::icosphere(4), 8, params, seed)
    }

    fn assert_books_close(simulation: &Simulation, context: &str) {
        let (inventory, _) = simulation.keel_inventory();
        let residual = inventory - simulation.keel_flows().expected();
        assert!(
            residual.thickness.abs() < 1e-9 * inventory.thickness
                && residual.melt.abs() < 1e-9 * inventory.melt
                && residual.initial.abs() < 1e-9 * inventory.thickness,
            "{context}: residual {residual:?} of {inventory:?}"
        );
        for crust in simulation
            .plates
            .iter()
            .flat_map(|p| p.crust.iter().flatten())
        {
            assert!(crust.keel.is_valid(), "{context}: {:?}", crust.keel);
        }
    }

    /// The books of the residue close (sources, sinks and transfers against the inventory),
    /// with the lower plate's residue subducting in collisions and thrust under the upper
    /// plate, also with erosion-like crust-only changes.
    #[test]
    fn keel_books_close() {
        for underthrust in [0.0, 1.0] {
            let mut simulation = simulation(
                3,
                &[("keel.enabled", 1.0), ("keel.underthrust", underthrust)],
            );
            assert_books_close(&simulation, "start");
            let flows = simulation.keel_flows();
            assert!(flows.initial.thickness > flows.initial.initial);
            assert!(flows.initial.initial > 0.0);
            for step in 0..40 {
                simulation.step(1.0);
                assert_books_close(&simulation, &format!("{underthrust}: step {step}"));
                let cells = simulation.mesh.len();
                let thickness: Vec<f64> = (0..cells).map(|c| -((c % 7) as f64)).collect();
                let sediment: Vec<f64> = (0..cells).map(|c| (c % 5) as f64 - 2.0).collect();
                simulation.apply_surface_changes(
                    &thickness,
                    &sediment,
                    super::super::SurfaceSeaLevel::default(),
                );
                assert_books_close(&simulation, &format!("{underthrust}: surface {step}"));
            }
            let flows = simulation.keel_flows();
            assert!(flows.ridge.thickness > 0.0 && flows.subducted.thickness > 0.0);
            if underthrust > 0.0 {
                assert_eq!(flows.collision_lost, Keel::NONE);
            }
            assert!(simulation.keel_summary().is_some());
        }
    }

    /// With the keel off no sample carries residue and nothing is logged; with the residue
    /// carried but read by nothing (the passive state) the dynamics are those of the keel off.
    #[test]
    fn passive_keel_does_not_change_the_state() {
        let mut off = simulation(5, &[("keel.enabled", 0.0)]);
        let mut passive = simulation(
            5,
            &[
                ("keel.enabled", 1.0),
                ("keel.strength", 0.0),
                ("keel.heat_flow", 0.0),
                ("keel.melting", 0.0),
                ("keel.underthrust", 0.0),
            ],
        );
        let state = |simulation: &Simulation| {
            let samples: Vec<String> = simulation
                .plates
                .iter()
                .flat_map(|p| p.crust.iter())
                .map(|c| {
                    format!(
                        "{:?}",
                        c.map(|c| Crust {
                            keel: Keel::NONE,
                            ..c
                        })
                    )
                })
                .collect();
            (
                samples,
                simulation.owners.clone(),
                simulation.total_mass().to_bits(),
                simulation.mantle_temperature().to_bits(),
            )
        };
        for step in 0..20 {
            off.step(1.0);
            passive.step(1.0);
            assert!(state(&off) == state(&passive), "step {step}");
        }
        assert!(off.keel_summary().is_none());
        assert_eq!(off.keel_flows(), KeelFlows::default());
        assert!(
            off.plates
                .iter()
                .flat_map(|p| p.crust.iter().flatten())
                .all(|c| c.keel == Keel::NONE)
        );
        assert!(passive.keel_inventory().0.thickness > 0.0);
    }

    #[test]
    fn the_keel_parser_sets_every_switch() {
        let mut params = KeelParams::default();
        assert!(params.strength() && params.heat_flow() && params.melting());
        assert!(params.underthrust() && !params.sheet());
        params.set("enabled", 0.0).unwrap();
        assert!(!params.strength() && !params.melting() && !params.underthrust());
        params.set("enabled", 1.0).unwrap();
        params.set("sheet", 1.0).unwrap();
        assert!(params.sheet());
        params.set("underthrust", 0.0).unwrap();
        for name in ["strength", "sheet", "heat_flow", "melting"] {
            params.set(name, 0.0).unwrap();
        }
        params.set("underthrust", 1.0).unwrap();
        assert!(!params.strength() && !params.sheet() && !params.heat_flow());
        assert!(!params.melting() && params.underthrust());
        params.set("strength", 1.0).unwrap();
        assert!(params.strength() && !params.sheet());
        assert!(params.set("unknown", 1.0).is_err());
    }
}
