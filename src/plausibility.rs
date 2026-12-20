//! Plausibility checks that stop a run on a physically impossible state of the surface the
//! hydrology gets, the hydrology, the climate or the carbon cycle (#312), at the step where it appears, with an error that names
//! the quantity, its value and the time, like the speed limit of the plates (#302, #306).
//!
//! The bounds are generous: no healthy run comes near them (an Earth-like planet's coldest
//! annual mean is ~−60 °C, its hottest ~+50 °C; the lakes hold a tiny fraction of the water).
//! A state beyond them is a numerical failure, never physics, and continuing would only move
//! the failure somewhere far from its cause (#312: lakes of 3.7e35 m³, then a climate mean of
//! −6e14 °C, then a runaway of the sheet two steps later). The checks only read the state, so
//! a run that passes them is bit for bit the same with or without them;
//! `--no-plausibility-checks` turns them off.

/// The range (°C) outside which a temperature (a cell's annual mean, the global mean, the
/// bottom water) is impossible on an Earth-like planet with liquid water: below −150 °C even
/// CO₂ freezes out of the air at the pressures of the model's atmosphere, and above +300 °C
/// the ocean would boil off long before (the model has no runaway greenhouse, see
/// `sun::MAX_EPOCH`).
pub const TEMPERATURE_RANGE: (f64, f64) = (-150.0, 300.0);

/// The largest share of the ocean that lakes may take in one step: half. Lakes take their
/// water from the ocean, but even a basin the size of the Mediterranean holds ~0.3% of
/// Earth's ocean; half of it in one step is the ocean taken for a lake (#280, #312).
pub const MAX_OCEAN_LOSS_TO_LAKES: f64 = 0.5;

/// Below this share of the planet's water the ocean's loss to the lakes is not checked: an
/// ocean that small next to the lakes can legitimately change by half when a lake fills.
pub const MIN_CHECKED_OCEAN: f64 = 0.01;

/// The hydrology of a step: the water in lakes after it (`lake_volume`), the planet's water
/// (`water_volume`) and the ocean before it (`ocean_before`), all in m³, at `time` Myr.
/// Impossible: a non-finite or negative volume, lakes holding more than the planet's water,
/// or lakes that took more than [`MAX_OCEAN_LOSS_TO_LAKES`] of the ocean in one step.
pub fn check_hydrology(
    time: f64,
    lake_volume: f64,
    water_volume: f64,
    ocean_before: f64,
) -> Result<(), String> {
    let at = format!("at {time:.1} Myr");
    if !lake_volume.is_finite() || lake_volume < 0.0 {
        return Err(format!(
            "the lakes hold {lake_volume:.3e} m³ of water {at}: not a volume"
        ));
    }
    if !water_volume.is_finite() || water_volume < 0.0 {
        return Err(format!(
            "the planet's water is {water_volume:.3e} m³ {at}: not a volume"
        ));
    }
    if lake_volume > water_volume * (1.0 + 1e-9) {
        return Err(format!(
            "the lakes hold {lake_volume:.3e} m³ of water {at}, more than the planet's \
             {water_volume:.3e} m³: the hydrology took the ocean (or more) for a lake (#280, \
             #312)"
        ));
    }
    let ocean_after = water_volume - lake_volume;
    let loss = ocean_before - ocean_after;
    if ocean_before.is_finite()
        && ocean_before > MIN_CHECKED_OCEAN * water_volume
        && loss > MAX_OCEAN_LOSS_TO_LAKES * ocean_before
    {
        return Err(format!(
            "the ocean fell from {ocean_before:.3e} to {ocean_after:.3e} m³ {at} because the \
             lakes took {loss:.3e} m³ ({:.0}% of it) in one step: the hydrology took the ocean \
             for a lake (#280, #312)",
            100.0 * loss / ocean_before
        ));
    }
    Ok(())
}

/// The largest height (m) above or depth below sea level a cell's surface can have: no
/// Earth-like planet's relief comes near 100 km (Earth: −11 to +9 km; Olympus Mons on Mars
/// +22 km). Beyond it the crust under the cell is broken (#312: one cell at −9.3e16 m, which
/// the whole ocean then filled).
pub const MAX_RELIEF: f64 = 1e5;

/// The densest rock (kg/m³) a crust column can have: eclogite is ~3500 kg/m³, the mantle
/// ~3300; 5000 is iron-rich rock no crust is made of.
pub const MAX_CRUST_DENSITY: f64 = 5000.0;

/// The surface the hydrology gets at `time` Myr: every cell's `elevation` (m, relative to sea
/// level) finite and within ±[`MAX_RELIEF`], every crust `density` (kg/m³) finite, not
/// negative and below [`MAX_CRUST_DENSITY`]. Names the first cell that fails.
pub fn check_surface(time: f64, elevation: &[f64], density: &[f64]) -> Result<(), String> {
    // The crust first: one broken column moves the sea level and with it every cell's height.
    let bad_density = |d: f64| !(d.is_finite() && (0.0..=MAX_CRUST_DENSITY).contains(&d));
    if let Some((cell, d)) = worst(density, bad_density, |d| d.abs()) {
        let count = density.iter().filter(|&&d| bad_density(d)).count();
        return Err(format!(
            "the crust density of {count} cell(s) is outside 0 to {MAX_CRUST_DENSITY:.0} \
             kg/m³ at {time:.1} Myr, at cell {cell} {d:.6e} kg/m³: the crust is broken (#312)"
        ));
    }
    let bad_height = |e: f64| !(e.is_finite() && e.abs() <= MAX_RELIEF);
    if let Some((cell, e)) = worst(elevation, bad_height, |e| e.abs()) {
        let count = elevation.iter().filter(|&&e| bad_height(e)).count();
        return Err(format!(
            "the surface of {count} cell(s) lies beyond ±{MAX_RELIEF:.0} m relative to sea \
             level at {time:.1} Myr, at cell {cell} {e:.6e} m: the crust under it or the sea \
             level is broken (#312)"
        ));
    }
    Ok(())
}

/// The most extreme of the `values` that are `bad` (by `size`; NaN first), with its index.
fn worst(
    values: &[f64],
    bad: impl Fn(f64) -> bool,
    size: impl Fn(f64) -> f64,
) -> Option<(usize, f64)> {
    let key = |v: f64| if v.is_nan() { f64::INFINITY } else { size(v) };
    values
        .iter()
        .copied()
        .enumerate()
        .filter(|&(_, v)| bad(v))
        .max_by(|a, b| key(a.1).total_cmp(&key(b.1)))
}

/// A temperature (°C) named `what` at `time` Myr: finite and within [`TEMPERATURE_RANGE`].
pub fn check_temperature(time: f64, what: &str, value: f64) -> Result<(), String> {
    let (low, high) = TEMPERATURE_RANGE;
    if value.is_finite() && (low..=high).contains(&value) {
        Ok(())
    } else {
        Err(format!(
            "{what} is {value:.6e} °C at {time:.1} Myr, outside the possible range {low} to \
             {high} °C (#312)"
        ))
    }
}

/// The annual mean temperatures of the cells (°C) at `time` Myr: every cell's, and with them
/// the global mean and every zonal mean, finite and within [`TEMPERATURE_RANGE`]. Returns the
/// first failure (the global mean's, else the most extreme cell's).
pub fn check_climate(time: f64, annual_mean: &[f64]) -> Result<(), String> {
    if annual_mean.is_empty() {
        return Ok(());
    }
    // The cells have nearly equal areas.
    let mean = annual_mean.iter().sum::<f64>() / annual_mean.len() as f64;
    check_temperature(time, "the global mean temperature", mean)?;
    let (low, high) = TEMPERATURE_RANGE;
    let worst = annual_mean
        .iter()
        .enumerate()
        .filter(|&(_, &t)| !(t.is_finite() && (low..=high).contains(&t)))
        .max_by(|a, b| {
            let distance = |t: f64| {
                if t.is_nan() {
                    f64::INFINITY
                } else {
                    (t - high).max(low - t)
                }
            };
            distance(*a.1).total_cmp(&distance(*b.1))
        });
    match worst {
        Some((cell, &t)) => check_temperature(
            time,
            &format!("the annual mean temperature of cell {cell}"),
            t,
        ),
        None => Ok(()),
    }
}

/// The carbon cycle's state at `time` Myr: `quantities` are (name, value) pairs that must be
/// finite and not negative (pCO₂, the exogenic carbon and its share in the air, the ocean
/// volume); `forcing` (W/m²) must be finite.
pub fn check_carbon(time: f64, quantities: &[(&str, f64)], forcing: f64) -> Result<(), String> {
    for &(what, value) in quantities {
        if !value.is_finite() || value < 0.0 {
            return Err(format!(
                "{what} is {value:.6e} at {time:.1} Myr: it must be finite and not negative \
                 (#312)"
            ));
        }
    }
    if !forcing.is_finite() {
        return Err(format!(
            "the carbon cycle's greenhouse forcing is {forcing} W/m² at {time:.1} Myr (#312)"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const WATER: f64 = 1.58e18;

    #[test]
    fn a_healthy_hydrology_passes() {
        assert!(check_hydrology(4933.0, 3.0e14, WATER, WATER - 2.9e14).is_ok());
        // No lakes at all, and lakes that drain.
        assert!(check_hydrology(1.0, 0.0, WATER, WATER - 1e15).is_ok());
    }

    #[test]
    fn lakes_holding_more_than_the_water_stop_the_run() {
        // #312 at 4934 Myr.
        let error = check_hydrology(4934.0, 3.725e35, WATER, WATER - 3e14).unwrap_err();
        assert!(error.contains("3.725e35"), "{error}");
        assert!(error.contains("4934.0 Myr"), "{error}");
        assert!(error.contains("more than the planet's"), "{error}");
    }

    #[test]
    fn lakes_taking_most_of_the_ocean_in_a_step_stop_the_run() {
        // #280: the ocean fell from 1.6e9 to 6e5 km³ with the lakes inside the planet's water.
        let error = check_hydrology(137.0, WATER - 6e14, WATER, WATER - 1e14).unwrap_err();
        assert!(error.contains("ocean fell"), "{error}");
        assert!(error.contains("137.0 Myr"), "{error}");
        // An ocean below 1% of the planet's water (nearly all of it in lakes) may swing.
        assert!(check_hydrology(4000.0, 0.998 * WATER, WATER, 0.005 * WATER).is_ok());
    }

    #[test]
    fn non_finite_or_negative_volumes_stop_the_run() {
        assert!(check_hydrology(1.0, f64::NAN, WATER, WATER).is_err());
        assert!(check_hydrology(1.0, f64::INFINITY, WATER, WATER).is_err());
        assert!(check_hydrology(1.0, -1.0, WATER, WATER).is_err());
        assert!(check_hydrology(1.0, 0.0, f64::NAN, WATER).is_err());
    }

    #[test]
    fn a_broken_surface_stops_the_run() {
        let healthy = [-9682.3, -5000.0, 0.0, 4317.1];
        let densities = [0.0, 2800.0, 2950.0, 2972.3];
        assert!(check_surface(4933.0, &healthy, &densities).is_ok());
        // #312 at 4934 Myr: the sea level fell to −9.3e16 m into one broken cell.
        let error = check_surface(4934.0, &[9.35e16, -1.27e8], &densities[..2]).unwrap_err();
        assert!(
            error.contains("2 cell(s)") && error.contains("cell 0") && error.contains("4934.0 Myr"),
            "{error}"
        );
        let error = check_surface(4934.0, &healthy, &[2800.0, 4.1e15, 2900.0, 2900.0]).unwrap_err();
        assert!(
            error.contains("cell 1") && error.contains("4.100000e15"),
            "{error}"
        );
        assert!(error.contains("density"), "{error}");
        assert!(check_surface(1.0, &[f64::NAN], &[2800.0]).is_err());
    }

    #[test]
    fn impossible_temperatures_stop_the_run() {
        let healthy = [-55.0, -12.0, 15.0, 36.0, 44.5];
        assert!(check_climate(10.0, &healthy).is_ok());
        // #312: the global mean of −6e14 °C.
        let error = check_climate(4934.0, &[-6.046e14, 20.0]).unwrap_err();
        assert!(error.contains("global mean"), "{error}");
        assert!(error.contains("4934.0 Myr"), "{error}");
        // One cell out of range, with a plausible global mean: the cell is named.
        let mut cells = vec![15.0; 1000];
        cells[7] = 400.0;
        let error = check_climate(5.0, &cells).unwrap_err();
        assert!(error.contains("cell 7"), "{error}");
        cells[7] = f64::NAN;
        assert!(check_climate(5.0, &cells).is_err());
        assert!(check_temperature(5.0, "the bottom water", 1.5e10).is_err());
        assert!(check_temperature(5.0, "the bottom water", 3.0).is_ok());
    }

    #[test]
    fn impossible_carbon_states_stop_the_run() {
        let healthy = [("pCO₂ (bar)", 0.0089), ("the ocean volume (m³)", WATER)];
        assert!(check_carbon(4933.0, &healthy, 23.2).is_ok());
        let error = check_carbon(4934.0, &[("pCO₂ (bar)", -1e-3)], 1.0).unwrap_err();
        assert!(
            error.contains("pCO₂") && error.contains("4934.0 Myr"),
            "{error}"
        );
        assert!(check_carbon(1.0, &[("pCO₂ (bar)", f64::NAN)], 1.0).is_err());
        assert!(check_carbon(1.0, &healthy, f64::INFINITY).is_err());
    }
}
