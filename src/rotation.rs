//! The rotation of the planet: the day lengthens by tidal braking (#208, phase 2), and the
//! rotation rate sets the width of the circulation cells and the poleward transport of heat and
//! moisture by weather systems.
//!
//! **Day length.** Tides raised by a large moon brake the planet's spin and push the moon out;
//! the day of an Earth–Moon-like system lengthens from ~13 h at 4.0 Ga to 24 h today.
//! [`day_length`] interpolates linearly in age between geological constraints (piecewise linear,
//! no transcendental math):
//!
//! | age (Ma) | day (h) | constraint |
//! |---:|---:|---|
//! | 4000 (epoch 0) | 13.2 (± ~2) | extrapolated with the slope between 3.2 and 2.46 Ga |
//! | 3200 | 15.2 | Moodies Group tidal deposits, recomputed by Farhat et al. (2022, Table 3) (Eulenfeld & Heubeck, 2023, get ~13 h from the same rocks) |
//! | 2460 | 17.0 | Joffre Formation cyclostratigraphy (Lantink et al., 2022) |
//! | 1400 | 18.7 | Xiamaling Formation cyclostratigraphy (Meyers & Malinverno, 2018) |
//! | 500 | 21.8 | Luoyixi and Alum shale cyclostratigraphy (Farhat et al., 2022); Elatina tidal rhythmites, 620 Ma: 21.9 h (Williams, 2000) |
//! | 0 | 24.0 | today |
//!
//! After today the day lengthens by [`FUTURE_BRAKING`], the mean rate since 2.46 Ga (today's
//! faster rate is a transient near-resonance of the ocean tide; Farhat et al., 2022): 29.4 h at
//! the end of the longest run (1.9 Gyr after today). A stall of the day at ~19–21 h by a
//! resonance of the atmospheric thermal tide (Zahnle & Walker, 1987; Bartlett & Stevenson, 2016;
//! Mitchell & Kirscher, 2023) is not included: it rests mainly on stromatolite estimates and is
//! not supported by the robust cyclostratigraphic points above (Laskar et al., 2024,
//! Sedimentologika), which give a slow Proterozoic without a flat segment; whether the
//! resonance was strong enough to lock is debated (Wu et al., 2023, against Farhat et al.). See `notes/issue-208/phase2/`.
//!
//! **Climate.** [`Rotation`] gives the scalings by which the rotation rate `Ω` enters the climate,
//! each exactly neutral at today's rotation:
//!
//! - the eddy diffusivity of heat and moisture scales as `Ω^(−4/5)` (Vladilo et al., 2015:
//!   baroclinic eddies mixing over the Rhines scale; it follows aquaplanet GCMs over
//!   0.3–10 Ω₀, Kaspi & Showman, 2015);
//! - the edge of the Hadley cell, 30° today, as `Ω^(−1/2)` (Held, 2000: the cell ends where its
//!   winds become baroclinically unstable; the winter descending edge in idealised GCMs over a
//!   wide range of `Ω`, Hill, Bordoni & Mitchell, 2022; Mitchell & Hill, 2021, find a weaker
//!   `Ω^(−1/3)` for the downdraft width: 25° instead of 22° at a 13.2 h day). The wind belts of Earth's three-cell circulation are read at a
//!   [reference latitude](Rotation::reference_latitude): the Hadley cell maps to Earth's, the
//!   rest of the hemisphere to Earth's Ferrel and polar cells.
//!
//! The Coriolis parameter of the ocean's Ekman transport and gyres uses `Ω` itself.

use crate::math;

/// Today's day length in hours.
pub const PRESENT_DAY_LENGTH: f64 = 24.0;
/// Today's angular velocity of the rotation in rad/s (sidereal), which the climate used before
/// the rotation changed with time; [`Rotation::angular_velocity`] scales it with the day length
/// (the ratio of solar days differs from that of sidereal days by < 0.3%).
pub const EARTH_ROTATION: f64 = 7.292e-5;
/// Lengthening of the day after today, in hours per Myr: the mean rate since 2.46 Ga.
pub const FUTURE_BRAKING: f64 = (PRESENT_DAY_LENGTH - 17.0) / 2460.0;
/// Edge of the Hadley cell at today's rotation, in degrees from the equator of the circulation.
pub const PRESENT_HADLEY_EDGE: f64 = 30.0;
/// Exponent of the eddy diffusivity in the rotation rate (Vladilo et al., 2015).
const DIFFUSIVITY_EXPONENT: f64 = -0.8;
/// Exponent of the Hadley cell's edge in the rotation rate (Held, 2000).
const HADLEY_EXPONENT: f64 = -0.5;

/// Day length (hours) by age (Myr before today), from the oldest to today; see the module
/// documentation.
const DAY_LENGTH_BY_AGE: [(f64, f64); 6] = [
    (4000.0, 13.2),
    (3200.0, 15.2),
    (2460.0, 17.0),
    (1400.0, 18.7),
    (500.0, 21.8),
    (0.0, PRESENT_DAY_LENGTH),
];

/// The day length in hours `time` Myr into a run, which starts at epoch 0 (4.0 Ga, see
/// [`crate::sun`]). Before epoch 0 it stays at the start's value.
pub fn day_length(time: f64) -> f64 {
    let age = crate::sun::PRESENT_EPOCH * 1000.0 - time;
    if age <= 0.0 {
        return PRESENT_DAY_LENGTH - age * FUTURE_BRAKING;
    }
    for pair in DAY_LENGTH_BY_AGE.windows(2) {
        let ((old, old_day), (young, young_day)) = (pair[0], pair[1]);
        if age >= young {
            if age >= old {
                return old_day;
            }
            return young_day + (old_day - young_day) * (age - young) / (old - young);
        }
    }
    PRESENT_DAY_LENGTH
}

/// The rotation rate of the planet relative to today's, and the climate's scalings with it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rotation {
    /// `Ω / Ω₀`: today's day length over the day length.
    ratio: f64,
}

impl Default for Rotation {
    fn default() -> Self {
        Self::PRESENT
    }
}

impl Rotation {
    /// Today's rotation: every scaling is exactly neutral.
    pub const PRESENT: Self = Self { ratio: 1.0 };

    /// The rotation of a day of `hours` hours (positive).
    pub fn from_day_length(hours: f64) -> Self {
        Self {
            ratio: PRESENT_DAY_LENGTH / hours,
        }
    }

    /// The rotation `time` Myr into a run: a fixed day of `day_length` hours if positive,
    /// otherwise the tidal history [`day_length`].
    pub fn of_run(day_length: f64, time: f64) -> Self {
        if day_length > 0.0 {
            Self::from_day_length(day_length)
        } else {
            Self::from_day_length(self::day_length(time))
        }
    }

    /// `Ω / Ω₀`.
    pub fn ratio(&self) -> f64 {
        self.ratio
    }

    /// The day length in hours.
    pub fn day_length(&self) -> f64 {
        PRESENT_DAY_LENGTH / self.ratio
    }

    /// Whether this is exactly today's rotation.
    pub fn is_present(&self) -> bool {
        self.ratio == 1.0
    }

    /// The angular velocity in rad/s; exactly [`EARTH_ROTATION`] today.
    pub fn angular_velocity(&self) -> f64 {
        EARTH_ROTATION * self.ratio
    }

    /// Factor of the eddy diffusivity of heat and moisture, `(Ω/Ω₀)^(−4/5)`; exactly 1 today.
    pub fn eddy_diffusivity_factor(&self) -> f64 {
        if self.is_present() {
            1.0
        } else {
            math::powf(self.ratio, DIFFUSIVITY_EXPONENT)
        }
    }

    /// The edge of the Hadley cell in degrees from the equator of the circulation,
    /// `30° (Ω/Ω₀)^(−1/2)`, at most 60°.
    pub fn hadley_edge(&self) -> f64 {
        if self.is_present() {
            PRESENT_HADLEY_EDGE
        } else {
            (PRESENT_HADLEY_EDGE * math::powf(self.ratio, HADLEY_EXPONENT)).min(60.0)
        }
    }

    /// The latitude (degrees, either sign) of Earth's three-cell circulation that corresponds to
    /// the latitude `latitude` of this planet's circulation: inside the Hadley cell, linear from
    /// the equator to its edge at 30°; beyond it, linear from the edge to the pole. Exactly the
    /// input today.
    pub fn reference_latitude(&self, latitude: f64) -> f64 {
        if self.is_present() {
            return latitude;
        }
        let edge = self.hadley_edge();
        let magnitude = latitude.abs().min(90.0);
        let reference = if magnitude <= edge {
            magnitude * PRESENT_HADLEY_EDGE / edge
        } else {
            PRESENT_HADLEY_EDGE + (magnitude - edge) * (90.0 - PRESENT_HADLEY_EDGE) / (90.0 - edge)
        };
        reference.copysign(latitude)
    }

    /// The inverse of [`Self::reference_latitude`]: the latitude of this planet's circulation
    /// (degrees, either sign) that corresponds to Earth's `reference`. Exactly the input today.
    pub fn actual_latitude(&self, reference: f64) -> f64 {
        if self.is_present() {
            return reference;
        }
        let edge = self.hadley_edge();
        let magnitude = reference.abs().min(90.0);
        let actual = if magnitude <= PRESENT_HADLEY_EDGE {
            magnitude * edge / PRESENT_HADLEY_EDGE
        } else {
            edge + (magnitude - PRESENT_HADLEY_EDGE) * (90.0 - edge) / (90.0 - PRESENT_HADLEY_EDGE)
        };
        actual.copysign(reference)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day_lengthens_through_the_geological_constraints() {
        assert_eq!(day_length(0.0), 13.2);
        assert_eq!(day_length(-10.0), 13.2);
        assert!((day_length(800.0) - 15.2).abs() < 1e-12);
        assert!((day_length(1540.0) - 17.0).abs() < 1e-12);
        assert!((day_length(2600.0) - 18.7).abs() < 1e-12);
        assert!((day_length(3500.0) - 21.8).abs() < 1e-12);
        assert_eq!(day_length(4000.0), 24.0);
        // 29.4 h at the end of the longest run (1.2 S₀, epoch 5.9).
        let end = day_length(crate::sun::MAX_EPOCH * 1000.0);
        assert!((29.0..30.0).contains(&end), "{end}");
        // Monotonic.
        let mut last = 0.0;
        for step in 0..=600 {
            let day = day_length(step as f64 * 10.0);
            assert!(day >= last, "{step}: {day} < {last}");
            last = day;
        }
    }

    #[test]
    fn todays_rotation_is_exactly_neutral() {
        for rotation in [
            Rotation::PRESENT,
            Rotation::from_day_length(24.0),
            Rotation::of_run(24.0, 0.0),
            Rotation::of_run(0.0, 4000.0),
        ] {
            assert!(rotation.is_present());
            assert_eq!(
                rotation.angular_velocity().to_bits(),
                EARTH_ROTATION.to_bits()
            );
            assert_eq!(rotation.eddy_diffusivity_factor(), 1.0);
            assert_eq!(rotation.hadley_edge(), 30.0);
            for latitude in [-90.0, -47.3, -30.0, -0.1, 0.0, 12.345, 30.0, 59.9, 90.0] {
                let r = rotation.reference_latitude(latitude);
                assert_eq!(r.to_bits(), f64::to_bits(latitude));
                assert_eq!(
                    rotation.actual_latitude(latitude).to_bits(),
                    latitude.to_bits()
                );
            }
        }
    }

    #[test]
    fn faster_rotation_narrows_the_cells_and_weakens_the_eddies() {
        let early = Rotation::of_run(0.0, 0.0);
        assert!((early.day_length() - 13.2).abs() < 1e-12);
        // Ω/Ω₀ = 1.82: D × 0.62, Hadley edge 22°.
        assert!((early.eddy_diffusivity_factor() - 0.620).abs() < 0.005);
        assert!((early.hadley_edge() - 22.25).abs() < 0.05);
        assert!((early.reference_latitude(early.hadley_edge()) - 30.0).abs() < 1e-12);
        assert_eq!(early.reference_latitude(90.0), 90.0);
        assert_eq!(early.reference_latitude(0.0), 0.0);
        for latitude in [-80.0, -25.0, -5.0, 3.0, 20.0, 40.0, 70.0] {
            let back = early.actual_latitude(early.reference_latitude(latitude));
            assert!((back - latitude).abs() < 1e-12);
        }
        // The storm tracks (50° on Earth) move equatorward to ~45°.
        let storm = early.actual_latitude(50.0);
        assert!((44.0..46.0).contains(&storm), "{storm}");
        // A slower future day widens them.
        let late = Rotation::from_day_length(29.4);
        assert!(late.hadley_edge() > 30.0 && late.eddy_diffusivity_factor() > 1.0);
    }
}
