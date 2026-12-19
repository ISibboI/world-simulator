//! Plate dynamics: plate velocities from a balance of the torques acting on each plate.
//!
//! The mantle is so viscous that inertia is negligible: at every moment, the forces on each plate
//! balance. The forces considered are
//!
//! * **slab pull** along trenches, where the subducting slab pulls its plate towards the trench.
//!   It grows with the thickness of the slab, i.e. with the square root of its age;
//! * **ridge push** on the young flanks of spreading ridges, away from the ridge;
//! * **slab resistance** at trenches: the mantle resists the sinking of the slab, which opposes
//!   the motion of the subducting plate towards the trench relative to the mantle (Forsyth &
//!   Uyeda 1975), and the plate resists being bent into the trench, which opposes the
//!   convergence of the two plates across the trench, on both of them (Conrad & Hager 1999;
//!   Korenaga 2003; see [`super::lithosphere`]). It limits the speed that slab pull alone can
//!   give a plate, also a small one;
//! * **basal drag** between each plate and the mantle below it, `τ = c (v_mantle − v_plate)`,
//!   stronger under thick continental keels;
//! * **collision resistance** where continental crust of two plates converges, which opposes the
//!   relative motion of the plates across the boundary;
//! * **boundary shear coupling**: plate boundaries are weak shear zones through the lithosphere,
//!   which resist strike-slip motion along them (transform faults, oblique ridges and trenches,
//!   continental strike-slip faults; equally at all boundaries, since continental transforms are
//!   as weak as oceanic ones, ~10¹¹–10¹² N/m). Opening and closing across a boundary are not
//!   resisted by it.
//!
//! Drag and the resistances are linear in the plate velocities, so the torque balance of all
//! plates is one linear system for their angular velocities, solved directly. Collision
//! resistance only acts where the plates actually converge, which is resolved by re-solving with
//! the converging contacts only (active set).

use crate::math;
use glam::{DMat3, DVec3};

use super::*;

/// Seconds per million years.
pub(super) const SECONDS_PER_MYR: f64 = 1e6 * 365.25 * 24.0 * 3600.0;

/// Maximum number of solves for the set of converging collision contacts and the resisting
/// forces of subduction initiation. The damped iteration for a yielding contact alone needs
/// about ten; contacts that influence each other need more.
const MAX_ACTIVE_SET_ITERATIONS: usize = 100;

/// What happens at a boundary cell, seen from the plate the cell belongs to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum BoundaryKind {
    /// The plate subducts here under the other plate; the slab pulls the plate towards the
    /// boundary.
    Trench { slab_age: f64 },
    /// The plates move apart at young oceanic crust; ridge push acts away from the boundary.
    Ridge,
    /// Continental crust of both plates meets; converging motion is resisted.
    Collision,
    /// The plate is the lower plate of a diffuse convergent zone (no through-going thrust yet,
    /// see [`super::polarity::Segment::localised`]) and converges: the convergence is taken up by
    /// distributed shortening, resisted by the strength of the plate.
    Diffuse,
    /// Any other boundary (overriding side of a trench, transform, old divergent margin).
    Other,
}

/// A cell at the boundary of its plate towards one other plate.
#[derive(Clone, Copy, Debug)]
pub(super) struct BoundaryCell {
    pub(super) cell: u32,
    pub(super) plate: u32,
    pub(super) other: u32,
    /// Unit vector tangent to the sphere, pointing from the plate towards the other plate.
    pub(super) normal: DVec3,
    /// Relative velocity of the plate towards the other plate along `normal` in rad/Myr
    /// (positive where they converge).
    pub(super) convergence: f64,
    pub(super) kind: BoundaryKind,
    /// Id of the boundary segment of the pair covering the cell, if any (see
    /// [`super::polarity`]).
    pub(super) segment: Option<u32>,
    /// A neighbouring cell of the other plate.
    pub(super) neighbor: u32,
}

/// The state of the last torque balance (see [`Simulation::update_plate_velocities`]): its
/// boundary cells with their smoothed normals and the converged couplings of the resisting
/// forces, from which the deformation of the plates takes the forces on each cell (see
/// [`super::sheet`]).
#[derive(Clone, Debug, Default)]
pub(super) struct ForceBalance {
    pub(super) boundaries: Vec<BoundaryCell>,
    /// The normals used by the shear and collision couplings, per boundary cell.
    pub(super) normals: Vec<DVec3>,
    /// Boundary cells with a yielding (initiation, belt, diffuse-zone) resistance and its
    /// effective viscous coupling (N·s/m) between the two plates.
    pub(super) nascent: Vec<(usize, f64)>,
    /// Collision boundary cells that converge (collision resistance acts on the plate only).
    pub(super) active_collisions: Vec<usize>,
    /// Collision resistance coupling (N·s/m) per active collision cell.
    pub(super) collision_coupling: f64,
    /// Mantle flow velocity (m/s) at every cell.
    pub(super) mantle_velocity: Vec<DVec3>,
    /// With the megathrust's limit: the coupling (N·s/m) of the bending's force pair per
    /// boundary cell (the rest of the bending acts against the mantle; see
    /// [`megathrust_pair`]). Empty without the limit: the whole bending is the pair.
    pub(super) bending_pair: Vec<f64>,
    /// The megathrust's, power and net-rotation fields of [`LithosphereDiagnostics`] at this
    /// balance (the others are default).
    pub(super) diagnostics: LithosphereDiagnostics,
}

/// Cell steps from a trench (beyond the overriding plate's first cell) over which the trench
/// suction is spread (see [`Simulation::trench_suction`]): ~200–300 km at ~110 km cells.
const SUCTION_RINGS: usize = 2;

/// The trench suction of a trench cell on the overriding plate (see
/// [`Simulation::trench_suction`]).
#[derive(Clone, Debug)]
pub(super) struct Suction {
    /// The overriding plate's cells it acts on (evenly).
    pub(super) cells: Vec<u32>,
    /// Direction towards the trench (unit, tangent at the trench cell).
    pub(super) towards: DVec3,
    /// The force (N) in all.
    pub(super) force: f64,
    /// The coefficient (N·s/m) in all resisting the cells' motion towards the trench over the
    /// mantle.
    pub(super) resistance: f64,
}

impl Suction {
    /// Per cell: the cell, the unit direction towards the trench (tangent there), the force
    /// (N) and the resistance coefficient (N·s/m) on it.
    pub(super) fn per_cell<'a>(
        &'a self,
        mesh: &'a SphereMesh,
    ) -> impl Iterator<Item = (u32, DVec3, f64, f64)> + 'a {
        let share = 1.0 / self.cells.len() as f64;
        self.cells.iter().map(move |&cell| {
            let r = mesh.vertex(cell);
            let d = (self.towards - r * self.towards.dot(r)).normalize_or_zero();
            (cell, d, self.force * share, self.resistance * share)
        })
    }
}

/// Relative tolerance (of the cap) of the megathrust's force in the iteration of the torque
/// balance.
const MEGATHRUST_TOLERANCE: f64 = 0.02;

/// The coupling (N·s/m) of the bending's force pair across a trench whose bending coefficient
/// is `bending` (N·s/m), where the plates converge at `speed` (m/s) and the megathrust transmits
/// at most `cap` (N): the whole bending while its force `bending |speed|` stays below the cap,
/// else `cap / |speed|` (a plastic interface; Lamb 2006, Gao & Wang 2014).
pub(super) fn megathrust_pair(bending: f64, cap: f64, speed: f64) -> f64 {
    if bending * speed.abs() <= cap {
        bending
    } else {
        cap / speed.abs()
    }
}

impl Simulation {
    /// Finds all boundary cells and classifies them with the current plate velocities.
    ///
    /// The boundary normal of a cell is the smoothed one (see [`Self::smoothed_normals`]): the
    /// direction to the neighbouring cells of the other plate zig-zags by ±30° and more around
    /// the boundary, which made strike-slip contacts look partly converging (spurious trenches)
    /// and partly opening (spurious ridges).
    pub(super) fn boundary_cells(&self) -> Vec<BoundaryCell> {
        let params = &self.params;
        let min_convergence = params.min_trench_convergence / (params.planet_radius * 100.0 / 1e6);
        let mut result = Vec::new();
        // Per boundary cell: a neighbouring cell of the other plate.
        let mut neighbors = Vec::new();
        let rotations = self.rotations();
        // Per other plate: summed direction towards it and one representative neighbour.
        let mut towards: Vec<(u32, DVec3, u32)> = Vec::new();

        for cell in 0..self.mesh.len() as u32 {
            let owner = self.owners[cell as usize];
            let position = self.mesh.vertex(cell);
            towards.clear();
            for &neighbor in self.mesh.neighbors(cell) {
                let other = self.owners[neighbor as usize].plate;
                if other == owner.plate {
                    continue;
                }
                let direction = self.mesh.vertex(neighbor) - position;
                match towards.iter_mut().find(|(plate, _, _)| *plate == other) {
                    Some((_, sum, _)) => *sum += direction,
                    None => towards.push((other, direction, neighbor)),
                }
            }
            for &(other, direction, neighbor) in &towards {
                // Project onto the tangent plane.
                let normal = (direction - position * direction.dot(position)).normalize_or_zero();
                if normal == DVec3::ZERO {
                    continue;
                }
                result.push(BoundaryCell {
                    cell,
                    plate: owner.plate,
                    other,
                    normal,
                    convergence: 0.0,
                    kind: BoundaryKind::Other,
                    segment: None,
                    neighbor,
                });
                neighbors.push(neighbor);
            }
        }

        let normals = self.smoothed_normals(&result);
        for ((boundary, smoothed), &neighbor) in result.iter_mut().zip(normals).zip(&neighbors) {
            // Slivers and one-cell necks, where the centroids of the two plates lie on the wrong
            // sides, keep the direction to the neighbours.
            if smoothed.dot(boundary.normal) > 0.0 {
                boundary.normal = smoothed;
            }
            let position = self.mesh.vertex(boundary.cell);
            let crust = self.surface_crust(boundary.cell);
            let other_crust = self.surface_crust(neighbor);
            // The material velocities: the plates' rotations and their deformation.
            let relative = (self.plates[boundary.plate as usize].angular_velocity
                - self.plates[boundary.other as usize].angular_velocity)
                .cross(position)
                + self.deformation_velocity(boundary.cell)
                - self.deformation_velocity(neighbor);
            let convergence = relative.dot(boundary.normal);
            let segment =
                self.polarities
                    .segment_at(boundary.plate, boundary.other, position, &rotations);
            // A polarity only says which plate would subduct if the plates converge. A trench
            // needs a segment that subducts (converging, not nearly along strike) and convergence
            // at the cell, or an existing slab where the plates do not clearly diverge
            // (hysteresis: a slab keeps pulling while the plates are nearly at rest, and while it
            // decays after subduction stopped).
            let subducts_here = segment.is_some_and(|segment| {
                segment.overriding == boundary.other
                    && segment.localised
                    && ((segment.subducting && convergence > min_convergence)
                        || (segment.slab_length > 0.0 && convergence > -min_convergence))
            });

            boundary.kind = if crust.resists_subduction(self.criterion())
                && other_crust.resists_subduction(self.criterion())
            {
                BoundaryKind::Collision
            } else if subducts_here && !crust.resists_subduction(self.criterion()) {
                BoundaryKind::Trench {
                    slab_age: crust.age(self.time),
                }
            } else if !crust.resists_subduction(self.criterion())
                && segment.is_some_and(|segment| {
                    // A diffuse zone that converges across the segment (see
                    // `polarity::Segment::subducting`) but has no thrust yet.
                    segment.overriding == boundary.other && !segment.localised && segment.subducting
                })
            {
                BoundaryKind::Diffuse
            } else if convergence < 0.0
                && !crust.is_continental()
                && crust.age(self.time) <= params.ridge_age
            {
                BoundaryKind::Ridge
            } else {
                BoundaryKind::Other
            };
            boundary.convergence = convergence;
            boundary.segment = segment.map(|segment| segment.id);
        }
        result
    }

    /// Evaluates the motion across every boundary segment with the current plate velocities (see
    /// [`polarity::Segment::rate`]) and whether its lower plate subducts there (see
    /// [`polarity::Segment::subducting`]). `boundaries` are the current [`Self::boundary_cells`].
    /// Returns whether any segment started or stopped subducting. With `record`, segments whose
    /// slab was decaying and that subduct again are counted (once per step: the velocity solve
    /// records, the slab update does not), and the plates' rotations are the mean rotations of
    /// the torque balance (see `Simulation::deformation_velocity_absolute`).
    pub(super) fn update_segment_motion(
        &mut self,
        boundaries: &[BoundaryCell],
        record: bool,
    ) -> bool {
        let params = &self.params;
        let min_convergence = params.min_trench_convergence / (params.planet_radius * 100.0 / 1e6);
        let yield_rate = params.diffuse_convergence / (params.planet_radius * 100.0 / 1e6);
        // The deformation of the plates at a cell (see `sheet`). The velocity solve (`record`)
        // has just set the plates' mean rotations, before their frames follow their largest
        // blocks again, so there it is taken relative to those.
        let deformation = |cell: u32| {
            if record {
                self.deformation_velocity_absolute(cell)
            } else {
                self.deformation_velocity(cell)
            }
        };
        // Per segment id: Σ normal convergence, Σ |strike-slip|, cells, converging cells, cells
        // converging faster than a diffuse zone creeps.
        let mut sums: HashMap<u32, (f64, f64, usize, usize, usize)> = HashMap::default();
        for boundary in boundaries {
            let Some(id) = boundary.segment else {
                continue;
            };
            let Some(segment) = self.polarities.segment(boundary.plate, boundary.other, id) else {
                continue;
            };
            if segment.overriding != boundary.other
                || self
                    .surface_crust(boundary.cell)
                    .resists_subduction(self.criterion())
            {
                continue;
            }
            let r = self.mesh.vertex(boundary.cell);
            let relative = (self.plates[boundary.plate as usize].angular_velocity
                - self.plates[boundary.other as usize].angular_velocity)
                .cross(r)
                + deformation(boundary.cell)
                - deformation(boundary.neighbor);
            let entry = sums.entry(id).or_default();
            let convergence = relative.dot(boundary.normal);
            entry.0 += convergence;
            entry.1 += relative.dot(r.cross(boundary.normal)).abs();
            entry.2 += 1;
            entry.3 += usize::from(convergence > min_convergence);
            entry.4 += usize::from(convergence > yield_rate);
        }
        let obliquity = math::tan(params.min_trench_obliquity.to_radians());
        let polarity::Polarities {
            pairs, statistics, ..
        } = &mut self.polarities;
        let mut changed = false;
        for segment in pairs.values_mut().flat_map(|pair| pair.segments.iter_mut()) {
            let (rate, strike_rate, yielding) = match sums.get(&segment.id) {
                Some(&(normal, strike, count, converging, fast)) if count > 0 => (
                    normal / count as f64,
                    strike / count as f64,
                    // Where the converging part of a diffuse zone converges faster than it can
                    // creep, it has reached its strength (an oblique zone may converge along
                    // part of its length only).
                    2 * fast > converging,
                ),
                _ => (0.0, 0.0, false),
            };
            let subducting = rate > min_convergence && rate >= obliquity * strike_rate;
            if record && subducting && !segment.subducting && segment.slab_length > 0.0 {
                statistics.resumed_subductions += 1;
            }
            changed |= subducting != segment.subducting;
            segment.rate = rate;
            segment.strike_rate = strike_rate;
            segment.subducting = subducting;
            segment.yielding = subducting && yielding;
        }
        changed
    }

    /// Computes the angular velocities of all plates from the balance of torques, given the
    /// mantle flow velocity (m/s, tangent to the sphere) at each cell.
    pub(super) fn update_plate_velocities(&mut self, mantle_velocity: &[DVec3]) {
        let params = &self.params;
        let plate_count = self.plates.len();
        let radius = params.planet_radius;
        let cell_area = 4.0 * std::f64::consts::PI * radius * radius / self.mesh.len() as f64;

        // Torque balance per plate: drag matrix and driving torques.
        let mut drag = vec![DMat3::ZERO; plate_count];
        let mut driving = vec![DVec3::ZERO; plate_count];
        for cell in 0..self.mesh.len() as u32 {
            let plate = self.owners[cell as usize].plate as usize;
            let r = self.mesh.vertex(cell);
            let coefficient = self.basal_drag()
                * if self.surface_crust(cell).is_continental() {
                    params.continental_drag_factor
                } else {
                    1.0
                }
                * cell_area;
            // Drag torque: R r × c A (v_mantle − R ω × r) = c A R (r × v_mantle) − c A R² P ω,
            // with the projection P = I − r rᵀ.
            drag[plate] += (DMat3::IDENTITY - outer(r, r)) * (coefficient * radius * radius);
            driving[plate] += r.cross(mantle_velocity[cell as usize]) * (coefficient * radius);
        }

        let boundaries = self.boundary_cells();
        if params.ridge_push_distributed {
            // The ridge push of each plate's own sea floor (#303).
            for (cell, force) in self.distributed_ridge_push().into_iter().enumerate() {
                if force != DVec3::ZERO {
                    let plate = self.owners[cell].plate as usize;
                    driving[plate] += self.mesh.vertex(cell as u32).cross(force) * radius;
                }
            }
        }
        for boundary in &boundaries {
            let r = self.mesh.vertex(boundary.cell);
            let force = if params.ridge_push_distributed && boundary.kind == BoundaryKind::Ridge {
                DVec3::ZERO
            } else {
                self.boundary_force(boundary)
            };
            driving[boundary.plate as usize] += r.cross(force) * radius;
            // Trench suction on the overriding plate (#273), and its resistance
            // −k ((v_q − v_mantle) · d) d, as the slab resistance below.
            if let Some(suction) = self.trench_suction(boundary) {
                let q = boundary.other as usize;
                for (cell, d, force, k) in suction.per_cell(&self.mesh) {
                    let r = self.mesh.vertex(cell);
                    let m = r.cross(d);
                    driving[q] += m * (force * radius);
                    if k > 0.0 {
                        drag[q] += outer(m, m) * (k * radius * radius);
                        driving[q] += m * (k * radius * mantle_velocity[cell as usize].dot(d));
                    }
                }
            }
            // Slab resistance −k ((v_p − v_mantle) · n) n at R r gives the torque
            // −k R² m mᵀ ω + k R (v_mantle · n) m with m = r × n.
            let (resistance, _) = self.slab_resistances(boundary);
            if resistance > 0.0 {
                let m = r.cross(boundary.normal);
                drag[boundary.plate as usize] += outer(m, m) * (resistance * radius * radius);
                driving[boundary.plate as usize] += m
                    * (resistance
                        * radius
                        * mantle_velocity[boundary.cell as usize].dot(boundary.normal));
            }
        }

        let size = 3 * plate_count;
        let mut base = vec![0.0; size * size];
        let mut rhs = vec![0.0; size];
        for plate in 0..plate_count {
            // A small regularisation (like the drag under a millionth of a cell) keeps plates
            // without cells, or with a single cell (free to spin about its own axis), solvable.
            let block = drag[plate]
                + DMat3::IDENTITY * (1e-6 * params.basal_drag * cell_area * radius * radius);
            add_block(&mut base, size, plate, plate, block);
            for i in 0..3 {
                rhs[3 * plate + i] = driving[plate][i];
            }
        }

        // Bending at trenches (A): the force −k ((v_p − v_q) · n) n on the subducting plate p
        // at R r and the opposite on the overriding plate q give, with m = r × n and
        // (ω × r) · n = ω · m, the torques ∓k R² m mᵀ (ω_p − ω_q): symmetric blocks, like the
        // shear coupling below. Its power is k ((v_p − v_q) · n)² ≥ 0.
        //
        // With the megathrust's limit (see [`LithosphereParams::megathrust`]) the pair's
        // coupling is set per trench cell in the iteration below instead: `(index, bending,
        // cap)` with the cap (N) the megathrust's strength over the cell's trench length.
        let megathrust = self.coupling().megathrust_strength;
        let mut limited: Vec<(usize, f64, f64)> = Vec::new();
        for (index, boundary) in boundaries.iter().enumerate() {
            let (_, bending) = self.slab_resistances(boundary);
            if bending <= 0.0 {
                continue;
            }
            if let Some(strength) = megathrust {
                limited.push((index, bending, strength * self.boundary_length_per_cell()));
                continue;
            }
            let r = self.mesh.vertex(boundary.cell);
            let m = r.cross(boundary.normal);
            let block = outer(m, m) * (bending * radius * radius);
            let (p, q) = (boundary.plate as usize, boundary.other as usize);
            add_block(&mut base, size, p, p, block);
            add_block(&mut base, size, q, q, block);
            add_block(&mut base, size, p, q, -block);
            add_block(&mut base, size, q, p, -block);
        }

        // Boundary shear coupling: the force −k ((v_p − v_q) · t) t on p (and the opposite on q)
        // with the strike t = r × n gives, since (ω × r) · t = −ω · n, the torque
        // −k R² n nᵀ (ω_p − ω_q). Each side of a boundary contributes half, with the (smoothed)
        // boundary normal n of its cell.
        let length_per_cell = self.boundary_length_per_cell();
        let normals: Vec<DVec3> = boundaries.iter().map(|boundary| boundary.normal).collect();
        // The deformation of the plates at their boundaries (m/s, the cell's side minus the
        // other side; see `sheet`): the couplings resist the relative motion of the material,
        // not of the plates' rotations. From the last deformation solve (lagged).
        let deformation: Vec<DVec3> = boundaries
            .iter()
            .map(|boundary| {
                (self.deformation_velocity_absolute(boundary.cell)
                    - self.deformation_velocity_absolute(boundary.neighbor))
                    * (radius / SECONDS_PER_MYR)
            })
            .collect();
        // Torque on the plate of a boundary cell (and minus it on the other plate, if both) of
        // the coupling force −k ((Δu) · d) d at the cell.
        let coupling_torque = |index: usize, k: f64, direction: DVec3| {
            let r = self.mesh.vertex(boundaries[index].cell);
            r.cross(direction) * (-k * radius * deformation[index].dot(direction))
        };
        let add_torque = |rhs: &mut [f64], plate: usize, torque: DVec3| {
            for i in 0..3 {
                rhs[3 * plate + i] += torque[i];
            }
        };
        // The trench resistances on the last deformation too (#297, see
        // `SheetParams::implicit_resistances`): the slab resistance on the subducting side and
        // the suction's resistance on the overriding side against the mantle, the bending
        // across the trench (with the megathrust, in the iteration below).
        let implicit = params.sheet.implicit_resistances;
        let absolute =
            |cell: u32| self.deformation_velocity_absolute(cell) * (radius / SECONDS_PER_MYR);
        if implicit {
            for (index, boundary) in boundaries.iter().enumerate() {
                let r = self.mesh.vertex(boundary.cell);
                if let Some(suction) = self.trench_suction(boundary) {
                    for (cell, d, _, k) in suction.per_cell(&self.mesh) {
                        if k > 0.0 {
                            let torque = self.mesh.vertex(cell).cross(d)
                                * (-k * radius * absolute(cell).dot(d));
                            add_torque(&mut rhs, boundary.other as usize, torque);
                        }
                    }
                }
                let (resistance, bending) = self.slab_resistances(boundary);
                let n = boundary.normal;
                if resistance > 0.0 {
                    let torque =
                        r.cross(n) * (-resistance * radius * absolute(boundary.cell).dot(n));
                    add_torque(&mut rhs, boundary.plate as usize, torque);
                }
                if bending > 0.0 && megathrust.is_none() {
                    let torque = r.cross(n) * (-bending * radius * deformation[index].dot(n));
                    add_torque(&mut rhs, boundary.plate as usize, torque);
                    add_torque(&mut rhs, boundary.other as usize, -torque);
                }
            }
        }
        for (index, (boundary, &normal)) in boundaries.iter().zip(&normals).enumerate() {
            let k = 0.5 * params.basal_drag * params.boundary_coupling_width * length_per_cell;
            if k <= 0.0 {
                continue;
            }
            let block = outer(normal, normal) * (k * radius * radius);
            let (p, q) = (boundary.plate as usize, boundary.other as usize);
            add_block(&mut base, size, p, p, block);
            add_block(&mut base, size, q, q, block);
            add_block(&mut base, size, p, q, -block);
            add_block(&mut base, size, q, p, -block);
            let r = self.mesh.vertex(boundary.cell);
            let torque = coupling_torque(index, k, r.cross(normal));
            add_torque(&mut rhs, p, torque);
            add_torque(&mut rhs, q, -torque);
        }

        // Collision resistance: the force on the plate −k ((v_p − v_q) · n) n at R r gives the
        // torque −k R² m mᵀ (ω_p − ω_q) with m = r × n. Per boundary cell, it is as strong as the
        // basal drag under `collision_resistance` cells.
        let coupling = params.collision_resistance * params.basal_drag * cell_area;
        // With the smoothed normals (see `boundary_cells`): the raw ones scatter by ~20°, which
        // made strike-slip contacts look half converging and resisted along strike.
        let collision_indices: Vec<usize> = boundaries
            .iter()
            .enumerate()
            .filter(|(_, boundary)| boundary.kind == BoundaryKind::Collision)
            .map(|(index, _)| index)
            .collect();
        let collisions: Vec<(&BoundaryCell, DVec3)> = collision_indices
            .iter()
            .map(|&index| (&boundaries[index], normals[index]))
            .collect();
        let mut active = vec![true; collisions.len()];

        // Subduction initiation resistance: a plate that has not yet built a slab resists being
        // bent and thrust under its neighbour with a plastic strength (see
        // [`TectonicParams::initiation_resistance`]). The force opposes the convergence with a
        // fixed magnitude; in the linear system it is an effective viscous coupling
        // `strength / speed` from the last solve (Picard iteration), capped for slow contacts,
        // which are locked.
        // Contacts slower than their lock speed (m/s) are coupled viscously: localised thrusts
        // are locked below `locked_convergence`, diffuse zones creep up to
        // `diffuse_convergence` (see [`TectonicParams::diffuse_convergence`]).
        let to_m_per_s = |cm_per_yr: f64| cm_per_yr / 100.0 / (SECONDS_PER_MYR / 1e6);
        let (locked_speed, diffuse_speed) = (
            to_m_per_s(params.locked_convergence),
            to_m_per_s(params.diffuse_convergence),
        );
        let nascent: Vec<(&BoundaryCell, DVec3, f64, f64, usize)> = boundaries
            .iter()
            .zip(&normals)
            .enumerate()
            .filter_map(|(index, (boundary, &normal))| {
                // Thickened collision belts resist further convergence with their excess
                // potential energy, also a plastic force (see `Simulation::belt_resistance`).
                let belt = if boundary.kind == BoundaryKind::Collision {
                    self.belt_resistance(boundary.cell)
                } else {
                    0.0
                };
                let strength = self.initiation_strength(boundary) + belt;
                // A collision belt is a continental zone, not an oceanic diffuse one: below
                // `locked_convergence` its resistance falls linearly with the speed.
                let lock = if boundary.kind != BoundaryKind::Collision
                    && self.is_diffuse_contact(boundary)
                {
                    diffuse_speed
                } else {
                    locked_speed
                };
                (strength > 0.0).then_some((boundary, normal, strength, lock, index))
            })
            .collect();
        let mut nascent_coupling: Vec<f64> = nascent
            .iter()
            .map(|&(_, _, strength, lock, _)| strength / lock)
            .collect();

        // The megathrust's pair couplings (N·s/m), from the plates' last rotations: the whole
        // bending where the pair's force stays below the cap, else the cap over the
        // convergence (a plastic interface, iterated like the yielding contacts).
        let convergence_of = |omega_p: DVec3, omega_q: DVec3, index: usize| {
            let boundary = &boundaries[index];
            (omega_p - omega_q)
                .cross(self.mesh.vertex(boundary.cell))
                .dot(boundary.normal)
                * radius
        };
        // With the trench resistances on the deformation (#297), the pair resists the
        // convergence of the material, so its cap applies to that (the last deformation's).
        let with_deformation = |speed: f64, index: usize| {
            if implicit {
                speed + deformation[index].dot(boundaries[index].normal)
            } else {
                speed
            }
        };
        let mut pair_coupling: Vec<f64> = limited
            .iter()
            .map(|&(index, bending, cap)| {
                let boundary = &boundaries[index];
                let speed = convergence_of(
                    self.plates[boundary.plate as usize].angular_velocity,
                    self.plates[boundary.other as usize].angular_velocity,
                    index,
                ) / SECONDS_PER_MYR;
                megathrust_pair(bending, cap, with_deformation(speed, index))
            })
            .collect();

        let mut omega = vec![DVec3::ZERO; plate_count];
        let mut converged = false;
        for _ in 0..MAX_ACTIVE_SET_ITERATIONS {
            let mut matrix = base.clone();
            let mut rhs = rhs.clone();
            // The megathrust-limited bending: the pair `pair` across the trench (as above), and
            // the rest of the bending `bending − pair` on the subducting plate against the
            // mantle flow, `−(bending − pair) ((v_p − v_mantle) · n) n` (the hinge held by the
            // slab in the mantle once the interface slides; as the slab's mantle part).
            for (&(index, bending, _), &pair) in limited.iter().zip(&pair_coupling) {
                let boundary = &boundaries[index];
                let r = self.mesh.vertex(boundary.cell);
                let m = r.cross(boundary.normal);
                let (p, q) = (boundary.plate as usize, boundary.other as usize);
                let block = outer(m, m) * (pair * radius * radius);
                add_block(&mut matrix, size, p, p, block);
                add_block(&mut matrix, size, q, q, block);
                add_block(&mut matrix, size, p, q, -block);
                add_block(&mut matrix, size, q, p, -block);
                let rest = bending - pair;
                if implicit {
                    let n = boundary.normal;
                    let torque = m * (-pair * radius * deformation[index].dot(n));
                    add_torque(&mut rhs, p, torque);
                    add_torque(&mut rhs, q, -torque);
                    if rest > 0.0 {
                        let torque = m * (-rest * radius * absolute(boundary.cell).dot(n));
                        add_torque(&mut rhs, p, torque);
                    }
                }
                if rest > 0.0 {
                    add_block(
                        &mut matrix,
                        size,
                        p,
                        p,
                        outer(m, m) * (rest * radius * radius),
                    );
                    let torque = m
                        * (rest
                            * radius
                            * mantle_velocity[boundary.cell as usize].dot(boundary.normal));
                    add_torque(&mut rhs, p, torque);
                }
            }
            for (&(boundary, normal, _, _, index), &coupling) in
                nascent.iter().zip(&nascent_coupling)
            {
                if coupling <= 0.0 {
                    continue;
                }
                let torque = coupling_torque(index, coupling, normal);
                add_torque(&mut rhs, boundary.plate as usize, torque);
                add_torque(&mut rhs, boundary.other as usize, -torque);
                let r = self.mesh.vertex(boundary.cell);
                let m = r.cross(normal);
                let block = outer(m, m) * (coupling * radius * radius);
                let (p, q) = (boundary.plate as usize, boundary.other as usize);
                add_block(&mut matrix, size, p, p, block);
                add_block(&mut matrix, size, q, q, block);
                add_block(&mut matrix, size, p, q, -block);
                add_block(&mut matrix, size, q, p, -block);
            }
            for (((boundary, normal), _), &index) in collisions
                .iter()
                .zip(&active)
                .zip(&collision_indices)
                .filter(|((_, active), _)| **active)
            {
                if coupling > 0.0 {
                    let torque = coupling_torque(index, coupling, *normal);
                    add_torque(&mut rhs, boundary.plate as usize, torque);
                }
                let r = self.mesh.vertex(boundary.cell);
                let m = r.cross(*normal);
                let block = outer(m, m) * (coupling * radius * radius);
                add_block(
                    &mut matrix,
                    size,
                    boundary.plate as usize,
                    boundary.plate as usize,
                    block,
                );
                add_block(
                    &mut matrix,
                    size,
                    boundary.plate as usize,
                    boundary.other as usize,
                    -block,
                );
            }

            let solution = solve_linear_system(matrix, rhs, size);
            for (plate, omega) in omega.iter_mut().enumerate() {
                *omega = DVec3::new(
                    solution[3 * plate],
                    solution[3 * plate + 1],
                    solution[3 * plate + 2],
                );
            }

            // Collision resistance only acts where the continents converge.
            let mut changed = false;
            for (((boundary, normal), active), &index) in collisions
                .iter()
                .zip(active.iter_mut())
                .zip(&collision_indices)
            {
                let r = self.mesh.vertex(boundary.cell);
                let relative = (omega[boundary.plate as usize] - omega[boundary.other as usize])
                    .cross(r)
                    .dot(*normal)
                    + deformation[index].dot(*normal) / radius;
                let converging = relative > 0.0;
                if converging != *active {
                    *active = converging;
                    changed = true;
                }
            }
            // The effective coupling of the yielding contacts follows the new speeds: the
            // resisting force is the strength where the contact converges (less where it is
            // locked) and nothing where it opens.
            for (&(boundary, normal, strength, lock, index), coupling) in
                nascent.iter().zip(nascent_coupling.iter_mut())
            {
                let r = self.mesh.vertex(boundary.cell);
                let speed = (omega[boundary.plate as usize] - omega[boundary.other as usize])
                    .cross(r)
                    .dot(normal)
                    * radius
                    + deformation[index].dot(normal);
                let target = if speed > 0.0 {
                    strength / speed.max(lock)
                } else {
                    0.0
                };
                // The force of the solve just done against the force wanted.
                let force = *coupling * speed.max(0.0);
                let wanted = target * speed.max(0.0);
                let opening_but_coupled = speed <= 0.0 && *coupling > 0.0;
                if (force - wanted).abs() > 0.05 * strength || opening_but_coupled {
                    changed = true;
                    // Damped, so that the iteration does not flip between locked and free;
                    // an opening contact is released at once.
                    *coupling = if speed > 0.0 {
                        0.5 * (*coupling + target)
                    } else {
                        0.0
                    };
                }
            }
            // The megathrust's pair follows the new convergence.
            for (&(index, bending, cap), pair) in limited.iter().zip(pair_coupling.iter_mut()) {
                let boundary = &boundaries[index];
                let speed = with_deformation(
                    convergence_of(
                        omega[boundary.plate as usize],
                        omega[boundary.other as usize],
                        index,
                    ),
                    index,
                );
                let target = megathrust_pair(bending, cap, speed);
                if (*pair - target).abs() * speed.abs() > MEGATHRUST_TOLERANCE * cap {
                    changed = true;
                    *pair = 0.5 * (*pair + target);
                }
            }
            if !changed {
                converged = true;
                break;
            }
        }
        if !converged {
            self.unsettled_solves += 1;
            tracing::debug!(
                time = self.time,
                "Collision and subduction resistance did not converge"
            );
        }

        // The pair couplings for the deformation, held to the cap at the final rotations.
        let mut bending_pair = Vec::new();
        if !limited.is_empty() {
            bending_pair = vec![0.0; boundaries.len()];
            for (&(index, bending, cap), &pair) in limited.iter().zip(&pair_coupling) {
                let boundary = &boundaries[index];
                let speed = with_deformation(
                    convergence_of(
                        omega[boundary.plate as usize],
                        omega[boundary.other as usize],
                        index,
                    ),
                    index,
                );
                bending_pair[index] = pair.min(megathrust_pair(bending, cap, speed));
            }
        }
        for (plate, omega) in self.plates.iter_mut().zip(omega) {
            plate.angular_velocity = omega * SECONDS_PER_MYR;
        }
        self.update_segment_motion(&boundaries, true);
        // What the deformation of the plates needs to know about the forces (see `sheet`).
        let nascent = nascent
            .iter()
            .zip(&nascent_coupling)
            .filter(|&(_, &coupling)| coupling > 0.0)
            .map(|(&(_, _, _, _, index), &coupling)| (index, coupling))
            .collect();
        let active_collisions = collision_indices
            .iter()
            .zip(&active)
            .filter(|(_, active)| **active)
            .map(|(&index, _)| index)
            .collect();
        self.force_balance = Some(ForceBalance {
            diagnostics: LithosphereDiagnostics::default(),
            bending_pair,
            boundaries,
            normals,
            nascent,
            active_collisions,
            collision_coupling: coupling,
            mantle_velocity: mantle_velocity.to_vec(),
        });
        if let Some(balance) = self.force_balance.as_ref() {
            let mut diagnostics = LithosphereDiagnostics::default();
            self.megathrust_and_power(balance, &mut diagnostics);
            if let Some(balance) = self.force_balance.as_mut() {
                balance.diagnostics = diagnostics;
            }
        }
    }

    /// Whether a boundary cell belongs to a diffuse contact: no segment yet, or a segment that
    /// has not localised (see [`super::polarity::Segment::localised`]).
    fn is_diffuse_contact(&self, boundary: &BoundaryCell) -> bool {
        boundary
            .segment
            .and_then(|id| self.polarities.segment(boundary.plate, boundary.other, id))
            .is_none_or(|segment| !segment.localised)
    }
}

impl Simulation {
    /// The force (N, tangent to the sphere) acting on the plate at a boundary cell: slab pull at
    /// trenches, growing with the age of the slab (lithosphere thickness ∝ √age) and with the
    /// length of slab that has already sunk; ridge push at ridges.
    pub(super) fn boundary_force(&self, boundary: &BoundaryCell) -> DVec3 {
        let params = &self.params;
        let boundary_length = self.boundary_length_per_cell();
        match boundary.kind {
            BoundaryKind::Trench { slab_age } => {
                let buoyancy = self.trench_slab_buoyancy(boundary, slab_age);
                boundary.normal * (params.slab_pull * buoyancy.max(0.0) * boundary_length)
            }
            // Ridge push is the thermal contraction of the flanks, ∝ α ΔT (#208 step 2).
            BoundaryKind::Ridge => {
                -boundary.normal * (params.ridge_push * self.coupling().thermal * boundary_length)
            }
            BoundaryKind::Collision | BoundaryKind::Diffuse | BoundaryKind::Other => DVec3::ZERO,
        }
    }

    /// The trench suction (#273, see [`TectonicParams::trench_suction`]) of a trench boundary
    /// cell, on the overriding plate (`boundary.other`): `None` elsewhere, for buoyant slabs
    /// and with the suction off.
    ///
    /// The force, `trench_suction × slab pull` of the slab at the cell, pulls the overriding
    /// plate towards the trench. It is spread evenly over the overriding plate's cells within
    /// [`SUCTION_RINGS`] cell steps of the trench (from `boundary.neighbor`): the traction of
    /// the mantle wedge's flow acts on the base of the plate over the wedge, ~100–300 km behind
    /// the trench, not on its edge. The trenchward motion of the overriding plate over the
    /// mantle (the hinge's retreat, rollback) is resisted by the same fraction of the slab's
    /// mantle resistance (see [`Self::slab_resistances`]): the retreating slab has to move
    /// through the mantle, so the suction alone moves the plate at most as fast as the slab's
    /// pull alone would move the subducting plate over the mantle.
    pub(super) fn trench_suction(&self, boundary: &BoundaryCell) -> Option<Suction> {
        let params = &self.params;
        if params.trench_suction <= 0.0 {
            return None;
        }
        let BoundaryKind::Trench { slab_age } = boundary.kind else {
            return None;
        };
        let buoyancy = self.trench_slab_buoyancy(boundary, slab_age);
        if buoyancy <= 0.0 {
            return None;
        }
        let (mantle, _) = self.slab_resistances(boundary);
        // The cells of the overriding plate within the rings, nearest first.
        let mut cells = vec![boundary.neighbor];
        let mut ring = 0..1;
        for _ in 0..SUCTION_RINGS {
            let end = cells.len();
            for index in ring.clone() {
                for &n in self.mesh.neighbors(cells[index]) {
                    if self.owners[n as usize].plate == boundary.other && !cells.contains(&n) {
                        cells.push(n);
                    }
                }
            }
            ring = end..cells.len();
        }
        Some(Suction {
            cells,
            // The normal points from the subducting plate towards the overriding one.
            towards: -boundary.normal,
            force: params.trench_suction
                * params.slab_pull
                * buoyancy
                * self.boundary_length_per_cell(),
            resistance: params.trench_suction * mantle,
        })
    }

    /// Boundary normals (unit, tangent, from the plate towards the other plate) smoothed over a
    /// few rings: the direction between the centroids of the two plates' cells near each
    /// boundary cell. Single mesh edges zig-zag at ±30° or more around the true normal.
    pub(super) fn smoothed_normals(&self, boundaries: &[BoundaryCell]) -> Vec<DVec3> {
        const RINGS: usize = 3;
        let mut stamp = vec![u32::MAX; self.mesh.len()];
        let (mut frontier, mut next) = (Vec::new(), Vec::new());
        boundaries
            .iter()
            .enumerate()
            .map(|(index, boundary)| {
                let index = index as u32;
                let (mut own, mut other) = (DVec3::ZERO, DVec3::ZERO);
                frontier.clear();
                frontier.push(boundary.cell);
                stamp[boundary.cell as usize] = index;
                for _ in 0..=RINGS {
                    next.clear();
                    for &cell in &frontier {
                        let plate = self.owners[cell as usize].plate;
                        if plate == boundary.plate {
                            own += self.mesh.vertex(cell);
                        } else if plate == boundary.other {
                            other += self.mesh.vertex(cell);
                        }
                        for &neighbor in self.mesh.neighbors(cell) {
                            if stamp[neighbor as usize] != index {
                                stamp[neighbor as usize] = index;
                                next.push(neighbor);
                            }
                        }
                    }
                    std::mem::swap(&mut frontier, &mut next);
                }
                let r = self.mesh.vertex(boundary.cell);
                let direction = other.normalize_or_zero() - own.normalize_or_zero();
                let tangent = direction - r * direction.dot(r);
                tangent.try_normalize().unwrap_or(boundary.normal)
            })
            .collect()
    }

    /// Slab resistance coefficients (N·s/m) at a boundary cell, `(mantle, bending)`: at
    /// trenches, the force per unit of speed opposing
    ///
    /// - `mantle`: the motion of the subducting plate towards the trench relative to the
    ///   mantle (the mantle's resistance to the slab; with
    ///   [`LithosphereParams::bending_convergence`] off, the bending too);
    /// - `bending`: the convergence of the two plates across the trench, on both plates (A of
    ///   `notes/issue-208/step2/plan-abc.md`; 0 with `bending_convergence` off).
    ///
    /// The mantle's part grows with the length of the sunken slab like slab pull, so that at
    /// today's calibration full slab pull of reference-age lithosphere alone moves a plate at
    /// [`TectonicParams::slab_sinking_speed`] (mantle and bending together, with the scales of
    /// C at 1). The bending on the convergence does not: the plate is bent at the hinge however
    /// long the slab below is (Conrad & Hager 1999: `Φ ∝ η_L (h/R)³ u²` per trench length);
    /// with `bending_convergence` off it grows with the slab as in step 2. With
    /// [`LithosphereParams::slab_mantle_convergence`], the mantle's part is in `bending` too.
    pub(super) fn slab_resistances(&self, boundary: &BoundaryCell) -> (f64, f64) {
        let params = &self.params;
        let BoundaryKind::Trench { slab_age } = boundary.kind else {
            return (0.0, 0.0);
        };
        let boundary_length = self.boundary_length_per_cell();
        let length_factor = self.slab_length_factor(boundary);
        // cm/yr → m/s.
        let speed = params.slab_sinking_speed / 100.0 / (SECONDS_PER_MYR / 1e6);
        let unit = params.slab_pull * length_factor * boundary_length / speed;
        // The mantle's share with its viscosity, the bending's with the lid (#208 step 2).
        let coupling = self.coupling();
        if coupling.bending_convergence {
            let mantle = unit * coupling.mantle_resistance();
            let bending =
                params.slab_pull * boundary_length / speed * coupling.bending_resistance(slab_age);
            if coupling.slab_mantle_convergence {
                (0.0, mantle + bending)
            } else {
                (mantle, bending)
            }
        } else {
            (unit * coupling.slab_resistance(slab_age), 0.0)
        }
    }

    /// Net negative buoyancy of a slab of the given age (Myr) and length (m), relative to a full
    /// slab of the reference age (which pulls with [`TectonicParams::slab_pull`]). The thermal
    /// contraction of the lithosphere grows with the square root of its age and acts along the
    /// whole slab. Against it stands the buoyancy of the basaltic crust and the depleted mantle
    /// below it, which makes lithosphere younger than
    /// [`TectonicParams::neutral_buoyancy_age`] lighter than the asthenosphere (Cloos 1993;
    /// Oxburgh & Parmentier 1977). The crust only floats down to ~80–100 km depth, where it
    /// turns into dense eclogite, so this term acts on the shallow part of the slab only (the
    /// first [`TectonicParams::self_sustaining_slab_length`]). Negative values mean a buoyant
    /// slab, which resists being pushed down.
    pub(super) fn slab_buoyancy(&self, slab_age: f64, slab_length: f64) -> f64 {
        let params = &self.params;
        self.column_slab_buoyancy(
            slab_age,
            slab_length,
            1.0,
            lithosphere::SlabColumn {
                shallow: self.neutral_buoyancy_term(),
                deep: 0.0,
            },
            params.self_sustaining_slab_length,
        )
    }

    /// The reference crust's term `θ(a_n)` of [`Self::slab_buoyancy`]: its buoyancy in units of
    /// the thermal pull of reference-age lithosphere.
    fn neutral_buoyancy_term(&self) -> f64 {
        (self.params.neutral_buoyancy_age.max(0.0) / self.params.slab_pull_reference_age).sqrt()
    }

    /// [`Self::slab_buoyancy`] of a slab whose crust's terms are `column` (see
    /// [`lithosphere::Coupling::slab_column`]), with the thermal contraction `thermal_scale`
    /// relative to the reference mantle's and the crust unreacted (buoyant) over the first
    /// `unreacted` m of slab, eclogite (`column.deep`) beyond (#271).
    fn column_slab_buoyancy(
        &self,
        slab_age: f64,
        slab_length: f64,
        thermal_scale: f64,
        column: lithosphere::SlabColumn,
        unreacted: f64,
    ) -> f64 {
        let params = &self.params;
        let thermal = |age: f64| (age.max(0.0) / params.slab_pull_reference_age).sqrt();
        let fraction = |length: f64| (length / params.max_slab_length).clamp(0.0, 1.0);
        let crust = self.neutral_buoyancy_term();
        let shallow = params.self_sustaining_slab_length;
        let full = fraction(slab_length);
        let unreacted = fraction(slab_length.min(unreacted));
        let mut pull = thermal_scale * thermal(slab_age.min(params.slab_pull_max_age)) * full
            - column.shallow * unreacted;
        if column.deep != 0.0 {
            pull += column.deep * (full - unreacted);
        }
        pull / (1.0 - crust * fraction(shallow))
    }

    /// Net negative buoyancy of the slab at the trench boundary cell `boundary` of slab age
    /// `slab_age` (Myr), relative to a full slab of the reference age at today's mantle (see
    /// [`Self::slab_buoyancy`]): from the column of the trench's crust sample, its eclogite at
    /// depth and the thermal contraction over the mantle of the step (#271; see
    /// [`lithosphere::Coupling::slab_column`]): the shallow slab is the arriving sample's, the
    /// deep slab the normal ridge crust of the step's mantle. With `lithosphere.column=0`, the
    /// reference crust's.
    pub(super) fn trench_slab_buoyancy(&self, boundary: &BoundaryCell, slab_age: f64) -> f64 {
        let slab_length = self.slab_length(boundary);
        let coupling = self.coupling();
        if !coupling.column {
            return self.slab_buoyancy(slab_age, slab_length);
        }
        let column = coupling.slab_column(
            &self.surface_crust(boundary.cell),
            self.neutral_buoyancy_term(),
        );
        self.column_slab_buoyancy(
            slab_age,
            slab_length,
            coupling.thermal,
            column,
            coupling.unreacted_length * self.params.self_sustaining_slab_length,
        )
    }

    /// The basal drag coefficient (Pa·s/m, see [`TectonicParams::basal_drag`]) under the
    /// asthenosphere of the step: it scales with the asthenosphere's viscosity (#208 step 2;
    /// see [`lithosphere::Coupling::viscosity`]).
    pub(super) fn basal_drag(&self) -> f64 {
        self.params.basal_drag * self.coupling().drag
    }

    /// Strength (N per boundary cell) with which the plate of a boundary cell resists being
    /// thrust under the other plate there, as a force of fixed magnitude that opposes
    /// convergence:
    ///
    /// * where the plate would subduct but its thrust is not yet self-sustaining,
    ///   [`TectonicParams::initiation_resistance`] per metre, fading as the displacement on the
    ///   thrust grows to [`TectonicParams::self_sustaining_slab_length`] (the plate must be
    ///   bent and a thrust must break through it; see
    ///   [`super::polarity::Segment::displacement`]); in full at diffuse zones. This holds
    ///   whether or not the contact converges at the moment, and also where the plates have
    ///   not overlapped yet (no segment; then each side's oceanic cells carry half);
    /// * at trenches, the buoyancy of a slab of young lithosphere (see
    ///   [`Self::slab_buoyancy`]).
    pub(super) fn initiation_strength(&self, boundary: &BoundaryCell) -> f64 {
        let params = &self.params;
        let boundary_length = self.boundary_length_per_cell();
        let segment = boundary
            .segment
            .and_then(|id| self.polarities.segment(boundary.plate, boundary.other, id));
        // The strength fades with the convergence taken up on the thrust, not with the slab:
        // a slab seeded by an initiation event pulls from the start, but its thrust still has to
        // break through the plate.
        let displacement = segment.map_or(0.0, |segment| segment.displacement);
        let undeveloped = 1.0 - (displacement / params.self_sustaining_slab_length).min(1.0);
        let strength = match (boundary.kind, segment) {
            (BoundaryKind::Trench { slab_age }, _) => {
                params.initiation_resistance * undeveloped
                    + params.slab_pull * (-self.trench_slab_buoyancy(boundary, slab_age)).max(0.0)
            }
            (BoundaryKind::Diffuse | BoundaryKind::Other, Some(segment))
                if segment.overriding == boundary.other =>
            {
                if self
                    .surface_crust(boundary.cell)
                    .resists_subduction(self.criterion())
                {
                    0.0
                } else {
                    params.initiation_resistance * undeveloped
                }
            }
            (BoundaryKind::Other, None) => {
                if self
                    .surface_crust(boundary.cell)
                    .resists_subduction(self.criterion())
                {
                    0.0
                } else {
                    0.5 * params.initiation_resistance
                }
            }
            _ => 0.0,
        };
        strength * boundary_length
    }

    /// Length (m) of the slab below the trench at a boundary cell.
    pub(super) fn slab_length(&self, boundary: &BoundaryCell) -> f64 {
        boundary
            .segment
            .and_then(|id| self.polarities.segment(boundary.plate, boundary.other, id))
            .map_or(0.0, |segment| segment.slab_length)
    }

    /// Fraction of the full slab length that has sunk below the trench at a boundary cell.
    fn slab_length_factor(&self, boundary: &BoundaryCell) -> f64 {
        let slab_length = boundary
            .segment
            .and_then(|id| self.polarities.segment(boundary.plate, boundary.other, id))
            .map_or(0.0, |segment| segment.slab_length);
        (slab_length / self.params.max_slab_length).clamp(0.0, 1.0)
    }

    /// Updates the length of slab below each subduction zone: it grows with the convergence
    /// across the segment where its lower plate subducts (up to the length of an upper-mantle
    /// slab) and decays where it does not (the slab sinks or breaks off; below
    /// [`TectonicParams::min_slab_length`] it is gone). The convergence is the segment's net
    /// motion over its lower plate's boundary cells (see [`Self::update_segment_motion`]), so
    /// that a contact moving along strike does not keep a slab through cells whose normal happens
    /// to point into the motion. `boundaries` are the current [`Self::boundary_cells`].
    ///
    /// Diffuse convergent zones that yield localise (see
    /// [`TectonicParams::diffuse_convergence`]); the others accumulate shortening. Slabs grow
    /// only on localised segments, and so does the displacement on their thrust (see
    /// [`super::polarity::Segment::displacement`]); a localised segment stays localised until it
    /// expires.
    ///
    /// Returns whether a slab appeared or disappeared, a segment started or stopped
    /// subducting, or a zone localised, which changes the classification of boundary cells (see
    /// [`Self::boundary_cells`]).
    pub(super) fn update_slab_lengths(&mut self, dt: f64, boundaries: &[BoundaryCell]) -> bool {
        let mut slabs_changed = self.update_segment_motion(boundaries, false);
        // Segments with boundary cells of their lower plate (subducting or not) are in contact.
        let in_contact: HashSet<u32> = boundaries
            .iter()
            .filter_map(|boundary| {
                let id = boundary.segment?;
                let segment = self
                    .polarities
                    .segment(boundary.plate, boundary.other, id)?;
                (segment.overriding == boundary.other).then_some(id)
            })
            .collect();
        let params = &self.params;
        let decay = math::exp(-dt / params.slab_decay_time);
        let polarity::Polarities {
            pairs, statistics, ..
        } = &mut self.polarities;
        // Summed in a defined order below (hash-map order differs between platforms).
        let mut transient_stacked = Vec::new();
        for pair in pairs.values_mut() {
            for segment in &mut pair.segments {
                let had_slab = segment.slab_length > 0.0;
                // Trench fill: the mass-weighted mean sediment thickness subducted here,
                // averaged over time (samples are consumed here only now and then).
                let (sediment, squares) = std::mem::take(&mut segment.incoming);
                if sediment > 0.0 {
                    let elapsed = self.time - segment.fill_time;
                    let rate = 1.0 - math::exp(-elapsed.max(dt) / params.trench_fill_time);
                    segment.fill += (squares / sediment - segment.fill) * rate;
                    segment.fill_time = self.time;
                }
                if in_contact.contains(&segment.id) {
                    // Accretionary or erosive margin, with hysteresis between the two
                    // convergence thresholds (rad/Myr → cm/yr).
                    let rate = segment.rate * params.planet_radius * 1e-4;
                    if segment.fill <= params.subduction_channel_thickness
                        || rate > params.erosive_convergence
                    {
                        segment.accretionary = false;
                    } else if rate < params.accretionary_convergence {
                        segment.accretionary = true;
                    }
                    // A boundary keeps the segment in contact, also without overlap.
                    segment.last_contact = segment.last_contact.max(self.time);
                }
                if segment.subducting && segment.localised {
                    let growth = segment.rate * params.planet_radius * dt;
                    segment.slab_length =
                        (segment.slab_length + growth).min(params.max_slab_length);
                    // Slip on the thrust, by the smoothed normals of the force balance.
                    segment.displacement =
                        (segment.displacement + growth).min(params.max_slab_length);
                    polarity::Polarities::note_slab_growth(statistics, segment);
                } else {
                    segment.slab_length *= decay;
                    // A slab remnant this short has broken off: the trench is gone.
                    if segment.slab_length < params.min_slab_length {
                        segment.slab_length = 0.0;
                    }
                }
                if !segment.localised && segment.yielding {
                    // A diffuse zone that converges faster than it can creep has reached its
                    // strength and yields: it localises on a thrust (see
                    // `TectonicParams::diffuse_convergence`).
                    segment.localised = true;
                    slabs_changed = true;
                    statistics.localisations += 1;
                    if self.time - segment.created <= 2.0 {
                        transient_stacked.push(segment.stacked);
                    }
                } else if !segment.localised {
                    segment.shortening += segment.rate.max(0.0) * params.planet_radius * dt;
                }
                slabs_changed |= had_slab != (segment.slab_length > 0.0);
            }
        }
        transient_stacked.sort_by(f64::total_cmp);
        for stacked in transient_stacked {
            statistics.transient_stacked += stacked;
        }
        slabs_changed
    }

    /// Positions of trench cells with their subduction rate (convergence speed times boundary
    /// length, in m²/s), which feed the mantle downwellings. `boundaries` are the current
    /// [`Self::boundary_cells`].
    pub(super) fn subduction_rates(&self, boundaries: &[BoundaryCell]) -> Vec<(DVec3, f64)> {
        let boundary_length = self.boundary_length_per_cell();
        boundaries
            .iter()
            .filter(|boundary| matches!(boundary.kind, BoundaryKind::Trench { .. }))
            .filter_map(|boundary| {
                let r = self.mesh.vertex(boundary.cell);
                let relative = (self.plates[boundary.plate as usize].angular_velocity
                    - self.plates[boundary.other as usize].angular_velocity)
                    .cross(r)
                    .dot(boundary.normal)
                    * self.params.planet_radius
                    / SECONDS_PER_MYR;
                (relative > 0.0).then_some((r, relative * boundary_length))
            })
            .collect()
    }
}

impl Simulation {
    /// Where the slabs of the trench cells sink, with their mass flux in kg/s (see
    /// [`mantle::MantleFlow::dynamic_topography`]). The slab sinks under the overriding plate,
    /// [`MantleParams::slab_offset`] from the trench. Its excess mass per area is that of the
    /// cooled oceanic lithosphere, which the depth–age curve expresses isostatically:
    /// `(ρ_m − ρ_w) (d(age) − d(0))`, ~7 × 10⁶ kg/m² for old plates (cf. 2 ρ α ΔT √(κ t / π)).
    pub(super) fn sinking_slabs(&self, boundaries: &[BoundaryCell]) -> Vec<(DVec3, f64)> {
        let boundary_length = self.boundary_length_per_cell();
        let offset = self.params.mantle.slab_offset / self.params.planet_radius;
        boundaries
            .iter()
            .filter_map(|boundary| {
                let BoundaryKind::Trench { slab_age } = boundary.kind else {
                    return None;
                };
                let r = self.mesh.vertex(boundary.cell);
                let relative = (self.plates[boundary.plate as usize].angular_velocity
                    - self.plates[boundary.other as usize].angular_velocity)
                    .cross(r)
                    .dot(boundary.normal)
                    * self.params.planet_radius
                    / SECONDS_PER_MYR;
                // The thermal contraction ∝ ρ α ΔT of the step's mantle (#208 step 2).
                let excess = (crate::isostasy::MANTLE_DENSITY - crate::isostasy::WATER_DENSITY)
                    * (crust::oceanic_depth(0.0) - crust::oceanic_depth(slab_age))
                    * self.coupling().thermal;
                let position =
                    (r * math::cos(offset) + boundary.normal * math::sin(offset)).normalize();
                (relative > 0.0).then_some((position, relative * boundary_length * excess))
            })
            .collect()
    }
}

/// Diagnostics of the trench suction (#273) at the last torque balance, for the log.
#[derive(Clone, Copy, Debug, Default)]
pub struct SuctionDiagnostics {
    /// Trench cells with suction.
    pub cells: usize,
    /// Mean suction per metre of trench (N/m) over them.
    pub mean_force: f64,
    /// Mean speed (cm/yr) of the overriding plates' sucked cells towards their trenches over
    /// the mantle (the rollback rate), weighted by the force.
    pub rollback: f64,
    /// Mean net force per metre of trench (N/m) on the overriding plate towards the trench:
    /// the suction less its resistance and the megathrust's pair.
    pub mean_net: f64,
}

impl Simulation {
    /// The trench suction's diagnostics at the last torque balance (see
    /// [`SuctionDiagnostics`]).
    pub fn suction_diagnostics(&self) -> SuctionDiagnostics {
        let mut result = SuctionDiagnostics::default();
        let Some(balance) = self.force_balance.as_ref() else {
            return result;
        };
        let radius = self.params.planet_radius;
        let length = self.boundary_length_per_cell();
        let (mut force, mut rollback, mut net) = (0.0, 0.0, 0.0);
        for (index, boundary) in balance.boundaries.iter().enumerate() {
            let Some(suction) = self.trench_suction(boundary) else {
                continue;
            };
            result.cells += 1;
            force += suction.force;
            let mut cell_net = 0.0;
            for (cell, d, pull, k) in suction.per_cell(&self.mesh) {
                let r = self.mesh.vertex(cell);
                let v = self.plates[boundary.other as usize]
                    .angular_velocity
                    .cross(r)
                    * (radius / SECONDS_PER_MYR);
                let speed = (v - balance.mantle_velocity[cell as usize]).dot(d);
                rollback += pull * speed;
                cell_net += pull - k * speed;
            }
            // The megathrust's pair pushes the overriding plate away from the trench.
            let r = self.mesh.vertex(boundary.cell);
            let (_, bending) = self.slab_resistances(boundary);
            let pair = balance.bending_pair.get(index).copied().unwrap_or(bending);
            let convergence = (self.plates[boundary.plate as usize].angular_velocity
                - self.plates[boundary.other as usize].angular_velocity)
                .cross(r)
                .dot(boundary.normal)
                * (radius / SECONDS_PER_MYR);
            net += cell_net - pair * convergence;
        }
        if result.cells > 0 {
            let n = result.cells as f64;
            result.mean_force = force / n / length;
            result.mean_net = net / n / length;
            result.rollback = rollback / force.max(f64::MIN_POSITIVE) * 100.0 * 3.15576e7;
        }
        result
    }
}

/// Diagnostics of the plates' coupling to the mantle (#208 step 2, #271) for the log.
#[derive(Clone, Copy, Debug, Default)]
pub struct LithosphereDiagnostics {
    /// Asthenosphere viscosity relative to today's.
    pub viscosity: f64,
    /// Thermal lid's thickness (strength) relative to today's.
    pub lid_strength: f64,
    /// Slab resistance (mantle and bending) relative to today's for slabs of 20 and 80 Myr.
    pub bending_young: f64,
    pub bending_old: f64,
    /// The mantle's part of the slab resistance and the bending's for slabs of 20 and 80 Myr,
    /// relative to today's total (with the scales of the calibration).
    pub slab_mantle: f64,
    pub bend_young: f64,
    pub bend_old: f64,
    /// The basal drag's factor (viscosity and the calibration's mantle scale).
    pub drag: f64,
    /// Thermal contraction relative to today's.
    pub thermal: f64,
    /// Length of the unreacted slab relative to today's.
    pub unreacted: f64,
    /// Arc crust per subducted sample relative to today's.
    pub arc_melt: f64,
    /// Trench boundary cells.
    pub trenches: usize,
    /// Share of the trench cells whose slab is buoyant (resists being pulled down).
    pub buoyant_trenches: f64,
    /// Mean net slab buoyancy of the trench cells (1 = full reference slab).
    pub mean_slab_buoyancy: f64,
    /// Boundary cells on the lower plate of a localised segment.
    pub lower_plate_cells: usize,
    /// Share of those whose crust resists subduction (jams: accretes or collides).
    pub resisting: f64,
    /// Share that would resist by Cloos's threshold on the absolute column against the fully
    /// cooled plate (2000 m × the thermal contraction): the decision that flips all normal sea
    /// floor at one mantle temperature (plan §4).
    pub resisting_absolute: f64,
    /// Share of the bending trench cells whose force pair is held at the megathrust's strength
    /// (0 without the limit).
    pub megathrust_capped: f64,
    /// The pair's share of the bending coefficient over the trench cells (1 without the
    /// limit, 0 with the bending against the mantle, A off).
    pub megathrust_pair: f64,
    /// The bending's share of the resisting power of the mantle and the bending, `P_b / (P_b +
    /// P_drag + P_slab mantle)` (plan-abc, review S1), at the plates' rotations: the basal
    /// drag's power gross (`c |v|²`), the slab's parts at the trench cells' speeds.
    pub bending_power_share: f64,
    /// The lithosphere's net rotation as the equatorial speed (cm/yr) of the rotation
    /// `3/(2N) Σ r × v / R` over the cells.
    pub net_rotation: f64,
}

impl Simulation {
    /// The coupling's diagnostics at the last torque balance (see [`LithosphereDiagnostics`]).
    pub fn lithosphere_diagnostics(&self) -> LithosphereDiagnostics {
        let coupling = self.coupling();
        let criterion = coupling.criterion;
        let mut result = LithosphereDiagnostics {
            viscosity: coupling.viscosity,
            lid_strength: coupling.lid.strength_factor(),
            bending_young: coupling.slab_resistance(20.0),
            bending_old: coupling.slab_resistance(80.0),
            slab_mantle: coupling.mantle_resistance(),
            bend_young: coupling.bending_resistance(20.0),
            bend_old: coupling.bending_resistance(80.0),
            drag: coupling.drag,
            thermal: coupling.thermal,
            unreacted: coupling.unreacted_length,
            arc_melt: coupling.arc_melt,
            ..LithosphereDiagnostics::default()
        };
        let Some(balance) = self.force_balance.as_ref() else {
            return result;
        };
        let (mut buoyant, mut sum) = (0usize, 0.0);
        let (mut resisting, mut with_residue) = (0usize, 0usize);
        for boundary in &balance.boundaries {
            if let BoundaryKind::Trench { slab_age } = boundary.kind {
                let buoyancy = self.trench_slab_buoyancy(boundary, slab_age);
                result.trenches += 1;
                buoyant += usize::from(buoyancy < 0.0);
                sum += buoyancy;
            }
            let lower = boundary
                .segment
                .and_then(|id| self.polarities.segment(boundary.plate, boundary.other, id))
                .is_some_and(|segment| segment.localised && segment.overriding == boundary.other);
            if lower {
                let crust = self.surface_crust(boundary.cell);
                result.lower_plate_cells += 1;
                let resists = crust.resists_subduction(criterion);
                resisting += usize::from(resists);
                with_residue += usize::from(
                    resists
                        || (!criterion.relative
                            && criterion.buoyancy(&crust.basement())
                                >= coupling.absolute_threshold),
                );
            }
        }
        // From the torque balance itself: its boundaries' plate indices are stale once plates
        // have been split, merged or removed since.
        let stored = balance.diagnostics;
        result.megathrust_capped = stored.megathrust_capped;
        result.megathrust_pair = stored.megathrust_pair;
        result.bending_power_share = stored.bending_power_share;
        result.net_rotation = stored.net_rotation;
        let share = |count: usize, total: usize| count as f64 / total.max(1) as f64;
        result.buoyant_trenches = share(buoyant, result.trenches);
        result.mean_slab_buoyancy = sum / result.trenches.max(1) as f64;
        result.resisting = share(resisting, result.lower_plate_cells);
        result.resisting_absolute = share(with_residue, result.lower_plate_cells);
        result
    }
}

impl Simulation {
    /// The megathrust's, power and net-rotation fields of [`LithosphereDiagnostics`].
    fn megathrust_and_power(&self, balance: &ForceBalance, result: &mut LithosphereDiagnostics) {
        let params = &self.params;
        let radius = params.planet_radius;
        let cell_count = self.mesh.len();
        let cell_area = 4.0 * std::f64::consts::PI * radius * radius / cell_count as f64;
        // m/s
        let velocity = |plate: u32, r: DVec3| {
            self.plates[plate as usize].angular_velocity.cross(r) * (radius / SECONDS_PER_MYR)
        };
        let (mut drag, mut rotation) = (0.0, DVec3::ZERO);
        for cell in 0..cell_count as u32 {
            let r = self.mesh.vertex(cell);
            let v = velocity(self.owners[cell as usize].plate, r);
            let coefficient = self.basal_drag()
                * if self.surface_crust(cell).is_continental() {
                    params.continental_drag_factor
                } else {
                    1.0
                }
                * cell_area;
            drag += coefficient * v.dot(v);
            rotation += r.cross(v);
        }
        // rad/s → equatorial cm/yr.
        let net = rotation * (1.5 / cell_count as f64 / radius);
        result.net_rotation = net.length() * radius * 100.0 * SECONDS_PER_MYR / 1e6;
        let coupling = self.coupling();
        let (mut mantle, mut bending_power) = (0.0, 0.0);
        let (mut capped, mut cells, mut pair_sum, mut bending_sum) = (0usize, 0usize, 0.0, 0.0);
        for (index, boundary) in balance.boundaries.iter().enumerate() {
            let BoundaryKind::Trench { slab_age } = boundary.kind else {
                continue;
            };
            let r = self.mesh.vertex(boundary.cell);
            let n = boundary.normal;
            let v = velocity(boundary.plate, r).dot(n);
            let towards = v - balance.mantle_velocity[boundary.cell as usize].dot(n);
            let u = v - velocity(boundary.other, r).dot(n);
            let (k_mantle, k_bending) = self.slab_resistances(boundary);
            if coupling.bending_convergence {
                let pair = balance
                    .bending_pair
                    .get(index)
                    .copied()
                    .unwrap_or(k_bending);
                mantle += k_mantle * towards * v;
                bending_power += pair * u * u + (k_bending - pair) * towards * v;
                if k_bending > 0.0 {
                    cells += 1;
                    capped += usize::from(pair < k_bending * (1.0 - 1e-9));
                    pair_sum += pair;
                    bending_sum += k_bending;
                }
            } else {
                let total = coupling.slab_resistance(slab_age);
                let share = if total > 0.0 {
                    coupling.mantle_resistance() / total
                } else {
                    1.0
                };
                mantle += k_mantle * towards * v * share;
                bending_power += k_mantle * towards * v * (1.0 - share);
            }
        }
        result.megathrust_capped = capped as f64 / cells.max(1) as f64;
        result.megathrust_pair = if bending_sum > 0.0 {
            pair_sum / bending_sum
        } else if coupling.bending_convergence {
            1.0
        } else {
            0.0
        };
        let total = bending_power + drag + mantle;
        result.bending_power_share = if total > 0.0 {
            bending_power / total
        } else {
            0.0
        };
    }
}

pub(super) fn outer(a: DVec3, b: DVec3) -> DMat3 {
    DMat3::from_cols(a * b.x, a * b.y, a * b.z)
}

/// Adds a 3×3 block at block position (`row`, `column`) of a dense row-major matrix.
fn add_block(matrix: &mut [f64], size: usize, row: usize, column: usize, block: DMat3) {
    for i in 0..3 {
        for j in 0..3 {
            matrix[(3 * row + i) * size + 3 * column + j] += block.col(j)[i];
        }
    }
}

/// Solves `A x = b` for a dense row-major matrix by Gaussian elimination with partial pivoting.
fn solve_linear_system(mut matrix: Vec<f64>, mut rhs: Vec<f64>, size: usize) -> Vec<f64> {
    for column in 0..size {
        let pivot = (column..size)
            .max_by(|&a, &b| {
                matrix[a * size + column]
                    .abs()
                    .total_cmp(&matrix[b * size + column].abs())
            })
            .expect("non-empty range");
        if pivot != column {
            for j in 0..size {
                matrix.swap(pivot * size + j, column * size + j);
            }
            rhs.swap(pivot, column);
        }
        let diagonal = matrix[column * size + column];
        if diagonal.abs() < f64::MIN_POSITIVE {
            continue;
        }
        for row in column + 1..size {
            let factor = matrix[row * size + column] / diagonal;
            if factor == 0.0 {
                continue;
            }
            for j in column..size {
                matrix[row * size + j] -= factor * matrix[column * size + j];
            }
            rhs[row] -= factor * rhs[column];
        }
    }
    let mut solution = vec![0.0; size];
    for row in (0..size).rev() {
        let mut sum = rhs[row];
        for j in row + 1..size {
            sum -= matrix[row * size + j] * solution[j];
        }
        let diagonal = matrix[row * size + row];
        solution[row] = if diagonal.abs() < f64::MIN_POSITIVE {
            0.0
        } else {
            sum / diagonal
        };
    }
    solution
}

#[cfg(test)]
mod tests {
    /// Today's mantle (1350 °C, fixed): these tests check the present-day mechanics, which
    /// the mantle coupling of #208 step 2 leaves unchanged there.
    fn reference_params() -> TectonicParams {
        let mut params = TectonicParams::default();
        params.thermal.start_temperature = 1350.0;
        params.thermal.evolve = false;
        params
    }

    use super::*;

    #[test]
    fn solves_linear_systems() {
        let matrix = vec![2.0, 1.0, 0.0, 1.0, 3.0, 1.0, 0.0, 1.0, 4.0];
        let expected = [1.0, -2.0, 3.0];
        let rhs = (0..3)
            .map(|i| (0..3).map(|j| matrix[i * 3 + j] * expected[j]).sum())
            .collect();
        let solution = solve_linear_system(matrix, rhs, 3);
        for (x, e) in solution.iter().zip(expected) {
            assert!((x - e).abs() < 1e-12);
        }
    }

    fn one_plate_simulation() -> Simulation {
        let mut simulation = Simulation::new(SphereMesh::icosphere(3), 2, reference_params(), 3);
        // Merge everything into plate 0.
        for cell in 0..simulation.mesh.len() as u32 {
            let owner = simulation.owners[cell as usize];
            if owner.plate == 1 {
                let crust = simulation.plates[1].crust[owner.local as usize].take();
                simulation.plates[0].crust[owner.local as usize] = crust;
                simulation.owners[cell as usize].plate = 0;
            }
        }
        simulation
    }

    #[test]
    fn a_free_plate_follows_the_mantle() {
        let mut simulation = one_plate_simulation();
        // The whole mantle rotates rigidly around the z axis.
        let omega = DVec3::Z * 1e-15;
        let mantle: Vec<DVec3> = (0..simulation.mesh.len() as u32)
            .map(|cell| omega.cross(simulation.mesh.vertex(cell)) * simulation.params.planet_radius)
            .collect();
        simulation.update_plate_velocities(&mantle);
        let result = simulation.plates[0].angular_velocity / SECONDS_PER_MYR;
        assert!(
            (result - omega).length() < 1e-3 * omega.length(),
            "{result:?}"
        );
    }

    /// Two plates; plate 0 subducts under plate 1 along the +x part of its boundary.
    fn one_sided_trench(params: TectonicParams) -> Simulation {
        let mut simulation = Simulation::new(SphereMesh::icosphere(4), 2, params, 5);
        for plate in &mut simulation.plates {
            plate.angular_velocity = DVec3::ZERO;
        }
        // Plate 0 subducts under plate 1.
        simulation.polarities.clear();
        simulation.seed_subduction((0, 1), 1, 600e3);
        // Old oceanic crust everywhere, except that plate 0 is continental on the -x side, so
        // that it only subducts along the +x part of its boundary. Pulls from all sides of a
        // plate would cancel out.
        for (index, plate) in simulation.plates.iter_mut().enumerate() {
            for (local, crust) in plate.crust.iter_mut().enumerate() {
                if let Some(crust) = crust {
                    let x = simulation.mesh.vertex(local as u32).x;
                    *crust = if index == 0 && x < 0.0 {
                        Crust {
                            carbon: CrustCarbon::NONE,
                            thickness: 35_000.0,
                            density: crate::isostasy::CONTINENTAL_DENSITY,
                            birth: -1000.0,
                            floor_birth: NO_SEA_FLOOR,
                            excess_melt: 0.0,
                            sediment: 0.0,
                            layers: Layers::uniform(1.0),
                            moho_temperature: f64::NAN,
                            metasediment: 0.0,
                            orogeny: NO_OROGENY,
                            orogenic: 0.0,
                            craton: 0.0,
                            rifted: 0.0,
                            reheated: NO_REHEATING,
                            cohort: Cohort::NONE,
                        }
                    } else {
                        new_oceanic_crust(-100.0)
                    };
                }
            }
        }
        simulation
    }

    /// Mean speed (rad/Myr) of plate 0 towards plate 1 at the trench cells.
    fn mean_trench_convergence(simulation: &Simulation) -> f64 {
        let boundaries = simulation.boundary_cells();
        let trenches: Vec<_> = boundaries
            .iter()
            .filter(|b| matches!(b.kind, BoundaryKind::Trench { .. }))
            .collect();
        assert!(!trenches.is_empty());
        trenches
            .iter()
            .map(|b| {
                let r = simulation.mesh.vertex(b.cell);
                (simulation.plates[0].angular_velocity - simulation.plates[1].angular_velocity)
                    .cross(r)
                    .dot(b.normal)
            })
            .sum::<f64>()
            / trenches.len() as f64
    }

    #[test]
    fn trench_suction_pulls_the_overriding_plate_towards_the_trench() {
        let mut params = reference_params();
        params.trench_suction = 0.0;
        let off = one_sided_trench(params.clone());
        let boundaries = off.boundary_cells();
        assert!(boundaries.iter().all(|b| off.trench_suction(b).is_none()));

        params.trench_suction = 0.25;
        let mut on = one_sided_trench(params.clone());
        let boundaries = on.boundary_cells();
        let mut trenches = 0;
        for boundary in &boundaries {
            let suction = on.trench_suction(boundary);
            let BoundaryKind::Trench { slab_age } = boundary.kind else {
                assert!(suction.is_none());
                continue;
            };
            trenches += 1;
            let suction = suction.expect("a pulling slab sucks");
            assert_eq!(suction.cells[0], boundary.neighbor);
            assert!(suction.cells.len() > 1);
            let mut total = 0.0;
            for (cell, d, force, k) in suction.per_cell(&on.mesh) {
                assert_eq!(on.owners[cell as usize].plate, boundary.other);
                // Towards the trench, i.e. against the normal from the subducting plate.
                assert!(d.dot(boundary.normal) < -0.8);
                assert!(k > 0.0);
                total += force;
            }
            let pull = on.boundary_force(boundary).length();
            let expected = 0.25
                * params.slab_pull
                * on.trench_slab_buoyancy(boundary, slab_age)
                * on.boundary_length_per_cell();
            assert!((total - expected).abs() <= 1e-9 * expected);
            assert!((total - 0.25 * pull).abs() <= 1e-9 * pull);
            assert!(
                (suction.resistance - 0.25 * on.slab_resistances(boundary).0).abs()
                    <= 1e-9 * suction.resistance
            );
        }
        assert!(trenches > 0);

        // The overriding plate moves towards the trench.
        let towards_trench = |simulation: &mut Simulation| {
            let mantle = vec![DVec3::ZERO; simulation.mesh.len()];
            simulation.update_plate_velocities(&mantle);
            let boundaries = simulation.boundary_cells();
            let trench: Vec<_> = boundaries
                .iter()
                .filter(|b| matches!(b.kind, BoundaryKind::Trench { .. }))
                .collect();
            trench
                .iter()
                .map(|b| {
                    let r = simulation.mesh.vertex(b.neighbor);
                    -simulation.plates[1].angular_velocity.cross(r).dot(b.normal)
                })
                .sum::<f64>()
                / trench.len() as f64
        };
        let mut off = off;
        let before = towards_trench(&mut off);
        let after = towards_trench(&mut on);
        assert!(after > before, "{before} {after}");
    }

    #[test]
    fn slab_resistance_limits_the_speed_towards_the_trench() {
        let mut params = reference_params();
        // Hardly any basal drag: only slab resistance limits the motion. With the whole slab
        // resistance against the mantle (step 2's law): with the bending on the convergence
        // (A), the free overriding plate would be pushed along and the two plates would move
        // together (see `bending_resists_the_convergence_on_both_plates`).
        params.basal_drag *= 1e-4;
        params.lithosphere.bending_convergence = false;
        params.lithosphere.bending_scale = 1.0;
        params.lithosphere.mantle_scale = 1.0;
        // Without trench suction (#273), which would add the overriding plate's rollback to
        // the convergence.
        params.trench_suction = 0.0;
        let sinking_speed = params.slab_sinking_speed;
        let mut simulation = one_sided_trench(params.clone());
        let mantle = vec![DVec3::ZERO; simulation.mesh.len()];
        simulation.update_plate_velocities(&mantle);
        // rad/Myr → cm/yr
        let speed = mean_trench_convergence(&simulation) * 637.1;
        assert!(
            (0.3 * sinking_speed..1.2 * sinking_speed).contains(&speed),
            "{speed}"
        );

        params.slab_sinking_speed = 1e6;
        let mut free = one_sided_trench(params);
        free.update_plate_velocities(&mantle);
        assert!(mean_trench_convergence(&free) * 637.1 > 10.0 * speed);
    }

    /// Mean convergence (cm/yr) of the material (rotation and deformation of the sheet) of
    /// plate 0 towards plate 1 at the trench cells.
    fn material_trench_convergence(simulation: &Simulation) -> f64 {
        let boundaries = simulation.boundary_cells();
        let trenches: Vec<_> = boundaries
            .iter()
            .filter(|b| matches!(b.kind, BoundaryKind::Trench { .. }))
            .collect();
        assert!(!trenches.is_empty());
        let material = |cell: u32| {
            let owner = simulation.owners[cell as usize];
            let plate = &simulation.plates[owner.plate as usize];
            plate.angular_velocity.cross(simulation.mesh.vertex(cell))
                + plate.rotation * plate.sheet.velocity[owner.local as usize]
        };
        trenches
            .iter()
            .map(|b| (material(b.cell) - material(b.neighbor)).dot(b.normal) * 637.1)
            .sum::<f64>()
            / trenches.len() as f64
    }

    #[test]
    fn trench_resistances_hold_a_weak_trench_zone() {
        // #297: under a weak drag, a weak subducting plate deforms towards its trench. With
        // the trench resistances only on the rotations, nothing but the drag and the sheet's
        // viscosity holds the deformation; with them on the deformation too, the material
        // converges a few times as fast as the rigid plate at most.
        let convergence = |implicit: bool| {
            let mut params = reference_params();
            params.basal_drag *= 0.03;
            params.sheet.strong_viscosity = 1e27;
            params.sheet.rigid_viscosity = 1e30;
            params.sheet.implicit_resistances = implicit;
            let mut simulation = one_sided_trench(params);
            let mantle = vec![DVec3::ZERO; simulation.mesh.len()];
            // The torque balance and the sheet are coupled through the last deformation
            // (lagged): the material's convergence must settle without flipping.
            let mut history = Vec::new();
            for _ in 0..30 {
                simulation.update_plate_velocities(&mantle);
                simulation.deform_plates(1.0);
                history.push(material_trench_convergence(&simulation));
            }
            let last = history[history.len() - 1];
            for &earlier in &history[history.len() - 6..] {
                assert!(
                    (earlier - last).abs() <= 0.05 * last.abs().max(0.1),
                    "not settled: {history:?}"
                );
            }
            (mean_trench_convergence(&simulation) * 637.1, last)
        };
        let (rigid_off, off) = convergence(false);
        let (rigid_on, on) = convergence(true);
        // (At the time of writing: off 184 cm/yr against 7.6 for the rigid plate, on 14.5
        // against 5.8.)
        assert!(on > 0.0 && on < 0.2 * off, "{on} vs {off}");
        assert!(on < 4.0 * rigid_on.abs().max(1.0), "{on} vs {rigid_on}");
        assert!(off > 2.0 * rigid_off.abs(), "{off} vs {rigid_off}");
    }

    /// Mean speeds (cm/yr) at the trench cells along their normals: plate 0 (subducting) and
    /// plate 1 (overriding).
    fn trench_speeds(simulation: &Simulation) -> (f64, f64) {
        let boundaries = simulation.boundary_cells();
        let trenches: Vec<_> = boundaries
            .iter()
            .filter(|b| matches!(b.kind, BoundaryKind::Trench { .. }))
            .collect();
        assert!(!trenches.is_empty());
        let speed = |plate: usize, b: &BoundaryCell| {
            let r = simulation.mesh.vertex(b.cell);
            simulation.plates[plate]
                .angular_velocity
                .cross(r)
                .dot(b.normal)
                * 637.1
        };
        let n = trenches.len() as f64;
        (
            trenches.iter().map(|b| speed(0, b)).sum::<f64>() / n,
            trenches.iter().map(|b| speed(1, b)).sum::<f64>() / n,
        )
    }

    #[test]
    fn bending_resists_the_convergence_on_both_plates() {
        // A: the bending is a force pair across the trench. It holds the subducting plate back
        // and pushes the overriding plate along with it: the convergence falls, the
        // overriding plate moves with the subducting one. On the mantle flow (A off) it holds
        // the subducting plate only.
        let mut on = reference_params();
        on.lithosphere.bending_share = 1.0;
        on.lithosphere.bending_scale = 3.0;
        // The whole pair (the megathrust's limit is tested in `megathrust_limits_the_pair`).
        on.lithosphere.megathrust = false;
        let mut off = on.clone();
        off.lithosphere.bending_convergence = false;
        let mut results = Vec::new();
        for params in [on, off] {
            let mut simulation = one_sided_trench(params);
            let mantle = vec![DVec3::ZERO; simulation.mesh.len()];
            simulation.update_plate_velocities(&mantle);
            results.push(trench_speeds(&simulation));
        }
        let ((p_on, q_on), (p_off, q_off)) = (results[0], results[1]);
        assert!(p_on > 0.0 && p_off > 0.0, "{results:?}");
        assert!(p_on - q_on < p_off - q_off, "{results:?}");
        assert!(q_on > q_off + 0.1 * (p_off - q_off).abs(), "{results:?}");
    }

    #[test]
    fn megathrust_pair_never_exceeds_the_cap() {
        let cap = 2e17;
        for bending in [0.0, 1e20, 1e24, 1e27] {
            for speed in [-1e-8, -1e-9, 0.0, 1e-12, 1e-9, 3e-9, 1e-8] {
                let pair = megathrust_pair(bending, cap, speed);
                assert!((0.0..=bending).contains(&pair), "{bending} {speed}");
                assert!(
                    pair * f64::abs(speed) <= cap * (1.0 + 1e-12),
                    "{bending} {speed}"
                );
                // The whole bending below the cap.
                if bending * f64::abs(speed) <= cap {
                    assert_eq!(pair, bending);
                }
            }
        }
    }

    #[test]
    fn megathrust_limits_the_pair() {
        // The bending's pair across the trench transmits at most the megathrust's strength:
        // a weak interface pushes the overriding plate less than the whole pair, an unlimited
        // one (a huge strength) is A as without the limit, and the rest of the bending holds
        // the subducting plate against the mantle.
        let mut whole = reference_params();
        whole.lithosphere.bending_share = 1.0;
        whole.lithosphere.bending_scale = 3.0;
        whole.lithosphere.megathrust = false;
        let mut huge = whole.clone();
        huge.lithosphere.megathrust = true;
        huge.lithosphere.megathrust_strength = 1e30;
        let mut weak = huge.clone();
        weak.lithosphere.megathrust_strength = 1e10;
        let mut off = whole.clone();
        off.lithosphere.bending_convergence = false;
        let mut speeds = Vec::new();
        let mut simulations = Vec::new();
        for params in [whole, huge, weak, off] {
            let mut simulation = one_sided_trench(params);
            let mantle = vec![DVec3::ZERO; simulation.mesh.len()];
            simulation.update_plate_velocities(&mantle);
            speeds.push(trench_speeds(&simulation));
            simulations.push(simulation);
        }
        let close = |a: f64, b: f64| (a - b).abs() <= 1e-9 * a.abs().max(b.abs()).max(1e-6);
        assert!(
            close(speeds[0].0, speeds[1].0) && close(speeds[0].1, speeds[1].1),
            "{speeds:?}"
        );
        // The weak interface: less push on the overriding plate, more convergence.
        let (p_weak, q_weak) = speeds[2];
        let (p_whole, q_whole) = speeds[0];
        assert!(q_weak < q_whole, "{speeds:?}");
        assert!(p_weak - q_weak > p_whole - q_whole, "{speeds:?}");
        // The force the pair transmits stays within the cap, at every trench cell, in the
        // deformation's couplings (exactly) and in the torque balance (to the tolerance).
        let simulation = &simulations[2];
        let balance = simulation.force_balance.as_ref().unwrap();
        let cap = 1e10 * simulation.boundary_length_per_cell();
        let mut capped = 0;
        for (index, boundary) in balance.boundaries.iter().enumerate() {
            let (_, bending) = simulation.slab_resistances(boundary);
            if bending <= 0.0 {
                continue;
            }
            let r = simulation.mesh.vertex(boundary.cell);
            let u = (simulation.plates[boundary.plate as usize].angular_velocity
                - simulation.plates[boundary.other as usize].angular_velocity)
                .cross(r)
                .dot(boundary.normal)
                * simulation.params.planet_radius
                / SECONDS_PER_MYR;
            let pair = balance.bending_pair[index];
            assert!((0.0..=bending).contains(&pair));
            assert!(pair * u.abs() <= cap * (1.0 + 1e-9), "{pair} {u} {cap}");
            capped += usize::from(pair < bending);
        }
        assert!(capped > 0);
        let diagnostics = simulation.lithosphere_diagnostics();
        assert!(diagnostics.megathrust_capped > 0.0 && diagnostics.megathrust_pair < 1.0);
        // Without the limit, no cell is capped.
        let whole = simulations[0].lithosphere_diagnostics();
        assert_eq!(whole.megathrust_capped, 0.0);
        assert_eq!(whole.megathrust_pair, 1.0);
        assert!(
            simulations[0]
                .force_balance
                .as_ref()
                .unwrap()
                .bending_pair
                .is_empty()
        );
        let _ = p_weak;
    }

    #[test]
    fn young_lithosphere_is_buoyant_and_old_lithosphere_pulls() {
        let simulation = one_sided_trench(reference_params());
        let params = &simulation.params;
        let (shallow, full) = (params.self_sustaining_slab_length, params.max_slab_length);
        let neutral = params.neutral_buoyancy_age;
        // The shallow slab: buoyant below the neutral age, pulling above it.
        assert!(simulation.slab_buoyancy(0.0, shallow) < 0.0);
        assert!(simulation.slab_buoyancy(0.5 * neutral, shallow) < 0.0);
        assert!(simulation.slab_buoyancy(neutral, shallow).abs() < 1e-12);
        assert!(simulation.slab_buoyancy(2.0 * neutral, shallow) > 0.0);
        // A full slab of the reference age pulls with the calibrated slab pull, and full slabs
        // of mature lithosphere pull nearly as without the crustal buoyancy (√(age/reference)).
        let reference = params.slab_pull_reference_age;
        assert!((simulation.slab_buoyancy(reference, full) - 1.0).abs() < 1e-12);
        for age in [40.0, 60.0, 80.0] {
            let plain = (age / reference).sqrt();
            let ratio = simulation.slab_buoyancy(age, full) / plain;
            assert!((0.93..1.0).contains(&ratio), "{age}: {ratio}");
        }
        // Its deep part is eclogite: a full slab pulls even when young.
        assert!(simulation.slab_buoyancy(5.0, full) > 0.0);
        // No slab, no force.
        assert_eq!(simulation.slab_buoyancy(5.0, 0.0), 0.0);
        let mut previous = f64::NEG_INFINITY;
        for age in [0.0, 5.0, 10.0, 20.0, 50.0, 100.0] {
            let buoyancy = simulation.slab_buoyancy(age, shallow);
            assert!(buoyancy > previous, "{age}");
            previous = buoyancy;
        }
    }

    /// [`one_sided_trench`] with plate 0's ocean of the given age and slab length, moving as
    /// the mantle below plate 0 drags it at `mantle_speed` cm/yr in the +x direction (the
    /// mantle below plate 1 rests), with the given parameters.
    fn dragged(
        age_and_slab: (f64, f64),
        mantle_speed: f64,
        set: impl Fn(&mut TectonicParams),
    ) -> Simulation {
        dragged_with(age_and_slab, mantle_speed, |_| {}, set)
    }

    /// [`dragged`], with the segments of the trench changed by `segment` first.
    fn dragged_with(
        (age, slab_length): (f64, f64),
        mantle_speed: f64,
        segment: impl Fn(&mut polarity::Segment),
        set: impl Fn(&mut TectonicParams),
    ) -> Simulation {
        let params = TectonicParams {
            initiation_resistance: 0.0,
            slab_pull: 0.0,
            ..reference_params()
        };
        let mut simulation = one_sided_trench(params);
        simulation.polarities.clear();
        simulation.seed_subduction((0, 1), 1, slab_length);
        for pair in simulation.polarities.pairs.values_mut() {
            pair.segments.iter_mut().for_each(&segment);
        }
        for crust in simulation.plates[0].crust.iter_mut().flatten() {
            if !crust.is_continental() {
                *crust = new_oceanic_crust(-age);
            }
        }
        let mantle: Vec<DVec3> = (0..simulation.mesh.len() as u32)
            .map(|cell| {
                let r = simulation.mesh.vertex(cell);
                if simulation.owners[cell as usize].plate == 0 {
                    (DVec3::X - r * r.x) * mantle_speed / 100.0 / (SECONDS_PER_MYR / 1e6)
                } else {
                    DVec3::ZERO
                }
            })
            .collect();
        // First without pull and resistance, so that the boundary is classified with the
        // plates moving.
        simulation.update_plate_velocities(&mantle);
        set(&mut simulation.params);
        simulation.update_plate_velocities(&mantle);
        simulation
    }

    /// Mean speed (cm/yr) of plate 0 towards plate 1 over plate 0's boundary cells on the +x
    /// side (its oceanic side).
    fn mean_approach(simulation: &Simulation) -> f64 {
        let boundaries = simulation.boundary_cells();
        let normals = simulation.smoothed_normals(&boundaries);
        let cells: Vec<f64> = boundaries
            .iter()
            .zip(&normals)
            .filter(|(b, _)| b.plate == 0 && simulation.mesh.vertex(b.cell).x > 0.0)
            .map(|(b, &normal)| {
                let r = simulation.mesh.vertex(b.cell);
                (simulation.plates[0].angular_velocity - simulation.plates[1].angular_velocity)
                    .cross(r)
                    .dot(normal)
                    * 637.1
            })
            .collect();
        assert!(!cells.is_empty());
        cells.iter().sum::<f64>() / cells.len() as f64
    }

    #[test]
    fn plates_without_a_slab_resist_starting_to_subduct() {
        let strength = reference_params().initiation_resistance;
        let resist = |params: &mut TectonicParams| params.initiation_resistance = strength;
        let free = |_: &mut TectonicParams| {};
        // Old lithosphere without a slab, pushed by a slow mantle flow: with the resistance it
        // converges much more slowly, and the plate it is pushed against is pushed along.
        let unresisted = dragged((100.0, 0.0), 3.0, free);
        let resisted = dragged((100.0, 0.0), 3.0, resist);
        let (fast, slow) = (mean_approach(&unresisted), mean_approach(&resisted));
        assert!(fast > 0.5, "{fast}");
        assert!(slow < 0.5 * fast, "{slow} {fast}");
        assert!(
            resisted.plates[1].angular_velocity.length()
                > 2.0 * unresisted.plates[1].angular_velocity.length()
        );
        // A much stronger push overcomes the strength: the contact yields, and the resisting
        // force stays at the strength, so that it matters little.
        let (fast, yielding) = (
            mean_approach(&dragged((100.0, 0.0), 60.0, free)),
            mean_approach(&dragged((100.0, 0.0), 60.0, resist)),
        );
        assert!(yielding > 0.8 * fast, "{yielding} {fast}");
        // A self-sustaining slab of old lithosphere does not resist.
        let (fast, mature) = (
            mean_approach(&dragged((100.0, 600e3), 3.0, free)),
            mean_approach(&dragged((100.0, 600e3), 3.0, resist)),
        );
        assert!((mature - fast).abs() < 1e-6 * fast, "{mature} {fast}");
        // Opening is not resisted (the boundary is irregular, so a few of its cells converge
        // even when the plate is dragged away, and those are).
        let (opening, same) = (
            mean_approach(&dragged((100.0, 0.0), -3.0, free)),
            mean_approach(&dragged((100.0, 0.0), -3.0, resist)),
        );
        assert!(opening < -0.5, "{opening}");
        assert!(same < 0.85 * opening, "{same} {opening}");
    }

    #[test]
    fn diffuse_zones_creep_below_their_strength_and_localise_when_they_yield() {
        let strength = reference_params().initiation_resistance;
        let resist = |params: &mut TectonicParams| params.initiation_resistance = strength;
        let diffuse = |segment: &mut polarity::Segment| segment.localised = false;
        let free = |_: &mut TectonicParams| {};
        let v_d = reference_params().diffuse_convergence;
        // Pushed below the strength, a localised thrust without a slab is locked, while a diffuse
        // zone creeps by distributed shortening, but no faster than it can creep.
        let unresisted = mean_approach(&dragged((100.0, 0.0), 3.0, free));
        let locked = mean_approach(&dragged((100.0, 0.0), 3.0, resist));
        let mut creeping = dragged_with((100.0, 0.0), 3.0, diffuse, resist);
        let creep = mean_approach(&creeping);
        // (The mean over the boundary includes cells moving obliquely, so the locked thrust's
        // mean is not zero.)
        assert!(creep > 1.5 * locked.max(0.0), "{creep} {locked}");
        assert!(
            creep < v_d && creep < 0.75 * unresisted,
            "{creep} {unresisted}"
        );
        // It keeps shortening without localising or growing a slab.
        for _ in 0..10 {
            let boundaries = creeping.boundary_cells();
            creeping.update_slab_lengths(1.0, &boundaries);
        }
        let boundaries = creeping.boundary_cells();
        assert!(
            boundaries
                .iter()
                .any(|boundary| boundary.kind == BoundaryKind::Diffuse)
        );
        assert!(
            !boundaries
                .iter()
                .any(|boundary| matches!(boundary.kind, BoundaryKind::Trench { .. }))
        );
        assert!(
            creeping
                .polarities
                .segments()
                .all(|segment| !segment.localised && segment.slab_length == 0.0)
        );
        assert!(
            creeping
                .polarities
                .segments()
                .any(|segment| segment.shortening > 0.0)
        );
        // Pushed hard, it reaches the strength, yields and localises: a trench whose slab grows.
        let mut yielding = dragged_with((100.0, 0.0), 60.0, diffuse, resist);
        assert!(mean_approach(&yielding) > v_d);
        let boundaries = yielding.boundary_cells();
        assert!(yielding.update_slab_lengths(1.0, &boundaries));
        assert!(
            yielding
                .polarities
                .segments()
                .any(|segment| segment.localised)
        );
        for _ in 0..3 {
            let boundaries = yielding.boundary_cells();
            yielding.update_slab_lengths(1.0, &boundaries);
        }
        assert!(
            yielding
                .polarities
                .segments()
                .any(|segment| segment.slab_length > 0.0 && segment.displacement > 0.0)
        );
    }

    #[test]
    fn event_slabs_feel_the_initiation_strength() {
        let strength = reference_params().initiation_resistance;
        let resist = |params: &mut TectonicParams| params.initiation_resistance = strength;
        let free = |_: &mut TectonicParams| {};
        let fresh = |segment: &mut polarity::Segment| segment.displacement = 0.0;
        // A 150 km slab seeded by an initiation event, whose thrust has not moved yet, is
        // resisted like a plate without a slab; once 150 km have been taken up on the thrust it
        // is not.
        let unresisted = mean_approach(&dragged_with((100.0, 150e3), 3.0, fresh, free));
        let event = mean_approach(&dragged_with((100.0, 150e3), 3.0, fresh, resist));
        let established = mean_approach(&dragged((100.0, 150e3), 3.0, resist));
        assert!(event < 0.5 * unresisted, "{event} {unresisted}");
        assert!(
            (established - unresisted).abs() < 1e-6 * unresisted,
            "{established} {unresisted}"
        );
    }

    #[test]
    fn a_short_slab_of_young_lithosphere_resists_being_pushed_down() {
        let pull = reference_params().slab_pull;
        // A 150 km slab of 2 Myr old lithosphere, with its crustal buoyancy and with none (neutral
        // at its own age, so that it neither pulls nor resists; the slab's viscous resistance is
        // the same in both).
        let buoyant = dragged((2.0, 150e3), 3.0, |params| params.slab_pull = pull);
        let neutral = dragged((2.0, 150e3), 3.0, |params| {
            params.slab_pull = pull;
            params.neutral_buoyancy_age = 2.0;
        });
        let (slow, fast) = (mean_approach(&buoyant), mean_approach(&neutral));
        assert!(slow < 0.8 * fast, "{slow} {fast}");
    }

    #[test]
    fn creeping_contacts_build_no_slab() {
        let mut simulation = one_sided_trench(reference_params());
        simulation.polarities.clear();
        simulation.seed_subduction((0, 1), 1, 0.0);
        // Plate 0 creeps towards plate 1 at 0.05 cm/yr, below the trench threshold.
        simulation.plates[0].angular_velocity = DVec3::Y * (0.05 / 637.1);
        for _ in 0..50 {
            let boundaries = simulation.boundary_cells();
            simulation.update_slab_lengths(1.0, &boundaries);
        }
        assert!(
            simulation
                .polarities
                .segments()
                .all(|segment| segment.slab_length == 0.0)
        );
    }

    /// 1 cm/yr as an angular speed (rad/Myr) on the default planet.
    const CM_PER_YEAR: f64 = 1.0 / 637.1;

    #[test]
    fn boundary_normals_follow_the_boundary_not_the_mesh() {
        // Pure strike-slip along the zig-zag equator of the icosphere.
        let mut simulation = hemispheres(0.0, 4);
        simulation.plates[0].angular_velocity = DVec3::Z * (5.0 * CM_PER_YEAR);
        simulation.plates[1].angular_velocity = DVec3::ZERO;
        let boundaries = simulation.boundary_cells();
        assert!(!boundaries.is_empty());
        let max = boundaries
            .iter()
            .map(|b| b.convergence.abs())
            .fold(0.0, f64::max);
        let mean =
            boundaries.iter().map(|b| b.convergence.abs()).sum::<f64>() / boundaries.len() as f64;
        // The raw normals (towards the neighbours) are up to ~30° off and more.
        assert!(mean < 0.1 * 5.0 * CM_PER_YEAR, "{mean}");
        assert!(max < 0.3 * 5.0 * CM_PER_YEAR, "{max}");
        assert!(boundaries.iter().all(|b| b.kind == BoundaryKind::Other));
    }

    /// The two hemispheres of [`hemispheres`] with plate 0 subducting under plate 1 (slab of
    /// `slab_length`) and plate 0 moving at 5 cm/yr at `angle` degrees from the strike of the
    /// boundary near +y, towards plate 1.
    fn oblique_contact(angle: f64, slab_length: f64) -> Simulation {
        let mut simulation = hemispheres(0.0, 4);
        simulation.seed_subduction((0, 1), 1, slab_length);
        let speed = 5.0 * CM_PER_YEAR;
        let (along, across) = (math::cos(angle.to_radians()), math::sin(angle.to_radians()));
        // Near +y, the rotation about z moves along the equator, the one about x across it.
        simulation.plates[1].angular_velocity = DVec3::ZERO;
        simulation.plates[0].angular_velocity = (DVec3::Z * along + DVec3::X * across) * speed;
        if simulation.segment_near(DVec3::Y).rate < 0.0 {
            simulation.plates[0].angular_velocity = (DVec3::Z * along - DVec3::X * across) * speed;
        }
        simulation
    }

    impl Simulation {
        /// The segment of plates 0 and 1 closest to the world position `r`, with its motion
        /// evaluated for the current plate velocities.
        fn segment_near(&mut self, r: DVec3) -> polarity::Segment {
            let boundaries = self.boundary_cells();
            self.update_segment_motion(&boundaries, false);
            let rotations = self.rotations();
            self.polarities
                .segment_at(0, 1, r, &rotations)
                .expect("a segment covers the position")
                .clone()
        }
    }

    #[test]
    fn contacts_close_to_strike_do_not_subduct() {
        for (angle, subducts) in [(12.0, false), (45.0, true)] {
            let mut simulation = oblique_contact(angle, 0.0);
            let segment = simulation.segment_near(DVec3::Y);
            let measured = math::atan(segment.rate / segment.strike_rate).to_degrees();
            assert!((measured - angle).abs() < 5.0, "{angle}: {measured}");
            assert_eq!(segment.subducting, subducts, "{angle}");
            for _ in 0..5 {
                let boundaries = simulation.boundary_cells();
                simulation.update_slab_lengths(1.0, &boundaries);
            }
            let segment = simulation.segment_near(DVec3::Y);
            // The slab grows with the normal convergence, ~3.5 cm/yr = 35 km/Myr at 45°.
            if subducts {
                assert!(segment.slab_length > 100e3, "{}", segment.slab_length);
            } else {
                assert_eq!(segment.slab_length, 0.0);
            }
            // Converging cells near +y are trenches only where the segment subducts.
            let trenches_near = simulation
                .boundary_cells()
                .iter()
                .filter(|b| b.segment == Some(segment.id))
                .filter(|b| matches!(b.kind, BoundaryKind::Trench { .. }))
                .count();
            assert_eq!(trenches_near > 0, subducts, "{angle}: {trenches_near}");
        }
    }

    #[test]
    fn strike_slip_slabs_decay_and_stop_being_trenches() {
        let mut simulation = oblique_contact(0.0, 600e3);
        let trenches = |simulation: &Simulation| {
            simulation
                .boundary_cells()
                .iter()
                .filter(|b| matches!(b.kind, BoundaryKind::Trench { .. }))
                .count()
        };
        assert!(trenches(&simulation) > 0);
        for _ in 0..60 {
            let boundaries = simulation.boundary_cells();
            simulation.update_slab_lengths(1.0, &boundaries);
        }
        assert!(
            simulation
                .polarities
                .segments()
                .all(|segment| segment.slab_length == 0.0)
        );
        assert_eq!(trenches(&simulation), 0);
    }

    #[test]
    fn strike_slip_slabs_decay_with_solved_velocities() {
        // The mantle drags plate 0 along the boundary; the slabs' pull (symmetric around the
        // whole boundary) does not make the contact converge.
        let mut simulation = oblique_contact(0.0, 600e3);
        let omega = DVec3::Z * 1e-15;
        let mantle: Vec<DVec3> = (0..simulation.mesh.len() as u32)
            .map(|cell| {
                if simulation.owners[cell as usize].plate == 0 {
                    omega.cross(simulation.mesh.vertex(cell)) * simulation.params.planet_radius
                } else {
                    DVec3::ZERO
                }
            })
            .collect();
        for _ in 0..60 {
            simulation.update_plate_velocities(&mantle);
            let boundaries = simulation.boundary_cells();
            simulation.update_slab_lengths(1.0, &boundaries);
        }
        assert!(
            simulation
                .polarities
                .segments()
                .all(|segment| segment.slab_length == 0.0)
        );
    }

    #[test]
    fn slab_pull_per_boundary_length_matches_the_parameter() {
        // A trench along the whole equator: the summed slab pull on plate 0 per unit of
        // boundary length is `slab_pull` × the slab's buoyancy, on two meshes. (With the length
        // of a mesh edge per cell instead of the boundary length per cell, it was ~10% more.)
        let pull_per_length = |subdivisions: u32| {
            let mut simulation = hemispheres(0.0, subdivisions);
            simulation.seed_subduction((0, 1), 1, 600e3);
            simulation.plates[0].angular_velocity = DVec3::ZERO;
            simulation.plates[1].angular_velocity = DVec3::ZERO;
            let boundaries = simulation.boundary_cells();
            let force: f64 = boundaries
                .iter()
                .filter(|b| b.plate == 0)
                .map(|b| simulation.boundary_force(b).length())
                .sum();
            let expected = simulation.params.slab_pull * simulation.slab_buoyancy(50.0, 600e3);
            // The equator is 2πR long.
            force / (2.0 * std::f64::consts::PI * simulation.params.planet_radius) / expected
        };
        for subdivisions in [4, 5] {
            let ratio = pull_per_length(subdivisions);
            assert!((ratio - 1.0).abs() < 0.06, "{subdivisions}: {ratio}");
        }
    }

    #[test]
    fn segments_rotating_about_a_pole_inside_them_do_not_subduct() {
        // Plate 0 rotates about the axis through +y: near +y, one half of the segment converges,
        // the other opens.
        let mut simulation = oblique_contact(45.0, 0.0);
        simulation.plates[0].angular_velocity = DVec3::Y * (5.0 * CM_PER_YEAR / 0.1);
        let segment = simulation.segment_near(DVec3::Y);
        assert!(
            !segment.subducting,
            "{} {}",
            segment.rate, segment.strike_rate
        );
    }

    #[test]
    fn slab_pull_moves_a_plate_towards_its_trench() {
        let mut simulation = one_sided_trench(reference_params());
        let mantle = vec![DVec3::ZERO; simulation.mesh.len()];
        simulation.update_plate_velocities(&mantle);

        // At the trench, plate 0 moves towards plate 1 relative to plate 1.
        let boundaries = simulation.boundary_cells();
        let trenches: Vec<_> = boundaries
            .iter()
            .filter(|b| matches!(b.kind, BoundaryKind::Trench { .. }))
            .collect();
        assert!(!trenches.is_empty());
        let mean_convergence: f64 = trenches
            .iter()
            .map(|b| {
                let r = simulation.mesh.vertex(b.cell);
                (simulation.plates[0].angular_velocity - simulation.plates[1].angular_velocity)
                    .cross(r)
                    .dot(b.normal)
            })
            .sum::<f64>()
            / trenches.len() as f64;
        assert!(mean_convergence > 0.0);
        // Earth-like speed: a few cm/yr (1 rad/Myr = 637 cm/yr).
        let speed_cm_per_year = simulation.plates[0].angular_velocity.length() * 637.1;
        assert!(
            (0.5..30.0).contains(&speed_cm_per_year),
            "{speed_cm_per_year}"
        );
    }

    #[test]
    fn collisions_stop_convergence() {
        let mut simulation = Simulation::new(SphereMesh::icosphere(4), 2, reference_params(), 5);
        // All crust continental: the boundary is a collision zone.
        for plate in &mut simulation.plates {
            for crust in plate.crust.iter_mut().flatten() {
                *crust = Crust {
                    carbon: CrustCarbon::NONE,
                    thickness: 35_000.0,
                    density: crate::isostasy::CONTINENTAL_DENSITY,
                    birth: -1000.0,
                    floor_birth: NO_SEA_FLOOR,
                    excess_melt: 0.0,
                    sediment: 0.0,
                    layers: Layers::uniform(1.0),
                    moho_temperature: f64::NAN,
                    metasediment: 0.0,
                    orogeny: NO_OROGENY,
                    orogenic: 0.0,
                    craton: 0.0,
                    rifted: 0.0,
                    reheated: NO_REHEATING,
                    cohort: Cohort::NONE,
                };
            }
        }
        // The mantle drives the plates into each other: it flows towards the boundary from both
        // sides, approximated by flowing towards plate 1's interior.
        let target = simulation.mesh.vertex(
            (0..simulation.mesh.len() as u32)
                .find(|&cell| simulation.owners[cell as usize].plate == 1)
                .unwrap(),
        );
        let mantle: Vec<DVec3> = (0..simulation.mesh.len() as u32)
            .map(|cell| {
                let r = simulation.mesh.vertex(cell);
                let towards = target - r * target.dot(r);
                towards.normalize_or_zero() * 3e-9
            })
            .collect();
        simulation.update_plate_velocities(&mantle);
        let boundaries = simulation.boundary_cells();
        let convergence: Vec<f64> = boundaries
            .iter()
            .filter(|b| b.kind == BoundaryKind::Collision)
            .map(|b| {
                let r = simulation.mesh.vertex(b.cell);
                (simulation.plates[b.plate as usize].angular_velocity
                    - simulation.plates[b.other as usize].angular_velocity)
                    .cross(r)
                    .dot(b.normal)
            })
            .collect();
        assert!(!convergence.is_empty());
        let mean = convergence.iter().sum::<f64>() / convergence.len() as f64;
        // Without resistance, the plates would converge at roughly the mantle speed
        // (3e-9 m/s ≈ 0.015 rad/Myr). Collision resistance reduces this to a small fraction.
        assert!(mean < 0.002, "{mean}");
    }

    /// Two oceanic hemispheres split at the equator, without subduction, at rest, with the given
    /// boundary coupling width; returns the simulation and the boundary cells of plate 0.
    fn hemispheres(width: f64, subdivisions: u32) -> Simulation {
        let params = TectonicParams {
            boundary_coupling_width: width,
            ..reference_params()
        };
        let mut simulation = Simulation::new(SphereMesh::icosphere(subdivisions), 1, params, 1);
        for crust in simulation.plates[0].crust.iter_mut().flatten() {
            *crust = new_oceanic_crust(-50.0);
        }
        simulation.split_plate(0, DVec3::Z).unwrap();
        simulation.polarities.clear();
        simulation
    }

    /// Solves the plate velocities with the mantle under plate 0 moving like the rotation
    /// `omega` (rad/s), and returns the mean strike-slip and opening speed (rad/Myr) of plate 1
    /// relative to plate 0 at the boundary.
    fn relative_boundary_motion(simulation: &mut Simulation, omega: DVec3) -> (f64, f64) {
        let mantle: Vec<DVec3> = (0..simulation.mesh.len() as u32)
            .map(|cell| {
                if simulation.owners[cell as usize].plate == 0 {
                    omega.cross(simulation.mesh.vertex(cell)) * simulation.params.planet_radius
                } else {
                    DVec3::ZERO
                }
            })
            .collect();
        simulation.update_plate_velocities(&mantle);
        let boundaries: Vec<BoundaryCell> = simulation
            .boundary_cells()
            .into_iter()
            .filter(|b| b.plate == 0)
            .collect();
        let normals = simulation.smoothed_normals(&boundaries);
        let (mut strike, mut opening) = (0.0, 0.0);
        for (b, n) in boundaries.iter().zip(&normals) {
            let r = simulation.mesh.vertex(b.cell);
            let relative = (simulation.plates[1].angular_velocity
                - simulation.plates[0].angular_velocity)
                .cross(r);
            strike += relative.dot(r.cross(*n)).abs();
            opening += relative.dot(*n).abs();
        }
        let count = boundaries.len() as f64;
        (strike / count, opening / count)
    }

    #[test]
    fn thickened_belts_resist_their_own_collision() {
        // The same collision with a plateau of 60 km crust on both sides: its excess potential
        // energy resists the convergence; with the reference thickness nothing changes.
        let closing = DVec3::X * 2e-16;
        let motion = |thickness: f64, factor: f64| {
            let mut simulation = continental_hemispheres(50.0);
            simulation.params.belt_gpe_resistance = factor;
            for plate in &mut simulation.plates {
                for crust in plate.crust.iter_mut().flatten() {
                    crust.thickness = thickness;
                }
            }
            relative_boundary_motion(&mut simulation, closing).1
        };
        let (free, resisted) = (motion(60e3, 0.0), motion(60e3, 1.0));
        assert!(resisted < 0.9 * free, "{resisted} vs {free}");
        let (free, reference) = (motion(35e3, 0.0), motion(35e3, 1.0));
        assert!(
            (reference / free - 1.0).abs() < 1e-6,
            "{reference} vs {free}"
        );
    }

    /// Two continental hemispheres split at the equator, at rest, with the given collision
    /// resistance.
    fn continental_hemispheres(collision_resistance: f64) -> Simulation {
        let params = TectonicParams {
            collision_resistance,
            ..reference_params()
        };
        let mut simulation = Simulation::new(SphereMesh::icosphere(4), 1, params, 1);
        for crust in simulation.plates[0].crust.iter_mut().flatten() {
            *crust = Crust {
                carbon: CrustCarbon::NONE,
                thickness: 35_000.0,
                density: crate::isostasy::CONTINENTAL_DENSITY,
                birth: -1000.0,
                floor_birth: NO_SEA_FLOOR,
                excess_melt: 0.0,
                sediment: 0.0,
                layers: Layers::uniform(1.0),
                moho_temperature: f64::NAN,
                metasediment: 0.0,
                orogeny: NO_OROGENY,
                orogenic: 0.0,
                craton: 0.0,
                rifted: 0.0,
                reheated: NO_REHEATING,
                cohort: Cohort::NONE,
            };
        }
        simulation.split_plate(0, DVec3::Z).unwrap();
        simulation.polarities.clear();
        simulation
    }

    #[test]
    fn collisions_resist_convergence_but_not_strike_slip() {
        // Strike-slip along a continental contact is resisted only by the boundary coupling.
        let strike_slip = DVec3::Z * 1e-15;
        let (free, _) = relative_boundary_motion(&mut continental_hemispheres(0.0), strike_slip);
        let (resisted, _) =
            relative_boundary_motion(&mut continental_hemispheres(1000.0), strike_slip);
        assert!(resisted > 0.9 * free, "{resisted} vs {free}");
        // Convergence across it is resisted.
        let closing = DVec3::X * 1e-15;
        let (_, free) = relative_boundary_motion(&mut continental_hemispheres(0.0), closing);
        let (_, resisted) = relative_boundary_motion(&mut continental_hemispheres(1000.0), closing);
        assert!(resisted < 0.8 * free, "{resisted} vs {free}");
    }

    #[test]
    fn boundary_coupling_resists_strike_slip_but_not_opening() {
        // Strike-slip: the mantle rotates plate 0 about the pole, along the boundary.
        let strike_slip = DVec3::Z * 1e-15;
        let (free, _) = relative_boundary_motion(&mut hemispheres(0.0, 4), strike_slip);
        let (coupled, _) = relative_boundary_motion(&mut hemispheres(2000e3, 4), strike_slip);
        assert!(coupled < 0.8 * free, "{coupled} vs {free}");
        // Opening: the mantle rotates plate 0 about an equatorial axis, which moves the boundary
        // apart on one side and together on the other.
        let opening = DVec3::X * 1e-15;
        let (_, free) = relative_boundary_motion(&mut hemispheres(0.0, 4), opening);
        let (_, coupled) = relative_boundary_motion(&mut hemispheres(2000e3, 4), opening);
        assert!((coupled / free - 1.0).abs() < 0.05, "{coupled} vs {free}");
    }

    #[test]
    fn boundary_coupling_is_resolution_independent() {
        let strike_slip = DVec3::Z * 1e-15;
        let ratio = |subdivisions| {
            let (free, _) =
                relative_boundary_motion(&mut hemispheres(0.0, subdivisions), strike_slip);
            let (coupled, _) =
                relative_boundary_motion(&mut hemispheres(1000e3, subdivisions), strike_slip);
            coupled / free
        };
        let (coarse, fine) = (ratio(4), ratio(5));
        assert!((coarse / fine - 1.0).abs() < 0.05, "{coarse} vs {fine}");
    }

    #[test]
    fn strong_boundary_coupling_locks_strike_slip() {
        let strike_slip = DVec3::Z * 1e-15;
        let mut free_simulation = hemispheres(0.0, 4);
        let (free, _) = relative_boundary_motion(&mut free_simulation, strike_slip);
        let mut simulation = hemispheres(1e9, 4);
        let (locked, _) = relative_boundary_motion(&mut simulation, strike_slip);
        assert!(locked < 0.02 * free, "{locked} vs {free}");
        // The driven plate drags the other one along (equal and opposite coupling torques).
        assert!(simulation.plates[1].angular_velocity.z > 0.0);
    }

    /// Two plates, all oceanic crust, plate 0 would subduct under plate 1.
    fn two_oceanic_plates(slab_length: f64) -> Simulation {
        let mut simulation = Simulation::new(SphereMesh::icosphere(4), 2, reference_params(), 5);
        simulation.polarities.clear();
        simulation.seed_subduction((0, 1), 1, slab_length);
        for plate in &mut simulation.plates {
            for crust in plate.crust.iter_mut().flatten() {
                *crust = new_oceanic_crust(-100.0);
            }
        }
        simulation
    }

    /// Makes the plates move apart (`direction` = 1) or together (`direction` = -1) by rotating
    /// them in opposite senses about an axis through the boundary.
    fn set_relative_motion(simulation: &mut Simulation, direction: f64) {
        let boundary: Vec<BoundaryCell> = simulation.boundary_cells();
        let b = boundary.iter().find(|b| b.plate == 0).unwrap();
        let r = simulation.mesh.vertex(b.cell);
        // ω = r × n moves points at r along n.
        let axis = r.cross(b.normal).normalize();
        simulation.plates[0].angular_velocity = -axis * 0.01 * direction;
        simulation.plates[1].angular_velocity = axis * 0.01 * direction;
    }

    #[test]
    fn diverging_boundaries_are_not_trenches_despite_a_polarity() {
        let mut simulation = two_oceanic_plates(600e3);
        set_relative_motion(&mut simulation, 1.0);
        let boundaries = simulation.boundary_cells();
        // Where the plates diverge there must be no trench.
        assert!(
            boundaries
                .iter()
                .filter(|b| b.convergence < -0.001)
                .all(|b| !matches!(b.kind, BoundaryKind::Trench { .. }))
        );
        set_relative_motion(&mut simulation, -1.0);
        assert!(
            simulation
                .boundary_cells()
                .iter()
                .any(|b| matches!(b.kind, BoundaryKind::Trench { .. }))
        );
    }

    #[test]
    fn slabs_grow_with_convergence_and_decay_without() {
        let mut simulation = two_oceanic_plates(0.0);
        set_relative_motion(&mut simulation, -1.0);
        let mut previous = 0.0;
        let update = |simulation: &mut Simulation, dt| {
            let boundaries = simulation.boundary_cells();
            simulation.update_slab_lengths(dt, &boundaries);
        };
        for _ in 0..5 {
            update(&mut simulation, 1.0);
            let length = simulation.polarities.max_slab(0, 1);
            assert!(length > previous);
            previous = length;
        }
        for _ in 0..200 {
            update(&mut simulation, 1.0);
        }
        assert_eq!(
            simulation.polarities.max_slab(0, 1),
            simulation.params.max_slab_length
        );
        // Subduction stops: the plates come to rest.
        for plate in &mut simulation.plates {
            plate.angular_velocity = DVec3::ZERO;
        }
        update(&mut simulation, 10.0);
        let decayed = simulation.polarities.max_slab(0, 1);
        assert!(decayed < 0.5 * simulation.params.max_slab_length);
        assert!(decayed > 0.0);
        // Eventually the slab breaks off completely.
        update(&mut simulation, 100.0);
        assert_eq!(simulation.polarities.max_slab(0, 1), 0.0);
    }
}
