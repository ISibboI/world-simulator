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

/// A stack of up to [`MAX_LAYERS`] layers, top first: each layer's share of the column's mass
/// (the shares sum to 1) and its felsic mass fraction.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layers {
    len: u8,
    share: [f64; MAX_LAYERS],
    felsic: [f64; MAX_LAYERS],
    /// Melt each layer has given up, per unit of its present mass (see
    /// [`Layers::depletion_of`]).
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

impl Layers {
    /// One layer of the felsic fraction `felsic`.
    pub fn uniform(felsic: f64) -> Self {
        let mut layers = Self {
            len: 1,
            share: [0.0; MAX_LAYERS],
            felsic: [0.0; MAX_LAYERS],
            extracted: [0.0; MAX_LAYERS],
        };
        layers.share[0] = 1.0;
        layers.felsic[0] = felsic.clamp(0.0, 1.0);
        layers
    }

    /// Bulk continental crust (#267): a felsic-dominated upper layer
    /// ([`CONTINENTAL_UPPER_SHARE`] of the mass, [`UPPER_FELSIC`]) over a mafic-dominated lower
    /// layer ([`LOWER_FELSIC`]); in bulk [`CONTINENTAL_FELSIC`].
    pub fn continental() -> Self {
        Self::from_parts(&[
            (CONTINENTAL_UPPER_SHARE, UPPER_FELSIC),
            (1.0 - CONTINENTAL_UPPER_SHARE, LOWER_FELSIC),
        ])
    }

    /// Crust of the bulk felsic fraction `felsic` split into a part of the upper-layer
    /// composition ([`UPPER_FELSIC`]) on top and a part of the lower-layer composition
    /// ([`LOWER_FELSIC`]) below: arc crust, its melt over its cumulates (#267). Outside that
    /// range, one layer.
    pub fn differentiated(felsic: f64) -> Self {
        if felsic <= LOWER_FELSIC || felsic >= UPPER_FELSIC {
            return Self::uniform(felsic);
        }
        let upper = (felsic - LOWER_FELSIC) / (UPPER_FELSIC - LOWER_FELSIC);
        Self::from_parts(&[(upper, UPPER_FELSIC), (1.0 - upper, LOWER_FELSIC)])
    }

    /// Layers from `(share, felsic)` pairs, top first, the shares normalised (at most
    /// [`MAX_LAYERS`], merged by the usual rule beyond). Uniform mafic crust if the shares are
    /// all zero.
    pub fn from_parts(parts: &[(f64, f64)]) -> Self {
        let mut profile = Profile::<{ MIX_CAPACITY }>::new();
        for &(share, felsic) in parts {
            profile.push_bottom(share.max(0.0), share.max(0.0) * felsic.clamp(0.0, 1.0), 0.0);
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

    /// Bulk felsic mass fraction of the column.
    pub fn felsic(&self) -> f64 {
        self.iter()
            .map(|(share, felsic)| share * felsic)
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

    /// Share of the column's mass of the layer `index` (top first).
    pub fn share(&self, index: usize) -> f64 {
        self.share[index]
    }

    /// Felsic fraction of the layer `index` (top first).
    pub fn felsic_of(&self, index: usize) -> f64 {
        self.felsic[index]
    }

    /// Felsic melt the layer `index` (top first, #267) has given up, per unit of its present
    /// mass. It is carried as a mass (mixed, merged and removed with the layer's material);
    /// new crust has none.
    pub fn extracted_of(&self, index: usize) -> f64 {
        self.extracted[index]
    }

    /// Depletion of the bottom layer (see [`Layers::depletion_of`]).
    pub fn bottom_depletion(&self, residual: f64) -> f64 {
        self.depletion_of(self.count() - 1, residual)
    }

    /// Fertile source rock of the layer `index` (#267), per unit of its present mass: the layer
    /// is read as fertile felsic rock (the felsic end member) mixed with refractory granulite of
    /// the felsic fraction `residual`, so the fertile part is `(f − residual) / (1 − residual)`
    /// (0 at or below the floor). Moving felsic melt out of the layer lowers it by exactly the
    /// mass moved.
    pub fn fertile_source_of(&self, index: usize, residual: f64) -> f64 {
        if residual >= 1.0 {
            return 0.0;
        }
        ((self.felsic[index] - residual) / (1.0 - residual)).max(0.0)
    }

    /// Depletion of the layer `index` (#267): the degree of melting it has given up, the share
    /// of its fertile source rock (see [`Layers::fertile_source_of`], above the refractory
    /// floor `residual`) that has left as melt, `e / (e + P)` with `e` the extracted melt and
    /// `P` the fertile source it still has; 0 for a fertile layer, 1 for one drained to the
    /// floor by melting. On the scale of the melt fraction
    /// ([`super::eclogite::felsic_melt_fraction_at`]). Granulite at the floor mixed in changes
    /// neither, so it leaves the depletion as it is; material below the floor (basalt,
    /// cumulates) lowers the fertile source (it is clamped at 0 per layer), which only raises
    /// the depletion and suppresses melting; fertile felsic material dilutes it.
    pub fn depletion_of(&self, index: usize, residual: f64) -> f64 {
        let extracted = self.extracted[index];
        let fertile = self.fertile_source_of(index, residual);
        if extracted + fertile > 0.0 {
            extracted / (extracted + fertile)
        } else {
            0.0
        }
    }

    fn profile<const N: usize>(&self, mass: f64) -> Profile<N> {
        let mut profile = Profile::new();
        for i in 0..self.count() {
            let m = self.share[i] * mass;
            profile.push_bottom(m, m * self.felsic[i], m * self.extracted[i]);
        }
        profile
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
                    let (m, f, d) = added.part(i, added_mass);
                    profile.push_top(m, f, d);
                }
            }
            Placement::Bottom => {
                for i in 0..added.count() {
                    let (m, f, d) = added.part(i, added_mass);
                    profile.push_bottom(m, f, d);
                }
            }
            Placement::Wrapped => {
                for index in 0..added.count() {
                    let (m, f, d) = added.part(index, added_mass);
                    if index == 0 {
                        profile.push_top(m, f, d);
                    } else {
                        profile.push_bottom(m, f, d);
                    }
                }
            }
            Placement::Mixed => {
                profile = profile.mixed(&added.profile::<{ MIX_CAPACITY }>(added_mass));
            }
        }
        *self = profile.to_layers(k);
    }

    /// Mass, felsic mass and extracted melt of the layer `index` of a column of `mass`.
    fn part(&self, index: usize, mass: f64) -> (f64, f64, f64) {
        let m = self.share[index] * mass;
        (m, m * self.felsic[index], m * self.extracted[index])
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

    fn remove(&mut self, fraction: f64, from_top: bool) -> f64 {
        let fraction = fraction.clamp(0.0, 1.0);
        if fraction <= 0.0 {
            return 0.0;
        }
        if fraction >= 1.0 {
            let felsic = self.felsic();
            // Nothing left: keep the composition of what went last.
            let last = if from_top { self.count() - 1 } else { 0 };
            let extracted = self.extracted[last];
            *self = Self::uniform(self.felsic[last]);
            self.extracted[0] = extracted;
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
            let take = left.min(profile.mass[i]);
            let felsic = if profile.mass[i] > 0.0 {
                profile.felsic[i] * take / profile.mass[i]
            } else {
                0.0
            };
            if profile.mass[i] > 0.0 {
                profile.extracted[i] -= profile.extracted[i] * take / profile.mass[i];
            }
            profile.mass[i] -= take;
            profile.felsic[i] -= felsic;
            removed += felsic;
            left -= take;
        }
        *self = profile.to_layers(MAX_LAYERS);
        removed
    }

    /// Removes `amount` (a fraction of the column's mass) of mafic material from the layer
    /// `index`, at most its mafic part; returns the fraction removed. The column's mass falls by
    /// it, its felsic mass stays.
    ///
    /// Losing eclogite creates no fertile rock, but on the composition scale the layer's fertile
    /// source (see [`Layers::fertile_source_of`], above the floor `residual`) rises by up to
    /// `residual / (1 − residual)` per unit of mafic mass removed: the felsic part of the
    /// refractory granulite whose mafic part foundered would read as fertile. That rise is
    /// recorded as extracted melt (it is refractory, #267 evaluation), so for melt fractions up
    /// to 1/2 foundering never adds melt a layer can give up (it lowers it by at most
    /// `(1 − 2F)` times the rise). Exact bookkeeping would need a separate refractory felsic
    /// quantity.
    pub fn remove_mafic(&mut self, index: usize, amount: f64, residual: f64) -> f64 {
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        let mafic = (profile.mass[index] - profile.felsic[index]).max(0.0);
        let amount = amount.clamp(0.0, mafic);
        let source = |mass: f64, felsic: f64| {
            if residual >= 1.0 {
                0.0
            } else {
                ((felsic - residual * mass) / (1.0 - residual)).max(0.0)
            }
        };
        let before = source(profile.mass[index], profile.felsic[index]);
        // The extracted melt stays with the felsic material, all of which stays.
        profile.mass[index] -= amount;
        let after = source(profile.mass[index], profile.felsic[index]);
        profile.extracted[index] += (after - before).max(0.0);
        if profile.total() > 0.0 {
            *self = profile.to_layers(MAX_LAYERS);
        } else {
            *self = Self::uniform(self.felsic[index]);
        }
        amount
    }

    /// Moves `amount` (a fraction of the column's mass) of felsic material from the layer
    /// `index` into the top layer (melt rising through the crust), at most the layer's felsic
    /// part, and records it as the residue's extracted melt; returns the amount moved. The melt
    /// arrives fertile. Mass and felsic mass of the column are unchanged.
    pub fn move_felsic_up(&mut self, index: usize, amount: f64) -> f64 {
        if index == 0 || index >= self.count() {
            return 0.0;
        }
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        let amount = amount.clamp(0.0, profile.felsic[index]);
        if amount <= 0.0 {
            return 0.0;
        }
        profile.mass[index] -= amount;
        profile.felsic[index] -= amount;
        profile.extracted[index] += amount;
        profile.mass[0] += amount;
        profile.felsic[0] += amount;
        *self = profile.to_layers(MAX_LAYERS);
        amount
    }

    /// Removes `amount` (a fraction of the column's mass) of felsic material from the top
    /// layers down, each at most its felsic part: the metasediment on top of a basement (see
    /// [`super::Crust::basement`]).
    pub fn remove_felsic_from_top(&mut self, amount: f64) {
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        let mut left = amount.max(0.0);
        for index in 0..profile.len {
            let taken = left.min(profile.felsic[index]);
            if profile.mass[index] > 0.0 {
                profile.extracted[index] *= (1.0 - taken / profile.mass[index]).max(0.0);
            }
            profile.mass[index] -= taken;
            profile.felsic[index] -= taken;
            left -= taken;
        }
        *self = profile.to_layers(MAX_LAYERS);
    }

    /// Adds `amount` (a fraction of the column's mass before) of felsic material to the top
    /// layer: melt that rose from below the crust's base (the felsic part of foundering
    /// eclogite). The column's mass grows by it.
    pub fn add_felsic_on_top(&mut self, amount: f64) {
        if amount <= 0.0 {
            return;
        }
        let mut profile = self.profile::<{ MAX_LAYERS }>(1.0);
        profile.mass[0] += amount;
        profile.felsic[0] += amount;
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

/// A stack of layers as masses (kg/m² or fractions of a column) and felsic masses, top first,
/// with room for `N` layers: the working form of [`Layers`].
#[derive(Clone, Copy, Debug)]
struct Profile<const N: usize> {
    len: usize,
    mass: [f64; N],
    felsic: [f64; N],
    /// Extracted melt (see [`Layers::extracted_of`]).
    extracted: [f64; N],
}

impl<const N: usize> Profile<N> {
    fn new() -> Self {
        Self {
            len: 0,
            mass: [0.0; N],
            felsic: [0.0; N],
            extracted: [0.0; N],
        }
    }

    fn total(&self) -> f64 {
        self.mass[..self.len].iter().sum()
    }

    fn push_bottom(&mut self, mass: f64, felsic: f64, extracted: f64) {
        if self.len == N {
            self.merge_to(N - 1);
        }
        self.mass[self.len] = mass;
        self.felsic[self.len] = felsic;
        self.extracted[self.len] = extracted;
        self.len += 1;
    }

    fn push_top(&mut self, mass: f64, felsic: f64, extracted: f64) {
        if self.len == N {
            self.merge_to(N - 1);
        }
        self.mass.copy_within(0..self.len, 1);
        self.felsic.copy_within(0..self.len, 1);
        self.extracted.copy_within(0..self.len, 1);
        self.mass[0] = mass;
        self.felsic[0] = felsic;
        self.extracted[0] = extracted;
        self.len += 1;
    }

    /// Ward's cost of merging layers `i` and `i + 1`.
    fn cost(&self, i: usize) -> f64 {
        let (a, b) = (self.mass[i], self.mass[i + 1]);
        if a <= 0.0 || b <= 0.0 {
            return 0.0;
        }
        let difference = self.felsic[i] / a - self.felsic[i + 1] / b;
        a * b / (a + b) * difference * difference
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
            self.mass[best] += self.mass[best + 1];
            self.felsic[best] += self.felsic[best + 1];
            self.extracted[best] += self.extracted[best + 1];
            self.mass.copy_within(best + 2..self.len, best + 1);
            self.felsic.copy_within(best + 2..self.len, best + 1);
            self.extracted.copy_within(best + 2..self.len, best + 1);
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
            for i in 0..other.len {
                out.push_bottom(other.mass[i], other.felsic[i], other.extracted[i]);
            }
            return out;
        }
        let mut out = Self::new();
        // Walk both stacks at once in relative depth: `i`, `j` the current layers, `da`, `db`
        // the relative depths of their bottoms, `top` the depth reached.
        let (mut i, mut j) = (0, 0);
        let mut da = self.mass[0] / a;
        let mut db = other.mass[0] / b;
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
            let fa = if self.mass[i] > 0.0 {
                self.felsic[i] / self.mass[i]
            } else {
                0.0
            };
            let fb = if other.mass[j] > 0.0 {
                other.felsic[j] / other.mass[j]
            } else {
                0.0
            };
            let (pa, pb) = (
                ratio(self.extracted[i], self.mass[i]),
                ratio(other.extracted[j], other.mass[j]),
            );
            out.push_bottom(
                (a + b) * interval,
                a * interval * fa + b * interval * fb,
                a * interval * pa + b * interval * pb,
            );
            if last_a && last_b {
                break;
            }
            top = bottom;
            if !last_a && da <= bottom {
                i += 1;
                da += self.mass[i] / a;
            }
            if !last_b && db <= bottom {
                j += 1;
                db += other.mass[j] / b;
            }
        }
        // The intervals sum to the masses only up to rounding; put the exact totals back by
        // scaling (mass) and correcting the felsic mass on the largest layer.
        let felsic_target: f64 = self.felsic[..self.len].iter().sum::<f64>()
            + other.felsic[..other.len].iter().sum::<f64>();
        let total = out.total();
        if total > 0.0 {
            let scale = (a + b) / total;
            for index in 0..out.len {
                out.mass[index] *= scale;
            }
        }
        let felsic: f64 = out.felsic[..out.len].iter().sum();
        let largest = (0..out.len)
            .max_by(|&x, &y| out.mass[x].total_cmp(&out.mass[y]))
            .unwrap_or(0);
        out.felsic[largest] =
            (out.felsic[largest] + felsic_target - felsic).clamp(0.0, out.mass[largest]);
        let extracted_target: f64 = self.extracted[..self.len].iter().sum::<f64>()
            + other.extracted[..other.len].iter().sum::<f64>();
        let extracted: f64 = out.extracted[..out.len].iter().sum();
        out.extracted[largest] = (out.extracted[largest] + extracted_target - extracted).max(0.0);
        out
    }

    /// The stack as [`Layers`] of at most `k` layers.
    fn to_layers(mut self, k: usize) -> Layers {
        // Empty layers merge away first (they cost nothing).
        self.merge_to(k.clamp(1, MAX_LAYERS));
        let total = self.total();
        let mut layers = Layers {
            len: 0,
            share: [0.0; MAX_LAYERS],
            felsic: [0.0; MAX_LAYERS],
            extracted: [0.0; MAX_LAYERS],
        };
        if total <= 0.0 || self.len == 0 {
            let felsic = if self.len > 0 && self.mass[0] > 0.0 {
                self.felsic[0] / self.mass[0]
            } else {
                0.0
            };
            return Layers::uniform(felsic);
        }
        for index in 0..self.len {
            if self.mass[index] <= 0.0 {
                continue;
            }
            let n = usize::from(layers.len);
            layers.share[n] = self.mass[index] / total;
            layers.felsic[n] = (self.felsic[index] / self.mass[index]).clamp(0.0, 1.0);
            layers.extracted[n] = (self.extracted[index] / self.mass[index]).max(0.0);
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
            for i in 0..added.len {
                profile.push_bottom(added.mass[i], added.felsic[i], added.extracted[i]);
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
            assert!(layers.extracted_of(index) >= 0.0, "{layers:?}");
            assert!((0.0..=1.0).contains(&layers.depletion_of(index, LOWER_FELSIC)));
        }
    }

    fn extracted_mass(mass: f64, layers: &Layers) -> f64 {
        mass * layers
            .iter()
            .enumerate()
            .map(|(i, (share, _))| share * layers.extracted_of(i))
            .sum::<f64>()
    }

    /// A random stack with random depletions (the residue of melting in its lower layers).
    fn depleted(rng: &mut rand::rngs::ChaCha8Rng) -> Layers {
        use rand::RngExt;
        let mut layers = Layers::from_parts(&[
            (rng.random_range(0.0..1.0), rng.random_range(0.0..1.0)),
            (rng.random_range(0.0..1.0), rng.random_range(0.0..1.0)),
            (rng.random_range(0.0..1.0), rng.random_range(0.0..1.0)),
        ]);
        for index in 1..layers.count() {
            let amount = rng.random_range(0.0..0.1);
            layers.move_felsic_up(index, amount);
        }
        layers
    }

    /// Extracted melt is carried as a mass (#267): mixing, placements and merges conserve it,
    /// removal takes it in proportion, and the depletion stays within 0 to 1.
    #[test]
    fn extracted_melt_is_conserved() {
        use rand::rngs::ChaCha8Rng;
        use rand::{RngExt, SeedableRng};
        let mut rng = ChaCha8Rng::seed_from_u64(2671);
        for k in 1..=MAX_LAYERS {
            let mut layers = depleted(&mut rng);
            layers.merge_to(k);
            let mut mass = 1.0;
            let mut d = extracted_mass(mass, &layers);
            let mut mix = LayerMix::default();
            let (mut mix_mass, mut mix_d) = (0.0, 0.0);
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
                d += extracted_mass(added, &other);
                assert_valid(&layers);
                assert!((extracted_mass(mass, &layers) - d).abs() < 1e-9 * mass);
                // Erosion takes the top layers' depletion with them.
                let removed = rng.random_range(0.0..0.5);
                let before = layers;
                layers.remove_top(removed);
                let mut left = removed;
                for (i, (share, _)) in before.iter().enumerate() {
                    let take = left.min(share);
                    d -= mass * take * before.extracted_of(i);
                    left -= take;
                }
                mass *= 1.0 - removed;
                assert!((extracted_mass(mass, &layers) - d).abs() < 1e-9);
                mix.add(added, &other);
                mix_mass += added;
                mix_d += extracted_mass(added, &other);
            }
            let mixed = mix.layers(k);
            assert_valid(&mixed);
            assert!((extracted_mass(mix_mass, &mixed) - mix_d).abs() < 1e-9 * mix_mass);
        }
        // Melt arrives fertile; the residue records it.
        let mut layers = Layers::from_parts(&[(0.5, 0.9), (0.5, 0.6)]);
        layers.move_felsic_up(1, 0.1);
        assert_eq!(layers.extracted_of(0), 0.0);
        assert!((layers.extracted_of(1) - 0.1 / 0.4).abs() < 1e-12);
        // Per unit of the residue's mass 0.25 extracted and (0.5 − 0.2) / 0.8 fertile source
        // left; the fertile source before melting (0.5 of the layer's 0.5) is conserved.
        assert!((layers.depletion_of(1, LOWER_FELSIC) - 0.25 / 0.625).abs() < 1e-12);
        let source =
            |l: &Layers| l.share(1) * (l.fertile_source_of(1, LOWER_FELSIC) + l.extracted_of(1));
        assert!((source(&layers) - 0.5 * 0.5).abs() < 1e-12);
        // Basalt mixed in leaves the depletion as it is (nothing fertile added) …
        let mut diluted = layers;
        diluted.add(
            1.0,
            0.2,
            &Layers::uniform(LOWER_FELSIC),
            Placement::Bottom,
            1,
        );
        let mut merged = layers;
        merged.merge_to(1);
        assert!(
            (diluted.depletion_of(0, LOWER_FELSIC) - merged.depletion_of(0, LOWER_FELSIC)).abs()
                < 1e-12
        );
        // … granite dilutes it.
        let mut fresh = layers;
        fresh.add(1.0, 0.2, &Layers::uniform(0.9), Placement::Bottom, 1);
        assert!(fresh.depletion_of(0, LOWER_FELSIC) < merged.depletion_of(0, LOWER_FELSIC) - 0.01);
        // New crust is fertile.
        assert_eq!(Layers::differentiated(0.5).extracted_of(1), 0.0);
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
        let mut layers = Layers::continental();
        let moved = layers.move_felsic_up(1, 1.0);
        assert!((moved - 0.39 * LOWER_FELSIC).abs() < 1e-12);
        assert!((layers.felsic() - CONTINENTAL_FELSIC).abs() < 1e-12);
        assert_eq!(layers.bottom_felsic(), 0.0);
        let removed = layers.remove_mafic(1, 0.1, LOWER_FELSIC);
        assert!((removed - 0.1).abs() < 1e-12);
        assert!((layers.felsic() * 0.9 - CONTINENTAL_FELSIC).abs() < 1e-12);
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
