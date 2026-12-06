//! The deep ocean as a box model of the overturning (#257), solved for its equilibrium in every
//! step: the ocean ventilates in ~10³ years, far faster than a step of the simulation.
//!
//! Boxes, from the climate of the step:
//!
//! - **High-latitude surface `H_N`, `H_S`**: where the deep water forms, one per hemisphere,
//!   always poleward of the Hadley edge ([`Rotation::hadley_edge`]): the ocean poleward of the
//!   polar front (Earth's 60°, mapped with [`Rotation::actual_latitude`]; with little or no
//!   ocean there, also the ocean within 10° of the hemisphere's most poleward ocean, which may
//!   reach equatorward of the front) and the ocean with winter sea
//!   ice. Its temperature `T_H` is that of the late-winter mixed layer (each cell's coldest
//!   month), when the surface water is densest.
//! - **Low-latitude surface `L`**: the rest of the ocean, the warm water above the thermocline
//!   where the deep water upwells; its temperature `T_L` is the annual-mean sea-surface
//!   temperature.
//! - **Deep box `D`**: the lower half of the ocean column.
//!
//! Salinity is not tracked, so the density is temperature only ([`density_anomaly`]): brine
//! rejection enters only as the formation water at the freezing point under sea ice.
//!
//! The overturning follows the thermal-wind scaling with an advective–diffusive thermocline
//! (Robinson & Stommel 1959; Bryan 1987; Marotzke 1997): each hemisphere sinks
//! `ψ_h = C g'_h H² / f_h` with the reduced gravity `g'_h` between its formation water and the
//! low latitudes and the Coriolis parameter `f_h` of its formation region; the thermocline depth
//! `H = κ A / ψ` balances the upwelling `w = ψ / A` over the ocean's area `A` against the
//! diapycnal diffusivity `κ`. Together `ψ = (C κ² A² Σ_h g'_h / f_h)^(1/3)`: the 1/3 law, with
//! `C` calibrated so that an Earth-like reference state sinks [`DeepOceanParams::overturning`].
//!
//! The deep temperature follows Munk's (1966) abyssal recipe: upwelling balances the downward
//! diffusion of heat, which gives the profile `T(z) = T_B + (T_L − T_B) (e^{(z+D)/H} − 1) /
//! (e^{D/H} − 1)` from the temperature `T_B` of the densest formation water that sinks (the
//! abyss fills with it; the lighter source spreads above) at the bottom `z = −D` (the ocean's mean depth) to `T_L` at the surface. The
//! deep box's temperature is its mean over the lower half of the column; it is the bottom water
//! of the seafloor weathering and the carbonate precipitation.

use crate::math;
use crate::rotation::Rotation;

/// Freezing point of sea water (°C).
pub const SEA_WATER_FREEZING: f64 = -1.8;

const GRAVITY: f64 = 9.81;

/// Linear thermal expansion coefficient (1/K) at [`EOS_REFERENCE`] and its change per kelvin
/// (1/K²) of the simplified equation of state (Vallis 2017, §1.5).
const THERMAL_EXPANSION: f64 = 1.67e-4;
const THERMAL_EXPANSION_SLOPE: f64 = 1e-5;
/// Reference temperature (°C) of the equation of state.
const EOS_REFERENCE: f64 = 10.0;

/// Latitude (degrees) of Earth's polar front, the boundary of the Ferrel and the polar cell.
const POLAR_FRONT: f64 = 60.0;
/// Width (degrees) of the formation region of a hemisphere without ocean poleward of the front:
/// the ocean within it of the hemisphere's most poleward ocean cell.
const FALLBACK_WIDTH: f64 = 10.0;
/// Coldest-month sea-ice cover above which a cell forms deep water (brine rejection).
const WINTER_ICE: f64 = 0.5;

/// The reference state of the calibration: low latitudes (the ocean equatorward of 60°) at
/// 21 °C, Earth's annual-mean sea-surface temperature there, formation water at the freezing
/// point at 70° in both hemispheres, Earth's ocean area, today's rotation.
const REFERENCE_LOW_LATITUDES: f64 = 21.0;
const REFERENCE_LATITUDE: f64 = 70.0;
const REFERENCE_AREA: f64 = 3.6e14;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeepOceanParams {
    /// Diapycnal diffusivity `κ` (m²/s) of the ocean interior (Munk 1966; Munk & Wunsch 1998):
    /// with the overturning it sets the thermocline depth.
    pub diffusivity: f64,
    /// Overturning (Sv) of the reference state (see the module documentation), which calibrates
    /// the scaling: Earth's deep overturning, NADW plus the deep AABW cell, is ~20–30 Sv.
    pub overturning: f64,
}

impl Default for DeepOceanParams {
    fn default() -> Self {
        Self {
            diffusivity: 1e-4,
            overturning: 20.0,
        }
    }
}

/// An ocean cell as the box model sees it.
#[derive(Clone, Copy, Debug)]
pub struct OceanCell {
    /// Latitude in degrees.
    pub latitude: f64,
    /// Annual-mean surface temperature (°C).
    pub annual: f64,
    /// Coldest-month surface temperature (°C).
    pub winter: f64,
    /// Sea-ice cover (0 to 1) of the coldest-month, or of the iciest month.
    pub winter_ice: f64,
    /// Depth (m), positive.
    pub depth: f64,
}

/// The equilibrium of the box model.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DeepOcean {
    /// Temperature (°C) of the deep box: the bottom water.
    pub temperature: f64,
    /// Its change per kelvin of uniform surface warming: 1 while the formation water is above
    /// the freezing point, only about the profile's share of the low latitudes (~0.1) once all of
    /// it is at it, in between while part of the formation region is.
    pub sensitivity: f64,
    /// Sinking (Sv) in the north and the south.
    pub overturning: [f64; 2],
    /// Late-winter temperature (°C) of the formation regions, north and south (NaN without
    /// ocean), and their area shares of the ocean.
    pub formation: [f64; 2],
    pub formation_area: [f64; 2],
    /// Temperature (°C) of the bottom water's source: the densest formation water that sinks.
    pub source: f64,
    /// Annual-mean temperature (°C) of the low-latitude surface box (the ocean outside the
    /// formation regions).
    pub low_latitudes: f64,
    /// Weight of the low latitudes in the deep box, the profile's mean shape (0 to ¼).
    pub profile_weight: f64,
    /// Thermocline depth `κ A / ψ` (m; infinite without overturning), the ocean's mean depth
    /// (m) and area (m²).
    pub thermocline: f64,
    pub depth: f64,
    pub area: f64,
}

impl Default for DeepOcean {
    fn default() -> Self {
        Self {
            temperature: f64::NAN,
            sensitivity: f64::NAN,
            overturning: [f64::NAN; 2],
            formation: [f64::NAN; 2],
            formation_area: [f64::NAN; 2],
            source: f64::NAN,
            low_latitudes: f64::NAN,
            profile_weight: f64::NAN,
            thermocline: f64::NAN,
            depth: f64::NAN,
            area: f64::NAN,
        }
    }
}

impl DeepOcean {
    /// The total overturning (Sv).
    pub fn total_overturning(&self) -> f64 {
        self.overturning[0] + self.overturning[1]
    }

    /// The equilibrium of the box model for the ocean `cells` (each of `cell_area` m²) under the
    /// `rotation`; `None` without ocean.
    pub fn solve(
        params: &DeepOceanParams,
        cells: &[OceanCell],
        cell_area: f64,
        rotation: &Rotation,
    ) -> Option<Self> {
        let mut state = Self::equilibrium(params, cells, cell_area, rotation, 0.0)?;
        let warmer = Self::equilibrium(params, cells, cell_area, rotation, 0.5)?;
        let colder = Self::equilibrium(params, cells, cell_area, rotation, -0.5)?;
        state.sensitivity = warmer.temperature - colder.temperature;
        Some(state)
    }

    /// The equilibrium with every surface temperature raised by `offset` (K); without
    /// [`Self::sensitivity`].
    fn equilibrium(
        params: &DeepOceanParams,
        cells: &[OceanCell],
        cell_area: f64,
        rotation: &Rotation,
        offset: f64,
    ) -> Option<Self> {
        if cells.is_empty() {
            return None;
        }
        let water = |t: f64| (t + offset).max(SEA_WATER_FREEZING);
        let hadley = rotation.hadley_edge();
        let front = rotation.actual_latitude(POLAR_FRONT);
        let mean = |filter: &dyn Fn(&OceanCell) -> bool, value: &dyn Fn(&OceanCell) -> f64| {
            let (sum, count) = cells
                .iter()
                .filter(|cell| filter(cell))
                .fold((0.0, 0usize), |(sum, count), cell| {
                    (sum + value(cell), count + 1)
                });
            (count > 0).then_some((sum / count as f64, count))
        };
        let depth = mean(&|_| true, &|c| c.depth.max(0.0)).map_or(0.0, |(d, _)| d);
        let area = cells.len() as f64 * cell_area;

        // Formation regions, poleward of the Hadley edge: the ocean poleward of the polar front
        // (or within FALLBACK_WIDTH of the hemisphere's most poleward ocean) and the ocean with
        // winter sea ice.
        let mut edges = [f64::INFINITY; 2];
        for (index, sign) in [1.0f64, -1.0].into_iter().enumerate() {
            let poleward = cells
                .iter()
                .filter(|c| c.latitude * sign > 0.0)
                .map(|c| c.latitude.abs())
                .fold(f64::NEG_INFINITY, f64::max);
            if poleward > hadley {
                edges[index] = front.min(poleward - FALLBACK_WIDTH).max(hadley);
            }
        }
        let region = |index: usize, c: &OceanCell| {
            let sign = if index == 0 { 1.0 } else { -1.0 };
            let latitude = c.latitude.abs();
            edges[index].is_finite()
                && c.latitude * sign > 0.0
                && latitude > hadley
                && (latitude >= edges[index] || c.winter_ice > WINTER_ICE)
        };
        // The low-latitude box: the rest of the ocean.
        let low_latitudes = mean(&|c| !region(0, c) && !region(1, c), &|c| water(c.annual))
            .or_else(|| mean(&|_| true, &|c| water(c.annual)))
            .map_or(0.0, |(t, _)| t);

        // Late-winter temperature, size and mean latitude of the formation regions.
        let mut formation = [f64::NAN; 2];
        let mut formation_area = [0.0; 2];
        let mut buoyancy = [0.0; 2];
        for index in 0..2 {
            let Some((temperature, count)) = mean(&|c| region(index, c), &|c| water(c.winter))
            else {
                continue;
            };
            let latitude = mean(&|c| region(index, c), &|c| c.latitude.abs()).map_or(90.0, |l| l.0);
            formation[index] = temperature;
            formation_area[index] = count as f64 / cells.len() as f64;
            let reduced_gravity =
                GRAVITY * (density_anomaly(temperature) - density_anomaly(low_latitudes)).max(0.0);
            buoyancy[index] = reduced_gravity / coriolis(rotation.angular_velocity(), latitude);
        }

        // ψ = ψ_ref (A / A_ref)^(2/3) (Σ / Σ_ref)^(1/3): κ cancels with the calibration.
        let reference_buoyancy = 2.0
            * GRAVITY
            * (density_anomaly(SEA_WATER_FREEZING) - density_anomaly(REFERENCE_LOW_LATITUDES))
            / coriolis(Rotation::PRESENT.angular_velocity(), REFERENCE_LATITUDE);
        let sum = buoyancy[0] + buoyancy[1];
        let total = params.overturning
            * math::cbrt((area / REFERENCE_AREA).powi(2) * sum / reference_buoyancy);
        let overturning = if sum > 0.0 {
            [total * buoyancy[0] / sum, total * buoyancy[1] / sum]
        } else {
            [0.0; 2]
        };
        // The bottom water is the densest (coldest) water that sinks; the abyss fills with it,
        // the lighter source spreads above. Without any sinking, the coldest surface water.
        let sinking = (0..2).filter(|&i| buoyancy[i] > 0.0).map(|i| formation[i]);
        let source = if sum > 0.0 {
            sinking.fold(f64::INFINITY, f64::min)
        } else {
            formation
                .into_iter()
                .filter(|t| t.is_finite())
                .fold(low_latitudes, f64::min)
        };
        let thermocline = if total > 0.0 {
            params.diffusivity * area / (total * 1e6)
        } else {
            f64::INFINITY
        };
        let ratio = if thermocline.is_finite() && thermocline > 0.0 {
            depth / thermocline
        } else {
            0.0
        };
        let profile_weight = lower_half_profile_mean(ratio);
        let temperature =
            (source + (low_latitudes - source) * profile_weight).max(SEA_WATER_FREEZING);
        Some(Self {
            temperature,
            sensitivity: f64::NAN,
            overturning,
            formation,
            formation_area,
            source,
            low_latitudes,
            profile_weight,
            thermocline,
            depth,
            area,
        })
    }
}

/// `ρ/ρ₀ − 1` of sea water of the temperature `t` (°C) at constant salinity at the surface:
/// `−α₀ (T − T₀) − (β*/2)(T − T₀)²` (Vallis 2017, §1.5). The expansion `α₀ + β*(T − T₀)` is
/// 3.2e-4/K at 25 °C, 0.5e-4/K at the freezing point.
pub fn density_anomaly(t: f64) -> f64 {
    let d = t - EOS_REFERENCE;
    -THERMAL_EXPANSION * d - 0.5 * THERMAL_EXPANSION_SLOPE * d * d
}

/// `f = 2Ω sin φ` (1/s) at the latitude `latitude` (degrees), at least that of 5°.
fn coriolis(angular_velocity: f64, latitude: f64) -> f64 {
    2.0 * angular_velocity * math::sin(latitude.abs().max(5.0).to_radians())
}

/// Mean of the advective–diffusive profile shape `(e^{rs} − 1)/(e^r − 1)` over the lower half of
/// the column, `s ∈ [0, ½]` from the bottom, for the ratio `r` of the depth to the thermocline
/// depth: `2[(e^{−r/2} − e^{−r})/r − e^{−r}/2] / (1 − e^{−r})`, which tends to ¼ (a linear,
/// purely diffusive profile) as `r → 0` and to 0 for a thin thermocline.
pub fn lower_half_profile_mean(r: f64) -> f64 {
    if r < 1e-3 {
        // Series: ¼ − r/12 + O(r²).
        return 0.25 - r / 12.0;
    }
    let half = math::exp(-0.5 * r);
    let full = half * half;
    2.0 * ((half - full) / r - 0.5 * full) / (1.0 - full)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An ocean of `cells` cells evenly spread in latitude, with the given temperature by
    /// latitude (annual, winter) and depth, and winter ice below the freezing point.
    fn ocean(temperature: impl Fn(f64) -> (f64, f64), depth: f64) -> Vec<OceanCell> {
        (0..1800)
            .map(|i| {
                // Equal-area spacing: sin φ uniform.
                let latitude = math::asin(-1.0 + (i as f64 + 0.5) / 900.0).to_degrees();
                let (annual, winter) = temperature(latitude);
                OceanCell {
                    latitude,
                    annual,
                    winter,
                    winter_ice: if winter <= SEA_WATER_FREEZING {
                        1.0
                    } else {
                        0.0
                    },
                    depth,
                }
            })
            .collect()
    }

    fn earth_like(latitude: f64) -> (f64, f64) {
        let annual = 28.0 - 30.0 * math::sin(latitude.to_radians()).powi(2);
        (annual, annual - 0.1 * latitude.abs())
    }

    fn solve(cells: &[OceanCell], rotation: Rotation) -> DeepOcean {
        DeepOcean::solve(
            &DeepOceanParams::default(),
            cells,
            REFERENCE_AREA / cells.len() as f64,
            &rotation,
        )
        .unwrap()
    }

    #[test]
    fn profile_mean_limits() {
        assert!((lower_half_profile_mean(0.0) - 0.25).abs() < 1e-12);
        // Continuous at the switch to the series.
        let below = lower_half_profile_mean(0.999e-3);
        let above = lower_half_profile_mean(1.001e-3);
        assert!((below - above).abs() < 1e-6, "{below} {above}");
        // The plan's reference: D = 3.7 km, H = 1.8 km.
        let reference = lower_half_profile_mean(3700.0 / 1800.0);
        assert!((reference - 0.109).abs() < 0.002, "{reference}");
        assert!(lower_half_profile_mean(1000.0) < 1e-3);
        let mut previous = 0.25;
        for i in 1..200 {
            let value = lower_half_profile_mean(0.1 * i as f64);
            assert!(value < previous && value > 0.0);
            previous = value;
        }
    }

    #[test]
    fn density_is_densest_cold() {
        assert!(density_anomaly(-1.8) > density_anomaly(4.0));
        assert!(density_anomaly(4.0) > density_anomaly(25.0));
        // The expansion grows with the temperature.
        let cold = density_anomaly(0.0) - density_anomaly(1.0);
        let warm = density_anomaly(25.0) - density_anomaly(26.0);
        assert!(warm > 4.0 * cold, "{cold} {warm}");
    }

    /// The reference state sinks the reference overturning; an Earth-like ocean gets deep water
    /// of 0–3 °C.
    #[test]
    fn earth_like_ocean() {
        // The reference itself: 21 °C equatorward of 60°, freezing poleward of it.
        let reference = ocean(
            |latitude| {
                if latitude.abs() >= 60.0 {
                    (-5.0, -5.0)
                } else {
                    (21.0, 21.0)
                }
            },
            3700.0,
        );
        let state = solve(&reference, Rotation::PRESENT);
        // The formation regions' mean latitude is ~70° (equal area poleward of 60°: 69.6°).
        assert!((state.total_overturning() - 20.0).abs() < 0.2, "{state:?}");
        assert!((state.overturning[0] - state.overturning[1]).abs() < 1e-9);
        assert!((state.thermocline - 1800.0).abs() < 20.0, "{state:?}");
        // −1.8 + 0.1096 × 22.8 °C.
        assert!((state.temperature - 0.70).abs() < 0.05, "{state:?}");
        // At the freezing point only the low latitudes' share follows a warming, less the
        // stronger overturning of the larger contrast.
        assert!(
            state.sensitivity > 0.0 && state.sensitivity < state.profile_weight,
            "{state:?}"
        );

        let state = solve(&ocean(earth_like, 3700.0), Rotation::PRESENT);
        assert!((0.0..3.0).contains(&state.temperature), "{state:?}");
        assert!(
            (10.0..40.0).contains(&state.total_overturning()),
            "{state:?}"
        );
    }

    /// Faster rotation weakens the overturning (`f^(−1/3)`) and deepens the thermocline, which
    /// mixes more warm water down.
    #[test]
    fn faster_rotation_weakens_the_overturning() {
        let cells = ocean(earth_like, 3700.0);
        let today = solve(&cells, Rotation::PRESENT);
        let fast = solve(&cells, Rotation::from_day_length(12.0));
        assert!(fast.total_overturning() < today.total_overturning());
        assert!(fast.thermocline > today.thermocline);
        // Ω × 2 at fixed temperatures: ψ × 2^(−1/3) if the regions did not move; they move
        // with the Hadley edge and the front.
        let ratio = fast.total_overturning() / today.total_overturning();
        assert!((ratio - 0.794).abs() < 0.1, "{ratio}");
    }

    /// A colder formation region strengthens the overturning; the deep water follows it and
    /// never falls below the freezing point.
    #[test]
    fn colder_poles() {
        // The same low latitudes; the cold case is colder poleward of 50°.
        let profile = |extra: f64| {
            move |l: f64| {
                let t = 30.0 - 0.3 * l.abs() - extra * (l.abs() - 50.0).max(0.0);
                (t, t - 2.0)
            }
        };
        let warm = solve(&ocean(profile(0.0), 4000.0), Rotation::PRESENT);
        let cold = solve(&ocean(profile(0.5), 4000.0), Rotation::PRESENT);
        assert!(cold.total_overturning() > warm.total_overturning());
        assert!(cold.temperature < warm.temperature);
        assert!(cold.temperature >= SEA_WATER_FREEZING);
        assert!(warm.formation[0] > cold.formation[0]);
    }

    /// The densest sinking source fills the abyss; a hemisphere without polar ocean
    /// forms its water at its most poleward ocean.
    #[test]
    fn hemispheres() {
        let asymmetric = solve(
            &ocean(
                |l| {
                    let t = 28.0 - 0.2 * l.abs() - if l > 0.0 { 0.0 } else { 0.05 * l.abs() };
                    (t, t)
                },
                4000.0,
            ),
            Rotation::PRESENT,
        );
        // The colder south sinks more and fills the abyss.
        assert!(asymmetric.overturning[1] > asymmetric.overturning[0]);
        assert_eq!(asymmetric.source, asymmetric.formation[1]);
        // Above the freezing point the deep water follows a warming fully.
        assert!(
            (asymmetric.sensitivity - 1.0).abs() < 0.05,
            "{asymmetric:?}"
        );

        // Land poleward of 40° in the north.
        let cells: Vec<OceanCell> = ocean(earth_like, 4000.0)
            .into_iter()
            .filter(|c| c.latitude < 40.0)
            .collect();
        let state = solve(&cells, Rotation::PRESENT);
        assert!(state.formation[0].is_finite() && state.overturning[0] > 0.0);
        assert!(state.formation_area[0] > 0.0);

        // No density contrast: no overturning, a diffusive profile.
        let uniform = solve(&ocean(|_| (15.0, 15.0), 4000.0), Rotation::PRESENT);
        assert_eq!(uniform.total_overturning(), 0.0);
        assert!(uniform.thermocline.is_infinite());
        assert!((uniform.temperature - 15.0).abs() < 1e-9);
        assert!(
            DeepOcean::solve(&DeepOceanParams::default(), &[], 1.0, &Rotation::PRESENT).is_none()
        );
    }
}
