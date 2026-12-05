//! Wind-driven ocean gyres on the coarse mesh of the energy balance model.
//!
//! The depth-integrated volume transport `(U, V) = (−∂ψ/∂y, ∂ψ/∂x)` of the wind-driven
//! circulation follows Stommel's (1948) vorticity balance
//!
//! ```text
//! β ∂ψ/∂x + r ∇²ψ = curl τ / ρ₀
//! ```
//!
//! with the planetary vorticity gradient `β = 2Ω cos φ / R`, the wind stress `τ` and a bottom
//! friction `r`. In the interior this is Sverdrup's balance `β V = curl τ / ρ₀`, integrated
//! westward from the eastern coasts; along the western coasts the friction closes the gyres in
//! narrow, fast western boundary currents. The width of these currents, `r / β`, cannot be
//! narrower than a cell of the coarse mesh (~440 km), which sets `r`; the interior transport does
//! not depend on it. Continents and islands are walls (`ψ = 0`), so there is no flow around them.
//!
//! The currents carry the heat of the upper ocean: the heat flux across a cell edge is
//! `ρ c_p γ Q T` for the volume flux `Q` and the temperature `T` of the mixed layer upstream,
//! where `γ` is the share of the wind-driven transport that flows at the temperature of the
//! surface (the warm water above the thermocline).

use crate::math;
use glam::DVec3;

use crate::rotation::Rotation;
use crate::sparse::{Hierarchy, Multigrid};
use crate::sphere::SphereMesh;

const SEA_WATER_DENSITY: f64 = 1025.0;

/// Volume fluxes of the gyres across the edges between ocean cells.
#[derive(Clone, Debug, Default)]
pub struct Gyres {
    /// For every cell, the neighbours and the volume flux to each (m³/s, positive outwards).
    pub fluxes: Vec<Vec<(u32, f64)>>,
    /// The streamfunction (m³/s) of every cell.
    pub streamfunction: Vec<f64>,
}

#[derive(Clone)]
pub struct GyreModel {
    hierarchy: Hierarchy,
    radius: f64,
    /// For every cell and neighbour, the third cells of the two triangles on their edge: the
    /// corner of the Voronoi edge to the left and to the right of the direction to the neighbour.
    corners: Vec<Vec<(u32, u32)>>,
}

impl GyreModel {
    pub fn new(mesh: &SphereMesh, radius: f64) -> Self {
        let mut third: crate::hash::HashMap<(u32, u32), Vec<u32>> = Default::default();
        for &[a, b, c] in mesh.faces() {
            for (i, j, k) in [(a, b, c), (b, c, a), (c, a, b)] {
                third.entry((i.min(j), i.max(j))).or_default().push(k);
            }
        }
        let corners = (0..mesh.len() as u32)
            .map(|cell| {
                let position = mesh.vertex(cell);
                mesh.neighbors(cell)
                    .iter()
                    .map(|&j| {
                        let ks = &third[&(cell.min(j), cell.max(j))];
                        let direction = mesh.vertex(j) - position;
                        let left =
                            |k: u32| direction.cross(mesh.vertex(k) - position).dot(position) > 0.0;
                        if left(ks[0]) {
                            (ks[0], ks[1])
                        } else {
                            (ks[1], ks[0])
                        }
                    })
                    .collect()
            })
            .collect();
        Self {
            hierarchy: Hierarchy::new(mesh, mesh.subdivisions().min(1)),
            radius,
            corners,
        }
    }

    /// Solves for the gyres of the ocean cells (`ocean[c]`) under the zonal wind stress
    /// `stress(latitude in degrees)` (N/m², eastward) with the bottom friction `friction` (1/s)
    /// at today's rotation, on a planet with the `rotation` (#208): `β` follows its angular
    /// velocity, and the friction scales with it so that the western boundary currents keep
    /// their width `r / β` (set by the mesh). The interior (Sverdrup) transport `curl τ / ρ₀ β`
    /// falls as the rotation speeds up.
    pub fn solve(
        &self,
        mesh: &SphereMesh,
        ocean: &[bool],
        stress: &dyn Fn(f64) -> f64,
        friction: f64,
        rotation: &Rotation,
    ) -> Gyres {
        let friction = friction * rotation.ratio();
        let n = mesh.len();
        let spacing = mesh.mean_edge_angle() * self.radius;
        let laplacian = 2.0 / (3.0 * spacing * spacing);
        let mut values = Vec::with_capacity(n * 7);
        let mut rhs = vec![0.0; n];
        for cell in 0..n as u32 {
            let neighbors = mesh.neighbors(cell);
            if !ocean[cell as usize] {
                values.push(1.0);
                values.extend(std::iter::repeat_n(0.0, neighbors.len()));
                continue;
            }
            let position = mesh.vertex(cell);
            let latitude = math::asin(position.z.clamp(-1.0, 1.0));
            let east = east_of(position);
            let beta = 2.0 * rotation.angular_velocity() * math::cos(latitude) / self.radius;
            // Forward (eastward) difference for ∂ψ/∂x: the Sverdrup interior is integrated
            // westward from the eastern coast.
            let weights: Vec<f64> = neighbors
                .iter()
                .map(|&j| (mesh.vertex(j) - position).normalize().dot(east).max(0.0))
                .collect();
            let norm: f64 = weights.iter().map(|w| w * w).sum::<f64>() * spacing;
            let mut diagonal = 0.0;
            let mut off = Vec::with_capacity(neighbors.len());
            for (&j, &w) in neighbors.iter().zip(&weights) {
                let mut value = friction * laplacian;
                diagonal -= friction * laplacian;
                if norm > 0.0 {
                    value += beta * w / norm;
                    diagonal -= beta * w / norm;
                }
                // Coasts are walls: ψ = 0 there.
                off.push(if ocean[j as usize] { value } else { 0.0 });
            }
            values.push(diagonal);
            values.extend(off);
            rhs[cell as usize] =
                wind_stress_curl(latitude, stress, self.radius) / SEA_WATER_DENSITY;
        }
        let multigrid = Multigrid::new(&self.hierarchy, values);
        let (streamfunction, iterations) = multigrid.solve(&rhs, 1e-8, 400);

        tracing::debug!(iterations, "Gyres solved");
        self.gyres(mesh, ocean, streamfunction)
    }

    /// The gyres of a streamfunction (m³/s per cell) in the ocean cells (`ocean[c]`).
    pub fn gyres(&self, mesh: &SphereMesh, ocean: &[bool], streamfunction: Vec<f64>) -> Gyres {
        let n = mesh.len();
        // Volume flux across every Voronoi edge from ψ at its two corners (the mean of the three
        // cells around each corner): for the transport r̂ × ∇ψ, the flux from a cell to its
        // neighbour is ψ(right corner) − ψ(left corner). The fluxes of a cell then add up to
        // zero exactly. Corners on a coast take ψ = 0 (walls), so nothing flows into land.
        let corner = |cell: u32, j: u32, k: u32| {
            if ocean[cell as usize] && ocean[j as usize] && ocean[k as usize] {
                (streamfunction[cell as usize]
                    + streamfunction[j as usize]
                    + streamfunction[k as usize])
                    / 3.0
            } else {
                0.0
            }
        };
        let fluxes = (0..n as u32)
            .map(|cell| {
                if !ocean[cell as usize] {
                    return Vec::new();
                }
                mesh.neighbors(cell)
                    .iter()
                    .zip(&self.corners[cell as usize])
                    .filter(|&(&j, _)| ocean[j as usize])
                    .map(|(&j, &(left, right))| (j, corner(cell, j, right) - corner(cell, j, left)))
                    .collect()
            })
            .collect();
        Gyres {
            fluxes,
            streamfunction,
        }
    }

    /// The depth-integrated volume transport of the gyres at every ocean cell (`ocean[c]`), as
    /// (eastward, northward) in m²/s; NaN for the other cells. It is the vector `U` that fits the
    /// fluxes across the cell's Voronoi edges best (least squares of `U·(r̂ × e) − q` over its
    /// edges `e`, from corner to corner), with the edges to land as walls (`q = 0`).
    pub fn transport(&self, mesh: &SphereMesh, ocean: &[bool], gyres: &Gyres) -> Vec<[f64; 2]> {
        (0..mesh.len() as u32)
            .map(|cell| {
                if !ocean[cell as usize] {
                    return [f64::NAN; 2];
                }
                let position = mesh.vertex(cell);
                let east = east_of(position);
                let north = position.cross(east);
                let centroid =
                    |j: u32, k: u32| (position + mesh.vertex(j) + mesh.vertex(k)).normalize();
                let fluxes = &gyres.fluxes[cell as usize];
                // Normal equations of the 2×2 least-squares problem.
                let (mut a, mut b) = ([[0.0; 2]; 2], [0.0; 2]);
                for (&j, &(left, right)) in mesh
                    .neighbors(cell)
                    .iter()
                    .zip(&self.corners[cell as usize])
                {
                    // The flux across the edge from its left corner to its right one is
                    // ψ(right) − ψ(left) = ∇ψ·e = U·(r̂ × e) for the edge vector e, since
                    // ∇ψ = U × r̂: so `m = r̂ × e` (outward, as long as the edge) per edge.
                    let edge = (centroid(j, right) - centroid(j, left)) * self.radius;
                    let m = position.cross(edge);
                    let normal = [m.dot(east), m.dot(north)];
                    let q = fluxes
                        .iter()
                        .find(|&&(other, _)| other == j)
                        .map_or(0.0, |&(_, q)| q);
                    for row in 0..2 {
                        for column in 0..2 {
                            a[row][column] += normal[row] * normal[column];
                        }
                        b[row] += q * normal[row];
                    }
                }
                let determinant = a[0][0] * a[1][1] - a[0][1] * a[1][0];
                if determinant.abs() < 1e-30 {
                    return [0.0; 2];
                }
                [
                    (a[1][1] * b[0] - a[0][1] * b[1]) / determinant,
                    (a[0][0] * b[1] - a[1][0] * b[0]) / determinant,
                ]
            })
            .collect()
    }
}

impl Gyres {
    /// Heat delivered to every cell (W) by the currents carrying the share `share` of their
    /// volume at the temperature `temperature` (°C; relative to `reference`), upstream.
    pub fn heat_convergence(
        &self,
        temperature: &[f64],
        reference: f64,
        share: f64,
        heat_capacity: f64,
        out: &mut [f64],
    ) {
        out.fill(0.0);
        for (cell, fluxes) in self.fluxes.iter().enumerate() {
            for &(j, q) in fluxes {
                // Each edge once, from the cell with the lower index.
                if (j as usize) < cell {
                    continue;
                }
                let upstream = if q > 0.0 { cell } else { j as usize };
                let heat = SEA_WATER_DENSITY
                    * heat_capacity
                    * share
                    * q
                    * (temperature[upstream] - reference);
                out[cell] -= heat;
                out[j as usize] += heat;
            }
        }
    }
}

fn east_of(position: DVec3) -> DVec3 {
    let east = DVec3::Z.cross(position);
    if east.length_squared() < 1e-12 {
        DVec3::X
    } else {
        east.normalize()
    }
}

/// Curl (N/m³) of a zonal wind stress that depends on latitude only:
/// `−(1 / (R cos φ)) ∂(τ cos φ)/∂φ`.
fn wind_stress_curl(latitude: f64, stress: &dyn Fn(f64) -> f64, radius: f64) -> f64 {
    let h = 0.5f64.to_radians();
    let at = |l: f64| stress(l.to_degrees()) * math::cos(l);
    -(at(latitude + h) - at(latitude - h)) / (2.0 * h) / (radius * math::cos(latitude).max(0.05))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gyres_weaken_as_one_over_the_rotation_rate() {
        let mesh = SphereMesh::icosphere(3);
        let ocean: Vec<bool> = (0..mesh.len() as u32)
            .map(|c| {
                let p = mesh.vertex(c);
                math::atan2(p.y, p.x).to_degrees().abs() < 60.0 && p.z.abs() < 0.9
            })
            .collect();
        let model = GyreModel::new(&mesh, 6.371e6);
        let solve = |rotation: Rotation| {
            model.solve(
                &mesh,
                &ocean,
                &|l| crate::climate::surface_wind_stress(l, 4.5, &Rotation::PRESENT),
                1e-5,
                &rotation,
            )
        };
        let today = solve(Rotation::PRESENT);
        let twice = solve(Rotation::from_day_length(12.0));
        let max = |g: &Gyres| g.streamfunction.iter().fold(0.0f64, |m, p| m.max(p.abs()));
        // β and the friction both double, so the streamfunction halves.
        let ratio = max(&twice) / max(&today);
        assert!((ratio - 0.5).abs() < 0.01, "{ratio}");
    }

    #[test]
    fn transport_of_a_zonal_flow() {
        // ψ = −U₀ R sin φ is an eastward transport U₀ cos φ (U = −∂ψ/∂y).
        let mesh = SphereMesh::icosphere(4);
        let radius = 6.371e6;
        let u0 = 20.0;
        let ocean = vec![true; mesh.len()];
        let model = GyreModel::new(&mesh, radius);
        let psi = (0..mesh.len() as u32)
            .map(|c| -u0 * radius * mesh.vertex(c).z)
            .collect();
        let gyres = model.gyres(&mesh, &ocean, psi);
        let transport = model.transport(&mesh, &ocean, &gyres);
        for (cell, [east, north]) in transport.iter().enumerate() {
            let z = mesh.vertex(cell as u32).z;
            if z.abs() > 0.9 {
                continue;
            }
            let expected = u0 * (1.0 - z * z).sqrt();
            assert!((east - expected).abs() < 0.05 * u0, "{east} vs {expected}");
            assert!(north.abs() < 0.05 * u0, "{north}");
        }
        // Land has none; the flow along a coast stays along it.
        let ocean: Vec<bool> = (0..mesh.len() as u32)
            .map(|c| mesh.vertex(c).z < 0.3)
            .collect();
        let psi = (0..mesh.len() as u32)
            .map(|c| -u0 * radius * mesh.vertex(c).z.min(0.3))
            .collect();
        let gyres = model.gyres(&mesh, &ocean, psi);
        let transport = model.transport(&mesh, &ocean, &gyres);
        for (cell, [east, north]) in transport.iter().enumerate() {
            if ocean[cell] {
                assert!(east.is_finite() && north.is_finite());
            } else {
                assert!(east.is_nan() && north.is_nan());
            }
        }
    }

    #[test]
    fn subtropical_gyres_turn_clockwise_with_western_boundary_currents() {
        let mesh = SphereMesh::icosphere(4);
        let radius = 6.371e6;
        // An ocean basin between 60°W and 60°E.
        let ocean: Vec<bool> = (0..mesh.len() as u32)
            .map(|c| {
                let p = mesh.vertex(c);
                let longitude = math::atan2(p.y, p.x).to_degrees();
                longitude.abs() < 60.0 && p.z.abs() < 0.9
            })
            .collect();
        let model = GyreModel::new(&mesh, radius);
        let gyres = model.solve(
            &mesh,
            &ocean,
            &|l| crate::climate::surface_wind_stress(l, 4.5, &Rotation::PRESENT),
            1e-5,
            &Rotation::PRESENT,
        );
        // Subtropical gyres: clockwise in the north (ψ > 0 with U = −∂ψ/∂y), anticlockwise in
        // the south.
        let mean_at = |lat: f64, lon_from: f64, lon_to: f64| {
            let cells: Vec<usize> = (0..mesh.len())
                .filter(|&c| {
                    let p = mesh.vertex(c as u32);
                    let latitude = math::asin(p.z).to_degrees();
                    let longitude = math::atan2(p.y, p.x).to_degrees();
                    ocean[c]
                        && (latitude - lat).abs() < 4.0
                        && (lon_from..lon_to).contains(&longitude)
                })
                .collect();
            cells.iter().map(|&c| gyres.streamfunction[c]).sum::<f64>() / cells.len() as f64
        };
        let north = mean_at(30.0, -40.0, 40.0);
        let south = mean_at(-30.0, -40.0, 40.0);
        assert!(north > 5e6, "{north}");
        assert!(south < -5e6, "{south}");
        // The extreme of ψ lies in the west (western intensification).
        assert!(mean_at(30.0, -50.0, -20.0).abs() > mean_at(30.0, 20.0, 50.0).abs());
        // The currents neither create nor destroy water, and carry no heat at a uniform
        // temperature.
        for fluxes in &gyres.fluxes {
            let net: f64 = fluxes.iter().map(|(_, q)| q).sum();
            assert!(net.abs() < 1.0, "{net} m³/s");
        }
        let mut heat = vec![0.0; mesh.len()];
        gyres.heat_convergence(&vec![25.0; mesh.len()], 0.0, 0.5, 3990.0, &mut heat);
        assert!(
            heat.iter().all(|h| h.abs() < 1e7),
            "{:e}",
            heat.iter().fold(0.0f64, |m, h| m.max(h.abs()))
        );
        // The western boundary current carries warm water poleward: with warm water in the
        // south, the northern half of the basin gains heat.
        let temperature: Vec<f64> = (0..mesh.len() as u32)
            .map(|c| 25.0 - 20.0 * math::asin(mesh.vertex(c).z).abs() / 1.0)
            .collect();
        gyres.heat_convergence(&temperature, 0.0, 0.5, 3990.0, &mut heat);
        let gain: f64 = (0..mesh.len())
            .filter(|&c| (math::sin(35f64.to_radians())..0.9).contains(&mesh.vertex(c as u32).z))
            .map(|c| heat[c])
            .sum();
        assert!(gain > 0.0, "{gain:e} W");
    }
}
