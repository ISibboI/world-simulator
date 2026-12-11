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
//! grows beyond `k` merges the neighbouring pair whose merging loses the least compositional
//! variance (Ward's criterion, `m_i m_j / (m_i + m_j) (f_i − f_j)²`): similar or thin layers
//! merge first. Every operation conserves the column's mass and felsic mass exactly (up to
//! rounding). See `notes/issue-267/plan.md`.
//!
//! Each layer also carries its **restite** (part of its felsic fraction: the granulitic residue
//! of felsic melting, and the dry granulite of the start continents' lower crust and of arc
//! cumulates) and the melt its restite has given up ([`Layers::melt`]). Both are masses: mixing,
//! merging and removal carry them exactly like the felsic mass, foundering (mafic mass only)
//! leaves them, and only melting turns fertile felsic material into restite. Merges use the
//! felsic and the restite fraction in Ward's criterion. See `notes/issue-267/plan-restite.md`.
//!
//! [`TectonicParams::crust_layers`]: super::TectonicParams::crust_layers

use super::crust::CONTINENTAL_FELSIC;

/// Most layers a sample can hold (the largest allowed `crust_layers`).
pub const MAX_LAYERS: usize = 4;

/// Layers an accumulator of many columns keeps before it merges (see [`LayerMix`]).
const MIX_CAPACITY: usize = 8;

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
}

impl Layers {
    const EMPTY: Self = Self {
        len: 0,
        share: [0.0; MAX_LAYERS],
        felsic: [0.0; MAX_LAYERS],
        restite: [0.0; MAX_LAYERS],
        extracted: [0.0; MAX_LAYERS],
    };

    /// One layer of the felsic fraction `felsic`, all of it fertile.
    pub fn uniform(felsic: f64) -> Self {
        let mut layers = Self::EMPTY;
        layers.len = 1;
        layers.share[0] = 1.0;
        layers.felsic[0] = felsic.clamp(0.0, 1.0);
        layers
    }

    /// Bulk continental crust (#267): a felsic-dominated upper layer
    /// ([`CONTINENTAL_UPPER_SHARE`] of the mass, [`UPPER_FELSIC`], fertile) over a
    /// mafic-dominated lower layer ([`LOWER_FELSIC`], its felsic part refractory granulite, see
    /// [`REFRACTORY_DEGREE`]); in bulk [`CONTINENTAL_FELSIC`].
    pub fn continental() -> Self {
        Self::from_profile(&[
            Part::fertile(CONTINENTAL_UPPER_SHARE, UPPER_FELSIC),
            Part::refractory(1.0 - CONTINENTAL_UPPER_SHARE, LOWER_FELSIC),
        ])
    }

    /// Crust of the bulk felsic fraction `felsic` split into a part of the upper-layer
    /// composition ([`UPPER_FELSIC`], fertile) on top and a part of the lower-layer composition
    /// ([`LOWER_FELSIC`], refractory) below: arc crust, its melt over its cumulates (#267).
    /// Outside that range, one fertile layer.
    pub fn differentiated(felsic: f64) -> Self {
        if felsic <= LOWER_FELSIC || felsic >= UPPER_FELSIC {
            return Self::uniform(felsic);
        }
        let upper = (felsic - LOWER_FELSIC) / (UPPER_FELSIC - LOWER_FELSIC);
        Self::from_profile(&[
            Part::fertile(upper, UPPER_FELSIC),
            Part::refractory(1.0 - upper, LOWER_FELSIC),
        ])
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
        }
    }

    /// Adds `added_mass` (areal mass) of crust with the layers `added` to this column of
    /// `mass`, placed by `placement`, and merges to at most `k` layers.
    pub fn add(
        &mut self,
        mass: f64,
        added_mass: f64,
        added: &Layers,
        placement: Placement,
        k: usize,
    ) {
        if added_mass <= 0.0 {
            return;
        }
        if mass <= 0.0 {
            *self = *added;
            self.merge_to(k);
            return;
        }
        let mut profile = self.profile::<{ MIX_CAPACITY }>(mass);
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
        *self = profile.to_layers(k);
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
    pub fn melt(&mut self, index: usize, fraction: f64, rise: f64) -> Melt {
        if index == 0 || index >= self.count() || fraction <= 0.0 || rise <= 0.0 {
            return Melt::default();
        }
        let fraction = fraction.min(1.0);
        let rise = rise.min(1.0);
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        let part = profile.parts[index];
        let processed = (part.felsic - part.restite).max(0.0) * rise;
        let from_fertile = fraction * processed;
        let from_restite = ((fraction * (part.restite + part.extracted) - part.extracted).max(0.0)
            * rise)
            .min(part.restite.max(0.0));
        let total = from_fertile + from_restite;
        if total <= 0.0 {
            return Melt::default();
        }
        let layer = &mut profile.parts[index];
        layer.mass -= total;
        layer.felsic -= total;
        layer.restite = (layer.restite + processed - total).max(0.0);
        layer.extracted += total;
        profile.parts[0].mass += total;
        profile.parts[0].felsic += total;
        *self = profile.to_layers(MAX_LAYERS);
        Melt {
            total,
            from_restite,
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
        profile.parts[0].mass += amount;
        profile.parts[0].felsic += amount;
        *self = profile.to_layers(MAX_LAYERS);
    }

    /// Merges neighbouring layers (Ward's criterion) until at most `k` (1 to
    /// [`MAX_LAYERS`]) are left.
    pub fn merge_to(&mut self, k: usize) {
        if self.count() > k.max(1) {
            *self = self.profile::<{ MAX_LAYERS }>(1.0).to_layers(k);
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
}

impl Part {
    /// `mass` of fertile crust of the felsic fraction `felsic`.
    fn fertile(mass: f64, felsic: f64) -> Self {
        let mass = mass.max(0.0);
        Self {
            mass,
            felsic: mass * felsic.clamp(0.0, 1.0),
            ..Self::default()
        }
    }

    /// `mass` of crust of the felsic fraction `felsic` whose felsic part is refractory
    /// granulite at [`REFRACTORY_DEGREE`].
    fn refractory(mass: f64, felsic: f64) -> Self {
        let part = Self::fertile(mass, felsic);
        Self {
            restite: part.felsic,
            extracted: part.felsic * REFRACTORY_DEGREE / (1.0 - REFRACTORY_DEGREE),
            ..part
        }
    }

    fn add(&mut self, other: &Part) {
        self.mass += other.mass;
        self.felsic += other.felsic;
        self.restite += other.restite;
        self.extracted += other.extracted;
    }

    fn subtract(&mut self, other: &Part) {
        self.mass -= other.mass;
        self.felsic -= other.felsic;
        self.restite -= other.restite;
        self.extracted -= other.extracted;
    }

    fn scaled(&self, factor: f64) -> Part {
        Part {
            mass: self.mass * factor,
            felsic: self.felsic * factor,
            restite: self.restite * factor,
            extracted: self.extracted * factor,
        }
    }

    /// Felsic and restite fractions.
    fn fractions(&self) -> (f64, f64) {
        (
            ratio(self.felsic, self.mass),
            ratio(self.restite, self.mass),
        )
    }
}

/// A stack of layers as [`Part`]s, top first, with room for `N` layers: the working form of
/// [`Layers`].
#[derive(Clone, Copy, Debug)]
struct Profile<const N: usize> {
    len: usize,
    parts: [Part; N],
}

impl<const N: usize> Profile<N> {
    fn new() -> Self {
        Self {
            len: 0,
            parts: [Part::default(); N],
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

    /// Ward's cost of merging layers `i` and `i + 1`, in the felsic and restite fractions.
    fn cost(&self, i: usize) -> f64 {
        let (a, b) = (self.parts[i], self.parts[i + 1]);
        if a.mass <= 0.0 || b.mass <= 0.0 {
            return 0.0;
        }
        let ((fa, ra), (fb, rb)) = (a.fractions(), b.fractions());
        a.mass * b.mass / (a.mass + b.mass) * ((fa - fb).powi(2) + (ra - rb).powi(2))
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
            let next = self.parts[best + 1];
            self.parts[best].add(&next);
            self.parts.copy_within(best + 2..self.len, best + 1);
            self.len -= 1;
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
            for part in &other.parts[..other.len] {
                out.push_bottom(*part);
            }
            return out;
        }
        let mut out = Self::new();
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
}

impl Default for LayerMix {
    fn default() -> Self {
        Self {
            profile: Profile::new(),
        }
    }
}

impl LayerMix {
    /// Adds `mass` (areal mass) of a column with the layers `layers`.
    pub fn add(&mut self, mass: f64, layers: &Layers) {
        if mass <= 0.0 {
            return;
        }
        let added = layers.profile::<{ MAX_LAYERS }>(mass);
        self.profile = if self.profile.len == 0 {
            let mut profile = Profile::new();
            for part in &added.parts[..added.len] {
                profile.push_bottom(*part);
            }
            profile
        } else {
            self.profile.mixed(&added)
        };
    }

    /// The mixture's layers, at most `k`.
    pub fn layers(&self, k: usize) -> Layers {
        if self.profile.len == 0 {
            return Layers::uniform(0.0);
        }
        self.profile.to_layers(k)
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
    fn totals(mass: f64, layers: &Layers) -> [f64; 3] {
        let mut sums = [0.0; 3];
        for i in 0..layers.count() {
            let m = mass * layers.share(i);
            sums[0] += m * layers.felsic_of(i);
            sums[1] += m * layers.restite_of(i);
            sums[2] += m * layers.extracted_of(i);
        }
        sums
    }

    fn assert_totals(mass: f64, layers: &Layers, expected: [f64; 3]) {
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
            layers.melt(index, fraction, rise);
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
        for k in 1..=MAX_LAYERS {
            let mut layers = depleted(&mut rng);
            layers.merge_to(k);
            let mut mass = 1.0;
            let mut sums = totals(mass, &layers);
            let mut mix = LayerMix::default();
            let (mut mix_mass, mut mix_sums) = (0.0, [0.0; 3]);
            for _ in 0..300 {
                let other = depleted(&mut rng);
                let added = rng.random_range(0.0..1.0);
                let placement = [
                    Placement::Top,
                    Placement::Bottom,
                    Placement::Wrapped,
                    Placement::Mixed,
                ][rng.random_range(0..4)];
                layers.add(mass, added, &other, placement, k);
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
                );
                let (p1, t1) = (fertile(&layers), totals(mass, &layers));
                assert_valid(&layers);
                assert!((t1[0] - t0[0]).abs() < 1e-9 * mass);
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
            let mixed = mix.layers(k);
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
        let melt = layers.melt(1, 0.3, 1.0);
        assert!((melt.total - 0.3 * 0.3).abs() < 1e-12 && melt.from_restite == 0.0);
        assert_eq!(layers.restite_of(0), 0.0);
        assert_eq!(layers.extracted_of(0), 0.0);
        // The residue: 0.41 of the column, 0.21 restite and 0.2 mafic.
        assert!((layers.share(1) - 0.41).abs() < 1e-12);
        assert!((layers.restite_of(1) - 0.21 / 0.41).abs() < 1e-12);
        assert!(layers.fertile_of(1) < 1e-12);
        assert!((layers.depletion_of(1) - 0.3).abs() < 1e-12);
        // At the same melt fraction nothing more; at 50% the difference of the source.
        assert_eq!(layers.melt(1, 0.3, 1.0).total, 0.0);
        let more = layers.melt(1, 0.5, 1.0);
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
        assert_eq!(Layers::differentiated(0.5).restite_of(0), 0.0);
        assert_eq!(
            Layers::differentiated(0.5).depletion_of(1),
            REFRACTORY_DEGREE
        );
        let continent = Layers::continental();
        assert_eq!(continent.restite_of(0), 0.0);
        assert!((continent.restite_of(1) - LOWER_FELSIC).abs() < 1e-15);
        assert!(
            (continent.restite() - (1.0 - CONTINENTAL_UPPER_SHARE) * LOWER_FELSIC).abs() < 1e-15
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
        let layers = Layers::continental();
        assert_eq!(layers.count(), 2);
        assert!((layers.felsic() - CONTINENTAL_FELSIC).abs() < 1e-12);
        assert!((UPPER_FELSIC - 0.905).abs() < 1e-3);
        let arc = Layers::differentiated(CONTINENTAL_FELSIC);
        assert!((arc.share(0) - CONTINENTAL_UPPER_SHARE).abs() < 1e-12);
        let oceanic_arc = Layers::differentiated(0.25);
        assert!((oceanic_arc.felsic() - 0.25).abs() < 1e-12);
        assert!((oceanic_arc.share(0) - 0.0709).abs() < 1e-3);
    }

    /// The worked example of the plan: a continent and oceanic crust mixed by relative depth.
    #[test]
    fn mixing_by_relative_depth_matches_the_worked_example() {
        let mut layers = Layers::continental();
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
        let mut layers = Layers::continental();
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
        column.add(1.0, 0.5, &Layers::continental(), Placement::Wrapped, 2);
        assert!((column.top_felsic() - UPPER_FELSIC).abs() < 1e-12);
        assert!((column.felsic() * 1.5 - 0.5 * CONTINENTAL_FELSIC).abs() < 1e-12);
        // Three layers with k = 3.
        let mut column = Layers::uniform(0.0);
        column.add(1.0, 0.5, &Layers::continental(), Placement::Wrapped, 3);
        assert_eq!(column.count(), 3);
    }

    #[test]
    fn erosion_takes_the_top_layer() {
        let mut layers = Layers::continental();
        let removed = layers.remove_top(0.1);
        assert!((removed - 0.1 * UPPER_FELSIC).abs() < 1e-12);
        assert!((layers.felsic() * 0.9 - (CONTINENTAL_FELSIC - removed)).abs() < 1e-12);
        // Deeper than the upper layer: the rest from the lower one.
        let mut layers = Layers::continental();
        let removed = layers.remove_top(0.7);
        assert!((removed - (0.61 * UPPER_FELSIC + 0.09 * LOWER_FELSIC)).abs() < 1e-12);
        assert_eq!(layers.count(), 1);
        assert!((layers.felsic() - LOWER_FELSIC).abs() < 1e-12);
        // From below.
        let mut layers = Layers::continental();
        let removed = layers.remove_bottom(0.39);
        assert!((removed - 0.39 * LOWER_FELSIC).abs() < 1e-12);
        assert!((layers.felsic() - UPPER_FELSIC).abs() < 1e-12);
    }

    #[test]
    fn melt_moves_felsic_mass_up_and_foundering_takes_mafic_mass() {
        let mut layers = Layers::from_parts(&[(0.61, 0.9), (0.39, 0.5)]);
        let felsic = layers.felsic();
        let moved = layers.melt(1, 0.5, 1.0).total;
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
            let mut layers = Layers::continental();
            layers.merge_to(k);
            let mut mass = 1.0;
            let mut felsic = mass * layers.felsic();
            let mut mix = LayerMix::default();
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
            let mixed = mix.layers(k);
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
}
