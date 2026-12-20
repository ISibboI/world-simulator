//! Mafic underplating of the crust by decompression melts of the mantle (#277).
//!
//! Two sources of basalt that the model's mantle makes but did not add to the crust before:
//!
//! - **Rifts** ([`Melting::rift_melt`]): stretching lithosphere by β lifts its base from `L` to
//!   `L/β`, and the asthenosphere melts by decompression once it rises above the depth `z_s` at
//!   which it starts to melt (McKenzie & Bickle 1988; White & McKenzie 1989). The melt of a
//!   column whose top rises to `L` is `M(L) = h_r ((z_s − L)/z_s)²` (a ridge for `L` = 0), the
//!   form the plumes use ([`super::volcanism::lid_factor`]). In uniform stretching the mantle
//!   below a rift thins by the same β as its crust, so the lithosphere's base is taken as
//!   `L = L_c h / h_c` (`h` the crust thickness, `h_c` = 35 km of normal continental crust under
//!   `L_c` = 130 km of lithosphere), and one stretching increment melts
//!   `M(L_after) − M(L_before)`. The crust does not heal: mantle that has melted and cooled back
//!   into lithosphere (depleted) does not melt again when the rift stretches further, only the
//!   fresh asthenosphere that the further thinning brings up does (a thermal proxy, which heals,
//!   would melt the same mantle again and again).
//! - **Foundered roots** ([`Melting::delamination_melt`]): what founders as eclogite is replaced
//!   by asthenosphere rising from the lithosphere's base to the Moho, which melts by the fraction
//!   that decompression to the Moho gives, `F(z) = (2 h_r ρ_r / (z_s ρ_m)) (z_s − z)/z_s`
//!   (post-delamination magmatism; Kay & Kay 1993, Ducea 2001).
//!
//! Both use the model's own mantle melting: the ridge crust `h_r(T_p)`
//! ([`normal_ridge_thickness`], [`ridge_crust_density`]) and the melting depth
//! `z_s ∝ T_p − T_sol` ([`melting_depth`], as for the ridge degassing). The basalt is split by
//! the continental intrusive-to-extrusive ratio (I/E ≈ 10; Crisp 1984, White, Crisp & Spera
//! 2006): the intrusive part is underplated at the base of the crust, the extrusive part lies on
//! top; both are the mafic end member. The intrusive part releases its latent heat and its heat
//! above the Moho temperature at the Moho ([`super::eclogite::latent_moho_change`]). Underplate
//! below the eclogite transition founders like any mafic crust. Arcs and plumes are unchanged:
//! arc crust already has its gabbroic base, plume crust is already underplated. See
//! `notes/issue-277/plan.md`.

use super::crust::{normal_ridge_thickness, ridge_crust_density};
use super::eclogite::{REFERENCE_MANTLE_TEMPERATURE, latent_moho_change};
use super::keel::{self, Keel, KeelSource};
use super::weak_zones::REFERENCE_CONTINENTAL_THICKNESS;
use super::*;
use crate::isostasy::MANTLE_DENSITY;

/// Erupted (extrusive) share of continental magma, `1 / (1 + I/E)` with I/E ≈ 10 (Crisp 1984;
/// White, Crisp & Spera 2006): most magma stalls in the thick crust.
pub(super) const CONTINENTAL_ERUPTED: f64 = 1.0 / 11.0;

/// Dry solidus of peridotite at the surface (°C; as in [`super::thermal`]).
const SURFACE_SOLIDUS: f64 = 1120.0;

/// Pressure (Pa) at which mantle of the reference potential temperature starts to melt
/// (~2 GPa at 1350 °C; [`super::thermal`]).
const REFERENCE_MELTING_PRESSURE: f64 = 2.0e9;

/// Gravitational acceleration (m/s²).
const GRAVITY: f64 = 9.81;

/// Latent heat of crystallisation of basalt (J/kg; Turcotte & Schubert).
const BASALT_LATENT_HEAT: f64 = 4.0e5;

/// Specific heat of basaltic magma and gabbro (J/(kg K)).
const BASALT_HEAT_CAPACITY: f64 = 1000.0;

/// Temperature (°C) of basaltic magma ponding at the base of the crust: near its liquidus at
/// 1–1.5 GPa (~1250 °C); the heat it brings is its latent heat and its excess over the Moho
/// temperature, and the Moho never gets hotter than the magma.
const INTRUSION_TEMPERATURE: f64 = 1250.0;

/// Parameters of the underplating (prefix `underplating.` in `--set`).
#[derive(Clone, Debug)]
pub struct UnderplatingParams {
    /// Whether decompression melts underplate the crust (`underplating.enabled=0`: main as
    /// before #277).
    pub enabled: bool,
    /// The two sources, each switchable for ablations.
    pub rift: bool,
    pub delamination: bool,
}

impl Default for UnderplatingParams {
    fn default() -> Self {
        Self {
            enabled: true,
            rift: true,
            delamination: true,
        }
    }
}

impl UnderplatingParams {
    /// Sets the parameter `name` (without the `underplating.` prefix; off for 0).
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        match name {
            "enabled" => self.enabled = value != 0.0,
            "rift" => self.rift = value != 0.0,
            "delamination" => self.delamination = value != 0.0,
            _ => anyhow::bail!("unknown underplating parameter {name}"),
        }
        Ok(())
    }
}

/// Depth (m) at which mantle of potential temperature `potential` (°C) starts to melt by
/// decompression: ∝ `T_p − T_sol`, ~62 km at 1350 °C, ~115 km at 1550 °C; 0 below the solidus.
pub fn melting_depth(potential: f64) -> f64 {
    let reference = REFERENCE_MELTING_PRESSURE / (MANTLE_DENSITY * GRAVITY);
    (reference * (potential - SURFACE_SOLIDUS) / (REFERENCE_MANTLE_TEMPERATURE - SURFACE_SOLIDUS))
        .max(0.0)
}

/// The mantle's decompression melting in one step, and what the underplating added.
#[derive(Clone, Copy, Debug)]
pub(super) struct Melting {
    /// Melt mass (kg/m²) of a ridge: `h_r ρ_r`.
    pub ridge_mass: f64,
    /// Melting depth `z_s` (m).
    pub depth: f64,
    /// Thickness (m) of cold continental lithosphere.
    pub lid: f64,
    pub rift: bool,
    pub delamination: bool,
    /// Thickness cap of the crust (m) and how stacks merge.
    pub max_thickness: f64,
    pub merging: Merging,
    /// Added so far (kg/m² summed over samples): by rifts, by foundered roots, and the heat
    /// released at the Moho (J/m² summed over samples).
    pub added_rift: f64,
    pub added_delamination: f64,
    pub heat: f64,
    /// Whether the melts leave residue in the lithosphere (`keel.enabled`, #274), at the mantle
    /// potential temperature `potential` (°C), and what they left so far (summed over samples).
    pub keel: bool,
    pub potential: f64,
    pub keel_rift: Keel,
    pub keel_delamination: Keel,
    /// Whether continental lithosphere melts below its keel's lid where it is thicker than
    /// [`Melting::lid`] (`keel.melting`, #274).
    pub keel_lid: bool,
}

impl Melting {
    /// Melt mass (kg/m²) of a column whose top rises to the depth `top` (m): `M(L)`.
    fn column_melt(&self, top: f64) -> f64 {
        if self.depth <= 0.0 {
            return 0.0;
        }
        let column = ((self.depth - top) / self.depth).clamp(0.0, 1.0);
        self.ridge_mass * column * column
    }

    /// Melt mass (kg/m²) of stretching continental lithosphere whose crust thins from `before`
    /// to `after` m (see the module documentation); 0 if the rift source is off.
    #[cfg(test)]
    pub fn rift_melt(&self, before: f64, after: f64) -> f64 {
        self.rift_melt_below(0.0, before, after)
    }

    /// [`Melting::rift_melt`] of lithosphere at least `keel` m thick per m of crust (a keel
    /// stretched together with its crust, #274; 0 without).
    fn rift_melt_below(&self, keel: f64, before: f64, after: f64) -> f64 {
        if !self.rift || after >= before || after < 0.0 {
            return 0.0;
        }
        let base = |thickness: f64| {
            (self.lid * thickness / REFERENCE_CONTINENTAL_THICKNESS).max(keel * thickness)
        };
        (self.column_melt(base(after)) - self.column_melt(base(before))).max(0.0)
    }

    /// Thickness (m) of the cold lithosphere of `crust`: [`Melting::lid`], or the keel's
    /// lithosphere where it is thicker (`keel.melting`, #274).
    pub fn lid_of(&self, crust: &Crust) -> f64 {
        if self.keel_lid && crust.is_continental_origin() {
            self.lid.max(keel::lithosphere(crust))
        } else {
            self.lid
        }
    }

    /// Melt fraction (by mass) of mantle that rose from below the melting depth to `depth` (m).
    fn melt_fraction(&self, depth: f64) -> f64 {
        if self.depth <= 0.0 {
            return 0.0;
        }
        let column = ((self.depth - depth) / self.depth).clamp(0.0, 1.0);
        2.0 * self.ridge_mass / (self.depth * MANTLE_DENSITY) * column
    }

    /// Melt mass (kg/m²) of the asthenosphere that fills the space of `foundered` kg/m² of crust
    /// removed at the density `density` (the column's thickness it took) at the Moho depth
    /// `moho` (m), rising from the lithosphere's base `lid` (m); 0 if the source is off. An
    /// approximation: only the crustal root's space is filled (the mantle lithosphere that may
    /// go with it is not modelled), by mantle that rose from the lithosphere's base.
    pub fn delamination_melt(&self, foundered: f64, density: f64, moho: f64, lid: f64) -> f64 {
        if !self.delamination || foundered <= 0.0 || density <= 0.0 {
            return 0.0;
        }
        let source = lid.min(self.depth).max(moho);
        let fraction = (self.melt_fraction(moho) - self.melt_fraction(source)).max(0.0);
        foundered / density * MANTLE_DENSITY * fraction
    }

    /// Thickness (m) of the lithosphere of `crust` with the thermal fraction `fraction`
    /// ([`Melting::lid_of`]).
    pub fn lithosphere_base_of(&self, crust: &Crust, fraction: f64) -> f64 {
        self.lid_of(crust) * (1.0 - fraction.clamp(0.0, 1.0))
    }

    /// Adds the residue of `melt` kg/m² of decompression melt to the lithosphere of `crust`
    /// (#274, [`Keel::of_melt`]), its thickness at most `cap` m; returns it. Nothing without
    /// [`Melting::keel`].
    pub fn add_residue(&self, crust: &mut Crust, melt: f64, cap: f64) -> Keel {
        if !self.keel || melt <= 0.0 {
            return Keel::NONE;
        }
        let mut residue = Keel::of_melt(melt, self.potential);
        residue.thickness = residue.thickness.min(cap.max(0.0));
        crust.keel += residue;
        residue
    }

    /// Adds `melt` kg/m² of basalt to `crust`: the intrusive part at the base (with its heat at
    /// the Moho), the extrusive part on top. Returns the mass added (the thickness cap may keep
    /// some out).
    pub fn underplate(&mut self, crust: &mut Crust, melt: f64) -> f64 {
        if melt <= 0.0 || crust.thickness <= 0.0 {
            return 0.0;
        }
        let before = crust.mass();
        let intruded = melt * (1.0 - CONTINENTAL_ERUPTED);
        let erupted = melt - intruded;
        let basalt = |mass: f64, placement: Placement| AddedCrust {
            thickness: mass / PLUME_CRUST_DENSITY,
            density: PLUME_CRUST_DENSITY,
            layers: Layers::uniform(0.0),
            metasediment: 0.0,
            carbon: CrustCarbon::NONE,
            moho_temperature: f64::NAN,
            placement,
        };
        crust.add_crust_with(
            &basalt(intruded, Placement::Bottom),
            self.max_thickness,
            self.merging,
        );
        // The lavas on top only where they fit below the thickness cap (else the cap would
        // thin the column from below, taking its lower crust).
        let room = (self.max_thickness - crust.thickness).max(0.0) * PLUME_CRUST_DENSITY;
        let erupted = erupted.min(room);
        if erupted > 0.0 {
            crust.add_crust_with(
                &basalt(erupted, Placement::Top),
                self.max_thickness,
                self.merging,
            );
        }
        if crust.moho_temperature.is_finite() && crust.moho_temperature < INTRUSION_TEMPERATURE {
            let heat = BASALT_LATENT_HEAT
                + BASALT_HEAT_CAPACITY * (INTRUSION_TEMPERATURE - crust.moho_temperature);
            let change = latent_moho_change(heat, intruded, None, crust.thickness, crust.thickness);
            crust.moho_temperature = (crust.moho_temperature + change).min(INTRUSION_TEMPERATURE);
            self.heat += heat * intruded;
        }
        crust.mass() - before
    }

    /// Melts the lithosphere below `crust`, whose crust thinned from `before` to `after` m,
    /// and underplates the melt; returns the mass added.
    pub fn rift(&mut self, crust: &mut Crust, before: f64, after: f64) -> f64 {
        let keel = if self.keel_lid && crust.is_continental_origin() && after > 0.0 {
            keel::lithosphere(crust) / after
        } else {
            0.0
        };
        let melt = self.rift_melt_below(keel, before, after);
        let added = self.underplate(crust, melt);
        self.added_rift += added;
        self.keel_rift += self.add_residue(crust, added, f64::INFINITY);
        added
    }
}

impl Simulation {
    /// The step's decompression melting for the underplating, or `None` when it is off (then
    /// nothing changes: main as before #277).
    pub(super) fn melting(&self) -> Option<Melting> {
        let params = &self.params.underplating;
        if !params.enabled {
            return None;
        }
        let excess = self.mantle_excess();
        let potential = self.mantle_temperature();
        // (The magma's temperature at the Moho is its liquidus, not the potential temperature.)
        Some(Melting {
            ridge_mass: normal_ridge_thickness(excess) * ridge_crust_density(excess),
            depth: melting_depth(potential),
            lid: self.params.volcanism.continental_lid,
            rift: params.rift,
            delamination: params.delamination,
            max_thickness: self.params.max_crust_thickness,
            merging: self.layer_merging(),
            added_rift: 0.0,
            added_delamination: 0.0,
            heat: 0.0,
            keel: self.params.keel.enabled,
            potential,
            keel_rift: Keel::NONE,
            keel_delamination: Keel::NONE,
            keel_lid: self.params.keel.melting(),
        })
    }

    /// Books what `melting` added in the ledger (crust mass and diagnostics).
    pub(super) fn record_underplating(&mut self, melting: &Melting) {
        let added = melting.added_rift + melting.added_delamination;
        if added != 0.0 {
            self.ledger.record(ledger::Term::Underplating, added);
        }
        self.ledger.underplating_rift += melting.added_rift;
        self.ledger.underplating_delamination += melting.added_delamination;
        self.ledger.underplating_heat += melting.heat;
        self.book_keel(KeelSource::Rift, melting.keel_rift);
        self.book_keel(KeelSource::Delamination, melting.keel_delamination);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn melting(potential: f64) -> Melting {
        let excess = potential - REFERENCE_MANTLE_TEMPERATURE;
        Melting {
            ridge_mass: normal_ridge_thickness(excess) * ridge_crust_density(excess),
            depth: melting_depth(potential),
            lid: VolcanismParams::default().continental_lid,
            rift: true,
            delamination: true,
            max_thickness: TectonicParams::default().max_crust_thickness,
            merging: Merging::composition(4),
            added_rift: 0.0,
            added_delamination: 0.0,
            heat: 0.0,
            keel: false,
            potential,
            keel_rift: Keel::NONE,
            keel_delamination: Keel::NONE,
            keel_lid: false,
        }
    }

    #[test]
    fn melting_starts_deeper_in_hotter_mantle() {
        assert!((melting_depth(1350.0) - 61.8e3).abs() < 0.5e3);
        assert!((melting_depth(1550.0) - 115.5e3).abs() < 1e3);
        assert_eq!(melting_depth(1100.0), 0.0);
    }

    /// McKenzie & Bickle (1988): with today's mantle, cold continental lithosphere melts only
    /// once stretched by ~2, a few km at β = 5; full stretching gives a ridge's crust.
    #[test]
    fn rift_melt_follows_mckenzie_and_bickle() {
        let m = melting(1350.0);
        let km = |mass: f64| mass / m.ridge_mass * normal_ridge_thickness(0.0) / 1e3;
        let h = REFERENCE_CONTINENTAL_THICKNESS;
        let stretched = |beta: f64| h / beta;
        assert_eq!(m.rift_melt(h, stretched(1.5)), 0.0);
        let five = km(m.rift_melt(h, stretched(5.0)));
        assert!((1.0..4.0).contains(&five), "{five} km at β = 5");
        assert!((km(m.rift_melt(h, 0.0)) - 7.0).abs() < 1e-6);
        // Hot mantle melts early (volcanic margins).
        let hot = melting(1590.0);
        let two = hot.rift_melt(h, stretched(2.0)) / hot.ridge_mass;
        assert!(two > 0.1, "{two} of a ridge at β = 2");
        // Increments add up to the whole, and re-thickening does not melt.
        let steps = hot.rift_melt(h, 25e3) + hot.rift_melt(25e3, 15e3);
        assert!((steps - hot.rift_melt(h, 15e3)).abs() < 1e-9 * hot.ridge_mass);
        assert_eq!(hot.rift_melt(15e3, 25e3), 0.0);
        let mut off = hot;
        off.rift = false;
        assert_eq!(off.rift_melt(h, 15e3), 0.0);
    }

    #[test]
    fn foundered_roots_melt_more_in_hotter_mantle() {
        let hot = melting(1590.0);
        let ratio = hot.delamination_melt(1.0, 2950.0, 50e3, 130e3);
        assert!((0.15..0.35).contains(&ratio), "{ratio}");
        let today = melting(1350.0).delamination_melt(1.0, 2950.0, 50e3, 130e3);
        assert!(today < 0.1 && today > 0.0, "{today}");
        // Below the melting depth nothing melts; a source above it melts less.
        assert_eq!(
            melting(1350.0).delamination_melt(1.0, 2950.0, 70e3, 130e3),
            0.0
        );
        assert!(hot.delamination_melt(1.0, 2950.0, 50e3, 80e3) < ratio);
    }

    #[test]
    fn underplate_goes_mostly_to_the_base_and_heats_the_moho() {
        let mut m = melting(1590.0);
        let mut crust = Crust {
            layers: Layers::continental([0.5; 3]),
            moho_temperature: 700.0,
            ..crate::tectonics::crust::new_oceanic_crust(0.0)
        };
        crust.thickness = 35e3;
        crust.density = CONTINENTAL_DENSITY;
        let (mass, felsic) = (crust.mass(), crust.felsic_mass());
        let melt = 1e6;
        let added = m.underplate(&mut crust, melt);
        assert!((added - melt).abs() < 1e-6 * melt);
        assert!((crust.mass() - mass - melt).abs() < 1e-6 * melt);
        assert!((crust.felsic_mass() - felsic).abs() < 1e-6 * felsic);
        assert_eq!(crust.layers.bottom_felsic(), 0.0);
        assert!(crust.layers.top_felsic() < UPPER_FELSIC_FOR_TEST);
        assert!(crust.moho_temperature > 700.0);
        assert!(m.heat > 0.0);
    }

    const UPPER_FELSIC_FOR_TEST: f64 = super::super::layers::UPPER_FELSIC;
}
