//! Closure of trapped ocean basins (#14): a prototype for comparing triggers (options
//! experiment of 2026-12, see `notes/issue-14/options-2026-12.md`). Off by default
//! (`basin.mode=0`).
//!
//! **Trapped basins.** Connected oceanic-basement cells of one plate that are enclosed by the
//! plate (no other plate next to them) or marginal (at least half of their rim is the plate's own
//! non-oceanic crust), smaller than [`BasinParams::max_area`]. They are analysed with the loads
//! of the breakup analysis ([`super::breakup`]) every time it runs.
//!
//! **Triggers.**
//! - `mode=1` (rule): a trapped basin below the piece threshold
//!   ([`super::events::PlateEventParams::min_subducting_area`]), at least
//!   [`BasinParams::rule_age`] old on average and under far-field compression closes.
//! - `mode=2` (force): the basin's margin fails when the loads across it beat its strength. For
//!   six great circles through the basin's centre, the section between the plate's cells on one
//!   side outside the basin (A) and the rest (the basin and the other side, B) carries the torque
//!   of A's loads: the breakup loads (net torque of the plate removed) plus the push of the
//!   cooled lithosphere of the old basin at its margin (the ridge-push force of its age, acting
//!   on the rim towards the basin). Its strength is the breakup strength, closing costing
//!   [`super::breakup::BreakupParams::compression`] × `F · s`, with `s` the lithosphere's relative
//!   strength (inherited orogenic and rift weakness and plume heating included), lowered at the
//!   basin's margin by the thermal blanket of its sediment. The overload is the limit analysis
//!   of the breakup ([`super::breakup::limit_overload`]); the basin closes (below the piece
//!   threshold) or starts to subduct at its margin (above it) when it reaches
//!   [`BasinParams::overload`].
//! - `mode=3`: as 2, but basins below the piece threshold subduct as plates of their own (the
//!   threshold lowered to [`BasinParams::slab_min_area`] for their split).
//! - `mode=4`: the rule of mode 1, with the basin squeezed shut instead of refilled.
//! - `mode=5` (sediment load): a basin below the threshold closes (squeezed) with a hazard that
//!   grows with the square of its fill, [`BasinParams::load_time`] at a fill as thick as the
//!   depth of burial metamorphism.
//! - `mode=6` (subduction invasion): trapped basins below the threshold with margin cells within
//!   [`super::events::PlateEventParams::invasion_reach`] (rings within their plate) of a trench
//!   where their plate subducts close with the model's invasion hazard per length of old margin
//!   ([`super::events::PlateEventParams::invasion_hazard`]), squeezed (or refilled with
//!   [`BasinParams::refill`]). Larger basins are initiation candidates with the same hazard
//!   already (see `Simulation::initiation_candidates`). The hazard is per basin in mode 5 and per
//!   length of margin in mode 6.
//!
//! **Squeezing (modes 4–6).** As the closure below, but the basin's area is covered by the crust
//! of its surroundings (shared from the rim inwards, mass-conserving, marked as a suture): the
//! rims converge and the sea disappears. On the fixed grid the rim's crust is spread and thinned
//! over the area instead of the plate shrinking and the rim thickening.
//!
//! **Closure (modes 1 and 2).** A stand-in for a slab the grid cannot resolve: the basin's
//! crystalline crust is underthrust below its rim into the mantle (booked as subducted crust,
//! its altered-crust carbon going down with it as at trenches), its sediment and metasediment are
//! scraped off and stacked onto the rim as an accretionary wedge (booked as trench accretion),
//! and its area is filled with new oceanic crust: a plate interior cannot shrink on a fixed grid
//! without moving, and small basins on Earth close by trench rollback with back-arc spreading
//! behind it (Calabria and the Tyrrhenian, the Hellenic arc and the Aegean).

use glam::{DMat3, DVec3};
use rand::RngExt;

use super::boundaries::CrustAddition;
use super::breakup::{ITERATIONS, SectionEdge, dissipation, limit_overload};
use super::cover::CoverTerm;
use super::crust::new_oceanic_crust;
use super::dynamics::SECONDS_PER_MYR;
use super::dynamics::{BoundaryCell, BoundaryKind};
use super::events::SplitAnchor;
use super::ledger::Term;
use super::*;
use crate::isostasy::{SEDIMENT_ROCK_DENSITY, sediment_bulk_thickness};

/// Parameters of the closure of trapped basins (`--set basin.NAME=VALUE`).
#[derive(Clone, Debug)]
pub struct BasinParams {
    /// 0 off, 1 rule, 2 force trigger with closure, 3 force trigger with small slabs, 4 rule
    /// with squeezing, 5 sediment-load hazard with squeezing, 6 subduction invasion (see the
    /// module documentation).
    pub mode: u8,
    /// Mean age (Myr) from which the rule closes a basin.
    pub rule_age: f64,
    /// Largest trapped basin (fraction of the surface).
    pub max_area: f64,
    /// Factor on the breakup strength for the basin sections (sensitivity only).
    pub strength_factor: f64,
    /// Overload from which the force trigger fires.
    pub overload: f64,
    /// Factor on the push of the old basin's cooled lithosphere (0 turns it off).
    pub buoyancy: f64,
    /// Factor on the thinning of the strong layer of the lithosphere by the thermal blanket of
    /// a basin's fill (sediment and metasediment): the strong layer (above ~600–800 °C, ~50 km
    /// in old lithosphere, [`STRONG_LAYER`]) loses about the fill's thickness (its conductivity
    /// ~2 vs ~3 W/m/K raises the isotherms, and the fill itself carries little).
    pub sediment_weakening: f64,
    /// Smallest subducting piece for the slabs of mode 3 (fraction of the surface).
    pub slab_min_area: f64,
    /// Whether the force trigger also starts subduction at the margins of trapped basins at or
    /// above the piece threshold (modes 2 and 3; the rule never acts there).
    pub large: bool,
    /// Time (Myr) for which a basin must stay overloaded before the force trigger fires (the
    /// localisation time of the breakup, [`super::breakup::BreakupParams::time`]).
    pub time: f64,
    /// Mode 5: mean waiting time (Myr) until a trapped basin below the piece threshold whose
    /// fill (sediment and metasediment) is as thick as the depth of burial metamorphism
    /// ([`TectonicParams::metamorphic_depth`]) closes; the hazard grows with the square of the
    /// fill (its load and its thermal blanket both grow with it). Earth's trapped basins with
    /// 10–20 km of fill (South Caspian, Black Sea, Gulf of Mexico) are younger than ~200 Myr.
    pub load_time: f64,
    /// Modes 5 and 6: close small basins by refilling them with new oceanic crust (as modes 1
    /// and 2) instead of squeezing them.
    pub refill: bool,
}

impl Default for BasinParams {
    fn default() -> Self {
        Self {
            mode: 0,
            rule_age: 300.0,
            max_area: 0.05,
            strength_factor: 1.0,
            overload: 1.0,
            buoyancy: 1.0,
            sediment_weakening: 1.0,
            slab_min_area: 0.0,
            large: false,
            time: 5.0,
            load_time: 100.0,
            refill: false,
        }
    }
}

impl BasinParams {
    /// Sets the parameter `name` (without the `basin.` prefix).
    pub fn set(&mut self, name: &str, value: f64) -> anyhow::Result<()> {
        match name {
            "mode" => self.mode = value.clamp(0.0, 6.0) as u8,
            "load_time" => self.load_time = value.max(1e-9),
            "refill" => self.refill = value != 0.0,
            "rule_age" => self.rule_age = value,
            "max_area" => self.max_area = value,
            "strength_factor" => self.strength_factor = value.max(0.0),
            "overload" => self.overload = value,
            "buoyancy" => self.buoyancy = value.max(0.0),
            "sediment_weakening" => self.sediment_weakening = value.max(0.0),
            "slab_min_area" => self.slab_min_area = value.max(0.0),
            "large" => self.large = value != 0.0,
            "time" => self.time = value.max(0.0),
            _ => anyhow::bail!("unknown basin parameter {name}"),
        }
        Ok(())
    }
}

/// The loads of the breakup analysis kept for the basins (per world cell): load (N), drag
/// coefficient, relative strength in shear and in opening.
pub(super) struct BasinForces {
    pub(super) load: Vec<DVec3>,
    pub(super) drag: Vec<f64>,
    pub(super) shear: Vec<f64>,
    pub(super) tension: Vec<f64>,
}

/// Totals of the basin closure so far.
#[derive(Clone, Debug, Default)]
pub struct BasinStatistics {
    /// Analyses, trapped basins analysed in them (summed), of them below the piece threshold.
    pub analyses: u64,
    pub regions: u64,
    pub small_regions: u64,
    /// Trapped basins at the last analysis, their cells, and their cells at least 300 Myr old.
    pub last_regions: usize,
    pub last_cells: usize,
    pub last_old_cells: usize,
    /// Analysed basins by overload: < 0.1, < 0.25, < 0.5, < 1, ≥ 1.
    pub overloads: [u64; 5],
    /// Largest overload seen.
    pub max_overload: f64,
    /// Firings of the trigger, and the sums of their overload, of their "margin-only" ratio
    /// (work over the dissipation at the margin alone), of the buoyancy's share of the work,
    /// and of the basins' mean age.
    pub fired: u64,
    pub fired_overload: f64,
    pub fired_margin_ratio: f64,
    pub fired_buoyancy_share: f64,
    pub fired_age: f64,
    /// Basins closed, their cells, crust (kg/m² summed over cells) underthrust and sediment
    /// stacked onto their rims.
    pub closures: u64,
    pub closed_cells: u64,
    /// Closures that touched a cell closed before (the same place closing again), and the
    /// closures per world cell so far.
    pub repeat_closures: u64,
    pub closed_at: Vec<u32>,
    pub crust_underthrust: f64,
    pub sediment_stacked: f64,
    /// Subduction started at the margin of basins above the threshold (and failed splits), and
    /// small basins split off as slabs (mode 3; and failed).
    pub initiations: u64,
    pub failed_initiations: u64,
    pub slabs: u64,
    pub failed_slabs: u64,
    /// Closures by squeezing, and cells of them that no neighbour could fill (refilled with
    /// oceanic crust instead).
    pub squeezed: u64,
    pub unfilled_cells: u64,
    /// Sum of the fill (m, bulk sediment and metasediment) of the basins that fired.
    pub fired_fill: f64,
    /// Mode 6: trapped basins seen per step (summed) within reach of a trench and not, and their
    /// cells at least 300 Myr old.
    pub near: u64,
    pub far: u64,
    pub old_near: u64,
    pub old_far: u64,
    /// Wall time (s).
    pub seconds: f64,
}

/// A trapped basin.
struct Region {
    plate: u32,
    cells: Vec<u32>,
    enclosed: bool,
    land: f64,
    mean_age: f64,
    max_age: f64,
    mean_bulk: f64,
}

/// The analysis of a basin: the best section's overload and how it fails, the work of the
/// plate's loads and of the basin's push, the dissipation of the whole section and at the
/// basin's margin, and the largest closing work of the plate's loads.
#[derive(Clone, Copy, Debug, Default)]
struct Analysis {
    overload: f64,
    opening: f64,
    work_loads: f64,
    work_buoyancy: f64,
    dissipation: f64,
    margin_dissipation: f64,
    compression: f64,
}

/// Push (N/m) of oceanic lithosphere of age `age` (Myr) towards younger or lighter
/// lithosphere: the ridge-push force of half-space cooling, `g ρ_m α ΔT κ t (1 + 2 ρ_m α ΔT /
/// (π (ρ_m − ρ_w)))` (Turcotte & Schubert 2014, eq. 6-405), saturating at 80 Myr like the plate
/// model's subsidence (≈ 3.3 × 10¹² N/m).
pub(super) fn basin_push(age: f64) -> f64 {
    let (g, rho_m, rho_w, alpha, delta_t, kappa) = (9.81, 3300.0, 1030.0, 3e-5, 1300.0, 1e-6);
    let t = age.clamp(0.0, 80.0) * SECONDS_PER_MYR;
    g * rho_m
        * alpha
        * delta_t
        * kappa
        * t
        * (1.0 + 2.0 * rho_m * alpha * delta_t / (std::f64::consts::PI * (rho_m - rho_w)))
}

/// Thickness (m) of the strong layer of old lithosphere (above ~600–800 °C).
const STRONG_LAYER: f64 = 50e3;

/// Directions of the sections searched through a basin (over 180°).
const DIRECTIONS: usize = 6;

impl Simulation {
    /// The trapped basins (see the module documentation).
    fn trapped_regions(&self) -> Vec<Region> {
        let n = self.mesh.len();
        let crusts: Vec<Crust> = (0..n as u32).map(|c| self.surface_crust(c)).collect();
        // Sea floor only: basins filled to land are not refilled with ocean.
        let ocean = self.ocean_mask();
        let floor = |c: u32| crusts[c as usize].is_oceanic() && ocean[c as usize];
        let max_cells = self.params.basins.max_area * n as f64;
        let mut visited = vec![false; n];
        let mut regions = Vec::new();
        for start in 0..n as u32 {
            if visited[start as usize] || !floor(start) {
                continue;
            }
            let plate = self.owners[start as usize].plate;
            visited[start as usize] = true;
            let mut cells = vec![start];
            let mut next = 0;
            let (mut enclosed, mut rim, mut land) = (true, 0usize, 0usize);
            while next < cells.len() {
                let cell = cells[next];
                next += 1;
                for &m in self.mesh.neighbors(cell) {
                    let other = self.owners[m as usize].plate;
                    if other != plate {
                        enclosed = false;
                        rim += 1;
                    } else if floor(m) {
                        if !visited[m as usize] {
                            visited[m as usize] = true;
                            cells.push(m);
                        }
                    } else {
                        rim += 1;
                        land += 1;
                    }
                }
            }
            let land = land as f64 / rim.max(1) as f64;
            if (cells.len() as f64) >= max_cells || !(enclosed || land >= 0.5) || rim == 0 {
                continue;
            }
            let ages: Vec<f64> = cells
                .iter()
                .map(|&c| crusts[c as usize].age(self.time))
                .collect();
            let count = cells.len() as f64;
            regions.push(Region {
                plate,
                enclosed,
                land,
                mean_age: ages.iter().sum::<f64>() / count,
                max_age: ages.iter().copied().fold(f64::MIN, f64::max),
                mean_bulk: cells
                    .iter()
                    .map(|&c| sediment_bulk_thickness(crusts[c as usize].sediment))
                    .sum::<f64>()
                    / count,
                cells,
            });
        }
        regions
    }

    /// Analyses the trapped basins with the loads of this step's breakup analysis and closes
    /// those the trigger of [`BasinParams::mode`] selects (plates from `first_new_plate` on were
    /// born in this step and are left alone).
    pub(super) fn close_trapped_basins(&mut self, forces: &BasinForces, first_new_plate: u32) {
        let start = web_time::Instant::now();
        let params = self.params.basins.clone();
        if !(1..=4).contains(&params.mode) {
            return;
        }
        let n = self.mesh.len();
        let threshold = self.params.events.min_subducting_area * n as f64;
        let regions = self.trapped_regions();
        let mut statistics = std::mem::take(&mut self.basin_statistics);
        statistics.analyses += 1;
        statistics.last_regions = regions.len();
        statistics.last_cells = regions.iter().map(|r| r.cells.len()).sum();
        statistics.last_old_cells = regions
            .iter()
            .flat_map(|r| r.cells.iter())
            .filter(|&&c| self.surface_crust(c).age(self.time) >= 300.0)
            .count();

        // Per plate with trapped basins: its cells, their index, and its loads with their net
        // torque removed (a drag-weighted rotation, as in the breakup analysis).
        let mut plates: Vec<u32> = regions.iter().map(|r| r.plate).collect();
        plates.sort_unstable();
        plates.dedup();
        let mut index = vec![u32::MAX; n];
        let mut loads = vec![DVec3::ZERO; n];
        let mut plate_cells: Vec<Vec<u32>> = vec![Vec::new(); self.plates.len()];
        for cell in 0..n as u32 {
            plate_cells[self.owners[cell as usize].plate as usize].push(cell);
        }
        for &plate in &plates {
            let cells = &plate_cells[plate as usize];
            let (mut matrix, mut net) = (DMat3::ZERO, DVec3::ZERO);
            for (i, &cell) in cells.iter().enumerate() {
                index[cell as usize] = i as u32;
                let r = self.mesh.vertex(cell);
                matrix += (DMat3::IDENTITY - dynamics::outer(r, r)) * forces.drag[cell as usize];
                net += r.cross(forces.load[cell as usize]);
            }
            let rotation = if matrix.determinant().abs() > 0.0 {
                matrix.inverse() * net
            } else {
                DVec3::ZERO
            };
            for &cell in cells {
                let r = self.mesh.vertex(cell);
                loads[cell as usize] =
                    forces.load[cell as usize] - rotation.cross(r) * forces.drag[cell as usize];
            }
        }

        let mut done = vec![false; self.plates.len()];
        // Time since the last analysis, and the overload timers of this one.
        let interval = if self.last_basin_analysis.is_nan() {
            self.params.breakup.interval
        } else {
            self.time - self.last_basin_analysis
        };
        self.last_basin_analysis = self.time;
        let mut timers: Vec<((u32, u32), f64)> = Vec::new();
        // Firings: (region, analysis).
        let mut fired: Vec<(usize, Analysis)> = Vec::new();
        for (k, region) in regions.iter().enumerate() {
            let small = (region.cells.len() as f64) < threshold;
            statistics.regions += 1;
            statistics.small_regions += u64::from(small);
            let analysis = self.analyse_basin(
                region,
                &plate_cells[region.plate as usize],
                &index,
                &loads,
                forces,
            );
            let bin = [0.1, 0.25, 0.5, 1.0]
                .iter()
                .filter(|&&limit| analysis.overload >= limit)
                .count();
            statistics.overloads[bin] += 1;
            statistics.max_overload = statistics.max_overload.max(analysis.overload);
            tracing::debug!(
                target: "basins",
                time = self.time,
                plate = region.plate,
                cells = region.cells.len(),
                enclosed = region.enclosed,
                land = region.land,
                age = region.mean_age,
                max_age = region.max_age,
                bulk = region.mean_bulk,
                overload = analysis.overload,
                opening = analysis.opening,
                work_loads = analysis.work_loads,
                work_buoyancy = analysis.work_buoyancy,
                dissipation = analysis.dissipation,
                margin_dissipation = analysis.margin_dissipation,
                compression = analysis.compression,
                "basin"
            );
            let fire = match params.mode {
                1 | 4 => small && region.mean_age >= params.rule_age && analysis.compression > 0.0,
                _ if !small && !params.large => false,
                _ if analysis.overload >= params.overload => {
                    // The yielding margin localises over `time` (keyed by the basin's oldest
                    // sample, which moves with it); it heals at once when not overloaded.
                    let oldest = region
                        .cells
                        .iter()
                        .copied()
                        .max_by(|&a, &b| {
                            self.surface_crust(a)
                                .age(self.time)
                                .total_cmp(&self.surface_crust(b).age(self.time))
                                .then(b.cmp(&a))
                        })
                        .expect("regions are not empty");
                    let owner = self.owners[oldest as usize];
                    let key = (self.plates[owner.plate as usize].id, owner.local);
                    let timer = self.basin_timers.get(&key).copied().unwrap_or(0.0) + interval;
                    timers.push((key, timer));
                    timer >= params.time - 1e-9
                }
                _ => false,
            };
            if fire && region.plate < first_new_plate {
                fired.push((k, analysis));
            }
        }
        self.basin_timers = timers.into_iter().collect();
        for (k, analysis) in fired {
            let region = &regions[k];
            if done[region.plate as usize] {
                continue;
            }
            let small = (region.cells.len() as f64) < threshold;
            statistics.fired += 1;
            statistics.fired_overload += analysis.overload;
            let work = analysis.work_loads + analysis.work_buoyancy;
            statistics.fired_margin_ratio += work / analysis.margin_dissipation.max(1e-300);
            statistics.fired_buoyancy_share += analysis.work_buoyancy / work.max(1e-300);
            statistics.fired_age += region.mean_age;
            let action = if small && params.mode != 3 {
                if region
                    .cells
                    .iter()
                    .any(|&c| statistics.closed_at.get(c as usize).is_some_and(|&k| k > 0))
                {
                    statistics.repeat_closures += 1;
                }
                if statistics.closed_at.len() != n {
                    statistics.closed_at = vec![0; n];
                }
                for &c in &region.cells {
                    statistics.closed_at[c as usize] += 1;
                }
                let squeeze = params.mode == 4;
                let (crust, sediment, unfilled) = self.close_basin(&region.cells, squeeze);
                statistics.squeezed += u64::from(squeeze);
                statistics.unfilled_cells += unfilled as u64;
                statistics.closures += 1;
                statistics.closed_cells += region.cells.len() as u64;
                statistics.crust_underthrust += crust;
                statistics.sediment_stacked += sediment;
                "closed"
            } else {
                // Subduction starts at the oldest margin cell next to continental crust.
                let margin = region
                    .cells
                    .iter()
                    .copied()
                    .filter(|&c| {
                        self.mesh.neighbors(c).iter().any(|&m| {
                            self.owners[m as usize].plate == region.plate
                                && self.surface_crust(m).is_continental_origin()
                        })
                    })
                    .max_by(|&a, &b| {
                        self.surface_crust(a)
                            .age(self.time)
                            .total_cmp(&self.surface_crust(b).age(self.time))
                            .then(b.cmp(&a))
                    });
                let saved = self.params.events.min_subducting_area;
                if small {
                    self.params.events.min_subducting_area = params.slab_min_area;
                }
                let split = margin.is_some_and(|cell| {
                    self.start_margin_subduction(cell, SplitAnchor::Margin { cell })
                });
                self.params.events.min_subducting_area = saved;
                match (small, split) {
                    (true, true) => statistics.slabs += 1,
                    (true, false) => statistics.failed_slabs += 1,
                    (false, true) => statistics.initiations += 1,
                    (false, false) => statistics.failed_initiations += 1,
                }
                if split {
                    done[region.plate as usize] = true;
                }
                if split { "subducting" } else { "failed" }
            };
            tracing::debug!(
                target: "basins",
                time = self.time,
                plate = region.plate,
                cells = region.cells.len(),
                enclosed = region.enclosed,
                age = region.mean_age,
                max_age = region.max_age,
                bulk = region.mean_bulk,
                overload = analysis.overload,
                work_loads = analysis.work_loads,
                work_buoyancy = analysis.work_buoyancy,
                dissipation = analysis.dissipation,
                margin_dissipation = analysis.margin_dissipation,
                compression = analysis.compression,
                action,
                "basin fired"
            );
        }
        statistics.seconds += start.elapsed().as_secs_f64();
        self.basin_statistics = statistics;
    }

    /// The force analysis of a basin (see the module documentation). `cells` are its plate's
    /// cells, `index` their positions, `loads` the plate's loads per world cell.
    fn analyse_basin(
        &self,
        region: &Region,
        cells: &[u32],
        index: &[u32],
        loads: &[DVec3],
        forces: &BasinForces,
    ) -> Analysis {
        let params = &self.params.basins;
        let geometry = &self.sheet_geometry;
        let radius = self.params.planet_radius;
        let force = self.section_force() * params.strength_factor;
        let compression = self.params.breakup.compression;
        let mut in_region = vec![false; cells.len()];
        for &c in &region.cells {
            in_region[index[c as usize] as usize] = true;
        }
        // Strength at the basin's cells, lowered by the thermal blanket of their sediment.
        let blanket = |c: usize| {
            if in_region[index[c] as usize] {
                let crust = self.surface_crust(c as u32);
                let fill = sediment_bulk_thickness(crust.sediment) + crust.metasediment_thickness();
                (1.0 - params.sediment_weakening * fill / STRONG_LAYER).max(0.0)
            } else {
                1.0
            }
        };
        let centre = region
            .cells
            .iter()
            .map(|&c| self.mesh.vertex(c))
            .sum::<DVec3>()
            .normalize_or_zero();
        let reference = if centre.x.abs() < 0.9 {
            DVec3::X
        } else {
            DVec3::Y
        };
        let e1 = (reference - centre * reference.dot(centre)).normalize();
        let e2 = centre.cross(e1);
        let mut best = Analysis {
            compression: f64::NEG_INFINITY,
            ..Analysis::default()
        };
        let mut best_overload = -1.0;
        for k in 0..DIRECTIONS {
            let (sin, cos) =
                crate::math::sin_cos(std::f64::consts::PI * k as f64 / DIRECTIONS as f64);
            let normal = e1 * cos + e2 * sin;
            let side: Vec<bool> = cells
                .iter()
                .enumerate()
                .map(|(i, &c)| !in_region[i] && self.mesh.vertex(c).dot(normal) > 0.0)
                .collect();
            let (mut torque_loads, mut torque_buoyancy) = (DVec3::ZERO, DVec3::ZERO);
            let mut edges: Vec<SectionEdge> = Vec::new();
            let mut margin: Vec<SectionEdge> = Vec::new();
            for (i, &cell) in cells.iter().enumerate() {
                if !side[i] {
                    continue;
                }
                let r = self.mesh.vertex(cell);
                torque_loads += r.cross(loads[cell as usize]);
                for slot in geometry.edges(cell) {
                    let m = geometry.neighbor[slot];
                    let j = index[m as usize];
                    if j == u32::MAX
                        || self.owners[m as usize].plate != self.owners[cell as usize].plate
                        || side[j as usize]
                    {
                        continue;
                    }
                    let (c, mm) = (cell as usize, m as usize);
                    let other = self.mesh.vertex(m);
                    let halves = SectionEdge::halves(
                        r,
                        other,
                        geometry.face[slot],
                        0.5 * (forces.shear[c] * blanket(c) + forces.shear[mm] * blanket(mm)),
                        0.5 * (forces.tension[c] * blanket(c) + forces.tension[mm] * blanket(mm)),
                        compression,
                    );
                    edges.extend(halves);
                    if in_region[j as usize] {
                        margin.extend(halves);
                        // The basin's cooled lithosphere is pushed on by the rim, in proportion to
                        // the part of its depression that its fill leaves open.
                        let age = self.surface_crust(m).age(self.time);
                        let open = (-self.surface_elevation(m) / -super::crust::oceanic_depth(age))
                            .clamp(0.0, 1.0);
                        let towards = (other - r * other.dot(r)).normalize_or_zero();
                        let push =
                            params.buoyancy * basin_push(age) * open * geometry.face[slot] * radius;
                        torque_buoyancy += r.cross(towards * push);
                    }
                }
            }
            // The closing motion of A towards the basin at its centre.
            let closing = normal.cross(centre);
            best.compression = best.compression.max(closing.dot(torque_loads));
            if edges.is_empty() {
                continue;
            }
            let mut omega = DVec3::ZERO;
            let (overload, opening) = limit_overload(
                torque_loads + torque_buoyancy,
                &edges,
                force,
                &mut omega,
                ITERATIONS,
            );
            if overload > best_overload {
                best_overload = overload;
                best = Analysis {
                    overload,
                    opening,
                    work_loads: omega.dot(torque_loads),
                    work_buoyancy: omega.dot(torque_buoyancy),
                    dissipation: dissipation(&edges, force, omega),
                    margin_dissipation: dissipation(&margin, force, omega),
                    compression: best.compression,
                };
            }
        }
        best
    }

    /// Closes the basin of `cells` (one plate; see the module documentation): refilled with new
    /// oceanic crust, or with `squeeze` filled by the crust of its surroundings. Returns the
    /// crust underthrust and the sediment stacked onto the rim (kg/m² summed over samples) and
    /// the samples that no neighbour could fill when squeezing (refilled instead).
    pub(super) fn close_basin(&mut self, cells: &[u32], squeeze: bool) -> (f64, f64, usize) {
        let n = self.mesh.len();
        let Some(&first) = cells.first() else {
            return (0.0, 0.0, 0);
        };
        let plate = self.owners[first as usize].plate;
        let mut in_region = vec![false; n];
        for &c in cells {
            in_region[c as usize] = true;
        }
        let mut rim: Vec<u32> = cells
            .iter()
            .flat_map(|&c| self.mesh.neighbors(c).iter().copied())
            .filter(|&m| !in_region[m as usize] && self.owners[m as usize].plate == plate)
            .collect();
        rim.sort_unstable();
        rim.dedup();
        if rim.is_empty() {
            return (0.0, 0.0, 0);
        }
        let mut locals: Vec<u32> = cells
            .iter()
            .map(|&c| self.owners[c as usize].local)
            .collect();
        locals.sort_unstable();
        locals.dedup();
        let (time, marble) = (self.time, self.params.marble);
        let (mut underthrust, mut wedge, mut wedge_marble, mut consumed) = (0.0, 0.0, 0.0, 0usize);
        let mut emptied: Vec<u32> = Vec::new();
        for local in locals {
            let Some(crust) = self.plates[plate as usize].crust[local as usize] else {
                continue;
            };
            if !crust.is_oceanic() {
                continue;
            }
            consumed += 1;
            // The basement goes down with its altered-crust carbon, as at trenches; its
            // metasediment (burial metamorphism of the fill) is scraped off with the sediment and
            // keeps the marble.
            let meta = crust.metasediment_mass();
            let basement = crust.thickness * crust.density - meta;
            self.ledger.record(Term::SubductedOceanic, -basement);
            let trench = &mut self.trench_sediment;
            trench.altered_subducted += crust.altered_carbon();
            trench.metasediment_accreted += meta;
            underthrust += basement;
            let sediment_mass = crust.sediment * SEDIMENT_ROCK_DENSITY;
            // Booked like trench accretion: removed as subducted sediment, added as accretion.
            self.ledger
                .record(Term::SubductedSediment, -sediment_mass - meta);
            self.cover_budget
                .record_removal(CoverTerm::Accreted, &crust, 0.0, crust.sediment);
            let carbonate = crust.cohort.carbonate * sediment_mass;
            trench.carbonate_accreted += carbonate;
            trench.accreted += sediment_mass;
            if marble {
                let formed = carbonate / crate::carbonate::CARBONATE_MOLAR_MASS;
                trench.marble_accretion += formed;
                wedge_marble += formed + crust.marble_carbon();
            } else {
                trench.marble_subducted += crust.marble_carbon();
            }
            wedge += sediment_mass + meta;
            if squeeze {
                self.plates[plate as usize].crust[local as usize] = None;
                emptied.push(local);
            } else {
                // Back-arc crust fills the area.
                let new = new_oceanic_crust(time);
                self.ledger.record(Term::NewSeaFloor, new.mass());
                self.plates[plate as usize].crust[local as usize] = Some(new);
            }
        }
        let unfilled = if squeeze {
            self.squeeze_shut(plate, emptied)
        } else {
            0
        };
        // The wedge and the arc go onto the rim, and when squeezed also onto the closed area
        // (the fold-and-thrust belt over the suture).
        let targets: Vec<u32> = if squeeze && unfilled == 0 {
            rim.iter().chain(cells.iter()).copied().collect()
        } else {
            rim.clone()
        };
        let share = 1.0 / targets.len() as f64;
        let mut additions: Vec<CrustAddition> = Vec::new();
        if wedge > 0.0 {
            let carbon = CrustCarbon {
                marble: wedge_marble / wedge,
                ..CrustCarbon::NONE
            };
            additions.extend(
                targets
                    .iter()
                    .map(|&cell| CrustAddition::accretion(cell, plate, wedge * share, carbon)),
            );
        }
        // Arc crust of the sub-grid slab on the rim, as for every subducted sample at trenches.
        let arc = self.params.arc_crust_per_subduction * consumed as f64 * share;
        if arc > 0.0 {
            additions.extend(
                targets
                    .iter()
                    .map(|&cell| CrustAddition::arc(cell, plate, arc, 1.0)),
            );
        }
        if !additions.is_empty() {
            self.apply_additions(&additions);
        }
        (underthrust, wedge, unfilled)
    }

    /// Fills the emptied samples `emptied` (local vertices of `plate`) of a closed basin with the
    /// crust of their surroundings, from the rim inwards: each takes a share of its neighbours
    /// that hold crust (see [`super::boundaries::neighbour_share`]), mass-conserving, and is marked
    /// as an orogen (a suture). The rims converge and close the basin; on the fixed grid its
    /// area is covered by their crust spread over it (thinned instead of thickened). Samples that
    /// no crust reaches get new oceanic crust. Returns their number.
    fn squeeze_shut(&mut self, plate: u32, mut emptied: Vec<u32>) -> usize {
        let time = self.time;
        while !emptied.is_empty() {
            let mesh = &self.mesh;
            let crust = &self.plates[plate as usize].crust;
            let (ring, rest): (Vec<u32>, Vec<u32>) = emptied.iter().partition(|&&local| {
                mesh.neighbors(local)
                    .iter()
                    .any(|&m| crust[m as usize].is_some())
            });
            if ring.is_empty() {
                break;
            }
            // The donors of the whole ring first, so that cells of a ring do not feed each other.
            let donors: Vec<Vec<u32>> = ring
                .iter()
                .map(|&local| {
                    mesh.neighbors(local)
                        .iter()
                        .copied()
                        .filter(|&m| crust[m as usize].is_some())
                        .collect()
                })
                .collect();
            for (local, neighbors) in ring.into_iter().zip(donors) {
                let plate = &mut self.plates[plate as usize];
                let mut filled = super::boundaries::neighbour_share(plate, &neighbors);
                if filled.is_continental_origin() {
                    filled.mark_orogeny(time);
                } else if filled.is_oceanic() {
                    // Oceanic donors (filled basins, thin margins) can give an oceanic mixture;
                    // its lithosphere was deformed in the closure and is as old as that, not as
                    // the youngest donor's sea floor, which would make it trapped old floor again.
                    filled.birth = time;
                }
                plate.crust[local as usize] = Some(filled);
                plate.consumed[local as usize] = false;
            }
            emptied = rest;
        }
        for &local in &emptied {
            let new = new_oceanic_crust(time);
            self.ledger.record(Term::NewSeaFloor, new.mass());
            self.plates[plate as usize].crust[local as usize] = Some(new);
        }
        emptied.len()
    }

    /// The hazard-triggered closures of trapped basins (modes 5 and 6, see the module
    /// documentation), every step of `dt` Myr; plates from `first_new_plate` on were born in
    /// this step. `boundaries` are the current boundary cells.
    pub(super) fn basin_hazards(
        &mut self,
        dt: f64,
        first_new_plate: u32,
        boundaries: &[BoundaryCell],
    ) {
        let start = web_time::Instant::now();
        let params = self.params.basins.clone();
        let n = self.mesh.len();
        let threshold = self.params.events.min_subducting_area * n as f64;
        let regions = self.trapped_regions();
        let mut statistics = std::mem::take(&mut self.basin_statistics);
        statistics.analyses += 1;
        statistics.last_regions = regions.len();
        statistics.last_cells = regions.iter().map(|r| r.cells.len()).sum();
        let fill_of = |crust: &Crust| {
            sediment_bulk_thickness(crust.sediment) + crust.metasediment_thickness()
        };
        // Rings (cells) from the nearest trench, up to the invasion reach (mode 6).
        let max_rings = (self.params.events.invasion_reach
            / (self.mesh.mean_edge_angle() * self.params.planet_radius))
            .round() as u32;
        let mut rings = vec![u32::MAX; n];
        if params.mode == 6 {
            let mut queue = std::collections::VecDeque::new();
            for boundary in boundaries {
                // Trenches where the cell's plate subducts, as for the invasion of passive margins
                // (`near_own_trench`).
                if matches!(boundary.kind, BoundaryKind::Trench { .. })
                    && rings[boundary.cell as usize] == u32::MAX
                {
                    rings[boundary.cell as usize] = 0;
                    queue.push_back(boundary.cell);
                }
            }
            while let Some(cell) = queue.pop_front() {
                let ring = rings[cell as usize];
                if ring >= max_rings {
                    continue;
                }
                let plate = self.owners[cell as usize].plate;
                for &m in self.mesh.neighbors(cell) {
                    if rings[m as usize] == u32::MAX && self.owners[m as usize].plate == plate {
                        rings[m as usize] = ring + 1;
                        queue.push_back(m);
                    }
                }
            }
        }
        let margin_length = self.boundary_length_per_cell();
        // Per basin that may close: (region, the cell where it starts, hazard per Myr, rings).
        let mut candidates: Vec<(usize, u32, f64, u32)> = Vec::new();
        for (k, region) in regions.iter().enumerate() {
            if region.plate >= first_new_plate {
                continue;
            }
            let small = (region.cells.len() as f64) < threshold;
            statistics.regions += 1;
            statistics.small_regions += u64::from(small);
            if params.mode == 5 {
                if !small {
                    continue;
                }
                let fill = region
                    .cells
                    .iter()
                    .map(|&c| fill_of(&self.surface_crust(c)))
                    .sum::<f64>()
                    / region.cells.len() as f64;
                let load = fill / self.params.metamorphic_depth;
                candidates.push((k, region.cells[0], load * load / params.load_time, 0));
                continue;
            }
            // Mode 6: basins below the threshold (larger ones are initiation candidates with the
            // invasion hazard already) with old margin cells within reach of a trench of their
            // plate, with the invasion hazard per length of margin.
            if !small {
                continue;
            }
            let old = region
                .cells
                .iter()
                .filter(|&&c| self.surface_crust(c).age(self.time) >= 300.0)
                .count() as u64;
            let mut hazard = 0.0;
            let mut best: Option<(f64, u32, u32)> = None;
            for &c in &region.cells {
                let margin = self.mesh.neighbors(c).iter().any(|&m| {
                    self.owners[m as usize].plate == region.plate
                        && self.surface_crust(m).is_continental_origin()
                });
                if !margin || rings[c as usize] > max_rings {
                    continue;
                }
                let h = self
                    .params
                    .events
                    .invasion_hazard(self.surface_crust(c).age(self.time))
                    * margin_length;
                hazard += h;
                if best.is_none_or(|(b, ..)| h > b) {
                    best = Some((h, c, rings[c as usize]));
                }
            }
            let near = region.cells.iter().any(|&c| rings[c as usize] <= max_rings);
            if near {
                statistics.near += 1;
                statistics.old_near += old;
            } else {
                statistics.far += 1;
                statistics.old_far += old;
            }
            if let Some((_, cell, ring)) = best
                && hazard > 0.0
            {
                candidates.push((k, cell, hazard, ring));
            }
        }
        let mut done = vec![false; self.plates.len()];
        for (k, cell, hazard, ring) in candidates {
            if !self
                .rng
                .random_bool((1.0 - crate::math::exp(-hazard * dt)).clamp(0.0, 1.0))
            {
                continue;
            }
            let region = &regions[k];
            if done[region.plate as usize] {
                continue;
            }
            let small = (region.cells.len() as f64) < threshold;
            let fill = region
                .cells
                .iter()
                .map(|&c| fill_of(&self.surface_crust(c)))
                .sum::<f64>()
                / region.cells.len() as f64;
            statistics.fired += 1;
            statistics.fired_age += region.mean_age;
            statistics.fired_fill += fill;
            let action = if small {
                if region
                    .cells
                    .iter()
                    .any(|&c| statistics.closed_at.get(c as usize).is_some_and(|&k| k > 0))
                {
                    statistics.repeat_closures += 1;
                }
                if statistics.closed_at.len() != n {
                    statistics.closed_at = vec![0; n];
                }
                for &c in &region.cells {
                    statistics.closed_at[c as usize] += 1;
                }
                let squeeze = !params.refill;
                let (crust, sediment, unfilled) = self.close_basin(&region.cells, squeeze);
                statistics.squeezed += u64::from(squeeze);
                statistics.unfilled_cells += unfilled as u64;
                statistics.closures += 1;
                statistics.closed_cells += region.cells.len() as u64;
                statistics.crust_underthrust += crust;
                statistics.sediment_stacked += sediment;
                "closed"
            } else {
                let split = self.start_margin_subduction(cell, SplitAnchor::Margin { cell });
                if split {
                    statistics.initiations += 1;
                    done[region.plate as usize] = true;
                    "subducting"
                } else {
                    statistics.failed_initiations += 1;
                    "failed"
                }
            };
            tracing::debug!(
                target: "basins",
                time = self.time,
                plate = region.plate,
                cells = region.cells.len(),
                enclosed = region.enclosed,
                land = region.land,
                age = region.mean_age,
                max_age = region.max_age,
                bulk = fill,
                hazard,
                ring,
                action,
                "basin fired"
            );
        }
        statistics.seconds += start.elapsed().as_secs_f64();
        self.basin_statistics = statistics;
    }

    /// Totals of the closure of trapped basins.
    pub fn basin_statistics(&self) -> &BasinStatistics {
        &self.basin_statistics
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn simulation(seed: u64) -> Simulation {
        Simulation::new(SphereMesh::icosphere(4), 8, TectonicParams::default(), seed)
    }

    /// The push of the old basin is the ridge-push force of ~80 Myr old lithosphere.
    #[test]
    fn basin_push_saturates_at_the_ridge_push_force() {
        assert_eq!(basin_push(0.0), 0.0);
        assert!(basin_push(40.0) < basin_push(80.0));
        assert_eq!(basin_push(80.0), basin_push(500.0));
        assert!(
            (basin_push(80.0) / 3.3e12 - 1.0).abs() < 0.05,
            "{}",
            basin_push(80.0)
        );
    }

    /// Closing a basin keeps the crust mass ledger closed, books its altered-crust carbon as
    /// subducted, stacks its sediment onto the rim and leaves young oceanic crust behind.
    #[test]
    fn closing_a_basin_keeps_the_books() {
        let mut simulation = simulation(3);
        simulation.initialize_altered_carbon(0.05, 10.0);
        simulation.step(1.0);
        // A patch of oceanic cells of one plate with oceanic neighbours of the same plate.
        let n = simulation.mesh.len() as u32;
        let centre = (0..n)
            .find(|&c| {
                let plate = simulation.owners[c as usize].plate;
                simulation.surface_crust(c).is_oceanic()
                    && simulation.mesh.neighbors(c).iter().all(|&m| {
                        simulation.owners[m as usize].plate == plate
                            && simulation.surface_crust(m).is_oceanic()
                    })
            })
            .expect("an oceanic interior cell");
        let mut cells = vec![centre];
        cells.extend(simulation.mesh.neighbors(centre).iter().copied());
        for &c in &cells {
            let owner = simulation.owners[c as usize];
            let crust = simulation.plates[owner.plate as usize].crust[owner.local as usize]
                .as_mut()
                .expect("shown");
            crust.sediment = 3000.0;
            crust.birth = simulation.time - 400.0;
        }
        let total = simulation.total_mass();
        let ledger_before = simulation.ledger.checked(total);
        let altered: f64 = {
            let mut locals: Vec<(u32, u32)> = cells
                .iter()
                .map(|&c| {
                    let o = simulation.owners[c as usize];
                    (o.plate, o.local)
                })
                .collect();
            locals.sort_unstable();
            locals.dedup();
            locals
                .iter()
                .map(|&(p, l)| {
                    simulation.plates[p as usize].crust[l as usize]
                        .unwrap()
                        .altered_carbon()
                })
                .sum()
        };
        let subducted_before = simulation.trench_sediment.altered_subducted;
        let (crust, sediment, _) = simulation.close_basin(&cells, false);
        assert!(crust > 0.0 && sediment > 0.0);
        // Carbon of the altered crust is also checked in the closure of the carbon books.
        let residual =
            simulation.ledger.checked(simulation.total_mass()).residual - ledger_before.residual;
        assert!(
            residual.abs() < 1e-9 * total,
            "residual {residual} of {total}"
        );
        let booked = simulation.trench_sediment.altered_subducted - subducted_before;
        assert!(
            (booked - altered).abs() <= 1e-9 * altered.max(1.0),
            "{booked} {altered}"
        );
        for &c in &cells {
            let crust = simulation.surface_crust(c);
            assert!(crust.age(simulation.time) < 1e-9);
            assert_eq!(crust.carbon, CrustCarbon::NONE);
        }
    }
    /// Squeezing a basin shut keeps the crust mass ledger and the altered carbon closed and
    /// leaves no oceanic crust behind.
    #[test]
    fn squeezing_a_basin_keeps_the_books_and_removes_the_sea() {
        let mut simulation = simulation(3);
        simulation.initialize_altered_carbon(0.05, 10.0);
        simulation.step(1.0);
        let n = simulation.mesh.len() as u32;
        // A one-cell sea of old oceanic crust inside a continent.
        let centre = (0..n)
            .find(|&c| {
                let plate = simulation.owners[c as usize].plate;
                simulation.surface_crust(c).is_continental_origin()
                    && simulation.mesh.neighbors(c).iter().all(|&m| {
                        simulation.owners[m as usize].plate == plate
                            && simulation.surface_crust(m).is_continental_origin()
                    })
            })
            .expect("a continental interior cell");
        let owner = simulation.owners[centre as usize];
        let mut sea = new_oceanic_crust(simulation.time - 400.0);
        sea.sediment = 3000.0;
        sea.carbon.altered = 0.05;
        simulation.plates[owner.plate as usize].crust[owner.local as usize] = Some(sea);
        let cells = vec![centre];
        let total = simulation.total_mass();
        let before = simulation.ledger.checked(total);
        let carbon = simulation.altered_carbon_inventory() + simulation.altered_carbon_flows().1;
        let (_, _, unfilled) = simulation.close_basin(&cells, true);
        assert_eq!(unfilled, 0);
        let residual =
            simulation.ledger.checked(simulation.total_mass()).residual - before.residual;
        assert!(
            residual.abs() < 1e-9 * total,
            "residual {residual} of {total}"
        );
        let after = simulation.altered_carbon_inventory() + simulation.altered_carbon_flows().1;
        assert!((after - carbon).abs() <= 1e-9 * carbon, "{after} {carbon}");
        for &c in &cells {
            assert!(!simulation.surface_crust(c).is_oceanic());
        }
    }
}
