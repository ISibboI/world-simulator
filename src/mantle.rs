//! Mantle reservoirs of carbon and water (#235, `notes/issue-235/plan.md`).
//!
//! One well-mixed mantle box holds the carbon `N_m` (mol) and the water `W_m` (kg). What the
//! mantle degasses is the mantle processed by melting (ridges, the arcs' mantle wedge, plume
//! tails, LIPs) times its concentration: the carbon cycle's existing mantle sources are scaled by
//! `N_m / N_ref` ([`MantleParams::reference_carbon`]), and the same processed mantle carries the
//! water `W_m / M` out. What it regasses is what the slabs carry past the arcs: the tectonics
//! records the subducted sea floor and its carbon by the slab's thermal parameter
//! Φ = age × convergence speed ([`SlabRecord`]), and the share that passes follows the slab's
//! temperature at 125 km depth, from van Keken et al. (2011)'s models of today's subduction zones
//! shifted with the mantle's potential temperature ([`slab_temperature`]).
//!
//! The switches (`--set mantle.carbon=`, `mantle.water=`, `mantle.slab_thermal=`) off give the
//! model without the reservoirs bit for bit: an infinite mantle with fixed slab shares.

use crate::carbon::{NEW_CRUST_AREAL_MASS, SEA_WATER_DENSITY};
use crate::isostasy::MANTLE_DENSITY;
use crate::math;
use crate::tectonics::REFERENCE_MANTLE_TEMPERATURE;

/// Number of bins of `ln Φ` in a [`SlabRecord`].
pub const PHI_BINS: usize = 32;
/// Range of Φ (km) the bins cover; smaller and larger Φ go into the end bins.
const PHI_MIN: f64 = 30.0;
const PHI_MAX: f64 = 30_000.0;

/// The bin of a thermal parameter Φ (km).
pub fn phi_bin(phi: f64) -> usize {
    let width = math::ln(PHI_MAX / PHI_MIN) / PHI_BINS as f64;
    let index = (math::ln(phi.max(PHI_MIN)) - math::ln(PHI_MIN)) / width;
    if index.is_finite() {
        (index.max(0.0) as usize).min(PHI_BINS - 1)
    } else {
        0
    }
}

/// The centre (km, geometric) of bin `index`.
pub fn bin_centre(index: usize) -> f64 {
    let width = math::ln(PHI_MAX / PHI_MIN) / PHI_BINS as f64;
    math::exp(math::ln(PHI_MIN) + (index as f64 + 0.5) * width)
}

/// What subducted with the slabs so far (cumulative), by the slab's thermal parameter Φ: per
/// bin, summed over subducted crust samples. The tectonics keeps it per sample (`area` in
/// samples, carbon in mol/m² summed over samples); [`crate::tectonics::Simulation::slab_record`]
/// scales it by the cell area to m² and mol.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SlabRecord {
    /// Area of subducted samples with oceanic crust formed at a ridge (the hydrated sea floor).
    pub area: [f64; PHI_BINS],
    /// Area of all subducted samples, and their Σ age (Myr) and Σ convergence speed (km/Myr)
    /// times area, for the mean age and speed per bin.
    pub all_area: [f64; PHI_BINS],
    pub age_area: [f64; PHI_BINS],
    pub speed_area: [f64; PHI_BINS],
    /// Carbon of the altered oceanic crust (#234) and of the marble (#233) of the subducted
    /// crystalline crust, and of the subducted sediment's carbonate (#200), in mol.
    pub altered: [f64; PHI_BINS],
    pub marble: [f64; PHI_BINS],
    pub carbonate: [f64; PHI_BINS],
    /// Carbon of the altered crust that foundered with eclogite (#228, mol): it sinks into hot
    /// mantle, not along a cold slab top.
    pub foundered: f64,
}

impl SlabRecord {
    /// Adds one subducted sample (`area`: 1 per sample in the tectonics).
    #[allow(clippy::too_many_arguments)]
    pub fn add(
        &mut self,
        phi: f64,
        sea_floor: bool,
        area: f64,
        age: f64,
        speed: f64,
        altered: f64,
        marble: f64,
        carbonate: f64,
    ) {
        let bin = phi_bin(phi);
        if sea_floor {
            self.area[bin] += area;
        }
        self.all_area[bin] += area;
        self.age_area[bin] += area * age;
        self.speed_area[bin] += area * speed;
        self.altered[bin] += altered;
        self.marble[bin] += marble;
        self.carbonate[bin] += carbonate;
    }

    /// Every quantity times `factor`.
    pub fn scaled(&self, factor: f64) -> Self {
        let scale = |a: [f64; PHI_BINS]| a.map(|x| x * factor);
        Self {
            area: scale(self.area),
            all_area: scale(self.all_area),
            age_area: scale(self.age_area),
            speed_area: scale(self.speed_area),
            altered: scale(self.altered),
            marble: scale(self.marble),
            carbonate: scale(self.carbonate),
            foundered: self.foundered * factor,
        }
    }

    /// `self − before`: what subducted between two records.
    pub fn since(&self, before: &Self) -> Self {
        let minus = |a: [f64; PHI_BINS], b: [f64; PHI_BINS]| {
            let mut out = a;
            for (x, y) in out.iter_mut().zip(b) {
                *x -= y;
            }
            out
        };
        Self {
            area: minus(self.area, before.area),
            all_area: minus(self.all_area, before.all_area),
            age_area: minus(self.age_area, before.age_area),
            speed_area: minus(self.speed_area, before.speed_area),
            altered: minus(self.altered, before.altered),
            marble: minus(self.marble, before.marble),
            carbonate: minus(self.carbonate, before.carbonate),
            foundered: self.foundered - before.foundered,
        }
    }

    pub fn total_area(&self) -> f64 {
        self.area.iter().sum()
    }

    /// The area of hydrated sea floor (m²) in the Φ classes < 300, 300–1000, 1000–3000,
    /// 3000–10 000 and > 10 000 km, for the log.
    pub fn area_by_class(&self) -> [f64; 5] {
        let mut classes = [0.0; 5];
        for (i, area) in self.area.iter().enumerate() {
            let phi = bin_centre(i);
            let class = [300.0, 1000.0, 3000.0, 10_000.0]
                .iter()
                .filter(|&&limit| phi >= limit)
                .count();
            classes[class] += area;
        }
        classes
    }
}

/// A level in the slab at 125 km depth, for [`slab_temperature`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlabLevel {
    /// The top of the sediment.
    Sediment,
    /// The top of the volcanic crust (the altered crust's carbon, marble).
    Crust,
    /// 7 km below the top of the crust: where the slab's water is held (`T₇`).
    Deep,
}

/// The slab's temperature (°C) at 125 km depth at a level, for a thermal parameter Φ (km) and
/// a mantle of potential temperature `mantle_temperature` (°C): van Keken et al. (2011)'s fits
/// to their 56 models of today's subduction zones, `a − b ln Φ`, plus `sensitivity` kelvin per
/// kelvin of the mantle's excess over today's ([`REFERENCE_MANTLE_TEMPERATURE`]; their §4.1:
/// the slab top sees half of a change of T_p, the slab's interior less).
pub fn slab_temperature(
    level: SlabLevel,
    phi: f64,
    mantle_temperature: f64,
    sensitivity: f64,
) -> f64 {
    let (a, b) = match level {
        SlabLevel::Sediment => (1331.0, 58.6),
        SlabLevel::Crust => (1303.0, 60.23),
        SlabLevel::Deep => (1622.0, 132.5),
    };
    a - b * math::ln(phi.max(1.0))
        + sensitivity * (mantle_temperature - REFERENCE_MANTLE_TEMPERATURE)
}

/// The share of the slab's bound water that passes 230 km depth (into the deep mantle) for a
/// slab whose temperature 7 km below its top is `t7` °C at 125 km: van Keken et al. (2011)'s
/// own model output (their Table 2, 56 zones weighted by input; `notes/issue-235/vk2011/`),
/// piecewise linear through the means of the temperature classes, constant outside.
pub fn retained_water(t7: f64) -> f64 {
    const POINTS: [(f64, f64); 5] = [
        (375.0, 0.68),
        (450.0, 0.60),
        (550.0, 0.24),
        (650.0, 0.10),
        (800.0, 0.02),
    ];
    if t7.is_nan() {
        return 0.0;
    }
    if t7 <= POINTS[0].0 {
        return POINTS[0].1;
    }
    for pair in POINTS.windows(2) {
        let ((t0, r0), (t1, r1)) = (pair[0], pair[1]);
        if t7 <= t1 {
            return r0 + (r1 - r0) * (t7 - t0) / (t1 - t0);
        }
    }
    POINTS[4].1
}

/// Parameters of the mantle reservoirs (prefix `mantle.`, part of
/// [`crate::carbon::CarbonParams`]).
#[derive(Clone, Debug)]
pub struct MantleParams {
    /// Whether the mantle's carbon is a finite reservoir: the mantle sources scale with
    /// `N_m / N_ref` and the deep carbon goes into it. Off: an infinite mantle (as before #235).
    pub carbon: bool,
    /// Whether the mantle's water is a reservoir that exchanges water with the ocean: degassing
    /// with the processed mantle, regassing with the slabs. Off: no water exchange.
    pub water: bool,
    /// Whether the slabs' deep shares follow their temperature (Φ and T_p): carbon survives
    /// decarbonation below [`Self::decarbonation_temperature`], water is retained by
    /// [`retained_water`]. Off: the fixed shares (carbon all survives and
    /// [`crate::carbon::CarbonParams::slab_return`] returns at arcs as before; water
    /// [`Self::fixed_water_share`]). Acts only on the reservoirs that are on.
    pub slab_thermal: bool,
    /// Mass of the mantle (kg; as in the mantle's heat capacity, `thermal.heat_capacity`).
    pub mass: f64,
    /// Height (m) of the ridges' melting column (Cowan & Abbot 2014; Foley 2015: 70 km): the
    /// mean extent of melting is the new crust's areal mass over the column's.
    pub melt_depth: f64,
    /// Carbon (mol) at the surface of an Earth-like planet today: crust, sediment, ocean and
    /// air (Hirschmann & Dasgupta 2009), for the start's mantle carbon.
    pub surface_carbon_today: f64,
    /// Water (mass fraction) of today's upper mantle (MORB source, 50–200 ppm), for the start's
    /// mantle water and the log.
    pub reference_water: f64,
    /// Mantle carbon (mol) and water (kg) at the start; NaN: derived from Earth-like totals
    /// (see [`Self::start_carbon_for`], [`Self::start_water_for`]).
    pub start_carbon: f64,
    pub start_water: f64,
    /// Water (kg/m²) bound in subducting sea floor: sediment, crust and the slab's mantle (van
    /// Keken et al. 2011: 1.0 × 10¹² kg/yr over 2.40 km²/yr).
    pub bound_water: f64,
    /// Temperature (°C) of decarbonation at 125 km depth (Foley & Smye 2018's line as quoted by
    /// Höning et al. 2019: 3.125 × 10⁻³ K/m · z + 835.5 K).
    pub decarbonation_temperature: f64,
    /// Warming (K per K of mantle excess) of the slab top and of the slab 7 km below it (van
    /// Keken et al. 2011 §4.1: 0.5 at the top, less below; 0.5 is the upper bound there).
    pub top_sensitivity: f64,
    pub deep_sensitivity: f64,
    /// The retained share of the bound water with [`Self::slab_thermal`] off (van Keken et al.
    /// 2011's global 0.34).
    pub fixed_water_share: f64,
}

impl Default for MantleParams {
    fn default() -> Self {
        Self {
            carbon: true,
            water: false,
            slab_thermal: true,
            mass: 4.0e24,
            melt_depth: 60e3,
            surface_carbon_today: 7.75e21,
            reference_water: 125e-6,
            start_carbon: f64::NAN,
            start_water: f64::NAN,
            bound_water: 4.2e5,
            decarbonation_temperature: 953.0,
            top_sensitivity: 0.5,
            deep_sensitivity: 0.5,
            fixed_water_share: 0.34,
        }
    }
}

impl MantleParams {
    /// Overrides one parameter by name (switches: 0 or 1).
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        let switch = match name {
            "carbon" => Some(&mut self.carbon),
            "water" => Some(&mut self.water),
            "slab_thermal" => Some(&mut self.slab_thermal),
            _ => None,
        };
        if let Some(switch) = switch {
            *switch = value != 0.0;
            return Ok(());
        }
        let field = match name {
            "mass" => &mut self.mass,
            "melt_depth" => &mut self.melt_depth,
            "surface_carbon_today" => &mut self.surface_carbon_today,
            "reference_water" => &mut self.reference_water,
            "start_carbon" => &mut self.start_carbon,
            "start_water" => &mut self.start_water,
            "bound_water" => &mut self.bound_water,
            "decarbonation_temperature" => &mut self.decarbonation_temperature,
            "top_sensitivity" => &mut self.top_sensitivity,
            "deep_sensitivity" => &mut self.deep_sensitivity,
            "fixed_water_share" => &mut self.fixed_water_share,
            _ => anyhow::bail!("unknown mantle parameter {name:?}"),
        };
        *field = value;
        Ok(())
    }

    /// The ridges' mean extent of melting: new crust over the mantle column it comes from.
    pub fn melt_fraction(&self) -> f64 {
        NEW_CRUST_AREAL_MASS / (MANTLE_DENSITY * self.melt_depth)
    }

    /// The mantle's carbon concentration (mol/kg) that gives the ridge coefficient
    /// `ridge_carbon` (mol per kg of new crust): all processed carbon degasses.
    pub fn reference_concentration(&self, ridge_carbon: f64) -> f64 {
        ridge_carbon * self.melt_fraction()
    }

    /// The mantle carbon (mol) at which the mantle sources are the model's coefficients'.
    pub fn reference_carbon(&self, ridge_carbon: f64) -> f64 {
        self.reference_concentration(ridge_carbon) * self.mass
    }

    /// The start's mantle carbon (mol) for a start with `exogenic` mol at the surface: given,
    /// or the Earth-like total (today's mantle at the reference concentration plus today's
    /// surface carbon) less the start's surface carbon.
    pub fn start_carbon_for(&self, ridge_carbon: f64, exogenic: f64) -> f64 {
        if self.start_carbon.is_finite() {
            self.start_carbon.max(0.0)
        } else {
            (self.reference_carbon(ridge_carbon) + self.surface_carbon_today - exogenic).max(0.0)
        }
    }

    /// The start's mantle water (kg) for a start with `ocean` kg of surface water and today's
    /// ocean of `ocean_today` kg: given, or the Earth-like total (today's mantle at
    /// [`Self::reference_water`] plus today's ocean) less the start's ocean.
    pub fn start_water_for(&self, ocean: f64, ocean_today: f64) -> f64 {
        if self.start_water.is_finite() {
            self.start_water.max(0.0)
        } else {
            (self.reference_water * self.mass + ocean_today - ocean).max(0.0)
        }
    }

    /// Whether carbon at the slab top survives decarbonation at bin `index`.
    pub fn carbon_survives(&self, level: SlabLevel, index: usize, mantle_temperature: f64) -> bool {
        slab_temperature(
            level,
            bin_centre(index),
            mantle_temperature,
            self.top_sensitivity,
        ) < self.decarbonation_temperature
    }

    /// The share of the bound water retained at bin `index` (fixed with `slab_thermal` off).
    pub fn water_share(&self, index: usize, mantle_temperature: f64, sensitivity: f64) -> f64 {
        if self.slab_thermal {
            retained_water(slab_temperature(
                SlabLevel::Deep,
                bin_centre(index),
                mantle_temperature,
                sensitivity,
            ))
        } else {
            self.fixed_water_share
        }
    }
}

/// Höning et al. (2019)'s global share of the subducted carbon that survives decarbonation at a
/// mantle of `mantle_temperature` °C, for the log (their uniform spread of slab-top temperatures
/// around a mean that rises with T_p): the share of slabs colder than the decarbonation
/// temperature. Here: today's spread of Φ, 300–6000 km, uniform in ln Φ, at the crust level.
pub fn honing_share(params: &MantleParams, mantle_temperature: f64) -> f64 {
    let (low, high) = (math::ln(300.0), math::ln(6000.0));
    let n = 200;
    let survived = (0..n)
        .filter(|&i| {
            let phi = math::exp(low + (i as f64 + 0.5) / n as f64 * (high - low));
            slab_temperature(
                SlabLevel::Crust,
                phi,
                mantle_temperature,
                params.top_sensitivity,
            ) < params.decarbonation_temperature
        })
        .count();
    survived as f64 / n as f64
}

/// The water exchange of a step, for the log (kg/yr unless noted).
#[derive(Clone, Copy, Debug, Default)]
pub struct WaterState {
    pub degassing: f64,
    pub regassing: f64,
    /// Bound water that subducted.
    pub subducted: f64,
    /// Regassing with the slab's interior warming by 0 and 0.25 K per K of T_p, with the fixed
    /// share, and Magni et al. (2014)'s law (abstract only), for comparison.
    pub regassing_deep_0: f64,
    pub regassing_deep_025: f64,
    pub regassing_fixed: f64,
    pub regassing_magni: f64,
    /// Regassing the ocean's floor did not allow.
    pub limited: f64,
    /// Area-weighted mean `T₇` (°C) of the subducted sea floor.
    pub mean_t7: f64,
    /// Subducted sea floor (m²/yr) by Φ class (see [`SlabRecord::area_by_class`]).
    pub area_by_class: [f64; 5],
}

/// The mantle's water (#235): a reservoir that exchanges water with the ocean.
#[derive(Clone, Debug)]
pub struct MantleWater {
    params: MantleParams,
    water: f64,
    initial: f64,
    degassed: f64,
    regassed: f64,
    state: WaterState,
}

/// What one step of the mantle's water needs.
pub struct WaterInput<'a> {
    pub years: f64,
    /// Mantle processed by melting in the step (kg/yr).
    pub processed: f64,
    /// What subducted in the step (m² and mol).
    pub slab: &'a SlabRecord,
    /// Mantle potential temperature (°C).
    pub mantle_temperature: f64,
    /// Ocean volume (m³) and the volume below which it is not drained.
    pub ocean_volume: f64,
    pub floor: f64,
}

impl MantleWater {
    pub fn new(params: MantleParams, water: f64) -> Self {
        Self {
            params,
            water,
            initial: water,
            degassed: 0.0,
            regassed: 0.0,
            state: WaterState::default(),
        }
    }

    #[cfg(test)]
    pub fn water(&self) -> f64 {
        self.water
    }

    #[cfg(test)]
    pub fn state(&self) -> &WaterState {
        &self.state
    }

    /// `W_m − initial − regassed + degassed`: zero up to rounding.
    pub fn residual(&self) -> f64 {
        self.water - self.initial - self.regassed + self.degassed
    }

    /// One step: returns the volume (m³) of water the ocean gains (negative: loses).
    pub fn step(&mut self, input: &WaterInput) -> f64 {
        let params = &self.params;
        let years = input.years;
        let concentration = self.water / params.mass;
        // All of the processed mantle's water degasses (D_H₂O ≈ 0.01 at F ≥ 0.1).
        let degassed = (concentration * input.processed * years).min(self.water);
        let t_p = input.mantle_temperature;
        let slab = input.slab;
        let regassing_at = |share: &dyn Fn(usize) -> f64| {
            (0..PHI_BINS)
                .map(|i| slab.area[i].max(0.0) * params.bound_water * share(i))
                .sum::<f64>()
        };
        let regassed_law = regassing_at(&|i| params.water_share(i, t_p, params.deep_sensitivity));
        let deep = |k: f64| {
            regassing_at(&|i| {
                retained_water(slab_temperature(SlabLevel::Deep, bin_centre(i), t_p, k))
            })
        };
        // Magni et al. (2014): water (kg/m²) past the arc from the slab's speed (cm/yr), age
        // (Myr) and T_p (°C), 1e5 × max(0, 1.06 v + 0.14 a − 0.023 T_p + 17).
        let magni = (0..PHI_BINS)
            .map(|i| {
                let all = slab.all_area[i];
                if all <= 0.0 || slab.area[i] <= 0.0 {
                    return 0.0;
                }
                let age = slab.age_area[i] / all;
                let speed = slab.speed_area[i] / all / 10.0;
                slab.area[i] * 1e5 * (1.06 * speed + 0.14 * age - 0.023 * t_p + 17.0).max(0.0)
            })
            .sum::<f64>();
        let subducted_area = slab.total_area().max(0.0);
        let t7_area = (0..PHI_BINS)
            .map(|i| {
                slab.area[i].max(0.0)
                    * slab_temperature(SlabLevel::Deep, bin_centre(i), t_p, params.deep_sensitivity)
            })
            .sum::<f64>();
        // The ocean is not drained below its floor.
        let room = ((input.ocean_volume - input.floor).max(0.0)) * SEA_WATER_DENSITY + degassed;
        let regassed = regassed_law.min(room);
        self.water += regassed - degassed;
        self.degassed += degassed;
        self.regassed += regassed;
        let per_year = |kg: f64| if years > 0.0 { kg / years } else { 0.0 };
        self.state = WaterState {
            degassing: per_year(degassed),
            regassing: per_year(regassed),
            subducted: per_year(subducted_area * params.bound_water),
            regassing_deep_0: per_year(deep(0.0)),
            regassing_deep_025: per_year(deep(0.25)),
            regassing_fixed: per_year(regassing_at(&|_| params.fixed_water_share)),
            regassing_magni: per_year(magni),
            limited: per_year(regassed_law - regassed),
            mean_t7: if subducted_area > 0.0 {
                t7_area / subducted_area
            } else {
                f64::NAN
            },
            area_by_class: slab.area_by_class().map(per_year),
        };
        (degassed - regassed) / SEA_WATER_DENSITY
    }

    /// One line for the log.
    pub fn summary(&self, ocean_volume_ratio: f64) -> String {
        let s = &self.state;
        let p = &self.params;
        let ocean_mass_today = 1.335e18 * SEA_WATER_DENSITY;
        let a = s.area_by_class;
        format!(
            "mantle water: {:.3e} kg ({:.0} ppm, {:.3} OM; start {:.3e}) | degassing {:.3e} kg/yr, \
             regassing {:.3e} (subducted {:.3e}, retained {:.3}, limited {:.2e}) | regassing \
             with k_deep 0 {:.3e}, 0.25 {:.3e}, fixed share {:.3e}, Magni {:.3e} | mean T₇ {:.0} °C \
             | sea floor by Φ < 300 / 300–1000 / 1000–3000 / 3000–10000 / > 10000 km: {:.2} / \
             {:.2} / {:.2} / {:.2} / {:.2} km²/yr | ocean {:.4} of the start | closure {:.1e}",
            self.water,
            1e6 * self.water / p.mass,
            self.water / ocean_mass_today,
            self.initial,
            s.degassing,
            s.regassing,
            s.subducted,
            s.regassing / s.subducted.max(1e-30),
            s.limited,
            s.regassing_deep_0,
            s.regassing_deep_025,
            s.regassing_fixed,
            s.regassing_magni,
            s.mean_t7,
            a[0] / 1e6,
            a[1] / 1e6,
            a[2] / 1e6,
            a[3] / 1e6,
            a[4] / 1e6,
            ocean_volume_ratio,
            self.residual() / self.initial.max(1.0),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_fits_give_van_kekens_temperatures() {
        let at = |level| slab_temperature(level, 1000.0, 1350.0, 0.5);
        assert!((at(SlabLevel::Sediment) - 926.2).abs() < 0.5);
        assert!((at(SlabLevel::Crust) - 886.9).abs() < 0.5);
        assert!((at(SlabLevel::Deep) - 706.7).abs() < 0.5);
        let hotter = slab_temperature(SlabLevel::Crust, 1000.0, 1450.0, 0.5);
        assert!((hotter - at(SlabLevel::Crust) - 50.0).abs() < 1e-9);
    }

    /// The Φ above which carbon decarbonates (plan §3.2).
    #[test]
    fn decarbonation_thresholds() {
        let params = MantleParams::default();
        let threshold = |level: SlabLevel, t_p: f64| {
            let (a, b) = match level {
                SlabLevel::Sediment => (1331.0, 58.6),
                _ => (1303.0, 60.23),
            };
            let shift = params.top_sensitivity * (t_p - 1350.0);
            math::exp((a + shift - params.decarbonation_temperature) / b)
        };
        for (level, t_p, expected) in [
            (SlabLevel::Crust, 1350.0, 330.0),
            (SlabLevel::Crust, 1500.0, 1150.0),
            (SlabLevel::Crust, 1575.0, 2150.0),
            (SlabLevel::Sediment, 1350.0, 630.0),
            (SlabLevel::Sediment, 1500.0, 2300.0),
            (SlabLevel::Sediment, 1575.0, 4300.0),
        ] {
            let phi = threshold(level, t_p);
            assert!(
                (phi / expected - 1.0).abs() < 0.03,
                "{level:?} {t_p}: {phi}"
            );
        }
        // Bins: the coldest slabs keep their carbon, the hottest lose it.
        assert!(params.carbon_survives(SlabLevel::Crust, PHI_BINS - 1, 1350.0));
        assert!(!params.carbon_survives(SlabLevel::Crust, 0, 1350.0));
    }

    /// The retention law reproduces van Keken et al.'s global 0.34 on their own 56 zones.
    #[test]
    fn retained_water_on_van_kekens_zones() {
        // Per zone (as `vk2011/vk.py` reads it): the last 18 numbers are longitude, latitude,
        // speed (km/Myr), age (Myr), length (km), sediment, and the water (Tg/Myr/m) entering,
        // at 100, 150 and 230 km.
        let table = include_str!("../notes/issue-235/vk2011/vk_table2.txt");
        let (mut input, mut model, mut law) = (0.0, 0.0, 0.0);
        let mut zones = 0;
        for line in table.lines() {
            let fields: Vec<&str> = line.split_whitespace().collect();
            if fields.len() < 20 {
                continue;
            }
            let numbers: Vec<f64> = fields[fields.len() - 18..]
                .iter()
                .map(|f| f.replace('−', "-").parse().unwrap())
                .collect();
            let (speed, age, length) = (numbers[2], numbers[3], numbers[4]);
            let (entering, deep) = (numbers[6], numbers[9]);
            let t7 = slab_temperature(SlabLevel::Deep, speed * age, 1350.0, 0.5);
            input += length * entering;
            model += length * deep;
            law += length * entering * retained_water(t7);
            zones += 1;
        }
        assert_eq!(zones, 56);
        assert!((model / input - 0.34).abs() < 0.01, "{}", model / input);
        assert!((law / input - 0.34).abs() < 0.02, "{}", law / input);
    }

    #[test]
    fn bins_cover_the_range() {
        assert_eq!(phi_bin(1.0), 0);
        assert_eq!(phi_bin(1e9), PHI_BINS - 1);
        assert_eq!(phi_bin(f64::NAN), 0);
        for i in 0..PHI_BINS {
            assert_eq!(phi_bin(bin_centre(i)), i);
        }
    }

    #[test]
    fn retained_water_is_piecewise_linear() {
        assert_eq!(retained_water(300.0), 0.68);
        assert_eq!(retained_water(900.0), 0.02);
        assert!((retained_water(500.0) - 0.42).abs() < 1e-12);
        let mut last = 1.0;
        for t in 300..900 {
            let r = retained_water(t as f64);
            assert!(r <= last);
            last = r;
        }
    }

    /// The reference inventory follows from the ridge coefficient and the melting column.
    #[test]
    fn reference_inventory() {
        let params = MantleParams::default();
        let n_ref = params.reference_carbon(0.03);
        assert!((n_ref / 1.23e22 - 1.0).abs() < 0.01, "{n_ref:e}");
        let start = params.start_carbon_for(0.03, crate::presets::START_CARBON);
        assert!((start / 1.82e22 - 1.0).abs() < 0.01, "{start:e}");
        let ocean_today = 1.335e18 * SEA_WATER_DENSITY;
        let water = params.start_water_for(1.25 * ocean_today, ocean_today);
        assert!((water / 1.57e20 - 1.0).abs() < 0.02, "{water:e}");
    }

    /// The water budget closes, the reservoir relaxes to the balance of degassing and
    /// regassing, and the floor limits the regassing.
    #[test]
    fn water_budget_closes_and_relaxes() {
        let params = MantleParams {
            water: true,
            ..MantleParams::default()
        };
        let mut slab = SlabRecord::default();
        slab.add(2000.0, true, 4.6e6, 60.0, 33.0, 0.0, 0.0, 0.0);
        let mut mantle = MantleWater::new(params.clone(), 1.57e20);
        let processed = 2.0e15;
        let mut ocean = 1.7e18;
        for _ in 0..20_000 {
            let change = mantle.step(&WaterInput {
                years: 1e6,
                processed,
                slab: &slab.scaled(1e6),
                mantle_temperature: 1350.0,
                ocean_volume: ocean,
                floor: 0.0,
            });
            ocean += change;
        }
        assert!(mantle.residual().abs() <= 1e-9 * mantle.water());
        let regassing =
            4.6e6 * params.bound_water * params.water_share(phi_bin(2000.0), 1350.0, 0.5);
        let steady = regassing / processed * params.mass;
        assert!(
            (mantle.water() / steady - 1.0).abs() < 1e-3,
            "{} {steady}",
            mantle.water()
        );
        // The floor: an ocean at its floor gives no more than the degassing back.
        let mut dry = MantleWater::new(params, 0.0);
        let change = dry.step(&WaterInput {
            years: 1e6,
            processed,
            slab: &slab.scaled(1e6),
            mantle_temperature: 1350.0,
            ocean_volume: 1e10,
            floor: 1e10,
        });
        assert_eq!(change, 0.0);
        assert!(dry.state().limited > 0.0);
    }

    /// With `slab_thermal` off the fixed share is retained.
    #[test]
    fn fixed_share_without_slab_temperatures() {
        let params = MantleParams {
            slab_thermal: false,
            ..MantleParams::default()
        };
        for i in 0..PHI_BINS {
            assert_eq!(params.water_share(i, 1600.0, 0.5), 0.34);
        }
    }
}
