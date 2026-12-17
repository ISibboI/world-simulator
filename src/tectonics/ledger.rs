//! Bookkeeping of the mass of the crust.
//!
//! Every operation that creates, destroys or moves crust records the change of mass it actually
//! caused (not its nominal size) in a term of the ledger. Comparing the total mass of all crust
//! samples, including samples hidden below other plates, with the recorded terms gives a
//! residual, which shows any change that is not accounted for. Summing all samples is costly, so
//! the comparison only runs when the ledger is reported (see [`MassLedger::checked`]); the
//! residual telescopes, so this gives the same result as checking after every operation.
//!
//! Masses are areal masses (kg/m²) summed over cells: crystalline crust counts as
//! `thickness · density`, sediment as `thickness · ρ_rock` (its rock mass, see
//! [`crate::isostasy::SEDIMENT_ROCK_DENSITY`]). Multiply by the cell area for kilograms.

use super::*;

/// Where crust mass came from or went to, accumulated over the simulation.
#[derive(Clone, Debug, Default)]
pub struct MassLedger {
    /// New oceanic crust at spreading ridges (+).
    pub new_sea_floor: f64,
    /// New arc crust above subducting slabs (+).
    pub arcs: f64,
    /// Crust of large igneous provinces emplaced by arriving plume heads (+; see
    /// `volcanism`).
    pub lips: f64,
    /// Crust added by plume tails (hotspot tracks, +).
    pub plume_tails: f64,
    /// Subducted oceanic crust (−).
    pub subducted_oceanic: f64,
    /// Subducted transitional crust: thickened arc crust or thinned continental crust (−).
    pub subducted_transitional: f64,
    /// Subducted sediment, after frontal accretion (−).
    pub subducted_sediment: f64,
    /// Sediment scraped off at trenches and added to the overriding plate (+; also counted as
    /// subducted before, so net neutral).
    pub accretion: f64,
    /// Crust of the lower plate in continental collisions, removed there (−) …
    pub collision_consumed: f64,
    /// … and stacked onto the overriding plate (+).
    pub collision_stacked: f64,
    /// Crust of the lower plate at diffuse convergent zones, removed there (−) …
    pub shortening_consumed: f64,
    /// … and stacked onto the upper plate by distributed shortening (+).
    pub shortening_stacked: f64,
    /// Crust removed from the overriding plate at trenches (−).
    pub subduction_erosion: f64,
    /// Difference between the crust added (arcs, accretion, collisions) and what was placed:
    /// additions that reached no crust of their plate (−). Crust that finds no room below the
    /// maximum thickness stays beyond it (#263; it was removed as "delamination" before).
    pub additions_lost: f64,
    /// Number of additions (arcs, accretion, collisions) of which some crust found no room
    /// below the maximum thickness and was placed beyond it (diagnostic, #263).
    pub additions_lost_events: u64,
    /// Number of additions that found no crust of their plate to go to and were dropped
    /// whole (diagnostic, #263; also booked as additions lost).
    pub additions_unplaced_events: u64,
    /// Of [`MassLedger::eclogite_foundering`], the mass that foundered from crust of
    /// continental origin (diagnostic, #263; −).
    pub foundered_continental: f64,
    /// Cumulate root implied by the arc crust added on thickened crust (diagnostic, #263; not
    /// a crust term): `ARC_CUMULATE_RATIO` times its mass, foundered at the base of the arc.
    pub arc_cumulates: f64,
    /// Felsic melt that rose from the lower layers into the top layer (diagnostic, #267; kg/m²
    /// summed over samples, a move within the crust, not a crust term).
    pub felsic_melt: f64,
    /// The part of [`Self::felsic_melt`] from layers at the largest melt fraction (#267
    /// diagnostic; before 2026-12-11 from fully mobile layers).
    pub felsic_melt_full: f64,
    /// The part of [`Self::felsic_melt`] from restite melting again when heated past its
    /// degree of melting (#267 diagnostic).
    pub felsic_melt_restite: f64,
    /// The heat-producing inventory the felsic melt took along (diagnostic, #278): its element
    /// inventories weighted by their heat production, in felsic-mass equivalents of new felsic
    /// crust (kg/m² summed over samples, like [`Self::felsic_melt`]); over the melt's mass, its
    /// heat production relative to new felsic crust.
    pub felsic_melt_heat: f64,
    /// Tonalitic melt of foundering eclogite that stayed in the crust as felsic material
    /// (diagnostic, #267): a conversion of mafic into felsic mass; the crust mass ledger books
    /// only the residue that foundered.
    pub mafic_melt: f64,
    /// Of [`MassLedger::eclogite_foundering`], the mass by the thickness of the column before
    /// (diagnostic, #267; +): < 40, 40–45, 45–50, 50–55, 55–65 and > 65 km.
    pub foundered_by_thickness: [f64; 6],
    /// Mafic lower crust turned to eclogite that foundered into the mantle (−, #228).
    pub eclogite_foundering: f64,
    /// Basalt of decompression melts underplated at the base of the crust and erupted on top
    /// (+, #277; see `underplating`).
    pub underplating: f64,
    /// Of [`Self::underplating`], the melt of stretching lithosphere and of the asthenosphere
    /// that replaced foundered roots (diagnostics, #277).
    pub underplating_rift: f64,
    pub underplating_delamination: f64,
    /// Heat (J/m² summed over samples) the underplate released at the Moho (diagnostic, #277).
    pub underplating_heat: f64,
    /// Change caused by lateral crustal flow (should be ~0; the thickness cap removes crust).
    pub crustal_flow: f64,
    /// Change caused by the deformation of the plates (transport and moving edges; should be
    /// ~0).
    pub deformation: f64,
    /// Change caused by merging plates (hidden crust of the absorbed plate is lost).
    pub merges: f64,
    /// Change caused by splitting plates (should be 0).
    pub splits: f64,
    /// Hidden crust of plates removed because they no longer cover any cell (−).
    pub removed_plates: f64,
    /// Net change caused by erosion and sedimentation (should be ~0: erosion conserves mass;
    /// the carbonate of #200 adds the CO₂ it took from the exogenic carbon).
    pub surface_processes: f64,
    /// CO₂ released by the decarbonation of carbonate sediment in burial metamorphism and
    /// collisions (−, #200).
    pub decarbonation: f64,
    /// Total change not accounted for by the terms above.
    pub residual: f64,
    /// Total mass at the last check.
    last_total: f64,
    /// Sum of the terms recorded since the last check.
    recorded_since_check: f64,
}

/// The terms of the ledger.
#[derive(Clone, Copy, Debug)]
pub(super) enum Term {
    NewSeaFloor,
    Arcs,
    Lips,
    PlumeTails,
    SubductedOceanic,
    SubductedTransitional,
    SubductedSediment,
    Accretion,
    CollisionConsumed,
    CollisionStacked,
    ShorteningConsumed,
    ShorteningStacked,
    SubductionErosion,
    AdditionsLost,
    EclogiteFoundering,
    Underplating,
    CrustalFlow,
    Deformation,
    Merges,
    Splits,
    RemovedPlates,
    SurfaceProcesses,
    Decarbonation,
}

impl MassLedger {
    pub(super) fn new(total: f64) -> Self {
        Self {
            last_total: total,
            ..Self::default()
        }
    }

    /// Records a mass change.
    pub(super) fn record(&mut self, term: Term, mass: f64) {
        let field = match term {
            Term::NewSeaFloor => &mut self.new_sea_floor,
            Term::Arcs => &mut self.arcs,
            Term::Lips => &mut self.lips,
            Term::PlumeTails => &mut self.plume_tails,
            Term::SubductedOceanic => &mut self.subducted_oceanic,
            Term::SubductedTransitional => &mut self.subducted_transitional,
            Term::SubductedSediment => &mut self.subducted_sediment,
            Term::Accretion => &mut self.accretion,
            Term::CollisionConsumed => &mut self.collision_consumed,
            Term::CollisionStacked => &mut self.collision_stacked,
            Term::ShorteningConsumed => &mut self.shortening_consumed,
            Term::ShorteningStacked => &mut self.shortening_stacked,
            Term::SubductionErosion => &mut self.subduction_erosion,
            Term::AdditionsLost => &mut self.additions_lost,
            Term::EclogiteFoundering => &mut self.eclogite_foundering,
            Term::Underplating => &mut self.underplating,
            Term::CrustalFlow => &mut self.crustal_flow,
            Term::Deformation => &mut self.deformation,
            Term::Merges => &mut self.merges,
            Term::Splits => &mut self.splits,
            Term::RemovedPlates => &mut self.removed_plates,
            Term::SurfaceProcesses => &mut self.surface_processes,
            Term::Decarbonation => &mut self.decarbonation,
        };
        *field += mass;
        self.recorded_since_check += mass;
    }

    /// Compares the actual total mass with the recorded changes; the difference goes into the
    /// residual.
    pub(super) fn check(&mut self, total: f64) {
        self.residual += total - self.last_total - self.recorded_since_check;
        self.last_total = total;
        self.recorded_since_check = 0.0;
    }

    /// A copy of the ledger, checked against the actual total mass `total`.
    pub(super) fn checked(&self, total: f64) -> Self {
        let mut ledger = self.clone();
        ledger.check(total);
        ledger
    }

    /// The terms with their names, for reporting.
    pub fn terms(&self) -> [(&'static str, f64); 24] {
        [
            ("new sea floor", self.new_sea_floor),
            ("arcs", self.arcs),
            ("LIPs", self.lips),
            ("plume tails", self.plume_tails),
            ("subducted oceanic", self.subducted_oceanic),
            ("subducted transitional", self.subducted_transitional),
            ("subducted sediment", self.subducted_sediment),
            ("accretion", self.accretion),
            ("collision consumed", self.collision_consumed),
            ("collision stacked", self.collision_stacked),
            ("shortening consumed", self.shortening_consumed),
            ("shortening stacked", self.shortening_stacked),
            ("subduction erosion", self.subduction_erosion),
            ("additions lost", self.additions_lost),
            ("eclogite foundering", self.eclogite_foundering),
            ("underplating", self.underplating),
            ("crustal flow", self.crustal_flow),
            ("merges", self.merges),
            ("splits", self.splits),
            ("removed plates", self.removed_plates),
            ("surface processes", self.surface_processes),
            ("decarbonation", self.decarbonation),
            ("residual", self.residual),
            ("total", self.last_total),
        ]
    }
}

/// Areal mass (kg/m²) of all crust samples of the given plates, including hidden ones.
pub(super) fn plates_mass(plates: &[Plate]) -> f64 {
    plates
        .iter()
        .flat_map(|plate| plate.crust.iter().flatten())
        .map(Crust::mass)
        .sum()
}

/// Carbonate in the sediment (#200, see [`Crust::carbonate`]) gained and lost so far by
/// process, in kg/m² summed over samples (multiply by the cell area for kg). The trench terms
/// are in [`super::TrenchSediment`].
#[derive(Clone, Copy, Debug, Default)]
pub struct CarbonateFlows {
    /// In the sediment of all samples (hidden ones included) at the start.
    pub initial: f64,
    /// Precipitated (+, see [`Simulation::exchange_carbonate`]).
    pub deposited: f64,
    /// Removed by the surface processes (−: erosion, waves, diffusion; dissolved and
    /// precipitated again).
    pub surface: f64,
    /// Turned into crust by burial metamorphism (−), and the part of it that decarbonated.
    pub metamorphosed: f64,
    pub decarbonated: f64,
}

/// Carbonate (kg/m² summed over samples) in the sediment of all samples of the given plates,
/// hidden ones included.
pub(super) fn plates_carbonate(plates: &[Plate]) -> f64 {
    plates
        .iter()
        .flat_map(|plate| plate.crust.iter().flatten())
        .map(|crust| crust.carbonate() * SEDIMENT_ROCK_DENSITY)
        .sum()
}

/// Carbon of the altered oceanic crust (#234, see [`Crust::carbon`]) gained and lost so far by
/// process, in mol/m² summed over samples (multiply by the cell area for mol). Subduction and
/// stacking are in [`super::TrenchSediment`].
#[derive(Clone, Copy, Debug, Default)]
pub struct AlteredCarbonFlows {
    /// Put into the sea floor that existed when the tracking started (all samples, hidden ones
    /// included).
    pub initial: f64,
    /// Taken up by seafloor weathering (+, see [`Simulation::alter_sea_floor`]).
    pub deposited: f64,
    /// Removed with crystalline crust by the surface processes (+: erosion of the bedrock).
    pub eroded: f64,
}

/// What [`Simulation::alter_sea_floor`] did with the carbon of a step (#240).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Alteration {
    /// Carbon (mol) put into the samples, and what found no room (to stay in the exogenic
    /// reservoir): together the carbon given.
    pub placed: f64,
    pub unplaced: f64,
    /// Carbon (mol) that the samples' shares by weight would have put above their capacity,
    /// which went to other samples or stayed unplaced.
    pub spilled: f64,
    /// Eligible samples (and their area, m²) thinner than the alteration depth: their capacity
    /// is set by their thickness.
    pub thin_samples: usize,
    pub thin_area: f64,
}

/// Carbon of the altered oceanic crust (mol/m² summed over samples) in the crust of all
/// samples of the given plates, hidden ones included.
pub(super) fn plates_altered_carbon(plates: &[Plate]) -> f64 {
    plates
        .iter()
        .flat_map(|plate| plate.crust.iter().flatten())
        .map(Crust::altered_carbon)
        .sum()
}

/// Marble (#233, see [`Crust::carbon`]) formed and lost so far by process, in mol/m² summed over
/// samples (in mol from [`super::Simulation::marble_flows`]). The trench terms are kept in
/// [`super::TrenchSediment`].
#[derive(Clone, Copy, Debug, Default)]
pub struct MarbleFlows {
    /// Held by the crust at the start (0: the start has no marble).
    pub initial: f64,
    /// Formed from sediment carbonate that did not decarbonate: by burial metamorphism, stacked
    /// in collisions and terrane accretion, and scraped off into accretionary wedges.
    pub burial: f64,
    pub collision: f64,
    pub accretion: f64,
    /// Held by the lower plate's crust stacked in collisions (heated again), and the part of it
    /// that decarbonated.
    pub stacked: f64,
    pub decarbonated: f64,
    /// Subducted with the slab and by subduction erosion of the overriding plate.
    pub subducted: f64,
    /// Removed with crystalline crust by the surface processes (+: erosion of the bedrock).
    pub eroded: f64,
}

impl MarbleFlows {
    /// All marble formed from sediment carbonate.
    pub fn formed(&self) -> f64 {
        self.burial + self.collision + self.accretion
    }
}

/// Marble (mol/m² summed over samples) in the crust of all samples of the given plates, hidden
/// ones included.
pub(super) fn plates_marble(plates: &[Plate]) -> f64 {
    plates
        .iter()
        .flat_map(|plate| plate.crust.iter().flatten())
        .map(Crust::marble_carbon)
        .sum()
}
