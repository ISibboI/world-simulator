//! The layered crystalline crust (#267): each crust sample holds a short stack of layers, top
//! to bottom, each with its share of the column's mass and its felsic mass fraction (the two
//! end members of #263: felsic = upper-crust composition, mafic = basalt and gabbro).
//!
//! All layers of a column have the column's density ([`super::Crust::density`], the one
//! isostatic density, independent of the composition as before), so a layer's thickness is its
//! share of the column's thickness, and depth fractions are mass fractions. The bulk felsic
//! fraction of a column ([`Layers::felsic`]) is what the code read as one number before.
//!
//! New material goes where it belongs (see [`Placement`]): metasediment and arc melt on top,
//! cumulates, underplated basalt and underthrust crust at the base. Columns mixed laterally
//! (cell shares moving with the deforming sheet, healed gaps, stretched rifts, merging plates,
//! lateral crustal flow) mix **by relative depth**: both stacks are cut at the union of their
//! layer boundaries (as mass fractions from the top), each interval mixes by mass, and the
//! result is merged back to at most `k` layers ([`TectonicParams::crust_layers`]). A stack that
//! grows beyond `k` merges the neighbouring pair whose merging loses the least variance of the
//! layers' state (Ward's criterion, `m_i m_j / (m_i + m_j) |x_i − x_j|²`, see [`Merging`]):
//! similar or thin layers merge first. Every operation conserves the column's mass and felsic
//! mass exactly (up to rounding). See `notes/issue-267/plan.md`.
//!
//! Each layer also carries its **restite** (part of its felsic fraction: the granulitic residue
//! of felsic melting, and the dry granulite of the start continents' lower crust and of arc
//! cumulates) and the melt its restite has given up ([`Layers::melt`]). Both are masses: mixing,
//! merging and removal carry them exactly like the felsic mass, foundering (mafic mass only)
//! leaves them, and only melting turns fertile felsic material into restite. Merges use the
//! felsic and the restite fraction in Ward's criterion (`x = (f, r)`). See
//! `notes/issue-267/plan-restite.md`.
//!
//! And each layer carries its inventories of the **heat-producing elements** U, Th and K (#278,
//! [`Layers::elements_of`]), also as masses: carried by every operation like the felsic mass,
//! moved up by melting according to their partition between melt and residue
//! ([`Layers::melt`]). See `notes/issue-278/plan.md`. Heat-aware merges (#284,
//! [`Merging::heat_weights`]) add the layers' heat anomaly to Ward's criterion
//! (`x = (f, r, h − f)`), so element-rich and depleted layers of similar composition stay apart.
//! See `notes/issue-284/plan.md`.
//!
//! [`TectonicParams::crust_layers`]: super::TectonicParams::crust_layers

use std::sync::atomic::{AtomicU64, Ordering};

use super::crust::CONTINENTAL_FELSIC;

/// Most layers a sample can hold (the largest allowed `crust_layers`).
pub const MAX_LAYERS: usize = 4;

/// Number of heat-producing elements a layer carries (#278): U, Th and K, in this order.
pub const ELEMENTS: usize = 3;

/// Layers an accumulator of many columns keeps before it merges (see [`LayerMix`]).
const MIX_CAPACITY: usize = 8;

/// How a stack merges to fewer layers: at most `k` layers, and what Ward's criterion compares
/// (see the module documentation).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Merging {
    /// Most layers kept (1 to [`MAX_LAYERS`]).
    pub k: usize,
    /// Heat-aware merges (#284): each element's share of the heat production of new felsic
    /// crust (they sum to 1). Ward's criterion then also compares the layers' heat anomaly
    /// `h − f`: the heat production per unit mass in units of new felsic crust's, `h = Σ wⱼ eⱼ`,
    /// less that of fertile new crust of the layer's felsic fraction `f` (0 for crust whose heat
    /// follows its composition; enriched melt above, depleted restite and old crust below 0).
    /// `None`: composition only (#282).
    pub heat_weights: Option<[f64; ELEMENTS]>,
}

impl Merging {
    /// Composition only (#282), at most `k` layers.
    pub const fn composition(k: usize) -> Self {
        Self {
            k,
            heat_weights: None,
        }
    }
}

/// Heat-aware merges since the last [`take_merge_counts`], and those of them whose pair differs
/// from the composition-only choice (#284 diagnostics; they do not affect the state).
static HEAT_AWARE_MERGES: [AtomicU64; 2] = [AtomicU64::new(0), AtomicU64::new(0)];

/// Heat-aware merges since the last call and the share of them whose pair the heat changed
/// (#284 diagnostics; process-wide), and resets the counts.
pub fn take_merge_counts() -> (u64, f64) {
    let all = HEAT_AWARE_MERGES[0].swap(0, Ordering::Relaxed);
    let changed = HEAT_AWARE_MERGES[1].swap(0, Ordering::Relaxed);
    (all, ratio(changed as f64, all as f64))
}

#[cfg(test)]
impl From<usize> for Merging {
    fn from(k: usize) -> Self {
        Self::composition(k)
    }
}

/// Mass share of the upper layer of the start continents (#267): Rudnick & Gao's (2003) upper
/// (31.7% of the mass, all felsic) and middle crust (29.6%, ~0.8 felsic) together, over the
/// lower crust (38.7%, ~0.2 felsic).
pub const CONTINENTAL_UPPER_SHARE: f64 = 0.61;

/// Felsic mass fraction of the mafic-dominated lower layer of continental crust: Rudnick &
/// Gao's mafic granulite lower crust (53.4 wt% SiO₂ between basalt at ~50.5 and upper crust at
/// 66.6).
pub const LOWER_FELSIC: f64 = 0.2;

/// Felsic mass fraction of the felsic-dominated upper layer of continental crust (~0.905):
/// what gives the bulk [`CONTINENTAL_FELSIC`] with [`LOWER_FELSIC`] below it.
pub const UPPER_FELSIC: f64 =
    (CONTINENTAL_FELSIC - (1.0 - CONTINENTAL_UPPER_SHARE) * LOWER_FELSIC) / CONTINENTAL_UPPER_SHARE;

/// Degree of melting (melt given up over the source) of refractory granulite in new crust: the
/// felsic part of the start continents' lower layer and of arc cumulates (#267, plan-restite):
/// dry granulite that has given up the largest melt fraction of the curve
/// ([`super::eclogite::EclogiteParams::felsic_melt_fraction`]), so it does not melt again.
pub const REFRACTORY_DEGREE: f64 = 0.5;

/// A stack of up to [`MAX_LAYERS`] layers, top first: each layer's share of the column's mass
/// (the shares sum to 1), its felsic mass fraction, the part of that which is restite, and the
/// melt its restite has given up (see [`Layers::restite_of`], [`Layers::extracted_of`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layers {
    len: u8,
    share: [f64; MAX_LAYERS],
    felsic: [f64; MAX_LAYERS],
    /// Restite per unit of the layer's mass, part of `felsic` (see [`Layers::restite_of`]).
    restite: [f64; MAX_LAYERS],
    /// Melt the layer's restite has given up, per unit of the layer's present mass (see
    /// [`Layers::extracted_of`]).
    extracted: [f64; MAX_LAYERS],
    /// Inventories of the heat-producing elements per unit of the layer's mass (#278, see
    /// [`Layers::elements_of`]).
    elements: [[f64; ELEMENTS]; MAX_LAYERS],
}

/// Where added crust goes in the receiving column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Placement {
    /// On top of the crystalline crust (below the sediment): metasediment, accreted wedges.
    Top,
    /// At the base: underplating, underthrust crust.
    Bottom,
    /// The added stack's top layer on top, its other layers at the base: arc crust, whose
    /// melt rises into the upper crust and whose cumulates stay at the base.
    Wrapped,
    /// Mixed into the column by relative depth (lateral mixing of columns).
    Mixed,
}

impl Default for Layers {
    fn default() -> Self {
        Self::uniform(0.0)
    }
}

/// Melt that left a layer in [`Layers::melt`] (fractions of the column's mass).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Melt {
    /// All melt that rose into the top layer.
    pub total: f64,
    /// The part of it that came from restite melting again (heated past its degree).
    pub from_restite: f64,
    /// The inventories of the heat-producing elements it took along (#278; per unit of the
    /// column's mass, see [`Layers::elements_of`]).
    pub elements: [f64; ELEMENTS],
}

impl Layers {
    const EMPTY: Self = Self {
        len: 0,
        share: [0.0; MAX_LAYERS],
        felsic: [0.0; MAX_LAYERS],
        restite: [0.0; MAX_LAYERS],
        extracted: [0.0; MAX_LAYERS],
        elements: [[0.0; ELEMENTS]; MAX_LAYERS],
    };

    /// One layer of the felsic fraction `felsic`, all of it fertile.
    pub fn uniform(felsic: f64) -> Self {
        let mut layers = Self::EMPTY;
        layers.len = 1;
        layers.share[0] = 1.0;
        layers.felsic[0] = felsic.clamp(0.0, 1.0);
        layers.elements[0] = [layers.felsic[0]; ELEMENTS];
        layers
    }

    /// One layer of the felsic fraction `felsic`, all of it fertile, holding the inventories
    /// `elements` of the heat-producing elements per unit of its mass (#285: crust made from
    /// sediment, which brings its own).
    pub fn uniform_with_elements(felsic: f64, elements: [f64; ELEMENTS]) -> Self {
        let mut layers = Self::uniform(felsic);
        layers.elements[0] = elements.map(|element| element.max(0.0));
        layers
    }

    /// Bulk continental crust (#267): a felsic-dominated upper layer
    /// ([`CONTINENTAL_UPPER_SHARE`] of the mass, [`UPPER_FELSIC`], fertile) over a
    /// mafic-dominated lower layer ([`LOWER_FELSIC`], its felsic part refractory granulite, see
    /// [`REFRACTORY_DEGREE`]); in bulk [`CONTINENTAL_FELSIC`]. The granulite keeps the share
    /// `residue` of its source's concentration of each heat-producing element
    /// ([`super::eclogite::EclogiteParams::refractory_residue`]); the upper layer holds the
    /// rest, so the column has the inventory of new crust of its bulk composition (#278).
    pub fn continental(residue: [f64; ELEMENTS]) -> Self {
        Self::split(CONTINENTAL_UPPER_SHARE, UPPER_FELSIC, LOWER_FELSIC, residue)
    }

    /// Crust of the bulk felsic fraction `felsic` split into a part of the upper-layer
    /// composition ([`UPPER_FELSIC`], fertile) on top and a part of the lower-layer composition
    /// ([`LOWER_FELSIC`], refractory, its heat-producing elements depleted to `residue` of the
    /// source's as in [`Layers::continental`]) below: arc crust, its melt over its cumulates
    /// (#267). Outside that range, one fertile layer.
    pub fn differentiated(felsic: f64, residue: [f64; ELEMENTS]) -> Self {
        if felsic <= LOWER_FELSIC || felsic >= UPPER_FELSIC {
            return Self::uniform(felsic);
        }
        let upper = (felsic - LOWER_FELSIC) / (UPPER_FELSIC - LOWER_FELSIC);
        Self::split(upper, UPPER_FELSIC, LOWER_FELSIC, residue)
    }

    /// A fertile upper part (`upper` of the mass, felsic fraction `upper_felsic`) over
    /// refractory granulite (`lower_felsic`) whose heat-producing elements are `residue` of the
    /// source's concentration; the upper part holds the rest of the column's inventory (that of
    /// new crust of the bulk composition, #278).
    fn split(upper: f64, upper_felsic: f64, lower_felsic: f64, residue: [f64; ELEMENTS]) -> Self {
        let mut top = Part::fertile(upper, upper_felsic);
        let bottom = Part::refractory(1.0 - upper, lower_felsic, residue);
        for (element, held) in top.elements.iter_mut().zip(bottom.elements) {
            *element += bottom.felsic - held;
        }
        Self::from_profile(&[top, bottom])
    }

    #[cfg(test)]
    /// Layers from `(share, felsic)` pairs, top first, all fertile, the shares normalised (at
    /// most [`MAX_LAYERS`], merged by the usual rule beyond). Uniform mafic crust if the shares
    /// are all zero.
    pub fn from_parts(parts: &[(f64, f64)]) -> Self {
        let parts: Vec<Part> = parts
            .iter()
            .map(|&(share, felsic)| Part::fertile(share, felsic))
            .collect();
        Self::from_profile(&parts)
    }

    #[cfg(test)]
    /// Layers from `(share, felsic, restite, extracted)`, top first, all per unit of the
    /// layer's mass (restite at most the felsic fraction), the shares normalised.
    pub fn from_parts_with_restite(parts: &[(f64, f64, f64, f64)]) -> Self {
        let parts: Vec<Part> = parts
            .iter()
            .map(|&(share, felsic, restite, extracted)| {
                let share = share.max(0.0);
                let felsic = felsic.clamp(0.0, 1.0);
                Part {
                    mass: share,
                    felsic: share * felsic,
                    restite: share * restite.clamp(0.0, felsic),
                    extracted: share * extracted.max(0.0),
                    elements: [share * felsic; ELEMENTS],
                }
            })
            .collect();
        Self::from_profile(&parts)
    }

    fn from_profile(parts: &[Part]) -> Self {
        let mut profile = Profile::<{ MIX_CAPACITY }>::new();
        for part in parts {
            profile.push_bottom(*part);
        }
        profile.to_layers(MAX_LAYERS)
    }

    /// Number of layers (at least 1).
    pub fn count(&self) -> usize {
        usize::from(self.len)
    }

    /// The layers as `(share, felsic)`, top first.
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = (f64, f64)> + ExactSizeIterator + '_ {
        (0..self.count()).map(|i| (self.share[i], self.felsic[i]))
    }

    /// Bulk felsic mass fraction of the column (felsic-derived material, restite included).
    pub fn felsic(&self) -> f64 {
        self.iter()
            .map(|(share, felsic)| share * felsic)
            .sum::<f64>()
            .clamp(0.0, 1.0)
    }

    #[cfg(test)]
    /// Bulk restite mass fraction of the column.
    pub fn restite(&self) -> f64 {
        (0..self.count())
            .map(|i| self.share[i] * self.restite[i])
            .sum::<f64>()
            .clamp(0.0, 1.0)
    }

    /// Felsic and restite fraction of the lowest `fraction` of the column's mass (#277
    /// diagnostic: a lower crust that does not depend on where the merges cut the stack).
    pub fn lower_part(&self, fraction: f64) -> (f64, f64) {
        let fraction = fraction.clamp(0.0, 1.0);
        if fraction <= 0.0 {
            return (self.bottom_felsic(), self.bottom_restite());
        }
        let (mut left, mut felsic, mut restite) = (fraction, 0.0, 0.0);
        for i in (0..self.count()).rev() {
            let taken = self.share[i].min(left);
            felsic += taken * self.felsic[i];
            restite += taken * self.restite[i];
            left -= taken;
            if left <= 0.0 {
                break;
            }
        }
        let taken = fraction - left.max(0.0);
        (ratio(felsic, taken), ratio(restite, taken))
    }

    /// Felsic fraction of the top layer: what erosion takes (#267).
    pub fn top_felsic(&self) -> f64 {
        self.felsic[0]
    }

    /// Felsic fraction of the bottom layer.
    pub fn bottom_felsic(&self) -> f64 {
        self.felsic[self.count() - 1]
    }

    /// Restite fraction of the bottom layer.
    pub fn bottom_restite(&self) -> f64 {
        self.restite[self.count() - 1]
    }

    /// Share of the column's mass of the layer `index` (top first).
    pub fn share(&self, index: usize) -> f64 {
        self.share[index]
    }

    /// Felsic fraction of the layer `index` (top first): felsic-derived material, fertile and
    /// restite. Melting does not change the felsic mass of a layer's residue, it only turns
    /// fertile material into restite.
    pub fn felsic_of(&self, index: usize) -> f64 {
        self.felsic[index]
    }

    /// Restite fraction of the layer `index` (top first, #267): the part of its felsic material
    /// that is granulitic residue of felsic melting (garnet, pyroxene, plagioclase, quartz;
    /// intermediate in silica, mafic in Fe–Mg; it has lost its micas, water and most of its K
    /// and U to the melt), or the dry granulite of the start continents' lower crust and of arc
    /// cumulates. It counts as felsic for the classification, the budgets and the radiogenic
    /// heat (the melt took its heat producers up within the same column), does not founder
    /// (it stays below mantle density) and melts only past its degree of melting
    /// ([`Layers::depletion_of`]). See `notes/issue-267/plan-restite.md`.
    pub fn restite_of(&self, index: usize) -> f64 {
        self.restite[index]
    }

    #[cfg(test)]
    /// Fertile felsic fraction of the layer `index`: felsic material that is not restite
    /// (upper-crust-like rock with micas: greywacke, pelite, granitoid, metasediment, melt).
    pub fn fertile_of(&self, index: usize) -> f64 {
        (self.felsic[index] - self.restite[index]).max(0.0)
    }

    /// Melt the restite of the layer `index` (top first, #267) has given up, per unit of the
    /// layer's present mass: carried as a mass (mixed, merged and removed with the restite);
    /// new crust has none.
    pub fn extracted_of(&self, index: usize) -> f64 {
        self.extracted[index]
    }

    /// Inventories of the heat-producing elements U, Th and K of the layer `index` (top first,
    /// #278) per unit of the layer's mass, in felsic-mass equivalents of new felsic crust of the
    /// reference epoch ([`super::thermal`]): fertile felsic crust of the felsic fraction `f`
    /// made then has `f` of each. Carried as masses like the felsic mass (mixed, merged and
    /// removed with it); melting moves them up with the melt by their partition
    /// ([`Layers::melt`]).
    pub fn elements_of(&self, index: usize) -> [f64; ELEMENTS] {
        self.elements[index]
    }

    /// Inventories of the heat-producing elements of the whole column per unit of its mass
    /// (see [`Layers::elements_of`]).
    pub fn elements(&self) -> [f64; ELEMENTS] {
        let mut sum = [0.0; ELEMENTS];
        for i in 0..self.count() {
            for (total, element) in sum.iter_mut().zip(self.elements[i]) {
                *total += self.share[i] * element;
            }
        }
        sum
    }

    /// Radiogenic heat production (W/m³) of the felsic material of the layer `index` with the
    /// heat production `production` (W/m³) per unit of each element's inventory (#278).
    pub fn heat_production_of(&self, index: usize, production: &[f64; ELEMENTS]) -> f64 {
        self.elements[index]
            .iter()
            .zip(production)
            .map(|(element, rate)| element * rate)
            .sum()
    }

    /// Multiplies every layer's element inventories by `factor` (#278: a new reference epoch,
    /// see [`super::thermal`]).
    pub fn scale_elements(&mut self, factor: f64) {
        for layer in &mut self.elements[..usize::from(self.len)] {
            for element in layer {
                *element *= factor;
            }
        }
    }

    /// Degree of melting of the restite of the layer `index` (#267): the share of its source
    /// that has left as melt, `e / (r + e)`, on the scale of the melt fraction
    /// ([`super::eclogite::felsic_melt_fraction_at`]); 0 without restite. Fertile material
    /// mixed in does not change it; refractory granulite has [`REFRACTORY_DEGREE`].
    pub fn depletion_of(&self, index: usize) -> f64 {
        ratio(
            self.extracted[index],
            self.restite[index] + self.extracted[index],
        )
    }

    /// Degree of melting of the bottom layer's restite (see [`Layers::depletion_of`]).
    pub fn bottom_depletion(&self) -> f64 {
        self.depletion_of(self.count() - 1)
    }

    fn profile<const N: usize>(&self, mass: f64) -> Profile<N> {
        let mut profile = Profile::new();
        for i in 0..self.count() {
            profile.push_bottom(self.part(i, mass));
        }
        profile
    }

    /// Mass, felsic mass, restite and extracted melt of the layer `index` of a column of
    /// `mass`.
    fn part(&self, index: usize, mass: f64) -> Part {
        let m = self.share[index] * mass;
        Part {
            mass: m,
            felsic: m * self.felsic[index],
            restite: m * self.restite[index],
            extracted: m * self.extracted[index],
            elements: self.elements[index].map(|element| m * element),
        }
    }

    /// Adds `added_mass` (areal mass) of crust with the layers `added` to this column of
    /// `mass`, placed by `placement`, and merges by `merging`.
    pub fn add(
        &mut self,
        mass: f64,
        added_mass: f64,
        added: &Layers,
        placement: Placement,
        merging: impl Into<Merging>,
    ) {
        let merging = merging.into();
        if added_mass <= 0.0 {
            return;
        }
        if mass <= 0.0 {
            *self = *added;
            self.merge_to(merging);
            return;
        }
        let mut profile = self.profile::<{ MIX_CAPACITY }>(mass);
        profile.heat_weights = merging.heat_weights;
        match placement {
            Placement::Top => {
                for i in (0..added.count()).rev() {
                    profile.push_top(added.part(i, added_mass));
                }
            }
            Placement::Bottom => {
                for i in 0..added.count() {
                    profile.push_bottom(added.part(i, added_mass));
                }
            }
            Placement::Wrapped => {
                for index in 0..added.count() {
                    let part = added.part(index, added_mass);
                    if index == 0 {
                        profile.push_top(part);
                    } else {
                        profile.push_bottom(part);
                    }
                }
            }
            Placement::Mixed => {
                profile = profile.mixed(&added.profile::<{ MIX_CAPACITY }>(added_mass));
            }
        }
        *self = profile.to_layers(merging.k);
    }

    /// Removes the top `fraction` (0 to 1) of the column's mass and returns the felsic mass
    /// removed as a fraction of the column's mass before.
    pub fn remove_top(&mut self, fraction: f64) -> f64 {
        self.remove(fraction, true)
    }

    /// Removes the bottom `fraction` (0 to 1) of the column's mass and returns the felsic mass
    /// removed as a fraction of the column's mass before.
    pub fn remove_bottom(&mut self, fraction: f64) -> f64 {
        self.remove(fraction, false)
    }

    /// Removes a fraction of the column's mass from the top or the bottom: each layer's
    /// felsic mass, restite and extracted melt go in proportion to the mass taken from it.
    fn remove(&mut self, fraction: f64, from_top: bool) -> f64 {
        let fraction = fraction.clamp(0.0, 1.0);
        if fraction <= 0.0 {
            return 0.0;
        }
        if fraction >= 1.0 {
            let felsic = self.felsic();
            // Nothing left: keep the composition of what went last.
            let last = if from_top { self.count() - 1 } else { 0 };
            *self = Self::from_profile(&[self.part(last, 1.0)]);
            return felsic;
        }
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        let mut left = fraction;
        let mut removed = 0.0;
        let len = profile.len;
        for step in 0..len {
            let i = if from_top { step } else { len - 1 - step };
            if left <= 0.0 {
                break;
            }
            let part = &mut profile.parts[i];
            let take = left.min(part.mass);
            let taken = part.scaled(ratio(take, part.mass));
            part.subtract(&taken);
            removed += taken.felsic;
            left -= take;
        }
        *self = profile.to_layers(MAX_LAYERS);
        removed
    }

    /// Removes `amount` (a fraction of the column's mass) of mafic material from the layer
    /// `index`, at most its mafic part; returns the fraction removed. The column's mass falls by
    /// it; its felsic mass, restite and the restite's extracted melt stay (exact: the fertile
    /// material and the restite's melt potential do not change, so foundering cannot make a
    /// layer fertile again).
    pub fn remove_mafic(&mut self, index: usize, amount: f64) -> f64 {
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        let part = &mut profile.parts[index];
        let mafic = (part.mass - part.felsic).max(0.0);
        let amount = amount.clamp(0.0, mafic);
        part.mass -= amount;
        *self = profile.to_layers(MAX_LAYERS);
        amount
    }

    /// Partial melting of the layer `index` (#267, below the top layer) for one step at the
    /// melt fraction `fraction` with the segregation share `rise` (`1 − e^{−dt/t_seg}`):
    /// - the share `rise` of its fertile material is processed: of `q` processed, `F q` melts
    ///   and `(1 − F) q` stays as restite of degree `F`;
    /// - its restite gives up `max(0, F (r + e) − e) · rise` more (melting again only when
    ///   hotter than it last melted). Restites of different degrees in one layer share one
    ///   degree; that never gives more melt than tracking them apart would.
    ///
    /// The melt rises into the top layer as fertile felsic material. The column's mass,
    /// felsic mass and mafic mass are unchanged; the restite's source `r + e` grows by `q`.
    ///
    /// The heat-producing elements (#278) go with the melt by batch melting: `residue(g)` is the
    /// share of a source's inventory of each element that stays in the residue at the degree of
    /// melting `g` ([`super::eclogite::residue_share`]). The layer's restite holds `c S ρ(g)` of
    /// an element (`S = r + e` its source, `g` its degree, `c` the fertile material's
    /// concentration), its fertile material the rest; processed fertile material gives
    /// `c q (1 − ρ(F))` to the melt and restite melting again from `g` to `g'` gives
    /// `c S (ρ(g) − ρ(g'))`. The column's inventories are conserved exactly.
    pub fn melt(
        &mut self,
        index: usize,
        fraction: f64,
        rise: f64,
        residue: &dyn Fn(f64) -> [f64; ELEMENTS],
    ) -> Melt {
        if index == 0 || index >= self.count() || fraction <= 0.0 || rise <= 0.0 {
            return Melt::default();
        }
        let fraction = fraction.min(1.0);
        let rise = rise.min(1.0);
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        let part = profile.parts[index];
        let fertile = (part.felsic - part.restite).max(0.0);
        let processed = fertile * rise;
        let from_fertile = fraction * processed;
        let from_restite = ((fraction * (part.restite + part.extracted) - part.extracted).max(0.0)
            * rise)
            .min(part.restite.max(0.0));
        let total = from_fertile + from_restite;
        if total <= 0.0 {
            return Melt::default();
        }
        // The elements: the fertile concentration from the layer's inventory and its restite's
        // degree, then what the processed material and the remelted restite give up.
        let source = (part.restite + part.extracted).max(0.0);
        let degree = ratio(part.extracted, source);
        let held = residue(degree);
        let melted = residue(fraction);
        let remelted = if from_restite > 0.0 {
            residue(ratio(part.extracted + from_restite, source))
        } else {
            held
        };
        let mut elements = [0.0; ELEMENTS];
        for (j, moved) in elements.iter_mut().enumerate() {
            let concentration = ratio(part.elements[j], fertile + source * held[j]);
            *moved = (concentration
                * (processed * (1.0 - melted[j]) + source * (held[j] - remelted[j]).max(0.0)))
            .clamp(0.0, part.elements[j].max(0.0));
        }
        let layer = &mut profile.parts[index];
        layer.mass -= total;
        layer.felsic -= total;
        layer.restite = (layer.restite + processed - total).max(0.0);
        layer.extracted += total;
        for (element, moved) in layer.elements.iter_mut().zip(elements) {
            *element -= moved;
        }
        let top = &mut profile.parts[0];
        top.mass += total;
        top.felsic += total;
        for (element, moved) in top.elements.iter_mut().zip(elements) {
            *element += moved;
        }
        *self = profile.to_layers(MAX_LAYERS);
        Melt {
            total,
            from_restite,
            elements,
        }
    }

    /// Removes `amount` (a fraction of the column's mass) of felsic material from the top
    /// layers down, each from its fertile part first, then from its restite (with the
    /// restite's extracted melt in proportion): the metasediment on top of a basement (see
    /// [`super::Crust::basement`]), the marble's CO₂.
    pub fn remove_felsic_from_top(&mut self, amount: f64) {
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        let mut left = amount.max(0.0);
        for part in &mut profile.parts[..profile.len] {
            let fertile = (part.felsic - part.restite).max(0.0);
            let from_fertile = left.min(fertile);
            let from_restite = (left - from_fertile).min(part.restite).max(0.0);
            part.extracted *= 1.0 - ratio(from_restite, part.restite).min(1.0);
            part.restite -= from_restite;
            let taken = from_fertile + from_restite;
            // The elements in proportion to the felsic mass (only views of the basement use
            // this, and they do not read them).
            let kept = 1.0 - ratio(taken, part.felsic).min(1.0);
            for element in &mut part.elements {
                *element *= kept;
            }
            part.mass -= taken;
            part.felsic -= taken;
            left -= taken;
        }
        *self = profile.to_layers(MAX_LAYERS);
    }

    /// Adds `amount` (a fraction of the column's mass before) of fertile felsic material to the
    /// top layer: melt that rose from below the crust's base (the felsic part of foundering
    /// eclogite). The column's mass grows by it.
    pub fn add_felsic_on_top(&mut self, amount: f64) {
        if amount <= 0.0 {
            return;
        }
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        let top = &mut profile.parts[0];
        top.mass += amount;
        top.felsic += amount;
        // New felsic crust of the epoch's composition (#278).
        for element in &mut top.elements {
            *element += amount;
        }
        *self = profile.to_layers(MAX_LAYERS);
    }

    /// Merges neighbouring layers (Ward's criterion, see [`Merging`]) until at most `k` (1 to
    /// [`MAX_LAYERS`]) are left.
    pub fn merge_to(&mut self, merging: impl Into<Merging>) {
        let merging = merging.into();
        if self.count() > merging.k.max(1) {
            let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
            profile.heat_weights = merging.heat_weights;
            *self = profile.to_layers(merging.k);
        }
    }
}

/// One layer as masses (kg/m² or fractions of a column): its mass, felsic mass, restite and
/// the restite's extracted melt.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Part {
    mass: f64,
    felsic: f64,
    restite: f64,
    extracted: f64,
    /// Inventories of the heat-producing elements (#278).
    elements: [f64; ELEMENTS],
}

impl Part {
    /// `mass` of fertile crust of the felsic fraction `felsic`.
    fn fertile(mass: f64, felsic: f64) -> Self {
        let mass = mass.max(0.0);
        let felsic = mass * felsic.clamp(0.0, 1.0);
        Self {
            mass,
            felsic,
            elements: [felsic; ELEMENTS],
            ..Self::default()
        }
    }

    /// `mass` of crust of the felsic fraction `felsic` whose felsic part is refractory
    /// granulite at [`REFRACTORY_DEGREE`], holding `residue` of its source's concentration of
    /// each heat-producing element (#278).
    fn refractory(mass: f64, felsic: f64, residue: [f64; ELEMENTS]) -> Self {
        let part = Self::fertile(mass, felsic);
        Self {
            restite: part.felsic,
            extracted: part.felsic * REFRACTORY_DEGREE / (1.0 - REFRACTORY_DEGREE),
            elements: residue.map(|share| part.felsic * share.max(0.0)),
            ..part
        }
    }

    fn add(&mut self, other: &Part) {
        self.mass += other.mass;
        self.felsic += other.felsic;
        self.restite += other.restite;
        self.extracted += other.extracted;
        for (element, added) in self.elements.iter_mut().zip(other.elements) {
            *element += added;
        }
    }

    fn subtract(&mut self, other: &Part) {
        self.mass -= other.mass;
        self.felsic -= other.felsic;
        self.restite -= other.restite;
        self.extracted -= other.extracted;
        for (element, removed) in self.elements.iter_mut().zip(other.elements) {
            *element -= removed;
        }
    }

    fn scaled(&self, factor: f64) -> Part {
        Part {
            mass: self.mass * factor,
            felsic: self.felsic * factor,
            restite: self.restite * factor,
            extracted: self.extracted * factor,
            elements: self.elements.map(|element| element * factor),
        }
    }

    /// Felsic and restite fractions.
    fn fractions(&self) -> (f64, f64) {
        (
            ratio(self.felsic, self.mass),
            ratio(self.restite, self.mass),
        )
    }

    /// Heat production per unit mass in units of new felsic crust's, with each element's
    /// share `weights` of it, less that of fertile new crust of the same felsic fraction
    /// (#284, see [`Merging::heat_weights`]).
    fn heat_anomaly(&self, weights: &[f64; ELEMENTS]) -> f64 {
        let inventory: f64 = self
            .elements
            .iter()
            .zip(weights)
            .map(|(element, weight)| element * weight)
            .sum();
        ratio(inventory - self.felsic, self.mass)
    }
}

/// A stack of layers as [`Part`]s, top first, with room for `N` layers: the working form of
/// [`Layers`].
#[derive(Clone, Copy, Debug)]
struct Profile<const N: usize> {
    len: usize,
    parts: [Part; N],
    /// What merges compare besides the composition (see [`Merging::heat_weights`]).
    heat_weights: Option<[f64; ELEMENTS]>,
}

impl<const N: usize> Profile<N> {
    fn new() -> Self {
        Self {
            len: 0,
            parts: [Part::default(); N],
            heat_weights: None,
        }
    }

    fn total(&self) -> f64 {
        self.parts[..self.len].iter().map(|part| part.mass).sum()
    }

    fn sum(&self) -> Part {
        let mut sum = Part::default();
        for part in &self.parts[..self.len] {
            sum.add(part);
        }
        sum
    }

    fn push_bottom(&mut self, part: Part) {
        if self.len == N {
            self.merge_to(N - 1);
        }
        self.parts[self.len] = part;
        self.len += 1;
    }

    fn push_top(&mut self, part: Part) {
        if self.len == N {
            self.merge_to(N - 1);
        }
        self.parts.copy_within(0..self.len, 1);
        self.parts[0] = part;
        self.len += 1;
    }

    /// Ward's cost of merging layers `i` and `i + 1`, in the felsic and restite fractions
    /// and, for heat-aware merges (#284), the heat production per unit mass (see
    /// [`Merging::heat_weights`]).
    fn cost(&self, i: usize) -> f64 {
        let (a, b) = (self.parts[i], self.parts[i + 1]);
        if a.mass <= 0.0 || b.mass <= 0.0 {
            return 0.0;
        }
        let ((fa, ra), (fb, rb)) = (a.fractions(), b.fractions());
        let mut distance = (fa - fb).powi(2) + (ra - rb).powi(2);
        if let Some(weights) = &self.heat_weights {
            distance += (a.heat_anomaly(weights) - b.heat_anomaly(weights)).powi(2);
        }
        a.mass * b.mass / (a.mass + b.mass) * distance
    }

    fn merge_to(&mut self, k: usize) {
        let k = k.max(1);
        while self.len > k {
            let mut best = 0;
            let mut best_cost = f64::INFINITY;
            for i in 0..self.len - 1 {
                let cost = self.cost(i);
                if cost < best_cost {
                    best_cost = cost;
                    best = i;
                }
            }
            if self.heat_weights.is_some() {
                self.count_heat_aware_merge(best);
            }
            let next = self.parts[best + 1];
            self.parts[best].add(&next);
            self.parts.copy_within(best + 2..self.len, best + 1);
            self.len -= 1;
        }
    }

    /// Counts a heat-aware merge of the pair `best` for the diagnostics, and whether the
    /// composition-only choice would have been another pair (#284).
    fn count_heat_aware_merge(&self, best: usize) {
        let composition = Self {
            heat_weights: None,
            ..*self
        };
        let mut other = 0;
        let mut other_cost = f64::INFINITY;
        for i in 0..self.len - 1 {
            let cost = composition.cost(i);
            if cost < other_cost {
                other_cost = cost;
                other = i;
            }
        }
        HEAT_AWARE_MERGES[0].fetch_add(1, Ordering::Relaxed);
        if other != best {
            HEAT_AWARE_MERGES[1].fetch_add(1, Ordering::Relaxed);
        }
    }

    /// The mixture of this column and `other` by relative depth (see the module
    /// documentation), with up to `N` layers.
    fn mixed<const M: usize>(&self, other: &Profile<M>) -> Self {
        let (a, b) = (self.total(), other.total());
        if b <= 0.0 {
            return *self;
        }
        if a <= 0.0 {
            let mut out = Self::new();
            out.heat_weights = self.heat_weights;
            for part in &other.parts[..other.len] {
                out.push_bottom(*part);
            }
            return out;
        }
        let mut out = Self::new();
        out.heat_weights = self.heat_weights;
        // Walk both stacks at once in relative depth: `i`, `j` the current layers, `da`, `db`
        // the relative depths of their bottoms, `top` the depth reached.
        let (mut i, mut j) = (0, 0);
        let mut da = self.parts[0].mass / a;
        let mut db = other.parts[0].mass / b;
        let mut top = 0.0;
        loop {
            let last_a = i + 1 >= self.len;
            let last_b = j + 1 >= other.len;
            let bottom = match (last_a, last_b) {
                (true, true) => 1.0,
                (true, false) => db,
                (false, true) => da,
                (false, false) => da.min(db),
            };
            let interval = (bottom - top).max(0.0);
            // The share of each layer in this interval, by mass.
            let (pa, pb) = (self.parts[i], other.parts[j]);
            let mut part = pa.scaled(ratio(a * interval, pa.mass));
            part.add(&pb.scaled(ratio(b * interval, pb.mass)));
            part.mass = (a + b) * interval;
            out.push_bottom(part);
            if last_a && last_b {
                break;
            }
            top = bottom;
            if !last_a && da <= bottom {
                i += 1;
                da += self.parts[i].mass / a;
            }
            if !last_b && db <= bottom {
                j += 1;
                db += other.parts[j].mass / b;
            }
        }
        // The intervals sum to the totals only up to rounding; put the exact totals back by
        // scaling (mass) and correcting the felsic mass, restite and extracted melt on the
        // largest layer.
        let mut target = self.sum();
        target.add(&other.sum());
        let total = out.total();
        if total > 0.0 {
            let scale = (a + b) / total;
            for part in &mut out.parts[..out.len] {
                part.mass *= scale;
            }
        }
        let now = out.sum();
        let largest = (0..out.len)
            .max_by(|&x, &y| out.parts[x].mass.total_cmp(&out.parts[y].mass))
            .unwrap_or(0);
        let part = &mut out.parts[largest];
        part.felsic = (part.felsic + target.felsic - now.felsic).clamp(0.0, part.mass);
        part.restite = (part.restite + target.restite - now.restite).clamp(0.0, part.felsic);
        part.extracted = (part.extracted + target.extracted - now.extracted).max(0.0);
        for j in 0..ELEMENTS {
            part.elements[j] = (part.elements[j] + target.elements[j] - now.elements[j]).max(0.0);
        }
        out
    }

    /// The stack as [`Layers`] of at most `k` layers.
    fn to_layers(mut self, k: usize) -> Layers {
        // Empty layers merge away first (they cost nothing).
        self.merge_to(k.clamp(1, MAX_LAYERS));
        let total = self.total();
        if total <= 0.0 || self.len == 0 {
            // Nothing left: one layer of the composition of the first (as fractions).
            let mut layers = Layers::uniform(0.0);
            if let Some(part) = self.parts[..self.len].first() {
                let felsic = ratio(part.felsic, part.mass).clamp(0.0, 1.0);
                layers.felsic[0] = felsic;
                layers.restite[0] = ratio(part.restite, part.mass).clamp(0.0, felsic);
                layers.extracted[0] = ratio(part.extracted, part.mass).max(0.0);
                layers.elements[0] = part
                    .elements
                    .map(|element| ratio(element, part.mass).max(0.0));
            }
            return layers;
        }
        let mut layers = Layers::EMPTY;
        for part in &self.parts[..self.len] {
            if part.mass <= 0.0 {
                continue;
            }
            let n = usize::from(layers.len);
            let felsic = (part.felsic / part.mass).clamp(0.0, 1.0);
            layers.share[n] = part.mass / total;
            layers.felsic[n] = felsic;
            layers.restite[n] = (part.restite / part.mass).clamp(0.0, felsic);
            layers.extracted[n] = (part.extracted / part.mass).max(0.0);
            layers.elements[n] = part.elements.map(|element| (element / part.mass).max(0.0));
            layers.len += 1;
        }
        layers
    }
}

/// `a / b`, 0 for an empty `b`.
fn ratio(a: f64, b: f64) -> f64 {
    if b > 0.0 { a / b } else { 0.0 }
}

/// Accumulates columns mixed laterally (many contributors: the deforming sheet, healed gaps,
/// stretched rifts), pairwise by relative depth in the order they are added (see the module
/// documentation).
#[derive(Clone, Copy, Debug)]
pub struct LayerMix {
    profile: Profile<{ MIX_CAPACITY }>,
    /// Most layers of the result.
    k: usize,
}

impl Default for LayerMix {
    /// An empty mixture that merges by composition to at most [`MAX_LAYERS`].
    fn default() -> Self {
        Self::new(Merging::composition(MAX_LAYERS))
    }
}

impl LayerMix {
    /// An empty mixture that merges by `merging`.
    pub fn new(merging: Merging) -> Self {
        let mut profile = Profile::new();
        profile.heat_weights = merging.heat_weights;
        Self {
            profile,
            k: merging.k,
        }
    }

    /// Adds `mass` (areal mass) of a column with the layers `layers`.
    pub fn add(&mut self, mass: f64, layers: &Layers) {
        if mass <= 0.0 {
            return;
        }
        let added = layers.profile::<{ MAX_LAYERS }>(mass);
        self.profile = if self.profile.len == 0 {
            let mut profile = Profile::new();
            profile.heat_weights = self.profile.heat_weights;
            for part in &added.parts[..added.len] {
                profile.push_bottom(*part);
            }
            profile
        } else {
            self.profile.mixed(&added)
        };
    }

    /// The mixture's layers, merged by the mixture's [`Merging`].
    pub fn layers(&self) -> Layers {
        if self.profile.len == 0 {
            return Layers::uniform(0.0);
        }
        self.profile.to_layers(self.k)
    }
}

/// Accumulates Moho temperatures (°C, #267) of columns mixed together, by mass (their heat
/// content); unknown temperatures (NaN, see [`super::Crust::moho_temperature`]) do not count.
#[derive(Clone, Copy, Debug, Default)]
pub struct HeatMix {
    mass: f64,
    sum: f64,
}

impl HeatMix {
    /// Adds `mass` of crust at the Moho temperature `temperature`.
    pub fn add(&mut self, mass: f64, temperature: f64) {
        if mass > 0.0 && temperature.is_finite() {
            self.mass += mass;
            self.sum += mass * temperature;
        }
    }

    /// The mixture's temperature, NaN if no contribution had one.
    pub fn temperature(&self) -> f64 {
        if self.mass > 0.0 {
            self.sum / self.mass
        } else {
            f64::NAN
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lower_part_reads_the_lowest_mass() {
        let layers = Layers::from_parts(&[(0.5, 0.9), (0.3, 0.5), (0.2, 0.0)]);
        let (felsic, restite) = layers.lower_part(0.4);
        assert!((felsic - 0.2 * 0.5 / 0.4).abs() < 1e-12, "{felsic}");
        assert_eq!(restite, 0.0);
        assert!((layers.lower_part(1.0).0 - layers.felsic()).abs() < 1e-12);
    }
    use crate::tectonics::eclogite::{EclogiteParams, residue_share};

    /// The default refractory residue (#278).
    fn residue() -> [f64; ELEMENTS] {
        EclogiteParams::default().refractory_residue()
    }

    /// The default partition of the heat-producing elements in melting (#278).
    fn melt_residue(degree: f64) -> [f64; ELEMENTS] {
        residue_share(&EclogiteParams::default(), degree)
    }

    /// Each element's share of new felsic crust's heat at 4.0 Ga (U, Th, K; #284).
    const HEAT_WEIGHTS: [f64; ELEMENTS] = [0.434, 0.156, 0.410];

    fn felsic_mass(mass: f64, layers: &Layers) -> f64 {
        mass * layers.felsic()
    }

    fn assert_valid(layers: &Layers) {
        let sum: f64 = layers.iter().map(|(share, _)| share).sum();
        assert!((sum - 1.0).abs() < 1e-12, "{layers:?}");
        for (index, (share, felsic)) in layers.iter().enumerate() {
            assert!(share > 0.0 && (0.0..=1.0).contains(&felsic), "{layers:?}");
            let restite = layers.restite_of(index);
            assert!((0.0..=felsic).contains(&restite), "{layers:?}");
            assert!(layers.extracted_of(index) >= 0.0, "{layers:?}");
            assert!((0.0..=1.0).contains(&layers.depletion_of(index)));
        }
    }

    /// Column totals of mass-weighted per-layer quantities: felsic, restite, extracted.
    /// Column totals of mass-weighted per-layer quantities: felsic, restite, extracted and the
    /// inventories of U, Th and K (#278).
    fn totals(mass: f64, layers: &Layers) -> [f64; 6] {
        let mut sums = [0.0; 6];
        for i in 0..layers.count() {
            let m = mass * layers.share(i);
            sums[0] += m * layers.felsic_of(i);
            sums[1] += m * layers.restite_of(i);
            sums[2] += m * layers.extracted_of(i);
            for (j, element) in layers.elements_of(i).into_iter().enumerate() {
                sums[3 + j] += m * element;
            }
        }
        sums
    }

    fn assert_totals(mass: f64, layers: &Layers, expected: [f64; 6]) {
        let got = totals(mass, layers);
        for (a, b) in got.iter().zip(expected) {
            assert!((a - b).abs() < 1e-9 * mass.max(1.0), "{got:?} {expected:?}");
        }
    }

    /// A random stack: fertile layers, refractory granulite (restite = felsic), and the
    /// restite of random melting in its lower layers.
    fn depleted(rng: &mut rand::rngs::ChaCha8Rng) -> Layers {
        use rand::RngExt;
        let mut layers = Layers::from_parts_with_restite(&[
            (
                rng.random_range(0.0..1.0),
                rng.random_range(0.0..1.0),
                0.0,
                0.0,
            ),
            (
                rng.random_range(0.0..1.0),
                rng.random_range(0.0..1.0),
                0.0,
                0.0,
            ),
            (
                rng.random_range(0.0..1.0),
                LOWER_FELSIC,
                LOWER_FELSIC,
                LOWER_FELSIC,
            ),
        ]);
        for index in 1..layers.count() {
            let fraction = rng.random_range(0.0..0.6);
            let rise = rng.random_range(0.0..1.0);
            layers.melt(index, fraction, rise, &melt_residue);
        }
        layers
    }

    /// Restite and extracted melt are carried as masses (#267): mixing, placements and merges
    /// conserve them (with the felsic mass), removal from the top and the bottom takes them in
    /// proportion, foundering keeps them, melting conserves the felsic mass and the restite's
    /// source, and the invariants (restite at most felsic, degree 0 to 1) hold.
    #[test]
    fn restite_and_extracted_melt_are_conserved() {
        use rand::rngs::ChaCha8Rng;
        use rand::{RngExt, SeedableRng};
        let mut rng = ChaCha8Rng::seed_from_u64(2671);
        // Composition-only and heat-aware merges (#284).
        let merges = (1..=MAX_LAYERS).flat_map(|k| {
            [None, Some(HEAT_WEIGHTS)].map(|heat_weights| Merging { k, heat_weights })
        });
        for merging in merges {
            let k = merging.k;
            let mut layers = depleted(&mut rng);
            layers.merge_to(merging);
            let mut mass = 1.0;
            let mut sums = totals(mass, &layers);
            let mut mix = LayerMix::new(merging);
            let (mut mix_mass, mut mix_sums) = (0.0, [0.0; 6]);
            for _ in 0..300 {
                let other = depleted(&mut rng);
                let added = rng.random_range(0.0..1.0);
                let placement = [
                    Placement::Top,
                    Placement::Bottom,
                    Placement::Wrapped,
                    Placement::Mixed,
                ][rng.random_range(0..4)];
                layers.add(mass, added, &other, placement, merging);
                assert!(layers.count() <= k);
                mass += added;
                for (sum, value) in sums.iter_mut().zip(totals(added, &other)) {
                    *sum += value;
                }
                assert_valid(&layers);
                assert_totals(mass, &layers, sums);
                // Erosion or thinning from below takes the layers' parts with them.
                let removed = rng.random_range(0.0..0.5);
                let from_top = rng.random_range(0..2) == 0;
                let before = layers;
                if from_top {
                    layers.remove_top(removed);
                } else {
                    layers.remove_bottom(removed);
                }
                let mut left = removed;
                let order: Vec<usize> = if from_top {
                    (0..before.count()).collect()
                } else {
                    (0..before.count()).rev().collect()
                };
                for i in order {
                    let take = left.min(before.share(i));
                    sums[0] -= mass * take * before.felsic_of(i);
                    sums[1] -= mass * take * before.restite_of(i);
                    sums[2] -= mass * take * before.extracted_of(i);
                    for (j, element) in before.elements_of(i).into_iter().enumerate() {
                        sums[3 + j] -= mass * take * element;
                    }
                    left -= take;
                }
                mass *= 1.0 - removed;
                assert_valid(&layers);
                assert_totals(mass, &layers, sums);
                // Foundering: mafic mass only.
                let index = rng.random_range(0..layers.count());
                let taken = layers.remove_mafic(index, rng.random_range(0.0..0.2));
                mass *= 1.0 - taken;
                assert_valid(&layers);
                assert_totals(mass, &layers, sums);
                // Melting: felsic mass conserved, the restite's source grows by the fertile
                // material processed.
                let index = rng.random_range(0..layers.count());
                let fertile = |l: &Layers| {
                    (0..l.count())
                        .map(|i| mass * l.share(i) * l.fertile_of(i))
                        .sum::<f64>()
                };
                let (p0, t0) = (fertile(&layers), totals(mass, &layers));
                let melt = layers.melt(
                    index,
                    rng.random_range(0.0..0.6),
                    rng.random_range(0.0..1.0),
                    &melt_residue,
                );
                let (p1, t1) = (fertile(&layers), totals(mass, &layers));
                assert_valid(&layers);
                assert!((t1[0] - t0[0]).abs() < 1e-9 * mass);
                // Each heat-producing element is conserved in the column (#278), and the melt
                // took what the top layer gained.
                for j in 3..6 {
                    assert!((t1[j] - t0[j]).abs() < 1e-9 * mass, "{t0:?} {t1:?}");
                }
                assert!(melt.elements.iter().all(|&e| e >= 0.0));
                // (The melt arrives fertile in the top layer.)
                let processed = p0 - p1 + mass * melt.total;
                assert!(((t1[1] + t1[2]) - (t0[1] + t0[2]) - processed).abs() < 1e-9 * mass);
                sums = t1;
                mix.add(added, &other);
                mix_mass += added;
                for (sum, value) in mix_sums.iter_mut().zip(totals(added, &other)) {
                    *sum += value;
                }
            }
            let mixed = mix.layers();
            assert_valid(&mixed);
            assert_totals(mix_mass, &mixed, mix_sums);
        }
    }

    /// Melt arrives fertile in the top layer and leaves restite of its degree (#267); basalt
    /// mixed in changes neither the fertile material nor the restite's degree; fresh granite
    /// adds fertile material; new crust is fertile, the start lower crust refractory.
    #[test]
    fn melting_leaves_restite() {
        let mut layers = Layers::from_parts(&[(0.5, 0.9), (0.5, 0.6)]);
        // All of the lower layer's fertile material processed at 30%.
        let melt = layers.melt(1, 0.3, 1.0, &melt_residue);
        assert!((melt.total - 0.3 * 0.3).abs() < 1e-12 && melt.from_restite == 0.0);
        assert_eq!(layers.restite_of(0), 0.0);
        assert_eq!(layers.extracted_of(0), 0.0);
        // The residue: 0.41 of the column, 0.21 restite and 0.2 mafic.
        assert!((layers.share(1) - 0.41).abs() < 1e-12);
        assert!((layers.restite_of(1) - 0.21 / 0.41).abs() < 1e-12);
        assert!(layers.fertile_of(1) < 1e-12);
        assert!((layers.depletion_of(1) - 0.3).abs() < 1e-12);
        // At the same melt fraction nothing more; at 50% the difference of the source.
        assert_eq!(layers.melt(1, 0.3, 1.0, &melt_residue).total, 0.0);
        let more = layers.melt(1, 0.5, 1.0, &melt_residue);
        assert!((more.total - 0.2 * 0.3).abs() < 1e-12 && more.total == more.from_restite);
        assert!((layers.depletion_of(1) - 0.5).abs() < 1e-12);
        let merged = |l: &Layers| {
            let mut l = *l;
            l.merge_to(1);
            l
        };
        // Basalt mixed in leaves the degree and the fertile material as they are.
        let mut diluted = layers;
        diluted.add(1.0, 0.2, &Layers::uniform(0.0), Placement::Bottom, 1);
        let one = merged(&layers);
        assert!((diluted.depletion_of(0) - one.depletion_of(0)).abs() < 1e-12);
        assert!((1.2 * diluted.fertile_of(0) - one.fertile_of(0)).abs() < 1e-12);
        // Granite adds fertile material, not restite.
        let mut fresh = layers;
        fresh.add(1.0, 0.2, &Layers::uniform(0.9), Placement::Bottom, 1);
        assert!((1.2 * fresh.fertile_of(0) - one.fertile_of(0) - 0.18).abs() < 1e-12);
        assert!((1.2 * fresh.restite_of(0) - one.restite_of(0)).abs() < 1e-12);
        // New crust is fertile; the start lower crust and arc cumulates are refractory.
        assert_eq!(Layers::differentiated(0.5, residue()).restite_of(0), 0.0);
        assert_eq!(
            Layers::differentiated(0.5, residue()).depletion_of(1),
            REFRACTORY_DEGREE
        );
        let continent = Layers::continental(residue());
        assert_eq!(continent.restite_of(0), 0.0);
        assert!((continent.restite_of(1) - LOWER_FELSIC).abs() < 1e-15);
        assert!(
            (continent.restite() - (1.0 - CONTINENTAL_UPPER_SHARE) * LOWER_FELSIC).abs() < 1e-15
        );
    }

    /// The heat-producing elements go up with the melt by their partition (#278): below
    /// ~900 °C Th stays (D = 1: the melt has the source's concentration), U is enriched in
    /// the melt; at the largest melt fraction (UHT) U and Th leave the residue; restite melting
    /// again gives up the difference of its residue shares; with D = 1 for all, the elements
    /// move in proportion to the felsic mass.
    #[test]
    fn melting_moves_the_heat_producing_elements_up() {
        let params = EclogiteParams::default();
        let start = Layers::from_parts(&[(0.5, 0.9), (0.5, 0.6)]);
        // HT: 30% melt (875 °C on the curve), all fertile material processed.
        let mut layers = start;
        let melt = layers.melt(1, 0.3, 1.0, &melt_residue);
        let processed = 0.5 * 0.6;
        assert!((melt.total - 0.3 * processed).abs() < 1e-12);
        let rho = residue_share(&params, 0.3);
        assert!((rho[1] - 0.7).abs() < 1e-12, "{rho:?}");
        for j in 0..ELEMENTS {
            assert!((melt.elements[j] - processed * (1.0 - rho[j])).abs() < 1e-12);
        }
        // Th leaves with the melt's mass only; U is enriched in the melt about twofold.
        assert!((melt.elements[1] - melt.total).abs() < 1e-12);
        assert!(melt.elements[0] / melt.total > 1.9, "{melt:?}");
        // The residue holds the rest; the top layer gained what the melt took.
        let bottom = layers.share(1) * layers.elements_of(1)[0];
        assert!((bottom - processed * rho[0]).abs() < 1e-12);
        let top = layers.share(0) * layers.elements_of(0)[0];
        assert!((top - 0.5 * 0.9 - melt.elements[0]).abs() < 1e-12);
        // Heated to the largest melt fraction (UHT): the restite melts again and gives up
        // most of its U and Th.
        let again = layers.melt(1, 0.5, 1.0, &melt_residue);
        let (g, g2) = (0.3, 0.5);
        let source = processed;
        let (held, now) = (residue_share(&params, g), residue_share(&params, g2));
        for j in 0..ELEMENTS {
            let expected = source * (held[j] - now[j]);
            assert!(
                (again.elements[j] - expected).abs() < 1e-12,
                "{j} {again:?}"
            );
        }
        let left = layers.share(1) * layers.elements_of(1)[1];
        assert!((left - source * now[1]).abs() < 1e-12);
        assert!(now[1] < 0.1, "{now:?}");
        // UHT melting of fresh fertile material at once.
        let mut uht = start;
        let melt = uht.melt(1, 0.5, 1.0, &melt_residue);
        assert!((melt.elements[1] / processed - (1.0 - now[1])).abs() < 1e-12);
        // With D = 1 for all elements, they move with the felsic mass.
        let mut inert = start;
        let melt = inert.melt(1, 0.5, 0.7, &|g| [1.0 - g; ELEMENTS]);
        for element in melt.elements {
            assert!((element - melt.total).abs() < 1e-12);
        }
    }

    /// The start continents and arc crust (#278): the column holds the inventory of new crust
    /// of its bulk composition; the refractory lower layer keeps the residue's share of its
    /// source's concentration, the upper layer the rest. New crust holds its felsic fraction.
    #[test]
    fn new_crust_holds_the_epochs_heat_producing_elements() {
        let residue = residue();
        let continent = Layers::continental(residue);
        let (column, lower) = (continent.elements(), continent.elements_of(1));
        for ((total, held), share) in column.iter().zip(lower).zip(residue) {
            assert!((total - CONTINENTAL_FELSIC).abs() < 1e-12);
            assert!((held - LOWER_FELSIC * share).abs() < 1e-12);
        }
        // Batch melting to 0.5 at UHT: U and Th keep 0.18 of the source's concentration, K
        // two thirds.
        assert!((residue[0] - 0.1 / 0.55).abs() < 1e-12 && residue[0] == residue[1]);
        assert!((residue[2] - 2.0 / 3.0).abs() < 1e-12);
        let arc = Layers::differentiated(0.5, residue);
        for j in 0..ELEMENTS {
            assert!((arc.elements()[j] - 0.5).abs() < 1e-12);
            assert!(arc.elements_of(0)[j] > arc.felsic_of(0) * arc.share(0));
        }
        assert_eq!(Layers::uniform(0.7).elements(), [0.7; ELEMENTS]);
        // Rescaled to a new reference epoch: the heat stays.
        let mut scaled = continent;
        scaled.scale_elements(0.5);
        let production = [1.0, 2.0, 3.0];
        assert!(
            (2.0 * scaled.heat_production_of(0, &production)
                - continent.heat_production_of(0, &production))
            .abs()
                < 1e-12
        );
    }

    /// Metasediment removed from the top takes fertile material first, then restite with its
    /// extracted melt in proportion.
    #[test]
    fn metasediment_is_taken_from_the_fertile_part() {
        let mut layers = Layers::from_parts_with_restite(&[(1.0, 0.8, 0.5, 0.25)]);
        layers.remove_felsic_from_top(0.2);
        // 0.3 fertile → 0.1, the restite untouched.
        assert!((0.8 * layers.restite_of(0) - 0.5).abs() < 1e-12);
        assert!((0.8 * layers.fertile_of(0) - 0.1).abs() < 1e-12);
        assert!((0.8 * layers.extracted_of(0) - 0.25).abs() < 1e-12);
        // 0.3 of the original column, 0.375 of the present one.
        layers.remove_felsic_from_top(0.375);
        // 0.1 fertile and 0.2 of the restite (0.4 of it, with 0.4 of its melt).
        assert!((0.5 * layers.restite_of(0) - 0.3).abs() < 1e-12);
        assert!(0.5 * layers.fertile_of(0) < 1e-12);
        assert!((0.5 * layers.extracted_of(0) - 0.15).abs() < 1e-12);
    }

    #[test]
    fn continental_crust_has_the_bulk_composition() {
        let layers = Layers::continental(residue());
        assert_eq!(layers.count(), 2);
        assert!((layers.felsic() - CONTINENTAL_FELSIC).abs() < 1e-12);
        assert!((UPPER_FELSIC - 0.905).abs() < 1e-3);
        let arc = Layers::differentiated(CONTINENTAL_FELSIC, residue());
        assert!((arc.share(0) - CONTINENTAL_UPPER_SHARE).abs() < 1e-12);
        let oceanic_arc = Layers::differentiated(0.25, residue());
        assert!((oceanic_arc.felsic() - 0.25).abs() < 1e-12);
        assert!((oceanic_arc.share(0) - 0.0709).abs() < 1e-3);
    }

    /// The worked example of the plan: a continent and oceanic crust mixed by relative depth.
    #[test]
    fn mixing_by_relative_depth_matches_the_worked_example() {
        let mut layers = Layers::continental(residue());
        layers.add(1.0, 0.25, &Layers::uniform(0.0), Placement::Mixed, 2);
        assert_eq!(layers.count(), 2);
        assert!((layers.share(0) - 0.61).abs() < 1e-12);
        let upper = 0.61 * UPPER_FELSIC / (1.25 * 0.61);
        assert!((layers.felsic_of(0) - upper).abs() < 1e-12, "{layers:?}");
        assert!((layers.felsic_of(1) - 0.2 / 1.25).abs() < 1e-12);
        assert!((felsic_mass(1.25, &layers) - CONTINENTAL_FELSIC).abs() < 1e-12);
    }

    #[test]
    fn mixing_a_column_with_itself_changes_nothing() {
        let mut layers = Layers::continental(residue());
        let original = layers;
        layers.add(2.0, 3.0, &original, Placement::Mixed, 2);
        for (a, b) in layers.iter().zip(original.iter()) {
            assert!((a.0 - b.0).abs() < 1e-12 && (a.1 - b.1).abs() < 1e-12);
        }
    }

    #[test]
    fn placements_put_crust_where_it_belongs() {
        let mut column = Layers::uniform(0.0);
        column.add(1.0, 1.0, &Layers::uniform(1.0), Placement::Top, 2);
        assert_eq!((column.top_felsic(), column.bottom_felsic()), (1.0, 0.0));
        let mut column = Layers::uniform(0.0);
        column.add(1.0, 1.0, &Layers::uniform(1.0), Placement::Bottom, 2);
        assert_eq!((column.top_felsic(), column.bottom_felsic()), (0.0, 1.0));
        // Arc crust on oceanic crust: melt on top, cumulates mixed into the base.
        let mut column = Layers::uniform(0.0);
        column.add(
            1.0,
            0.5,
            &Layers::continental(residue()),
            Placement::Wrapped,
            2,
        );
        assert!((column.top_felsic() - UPPER_FELSIC).abs() < 1e-12);
        assert!((column.felsic() * 1.5 - 0.5 * CONTINENTAL_FELSIC).abs() < 1e-12);
        // Three layers with k = 3.
        let mut column = Layers::uniform(0.0);
        column.add(
            1.0,
            0.5,
            &Layers::continental(residue()),
            Placement::Wrapped,
            3,
        );
        assert_eq!(column.count(), 3);
    }

    #[test]
    fn erosion_takes_the_top_layer() {
        let mut layers = Layers::continental(residue());
        let removed = layers.remove_top(0.1);
        assert!((removed - 0.1 * UPPER_FELSIC).abs() < 1e-12);
        assert!((layers.felsic() * 0.9 - (CONTINENTAL_FELSIC - removed)).abs() < 1e-12);
        // Deeper than the upper layer: the rest from the lower one.
        let mut layers = Layers::continental(residue());
        let removed = layers.remove_top(0.7);
        assert!((removed - (0.61 * UPPER_FELSIC + 0.09 * LOWER_FELSIC)).abs() < 1e-12);
        assert_eq!(layers.count(), 1);
        assert!((layers.felsic() - LOWER_FELSIC).abs() < 1e-12);
        // From below.
        let mut layers = Layers::continental(residue());
        let removed = layers.remove_bottom(0.39);
        assert!((removed - 0.39 * LOWER_FELSIC).abs() < 1e-12);
        assert!((layers.felsic() - UPPER_FELSIC).abs() < 1e-12);
    }

    #[test]
    fn melt_moves_felsic_mass_up_and_foundering_takes_mafic_mass() {
        let mut layers = Layers::from_parts(&[(0.61, 0.9), (0.39, 0.5)]);
        let felsic = layers.felsic();
        let moved = layers.melt(1, 0.5, 1.0, &melt_residue).total;
        assert!((moved - 0.39 * 0.5 * 0.5).abs() < 1e-12);
        assert!((layers.felsic() - felsic).abs() < 1e-12);
        let removed = layers.remove_mafic(1, 0.1);
        assert!((removed - 0.1).abs() < 1e-12);
        assert!((layers.felsic() * 0.9 - felsic).abs() < 1e-12);
        // At most the layer's mafic part.
        let mafic = layers.share(1) * (1.0 - layers.bottom_felsic());
        assert!((layers.remove_mafic(1, 1.0) - mafic).abs() < 1e-12);
        assert!((layers.bottom_felsic() - 1.0).abs() < 1e-12);
    }

    /// Random stacks, mixed and changed in random orders, conserve mass and felsic mass.
    #[test]
    fn layer_operations_conserve_felsic_mass() {
        use rand::rngs::ChaCha8Rng;
        use rand::{RngExt, SeedableRng};
        let mut rng = ChaCha8Rng::seed_from_u64(267);
        for k in 1..=MAX_LAYERS {
            let mut layers = Layers::continental(residue());
            layers.merge_to(k);
            let mut mass = 1.0;
            let mut felsic = mass * layers.felsic();
            let mut mix = LayerMix::new(Merging::composition(k));
            let mut mix_mass = 0.0;
            let mut mix_felsic = 0.0;
            for _ in 0..500 {
                let other = Layers::from_parts(&[
                    (rng.random_range(0.0..1.0), rng.random_range(0.0..1.0)),
                    (rng.random_range(0.0..1.0), rng.random_range(0.0..1.0)),
                    (rng.random_range(0.0..1.0), rng.random_range(0.0..1.0)),
                ]);
                let added = rng.random_range(0.0..1.0);
                let placement = [
                    Placement::Top,
                    Placement::Bottom,
                    Placement::Wrapped,
                    Placement::Mixed,
                ][rng.random_range(0..4)];
                layers.add(mass, added, &other, placement, k);
                mass += added;
                felsic += added * other.felsic();
                assert!(layers.count() <= k);
                assert_valid(&layers);
                assert!((felsic_mass(mass, &layers) - felsic).abs() < 1e-9 * mass);
                let removed = rng.random_range(0.0..0.5);
                felsic -= mass * layers.remove_top(removed);
                mass *= 1.0 - removed;
                assert!((felsic_mass(mass, &layers) - felsic).abs() < 1e-9 * mass);
                mix.add(added, &other);
                mix_mass += added;
                mix_felsic += added * other.felsic();
            }
            let mixed = mix.layers();
            assert_valid(&mixed);
            assert!((mixed.felsic() * mix_mass - mix_felsic).abs() < 1e-9 * mix_mass);
        }
    }

    #[test]
    fn heat_mixes_by_mass_and_ignores_unknown_temperatures() {
        let mut heat = HeatMix::default();
        heat.add(1.0, 500.0);
        heat.add(3.0, 700.0);
        heat.add(2.0, f64::NAN);
        assert!((heat.temperature() - 650.0).abs() < 1e-12);
        assert!(HeatMix::default().temperature().is_nan());
    }

    /// Heat-aware merges (#284) keep an element-rich and an element-poor layer of the same
    /// composition apart, where composition-only merges (#282) join them.
    #[test]
    fn heat_aware_merges_keep_rich_and_depleted_layers_apart() {
        // Fertile granite (rich in U, Th, K), the same granite depleted by melt extraction
        // (same felsic and restite fraction, a third of the elements), and a slightly more mafic
        // fertile layer at the base.
        let mut profile = Profile::<{ MAX_LAYERS }>::new();
        profile.push_bottom(unit_part(0.8, 0.0, 1.2));
        profile.push_bottom(unit_part(0.8, 0.0, 0.4));
        profile.push_bottom(unit_part(0.7, 0.0, 0.7));
        let composition = profile.to_layers(2);
        // Composition only: the two granites merge (cost 0), the heat is homogenised.
        assert!((composition.share(0) - 2.0 / 3.0).abs() < 1e-12);
        assert!((composition.elements_of(0)[0] - 0.8).abs() < 1e-12);
        profile.heat_weights = Some(HEAT_WEIGHTS);
        let heat_aware = profile.to_layers(2);
        // Heat-aware: the depleted granite merges with the layer of similar heat below.
        assert!((heat_aware.share(0) - 1.0 / 3.0).abs() < 1e-12);
        assert!((heat_aware.elements_of(0)[0] - 1.2).abs() < 1e-12);
        assert!((heat_aware.elements_of(1)[0] - 0.55).abs() < 1e-12);
    }

    /// Where the heat follows the composition (fertile crust of one epoch: elements = felsic
    /// fraction), heat-aware merges choose the same pairs as composition-only merges (#284).
    #[test]
    fn fertile_stacks_merge_alike_with_and_without_heat() {
        use rand::rngs::ChaCha8Rng;
        use rand::{RngExt, SeedableRng};
        let mut rng = ChaCha8Rng::seed_from_u64(284);
        for _ in 0..200 {
            let parts: Vec<(f64, f64)> = (0..MAX_LAYERS)
                .map(|_| (rng.random_range(0.01..1.0), rng.random_range(0.0..1.0)))
                .collect();
            let layers = Layers::from_parts(&parts);
            for k in 1..MAX_LAYERS {
                let mut composition = layers;
                composition.merge_to(k);
                let mut heat_aware = layers;
                heat_aware.merge_to(Merging {
                    k,
                    heat_weights: Some(HEAT_WEIGHTS),
                });
                assert_eq!(composition.count(), heat_aware.count());
                for i in 0..composition.count() {
                    assert!((composition.share(i) - heat_aware.share(i)).abs() < 1e-12);
                }
            }
        }
    }

    /// A layer of unit mass with the felsic and restite fraction and the same inventory of
    /// each element (#284 tests).
    fn unit_part(felsic: f64, restite: f64, elements: f64) -> Part {
        Part {
            mass: 1.0,
            felsic,
            restite,
            extracted: 0.0,
            elements: [elements; ELEMENTS],
        }
    }

    /// A stack of up to [`MAX_LAYERS`] parts, top first, as they are.
    fn stack(parts: &[Part]) -> Layers {
        let mut profile = Profile::<{ MAX_LAYERS }>::new();
        for part in parts {
            profile.push_bottom(*part);
        }
        profile.to_layers(MAX_LAYERS)
    }

    /// Heat-aware merges reach the placements (#284): fertile metasediment put on a melt-enriched
    /// top layer of the same composition joins it by composition only (a tie with the next
    /// pair, the upper pair wins), but stays apart when merges see the heat.
    #[test]
    fn heat_aware_merges_reach_placements() {
        let column = stack(&[
            unit_part(0.8, 0.0, 1.6),
            unit_part(0.8, 0.0, 0.8),
            unit_part(0.75, 0.0, 0.75),
            unit_part(0.2, 0.2, 0.05),
        ]);
        let added = Layers::uniform(0.8);
        let mut composition = column;
        composition.add(4.0, 1.0, &added, Placement::Top, Merging::composition(4));
        assert!((composition.share(0) - 0.4).abs() < 1e-12);
        assert!((composition.elements_of(0)[0] - 1.2).abs() < 1e-12);
        let mut heat_aware = column;
        let merging = Merging {
            k: 4,
            heat_weights: Some(HEAT_WEIGHTS),
        };
        heat_aware.add(4.0, 1.0, &added, Placement::Top, merging);
        assert!((heat_aware.share(0) - 0.2).abs() < 1e-12);
        assert!((heat_aware.elements_of(0)[0] - 0.8).abs() < 1e-12);
        assert!((heat_aware.elements_of(1)[0] - 1.6).abs() < 1e-12);
        // The two fertile layers below merged instead.
        assert!((heat_aware.share(2) - 0.4).abs() < 1e-12);
    }

    /// A [`LayerMix`] merges by the [`Merging`] it was made with, also after mixing (#284).
    #[test]
    fn layer_mixes_keep_their_merging() {
        let column = stack(&[
            unit_part(0.8, 0.0, 1.2),
            unit_part(0.8, 0.0, 0.4),
            unit_part(0.7, 0.0, 0.7),
        ]);
        for contributions in 1..=3 {
            let mut composition = LayerMix::new(Merging::composition(2));
            let mut heat_aware = LayerMix::new(Merging {
                k: 2,
                heat_weights: Some(HEAT_WEIGHTS),
            });
            for _ in 0..contributions {
                composition.add(3.0, &column);
                heat_aware.add(3.0, &column);
            }
            let (composition, heat_aware) = (composition.layers(), heat_aware.layers());
            assert!(
                (composition.share(0) - 2.0 / 3.0).abs() < 1e-9,
                "{composition:?}"
            );
            assert!(
                (heat_aware.share(0) - 1.0 / 3.0).abs() < 1e-9,
                "{heat_aware:?}"
            );
            assert!((heat_aware.elements_of(0)[0] - 1.2).abs() < 1e-9);
        }
    }
}
