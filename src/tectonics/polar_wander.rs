//! True polar wander (#219): the solid planet turns relative to its spin axis.
//!
//! A rotating planet spins about the axis of its largest moment of inertia. Its rotational
//! bulge holds it there, but the bulge is not rigid: it readjusts viscously to a new axis
//! within a relaxation time `T`. Any other (non-hydrostatic) mass anomaly therefore pulls the
//! solid planet round until the anomaly's axis of largest inertia lies on the spin axis. The
//! quasi-fluid limit of the Liouville equation gives the motion of the spin direction `n` in
//! the solid (Ricard, Spada & Sabadini 1993; Cambiotti, Ricard & Sabadini 2011, eq. 7–10;
//! Tsai & Stevenson 2007):
//!
//! ```text
//! dn/dt = [E n − (n·E n) n] / (T B)
//! ```
//!
//! with `E` the trace-free non-hydrostatic inertia tensor and `B = C − A` the hydrostatic
//! bulge's (Chambat et al. 2010; ∝ Ω²). For constant `E` over a step it is solved exactly: in
//! the eigenbasis of `E`, the component of `n` along the eigenvector `e_i` shrinks by
//! `exp((λ_i − λ₃) Δt / (T B))` against that along `e₃` ([`advance`]), which cannot overshoot.
//!
//! Here `E` comes from the sunken slabs of the mantle ([`super::mantle::MantleFlow`]) through
//! their self-gravitating degree-2 geoid kernels ([`super::kernels::stage_geoid_kernels`]),
//! which are negative: slab graveyards are geoid lows and go to the poles; slab-free regions
//! (and a supercontinent ringed by subduction) to the equator.
//!
//! The spin axis stays the world's +z: the motion is applied as a common rotation of all plates
//! and of the mantle's frame (see [`super::Simulation`]), so climate, ice and the viewer read
//! latitude as before. See `notes/issue-219/plan.md`.

use glam::{DQuat, DVec3};

use crate::math;

/// A symmetric 3×3 matrix.
pub type Symmetric3 = [[f64; 3]; 3];

/// `C − A` of the hydrostatic bulge over `M a²` at today's rotation (Chambat, Ricard & Valette
/// 2010: 1.0712 × 10⁻³ for Earth's hydrostatic figure). It grows as `Ω²`.
pub const BULGE_FRACTION: f64 = 1.0712e-3;

/// Relaxation time of the rotational bulge in kyr at the reference (upper-mantle) viscosity of
/// 10²¹ Pa s (Ricard et al. 1993a; literature range 13–100 kyr).
pub const REFERENCE_RELAXATION: f64 = 30.0;

/// Number of cyclic Jacobi sweeps in [`eigen`] (a 3×3 matrix converges in 4–5).
const JACOBI_SWEEPS: usize = 8;

/// Below this angle (rad) the spin axis counts as not moved.
const NO_ROTATION: f64 = 1e-12;

/// `M a²` (kg m²) of a planet of the given radius (m) and mean density (kg/m³).
pub fn planet_moment(radius: f64, mean_density: f64) -> f64 {
    4.0 / 3.0 * std::f64::consts::PI * mean_density * radius.powi(5)
}

/// Eigenvalues `λ₁ ≤ λ₂ ≤ λ₃` and their unit eigenvectors of a symmetric matrix, by cyclic
/// Jacobi rotations (only `+ − × ÷` and `sqrt`, so the same on every platform). A matrix that
/// is already diagonal (or zero) is returned as it is, without division by zero.
pub fn eigen(matrix: &Symmetric3) -> ([f64; 3], [DVec3; 3]) {
    let mut a = *matrix;
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..JACOBI_SWEEPS {
        for (p, q) in [(0, 1), (0, 2), (1, 2)] {
            if a[p][q] == 0.0 {
                continue;
            }
            // The rotation that zeroes a[p][q] (Numerical Recipes, `jacobi`).
            let theta = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
            let t = theta.signum() / (theta.abs() + (theta * theta + 1.0).sqrt());
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            // A ← Jᵀ A J with J the rotation in the (p, q) plane.
            for row in &mut a {
                let (akp, akq) = (row[p], row[q]);
                row[p] = c * akp - s * akq;
                row[q] = s * akp + c * akq;
            }
            let (row_p, row_q) = (a[p], a[q]);
            a[p] = std::array::from_fn(|k| c * row_p[k] - s * row_q[k]);
            a[q] = std::array::from_fn(|k| s * row_p[k] + c * row_q[k]);
            a[p][q] = 0.0;
            a[q][p] = 0.0;
            for row in &mut v {
                let (vp, vq) = (row[p], row[q]);
                row[p] = c * vp - s * vq;
                row[q] = s * vp + c * vq;
            }
        }
    }
    let mut order = [0, 1, 2];
    order.sort_by(|&i, &j| a[i][i].total_cmp(&a[j][j]));
    let values = order.map(|i| a[i][i]);
    let vectors = order.map(|i| DVec3::new(v[0][i], v[1][i], v[2][i]));
    (values, vectors)
}

/// The spin direction `n` (unit vector in the solid's frame) after a time over which the
/// non-hydrostatic tensor with eigenvalues `values` (ascending) and eigenvectors `vectors`
/// acted, given as `elapsed = Δt / (T B)` (1/(kg m²)): the exact solution of the quasi-fluid
/// equation for a constant tensor (see the module documentation).
pub fn advance(n: DVec3, values: &[f64; 3], vectors: &[DVec3; 3], elapsed: f64) -> DVec3 {
    let largest = values[2];
    let moved: DVec3 = (0..3)
        .map(|i| vectors[i] * (n.dot(vectors[i]) * math::exp((values[i] - largest) * elapsed)))
        .sum();
    let length = moved.length();
    if length > 0.0 && length.is_finite() {
        moved / length
    } else {
        n
    }
}

/// The smallest rotation (as a rotation vector: axis times angle, rad) that brings the
/// material at the direction `n` to +z. The spin axis has no sign, so `n` is taken in the
/// hemisphere of +z.
pub fn rotation_to_pole(n: DVec3) -> DVec3 {
    let n = if n.z < 0.0 { -n } else { n };
    let axis = n.cross(DVec3::Z);
    let sine = axis.length();
    let angle = math::atan2(sine, n.z);
    if angle < NO_ROTATION || sine == 0.0 {
        DVec3::ZERO
    } else {
        axis * (angle / sine)
    }
}

/// The angle (rad) between the spin axis +z and the axis `e` (without sign).
pub fn angle_to_pole(e: DVec3) -> f64 {
    math::angle_between(DVec3::Z, if e.z < 0.0 { -e } else { e })
}

/// Rotates a symmetric tensor: `Q M Qᵀ`.
#[cfg(test)]
pub fn rotate_tensor(matrix: &Symmetric3, rotation: DQuat) -> Symmetric3 {
    let columns = [DVec3::X, DVec3::Y, DVec3::Z].map(|axis| rotation * axis);
    let mut result = [[0.0; 3]; 3];
    for (i, row) in result.iter_mut().enumerate() {
        for (j, value) in row.iter_mut().enumerate() {
            *value = (0..3)
                .flat_map(|k| (0..3).map(move |l| (k, l)))
                .map(|(k, l)| columns[k][i] * matrix[k][l] * columns[l][j])
                .sum();
        }
    }
    result
}

/// The state of the polar wander between steps (only with [`super::TectonicParams::polar_wander`]).
#[derive(Clone, Debug)]
pub(super) struct PolarWander {
    /// The rotation (rotation vector, rad) computed at the end of the last step, to be applied
    /// over the next one (see [`super::Simulation::begin_step`]).
    pub pending: DVec3,
    /// Whether `pending` is the one-off initial alignment after the mantle was primed (#213).
    pub pending_alignment: bool,
    /// `Ω / Ω₀` of the step (#255); 1 until the planet sets it.
    pub rotation_ratio: f64,
    /// The spin axis in the mantle's frame after the initial alignment (or at the start
    /// without it); `None` until then.
    pub reference_pole: Option<DVec3>,
    /// Statistics.
    pub statistics: PolarWanderStatistics,
}

impl PolarWander {
    pub fn new() -> Self {
        Self {
            pending: DVec3::ZERO,
            pending_alignment: false,
            rotation_ratio: 1.0,
            reference_pole: None,
            statistics: PolarWanderStatistics::default(),
        }
    }
}

/// What the polar wander did so far (see [`super::Simulation::polar_wander_statistics`]).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct PolarWanderStatistics {
    /// The rate of the last step's polar wander (°/Myr), without the initial alignment.
    pub rate: f64,
    /// The fastest rate so far (°/Myr).
    pub max_rate: f64,
    /// Path length of the pole so far (°), without the initial alignment.
    pub path: f64,
    /// Angle (°) between the current spin axis and the reference pole (after the initial
    /// alignment) in the mantle's frame.
    pub total: f64,
    /// Angle (°) of the initial alignment (0 if none).
    pub initial_alignment: f64,
    /// Angle (°) between the spin axis and the axis of largest non-hydrostatic inertia at the
    /// end of the last step.
    pub lag: f64,
    /// `(λ₃ − λ₁) / M a²` and `(λ₃ − λ₂) / M a²` of the non-hydrostatic tensor of the last
    /// step.
    pub spread: f64,
    pub gap: f64,
    /// The relaxation time `T` of the bulge (Myr) and the bulge `B / M a²` of the last step.
    pub relaxation: f64,
    pub bulge: f64,
}

impl super::Simulation {
    /// Plans the polar wander of the next step at the end of a step of `dt` Myr (#219), from
    /// the slabs now in the mantle: the rate law's rotation, or the full alignment of the axis
    /// of largest inertia with the spin axis right after the mantle was primed (`primed`; a
    /// planet that existed before epoch 0 already spins about it). `applied` is the rotation
    /// the step just applied (`alignment`: the initial alignment), for the statistics.
    pub(super) fn plan_polar_wander(
        &mut self,
        dt: f64,
        primed: bool,
        applied: DVec3,
        alignment: bool,
    ) {
        if self.polar_wander.is_none() {
            return;
        }
        let radius = self.params.planet_radius;
        let frame = self.mantle.frame();
        let pole = frame.inverse() * DVec3::Z;
        let tensor = self.mantle.slab_inertia(&self.stage_geoid_kernels, radius);
        let (values, vectors) = eigen(&tensor);
        let moment = planet_moment(radius, super::kernels::MEAN_DENSITY);
        let relaxation =
            self.params.polar_wander_relaxation * 1e-3 * self.coupling().viscosity.max(0.0);
        let steady_start = self.params.mantle.steady_start;
        let state = self.polar_wander.as_mut().expect("polar wander is on");
        let ratio = state.rotation_ratio;
        let bulge = BULGE_FRACTION * moment * ratio * ratio;
        let statistics = &mut state.statistics;
        // What the step did.
        if !alignment {
            statistics.path += applied.length().to_degrees();
        }
        if alignment || (state.reference_pole.is_none() && !steady_start) {
            state.reference_pole = Some(pole);
        }
        statistics.total = state.reference_pole.map_or(0.0, |reference| {
            math::angle_between(reference, pole).to_degrees()
        });
        // What the next one will do.
        let largest = vectors[2];
        let rotation = if primed {
            let rotation = rotation_to_pole(largest);
            statistics.initial_alignment = rotation.length().to_degrees();
            tracing::info!(
                "Polar wander: initial alignment of the primed mantle's axis of largest inertia \
                 with the spin axis, {:.1}°",
                statistics.initial_alignment
            );
            rotation
        } else {
            let elapsed = dt / (relaxation * bulge);
            rotation_to_pole(advance(DVec3::Z, &values, &vectors, elapsed))
        };
        state.pending = rotation;
        state.pending_alignment = primed;
        if !primed {
            statistics.rate = rotation.length().to_degrees() / dt;
            statistics.max_rate = statistics.max_rate.max(statistics.rate);
            // The equation's own speed limit, (λ₃ − λ₁) / (2 T B).
            let limit = (values[2] - values[0]) / (2.0 * relaxation * bulge);
            debug_assert!(
                rotation.length() <= limit * dt * (1.0 + 1e-9) + 1e-12,
                "polar wander faster than its limit: {} > {}",
                rotation.length(),
                limit * dt
            );
        }
        statistics.lag = angle_to_pole(largest).to_degrees();
        statistics.spread = (values[2] - values[0]) / moment;
        statistics.gap = (values[2] - values[1]) / moment;
        statistics.relaxation = relaxation;
        statistics.bulge = bulge / moment;
        let relative = |value: f64| relaxation * bulge / value.max(f64::MIN_POSITIVE);
        tracing::debug!(
            time = self.time,
            rate = statistics.rate,
            lag = statistics.lag,
            gap = statistics.gap,
            spread = statistics.spread,
            relaxation,
            time_constant_gap = relative(values[2] - values[1]),
            time_constant_spread = relative(values[2] - values[0]),
            total = statistics.total,
            path = statistics.path,
            "Polar wander (°/Myr, °, M a², Myr)"
        );
    }

    /// Sets the rotation rate of the planet relative to today's (`Ω / Ω₀`, #255) for the
    /// polar wander's bulge; 1 until set.
    pub fn set_rotation_ratio(&mut self, ratio: f64) {
        if let Some(state) = self.polar_wander.as_mut() {
            state.rotation_ratio = ratio;
        }
    }

    /// What the polar wander did so far (`None` without it).
    pub fn polar_wander_statistics(&self) -> Option<PolarWanderStatistics> {
        self.polar_wander.as_ref().map(|state| state.statistics)
    }

    /// The polar wander's state for the state hash (#219): the mantle's frame and the pending
    /// rotation; `None` without it.
    pub fn polar_wander_state(&self) -> Option<(DQuat, DVec3)> {
        self.polar_wander
            .as_ref()
            .map(|state| (self.mantle.frame(), state.pending))
    }

    /// The mean `sin² φ` of the sunken slabs weighted with their stages' geoid kernels (see
    /// [`super::mantle::MantleFlow::slab_polarity`]).
    pub fn slab_polarity(&self) -> f64 {
        self.mantle.slab_polarity(&self.stage_geoid_kernels)
    }

    /// Where the land lies (#219): the mean `sin² φ` (latitude `φ`; 1/3 for an even spread over
    /// the sphere) of the land and of the continental crust, and the share of the land within
    /// 30° of the equator (1/2 for an even spread). NaN without land or continents.
    pub fn land_latitudes(&self) -> LandLatitudes {
        let ocean = self.ocean_mask();
        let (mut land, mut land_sum, mut tropical) = (0usize, 0.0, 0usize);
        let (mut continental, mut continental_sum) = (0usize, 0.0);
        for cell in 0..self.mesh.len() as u32 {
            let z = self.mesh.vertex(cell).z;
            if !ocean[cell as usize] {
                land += 1;
                land_sum += z * z;
                if z.abs() < 0.5 {
                    tropical += 1;
                }
            }
            if self.surface_crust(cell).is_continental() {
                continental += 1;
                continental_sum += z * z;
            }
        }
        let mean = |sum: f64, count: usize| {
            if count > 0 {
                sum / count as f64
            } else {
                f64::NAN
            }
        };
        LandLatitudes {
            land: mean(land_sum, land),
            continental: mean(continental_sum, continental),
            tropical_land: mean(tropical as f64, land),
        }
    }

    /// Prescribes the polar wander's rotation of the next step (tests).
    #[cfg(test)]
    pub(super) fn set_pending_polar_wander(&mut self, rotation: DVec3) {
        if let Some(state) = self.polar_wander.as_mut() {
            state.pending = rotation;
        }
    }
}

/// Where the land lies (see [`super::Simulation::land_latitudes`]).
#[derive(Clone, Copy, Debug)]
pub struct LandLatitudes {
    /// Mean `sin² φ` of the land and of the continental crust.
    pub land: f64,
    pub continental: f64,
    /// Share of the land within 30° of the equator.
    pub tropical_land: f64,
}

#[cfg(test)]
mod tests {
    use rand::SeedableRng;
    use rand::rngs::ChaCha8Rng;
    use rand::{Rng, RngExt};

    use super::*;

    fn random_symmetric(rng: &mut impl Rng) -> Symmetric3 {
        let mut m = [[0.0; 3]; 3];
        for i in 0..3 {
            for j in i..3 {
                let value = rng.random_range(-1.0..1.0);
                m[i][j] = value;
                m[j][i] = value;
            }
        }
        m
    }

    #[test]
    fn jacobi_reproduces_the_matrix() {
        let mut rng = ChaCha8Rng::seed_from_u64(3);
        for _ in 0..200 {
            let m = random_symmetric(&mut rng);
            let (values, vectors) = eigen(&m);
            assert!(values[0] <= values[1] && values[1] <= values[2]);
            for i in 0..3 {
                for j in 0..3 {
                    let rebuilt: f64 = (0..3)
                        .map(|k| vectors[k][i] * values[k] * vectors[k][j])
                        .sum();
                    assert!(
                        (rebuilt - m[i][j]).abs() < 1e-12,
                        "{rebuilt} vs {}",
                        m[i][j]
                    );
                }
                assert!((vectors[i].length() - 1.0).abs() < 1e-12);
            }
        }
    }

    #[test]
    fn jacobi_keeps_diagonal_and_zero_matrices() {
        let diagonal = [[3.0, 0.0, 0.0], [0.0, -1.0, 0.0], [0.0, 0.0, 2.0]];
        let (values, vectors) = eigen(&diagonal);
        assert_eq!(values, [-1.0, 2.0, 3.0]);
        assert_eq!(vectors, [DVec3::Y, DVec3::Z, DVec3::X]);
        let (values, vectors) = eigen(&[[0.0; 3]; 3]);
        assert_eq!(values, [0.0; 3]);
        // Nothing moves and nothing is NaN.
        let n = advance(DVec3::Z, &values, &vectors, 1e30);
        assert_eq!(n, DVec3::Z);
        assert_eq!(rotation_to_pole(n), DVec3::ZERO);
    }

    /// The tensor with eigenvalues (0, 0, Δ) and largest axis `e`.
    fn prolate(e: DVec3, delta: f64) -> ([f64; 3], [DVec3; 3]) {
        let (values, vectors) = eigen(&std::array::from_fn(|i| {
            std::array::from_fn(|j| delta * e[i] * e[j])
        }));
        (values, vectors)
    }

    #[test]
    fn the_rate_law_follows_the_analytic_solution() {
        // tan θ(t) = tan θ₀ exp(−Δ t / (T B)).
        let theta0 = 0.7f64;
        let e = DVec3::new(math::sin(theta0), 0.0, math::cos(theta0));
        let (delta, tb) = (0.003, 0.036);
        let (values, vectors) = prolate(e, delta);
        let angle = |n: DVec3| math::angle_between(n, e);
        let expected = |t: f64| math::atan(math::tan(theta0) * math::exp(-delta * t / tb));
        let one = advance(DVec3::Z, &values, &vectors, 1.0 / tb);
        let mut many = DVec3::Z;
        for _ in 0..100 {
            many = advance(many, &values, &vectors, 0.01 / tb);
        }
        assert!((angle(one) - expected(1.0)).abs() < 1e-12);
        assert!((angle(many) - expected(1.0)).abs() < 1e-12);
        // Initial speed Δ sin θ cos θ / (T B): at 45°, Δ/B = 0.003 and T = 36 kyr, 2.4°/Myr
        // (Tsai & Stevenson 2007, eq. 18).
        let e = DVec3::new(1.0, 0.0, 1.0).normalize();
        let (values, vectors) = prolate(e, 0.003);
        let dt = 1e-3;
        let n = advance(DVec3::Z, &values, &vectors, dt / 0.036);
        let speed = math::asin(n.cross(DVec3::Z).length()).to_degrees() / dt;
        assert!((speed - 2.387).abs() < 0.01, "{speed}");
    }

    #[test]
    fn the_axis_leaves_the_unstable_point() {
        let theta0 = (90.0f64 - 1e-6).to_radians();
        let e = DVec3::new(math::sin(theta0), 0.0, math::cos(theta0));
        let (values, vectors) = prolate(e, 1.0);
        let n = advance(DVec3::Z, &values, &vectors, 25.0);
        assert!(math::angle_between(n, e) < 1f64.to_radians());
    }

    #[test]
    fn the_rotation_to_the_pole_brings_the_axis_to_z() {
        for n in [
            DVec3::new(0.3, -0.2, 0.9).normalize(),
            DVec3::new(0.3, -0.2, -0.9).normalize(),
            DVec3::X,
        ] {
            let w = rotation_to_pole(n);
            let rotated = math::quat_from_scaled_axis(w) * n;
            assert!((rotated.z.abs() - 1.0).abs() < 1e-12, "{rotated}");
            assert!((w.length() - angle_to_pole(n)).abs() < 1e-12);
        }
        assert_eq!(rotation_to_pole(DVec3::Z), DVec3::ZERO);
    }

    #[test]
    fn rotated_tensors_have_rotated_axes() {
        let mut rng = ChaCha8Rng::seed_from_u64(5);
        let m = random_symmetric(&mut rng);
        let q = math::quat_from_scaled_axis(DVec3::new(0.4, -1.1, 0.3));
        let (values, vectors) = eigen(&m);
        let (rotated_values, rotated_vectors) = eigen(&rotate_tensor(&m, q));
        for i in 0..3 {
            assert!((values[i] - rotated_values[i]).abs() < 1e-12);
            assert!(((q * vectors[i]).dot(rotated_vectors[i]).abs() - 1.0).abs() < 1e-12);
        }
    }
}
