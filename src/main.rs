// On the web, the snapshot images and dumps are not written, so their code is unused there; the
// native build still checks for dead code.
#![cfg_attr(target_arch = "wasm32", allow(dead_code))]

mod aerosol;
mod carbon;
mod carbonate;
mod climate;
mod deep_ocean;
#[cfg(any(target_arch = "wasm32", test))]
mod device;
mod erosion;
mod escape;
mod hash;
mod isostasy;
mod koppen;
mod mantle;
mod math;
mod ocean;
mod pausing;
mod planet;
mod presets;
#[cfg(any(test, target_arch = "wasm32"))]
mod query;
mod reduced;
mod render;
mod rotation;
mod sea;
mod sparse;
mod sphere;
mod sun;
mod tectonics;
mod temperature;
mod viewer;
#[cfg(target_arch = "wasm32")]
mod web;

use std::ops::ControlFlow;
use std::path::PathBuf;
#[cfg(not(target_arch = "wasm32"))]
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};
use std::time::Duration;

use web_time::Instant;

use anyhow::{Context, ensure};
use clap::Parser;
#[cfg(not(target_arch = "wasm32"))]
use tracing::{debug, error};
use tracing::{info, warn};
#[cfg(not(target_arch = "wasm32"))]
use tracing_subscriber::EnvFilter;

use crate::erosion::WaveErosion;
use crate::isostasy::{ARC_DENSITY, OCEANIC_DENSITY};
use crate::planet::{
    CoverCohort, CoverExport, CoverTurnover, EXPORT_DESTINATIONS, Planet, PlanetStatistics,
};
use crate::presets::{Parameters, Start};
use crate::sphere::SphereMesh;
use crate::tectonics::{
    CoverBudget, CoverTerm, InitialConfiguration, MassLedger, MaterialBudget, PLUME_CRUST_DENSITY,
    SeaLevelBudget, Simulation, TrenchSediment,
};

/// The planet radius in metres; used for erosion, climate and to report linear speeds.
const EARTH_RADIUS: f64 = 6.371e6;

/// Simulates a planet with plate tectonics, an Earth-like water cycle and erosion, and writes
/// map snapshots as PNG images.
///
/// Log output is controlled with the `RUST_LOG` environment variable (default: `info`), e.g.
/// `RUST_LOG=debug` shows per-step timings.
#[derive(Parser, Debug, Clone)]
#[command(version, about)]
struct Cli {
    /// Seed for the random number generator. The 3D view (desktop and web) picks a random one
    /// if none is given; headless runs use 0.
    #[arg(long, default_value_t = 0)]
    seed: u64,

    /// Icosphere subdivisions. The planet has 10 * 4^n + 2 cells.
    #[arg(long, default_value_t = DEFAULT_SUBDIVISIONS)]
    subdivisions: u32,

    /// Number of tectonic plates at the start, with the model's steady size distribution (a few
    /// large and many small plates). Default: 21 for dispersed continents, where the model's
    /// plate count and degassing change least over the first ~200 Myr (#213), between the count
    /// of its first few hundred Myr (~25) and its long-term mean (~18); 11 for a supercontinent,
    /// as in plate reconstructions of Pangaea (see `InitialConfiguration::default_plates`).
    #[arg(long)]
    plates: Option<usize>,

    /// Fraction of the surface initially covered by continental crust (#208: the net crust
    /// volume was near today's since the early Archean; Korenaga, 2018). The tectonics then
    /// builds and recycles it.
    #[arg(long, default_value_t = 0.4)]
    continental_fraction: f64,

    /// Initial arrangement of the continents.
    #[arg(long, value_enum, default_value_t = InitialConfiguration::Dispersed)]
    initial: InitialConfiguration,

    /// Simulated duration in Myr. Every run starts at epoch 0, right after the oceans rained out
    /// (4.0 Ga), with a Sun at 74% of today's brightness that brightens with the simulated time.
    /// Shortened (with a warning) so that the run ends by 5904 Myr (epoch 5.90), when the Sun is
    /// 1.2 times as bright as today.
    #[arg(long, default_value_t = 500.0)]
    duration: f64,

    /// Time step in Myr. Steps are split into substeps automatically if plates move too fast.
    #[arg(long, default_value_t = 1.0)]
    dt: f64,

    /// Interval between snapshots in Myr.
    #[arg(long, default_value_t = 50.0)]
    snapshot_interval: f64,

    /// Directory to write snapshots into.
    #[arg(long, default_value = "output")]
    output: PathBuf,

    /// Width of the snapshot images in pixels.
    #[arg(long, default_value_t = 1024)]
    width: u32,

    /// Disable erosion.
    #[arg(long)]
    no_erosion: bool,

    /// Keep the greenhouse forcing of the start for the whole run instead of letting the carbon
    /// cycle (#154) change it: by default, tectonic degassing and weathering (the published
    /// laws, scaled by `carbon.phi`, 1 by default) set the CO₂ in every step from the start
    /// (#232). The fluxes are still computed and logged.
    #[arg(long)]
    no_carbon_cycle: bool,

    /// Keep all the planet's water instead of losing hydrogen, and with it water, to space
    /// (#210): by default the water vapour that passes the cold trap of the tropopause is split
    /// and its hydrogen escapes (diffusion- or XUV-limited), slowly in a temperate climate and
    /// fast in a moist greenhouse; the ocean and the sea level fall, the oxygen stays behind.
    #[arg(long)]
    no_escape: bool,

    /// Leave out the reduced gases (#202): by default volcanoes (with the mantle's redox state)
    /// and the serpentinization of slowly spreading sea floor release H₂ and a little CH₄,
    /// which meet the O₂, escape to space and add their greenhouse forcing. They need the
    /// escape, so `--no-escape` also leaves them out.
    #[arg(long)]
    no_reduced_gases: bool,

    /// Minimum discharge in m³/yr for a cell to be drawn as a river.
    #[arg(long, default_value_t = 1e11)]
    river_threshold: f64,

    /// Check the incremental plate matching against a full scan (slow; counts mismatches).
    #[arg(long)]
    verify_matching: bool,

    /// Run without the 3D view and only write snapshot images.
    #[arg(long)]
    headless: bool,

    /// What the 3D view shows at the start (it can be changed in the view, top left); ignored
    /// with `--headless`.
    #[arg(long, value_enum, default_value_t = viewer::RenderModeId::Topographic)]
    render_mode: viewer::RenderModeId,

    /// Vertical exaggeration of the relief in the 3D view.
    #[arg(long, default_value_t = 40.0)]
    exaggeration: f64,

    /// Measure the budget of felsic crust and sediment per step phase (slower).
    #[arg(long)]
    material_budget: bool,

    /// Time (Myr) from which the continental sedimentary cover is tracked as a cohort, to log
    /// how long it is preserved (its half-life).
    #[arg(long, default_value_t = 500.0)]
    cover_cohort: f64,

    /// Write the state of every cell (elevation, sediment, crust) as CSV with each snapshot,
    /// for analysis.
    #[arg(long)]
    cell_dump: bool,

    /// From this time (Myr) on, append the closed depressions after every step to `lakes.csv`
    /// in `--output` (time, then `cell:lake:spill` of every cell in a depression at the end of
    /// the step: lake depth and depth below the spill level in m; `sCELL` for the cells in a
    /// depression at the start of the step; `f:N:M` for the N depressions with M cells that the
    /// step's sediment filled), for analysing how long lakes persist.
    #[arg(long)]
    lake_log_from: Option<f64>,

    /// Log the plates for analysis (#123): every this many Myr, append the plate id of every
    /// cell to `plate_maps.csv` in `--output` (time, then the ids in cell order), and after every
    /// analysis of the sections (`breakup.interval`) append the most overloaded section of every
    /// plate to `plate_sections.csv` (see
    /// `tectonics::SectionRecord`). Changes nothing in the simulation.
    #[arg(long, value_name = "MYR")]
    plate_log: Option<f64>,

    /// At every snapshot, run the temperature model again on the same state with lakes as open
    /// water and as land, and log the difference on the lakes and the land around them (#173).
    #[arg(long)]
    lake_climate_contrast: bool,

    /// CO₂ relative to the pre-industrial 280 ppm at the start, instead of the start's exogenic
    /// carbon inventory (1.884e21 mol, 10 bar of CO₂ by the real laws, ~7.2 bar as the model
    /// counts it; `--set carbon.start_carbon=` changes it); the greenhouse forcing becomes
    /// 5.35 ln(ratio) W/m²,
    /// plus 0.39 ln²(ratio) above 1 (at least −30 W/m², no CO₂). The planet is barren and starts
    /// right after its oceans rained out (1.25 times today's ocean, no sediment, unaltered sea
    /// floor); see `presets`.
    #[arg(long)]
    co2: Option<f64>,

    /// Overrides a tectonic parameter for calibration, e.g. `--set basal_drag=8e14`, or an
    /// erosion, climate, temperature or carbon-cycle parameter with the prefix `erosion.`,
    /// `climate.`, `temperature.` or `carbon.`; can be repeated. See `TectonicParams::set`,
    /// `ErosionParams::set`, `ClimateParams::set`, `TemperatureParams::set` and
    /// `CarbonParams::set` for the names. Overrides are applied
    /// after the presets (the barren planet at its start, `--co2`).
    #[arg(long = "set", value_name = "NAME=VALUE")]
    overrides: Vec<String>,

    /// Compute sin, exp, ln, atan2, … exactly as the web version does (the `libm` crate) instead
    /// of with the platform's math library, so that the same options give bit for bit the same
    /// planet as on the web and on every other platform with this flag. To reproduce a web link
    /// that does not set the subdivisions, also give those of the web page (5 or 6, depending on
    /// the device; its parameter panel shows them). Runs at about the same speed. Always on in the web version. See `src/math.rs`.
    #[arg(long)]
    web_math: bool,
}

/// Default icosphere subdivisions: 6 on the desktop, 5 on the web, where the simulation runs about
/// 2× slower. The web page always passes the subdivisions to its worker: those in the URL, the
/// remembered ones or a guess for the device (5 or 6, see `crate::device`).
#[cfg(not(target_arch = "wasm32"))]
const DEFAULT_SUBDIVISIONS: u32 = 6;
#[cfg(target_arch = "wasm32")]
const DEFAULT_SUBDIVISIONS: u32 = 5;

/// Logs to stderr, filtered by `RUST_LOG` (default: `info`). Also captures `log` records of
/// dependencies.
#[cfg(not(target_arch = "wasm32"))]
fn init_logging() {
    use std::io::IsTerminal;

    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .with_writer(std::io::stderr)
        .with_ansi(std::io::stderr().is_terminal())
        .init();
}

const SECONDS_PER_YEAR: f64 = 365.25 * 24.0 * 3600.0;

#[cfg(not(target_arch = "wasm32"))]
fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    init_logging();

    if cli.headless {
        let planet = build_planet(&cli)?;
        std::fs::create_dir_all(&cli.output)
            .with_context(|| format!("creating output directory {}", cli.output.display()))?;
        return simulate(planet, &cli, |_, _| ControlFlow::Continue(())).map(|_| ());
    }

    // Wrong options end the program before the window opens; the window then shows the status
    // banner while the simulation thread builds the initial planet.
    cli.validate()?;
    // The parameter panel starts from the command line as given, with the random seed chosen
    // if it gives none.
    let args: Vec<String> = std::env::args_os()
        .map(|arg| arg.to_string_lossy().into_owned())
        .collect();
    let args = viewer::with_random_seed(&args);
    let cli = Cli::try_parse_from(&args)?;
    info!(seed = cli.seed, "Seed");
    viewer::run(viewer::Launch { cli, args }, simulation_thread_launcher())
}

/// Starts the simulations of the 3D view on a thread each, which builds its planet and runs
/// it. A restarted simulation first waits for the previous thread to end, so only one
/// simulation runs at a time. The previous simulation stops after the current part of its step
/// (see [`pausing`]), as it is cancelled and the view no longer receives its updates; a finished
/// one, which waits for requests of other fields, ends when the view drops its control.
#[cfg(not(target_arch = "wasm32"))]
fn simulation_thread_launcher() -> viewer::StartSimulation {
    use viewer::SimulationEvent;

    /// Sends the requests of the view to the simulation thread.
    struct ThreadControl(std::sync::mpsc::Sender<Request>);

    impl viewer::SimulationControl for ThreadControl {
        // Sending fails only once the simulation has ended.
        fn request_layers(&mut self, layers: viewer::Layers) {
            let _ = self.0.send(Request::Layers(layers));
        }

        fn set_paused(&mut self, paused: bool, request: u64) {
            let _ = self.0.send(Request::Paused(paused, request));
        }

        fn step(&mut self, request: u64) {
            let _ = self.0.send(Request::Step(request));
        }
    }

    // The thread of the latest simulation and its cancellation flag.
    let mut previous: Option<(std::thread::JoinHandle<()>, Arc<AtomicBool>)> = None;
    Box::new(move |launch, events, wake_up| {
        let previous_thread = previous.take().map(|(thread, cancelled)| {
            cancelled.store(true, Ordering::Relaxed);
            thread
        });
        let cancelled = Arc::new(AtomicBool::new(false));
        let (requests, received) = std::sync::mpsc::channel();
        let thread = {
            let cancelled = cancelled.clone();
            std::thread::spawn(move || {
                if let Some(thread) = previous_thread {
                    // A panic was reported when it happened.
                    let _ = thread.join();
                }
                // Replaced already while waiting (quick repeated restarts).
                if cancelled.load(Ordering::Relaxed) {
                    return;
                }
                let report = |message: String| {
                    error!("Simulation failed: {message}");
                    if events.send(SimulationEvent::Failed(message)).is_ok() {
                        wake_up();
                    }
                };
                let run = std::panic::AssertUnwindSafe(|| {
                    run_simulation_thread(&launch.cli, &cancelled, &events, &*wake_up, &received)
                });
                match std::panic::catch_unwind(run) {
                    Ok(Ok(())) => {}
                    Ok(Err(error)) => report(format!("{error:#}")),
                    Err(panic) => {
                        let message = panic
                            .downcast_ref::<&str>()
                            .map(|message| (*message).to_owned())
                            .or_else(|| panic.downcast_ref::<String>().cloned())
                            .unwrap_or_default();
                        report(format!("the simulation panicked: {message}"));
                    }
                }
            })
        };
        previous = Some((thread, cancelled));
        Box::new(ThreadControl(requests))
    })
}

/// A request of the 3D view to its simulation thread.
#[cfg(not(target_arch = "wasm32"))]
enum Request {
    /// Send these extra fields from now on.
    Layers(viewer::Layers),
    /// Pause or resume (with the number of the request, see [`pausing`]).
    Paused(bool, u64),
    /// Take one step while paused (see [`pausing::Pausing::step`]).
    Step(u64),
}

/// Runs one simulation of the 3D view, from building its planet on. It stops early once
/// `cancelled` is set or the view no longer receives its updates. The updates carry the extra
/// fields last requested through `requests` (at first those of the render mode of `cli`). The run
/// goes part by part and reads the requests after every part (see [`pausing`]): while paused, the
/// thread reports where it stopped and waits for requests: new fields (the state is sent again
/// with them if the thread stopped between steps), a step, or to resume. Once the run is
/// complete, the final state is sent again whenever new fields are requested, until the view
/// drops the sender.
#[cfg(not(target_arch = "wasm32"))]
fn run_simulation_thread(
    cli: &Cli,
    cancelled: &AtomicBool,
    events: &std::sync::mpsc::Sender<viewer::SimulationEvent>,
    wake_up: &dyn Fn(),
    requests: &std::sync::mpsc::Receiver<Request>,
) -> anyhow::Result<()> {
    use crate::pausing::{Pausing, Tick};
    use viewer::{Fields, MeshUpdate, SimulationEvent, SurfaceUpdate};

    if events.send(SimulationEvent::Generating).is_ok() {
        wake_up();
    }
    std::fs::create_dir_all(&cli.output)
        .with_context(|| format!("creating output directory {}", cli.output.display()))?;
    let planet = build_planet(cli)?;
    let mut first_update = true;
    let mut encoder = viewer::FrameEncoder::default();
    let mut publish = |planet: &Planet, step_time: Option<Duration>, layers: viewer::Layers| {
        if cancelled.load(Ordering::Relaxed) {
            return ControlFlow::Break(());
        }
        let start = Instant::now();
        let cells = viewer::cell_infos(planet);
        let cells_built = start.elapsed();
        let fields = Fields::extract(planet, layers);
        let fields_built = start.elapsed() - cells_built;
        let time = planet.tectonics().time();
        let plates = viewer::plate_infos(planet);
        let global = viewer::GlobalStatus::of(planet, &cells, &plates);
        // The frame of the history, here rather than in the view (#174).
        let frame = encoder.encode(time, global, &cells, &plates);
        debug!(
            ?cells_built,
            ?fields_built,
            frame_built = ?start.elapsed() - cells_built - fields_built,
            field_bytes = fields.bytes(),
            "Surface update built"
        );
        let update = SurfaceUpdate {
            time,
            cells: Arc::new(cells),
            plates: Arc::new(plates),
            frame,
            // The mesh only with the first update of a simulation.
            mesh: std::mem::take(&mut first_update).then(|| Arc::new(MeshUpdate::of(planet))),
            step_seconds: step_time.map(|time| time.as_secs_f64()),
            fields,
            global,
        };
        // Sending fails once the view started another simulation or was closed.
        if events.send(SimulationEvent::Surface(update)).is_err() {
            return ControlFlow::Break(());
        }
        wake_up();
        ControlFlow::Continue(())
    };
    let mut layers = cli.render_mode.layers();
    let mut pausing = Pausing::default();
    let mut run = Run::new(planet, cli)?;
    if publish(&run.planet, None, layers).is_break() {
        info!("Simulation stopped at the start");
        return Ok(());
    }
    // Takes a request; new fields come with the current state at once if it is between steps
    // (inside a step, the view builds them from the last state until the step is complete).
    type Publish<'a> = dyn FnMut(&Planet, Option<Duration>, viewer::Layers) -> ControlFlow<()> + 'a;
    fn take(
        request: Request,
        run: &mut Run,
        pausing: &mut Pausing,
        layers: &mut viewer::Layers,
        publish: &mut Publish,
    ) -> ControlFlow<()> {
        match request {
            Request::Layers(requested) => {
                let new = requested.0 & !layers.0 != 0;
                *layers = requested;
                if new && !run.in_step() {
                    let start = Instant::now();
                    let flow = publish(&run.planet, None, *layers);
                    // The time of this extra update does not count into the next step's.
                    run.previous_update += start.elapsed();
                    return flow;
                }
            }
            Request::Paused(value, number) => pausing.set_paused(value, number),
            Request::Step(number) => pausing.step(number),
        }
        ControlFlow::Continue(())
    }
    // Part by part, reading the requests after every part.
    let stopped = 'run: loop {
        while let Ok(request) = requests.try_recv() {
            if take(request, &mut run, &mut pausing, &mut layers, &mut publish).is_break() {
                break 'run true;
            }
        }
        if cancelled.load(Ordering::Relaxed) {
            break true;
        }
        match pausing.tick(&mut run, cli) {
            Tick::Part => {}
            Tick::Step(step_time) => {
                if publish(&run.planet, step_time, layers).is_break() {
                    break true;
                }
                run.finish_step(cli)?;
            }
            Tick::Halt(halt) => {
                if events.send(SimulationEvent::Halted(halt)).is_ok() {
                    wake_up();
                }
                // Fails once the view dropped its control (a restart or the window closed).
                let Ok(request) = requests.recv() else {
                    break true;
                };
                if take(request, &mut run, &mut pausing, &mut layers, &mut publish).is_break() {
                    break true;
                }
            }
            Tick::Complete => break false,
        }
    };
    if stopped {
        info!(time = run.planet.tectonics().time(), "Simulation stopped");
        return Ok(());
    }
    run.log_finished();
    // The run is complete: the final state again for every request of new fields, until the
    // view drops the sender (a restart or the window closed).
    while let Ok(request) = requests.recv() {
        if cancelled.load(Ordering::Relaxed) {
            break;
        }
        let Request::Layers(requested) = request else {
            continue;
        };
        let new = requested.0 & !layers.0 != 0;
        layers = requested;
        if new && publish(&run.planet, None, layers).is_break() {
            break;
        }
    }
    Ok(())
}

/// On the web, the same binary is the page (3D view) and the simulation worker; see [`web`].
#[cfg(target_arch = "wasm32")]
fn main() {
    web::start();
}

impl Cli {
    /// The number of plates at the start: `--plates`, or the default of the initial
    /// configuration.
    fn plates(&self) -> usize {
        self.plates.unwrap_or_else(|| self.initial.default_plates())
    }

    /// Checks the options that clap does not check itself.
    fn check(&self) -> anyhow::Result<()> {
        ensure!(
            self.subdivisions <= 8,
            "at most 8 subdivisions are supported"
        );
        let plates = self.plates();
        ensure!(plates >= 1, "there must be at least one plate");
        let cells = 10 * 4usize.pow(self.subdivisions) + 2;
        ensure!(
            plates <= cells,
            "there can be at most as many plates as cells ({cells} at {} subdivisions)",
            self.subdivisions
        );
        ensure!(self.dt > 0.0, "the time step must be positive");
        ensure!(self.duration >= 0.0, "the duration must not be negative");
        ensure!(
            self.duration == 0.0 || self.run_duration() > 0.0,
            "the time step is longer than a run may last: runs end by {:.0} Myr (epoch {:.2}), \
             when the Sun is {} times as bright as today (beyond, an ocean planet enters a \
             runaway greenhouse, which the model does not simulate)",
            sun::MAX_EPOCH * 1000.0,
            sun::MAX_EPOCH,
            sun::MAX_LUMINOSITY,
        );
        ensure!(self.width >= 2, "the image width must be at least 2");
        Ok(())
    }

    /// The parameters of the run: the presets, then the options, then the overrides
    /// (`--set`), which are also returned in order.
    fn parameters(&self) -> anyhow::Result<(Parameters, Vec<(&str, f64)>)> {
        let mut parameters = Parameters::new(EARTH_RADIUS, Start::new(self.co2)?);
        let params = &mut parameters.tectonics;
        params.continental_fraction = self.continental_fraction;
        params.initial = self.initial;
        params.matching.verify = self.verify_matching;
        params.track_material_budget = self.material_budget;
        params.breakup.diagnose = self.plate_log.is_some();
        parameters.carbon.enabled = !self.no_carbon_cycle;
        parameters.escape.enabled = !self.no_escape;
        parameters.escape.gases.enabled = !self.no_reduced_gases;
        let mut overrides = Vec::with_capacity(self.overrides.len());
        for assignment in &self.overrides {
            let (name, value) = assignment
                .split_once('=')
                .with_context(|| format!("expected NAME=VALUE, got {assignment}"))?;
            let value: f64 = value
                .parse()
                .with_context(|| format!("parsing the value of {name}"))?;
            parameters.set(name, value)?;
            overrides.push((name, value));
        }
        Ok((parameters, overrides))
    }

    /// Checks everything [`build_planet`] checks, without building the planet; used by the
    /// parameter panel of the 3D view before a restart.
    fn validate(&self) -> anyhow::Result<()> {
        self.check()?;
        self.parameters().map(|_| ())
    }

    /// The simulated duration in Myr: `--duration`, shortened to whole steps that end by
    /// [`sun::MAX_EPOCH`] (the run starts at epoch 0), when the Sun is
    /// [`sun::MAX_LUMINOSITY`] times as bright as today
    /// (beyond, an ocean planet enters a runaway greenhouse, which the model does not simulate;
    /// #212). Exactly `--duration` when the run ends before.
    fn run_duration(&self) -> f64 {
        let left = (sun::MAX_EPOCH * 1000.0 / self.dt).floor() * self.dt;
        self.duration.min(left.max(0.0))
    }
}

/// The luminosity of the Sun relative to today's above which an Earth-like planet enters a moist
/// greenhouse and loses its ocean to space within ~1 Gyr (Kasting, 1988; Kopparapu et al., 2013:
/// 1.01–1.1), reached at about epoch 5.0, 1 Gyr from today. The run's
/// end is checked: the sun brightens during the run.
const MOIST_GREENHOUSE: f64 = 1.1;

/// Checks the parameters and creates the initial planet.
fn build_planet(cli: &Cli) -> anyhow::Result<Planet> {
    cli.check()?;
    // Before anything is computed; only one simulation runs at a time.
    math::set_web_math(cli.web_math);
    if math::web_math() {
        info!("Using the math functions of the web version (`libm`)");
    }

    let mesh = SphereMesh::icosphere(cli.subdivisions);
    info!(
        cells = mesh.len(),
        spacing_km = EARTH_RADIUS * mesh.mean_edge_angle() / 1e3,
        "Created planet mesh"
    );
    let (parameters, overrides) = cli.parameters()?;
    if cli.co2.is_some_and(|co2| co2 > 36.0) {
        warn!(
            "the CO₂ forcing is fitted up to 10 000 ppmv, 36 times the pre-industrial CO₂ (Byrne & \
             Goldblatt, 2014); above that it is extrapolated"
        );
    }
    let duration = cli.run_duration();
    if duration < cli.duration {
        warn!(
            "the run is shortened from {} to {duration} Myr: it ends at epoch {:.3}, by epoch {:.2}, \
             when the Sun is {} times as bright as today; beyond, an ocean planet enters a runaway \
             greenhouse (its ocean boils into a steam atmosphere), which the model does not \
             simulate",
            cli.duration,
            duration / 1000.0,
            sun::MAX_EPOCH,
            sun::MAX_LUMINOSITY,
        );
    }
    if sun::Sun::of_run(duration).luminosity > MOIST_GREENHOUSE {
        warn!(
            "the Sun of this run ({} Myr) becomes more than {MOIST_GREENHOUSE} times as \
             bright as today's; a real ocean planet would lose its water in a moist greenhouse \
             (Kasting, 1988){}; the runaway greenhouse beyond ~1.2 times, where the ocean boils \
             into a steam atmosphere, is not simulated (runs end there)",
            duration,
            if cli.no_escape {
                ", which `--no-escape` turns off"
            } else {
                " (simulated: hydrogen escape from a wet stratosphere, #210)"
            }
        );
    }
    for (name, value) in overrides {
        info!(name, value, "Overrode parameter");
    }
    info!(
        solar_constant_at_start = parameters.temperature.orbit.solar_constant,
        greenhouse_forcing = parameters.temperature.greenhouse_forcing,
        continental_fraction = parameters.tectonics.continental_fraction,
        ocean_volume = parameters.tectonics.ocean_volume,
        start_carbon = parameters.carbon.start_carbon,
        "Planet presets (after the overrides; `--set temperature.solar_constant` does not \
         change the greenhouse forcing)"
    );
    let Parameters {
        tectonics: params,
        erosion,
        climate,
        temperature,
        carbon,
        escape,
    } = parameters;
    let simulation = Simulation::new(mesh, cli.plates(), params, cli.seed);
    let erosion = (!cli.no_erosion).then_some(erosion);
    let mut planet = Planet::new(
        simulation,
        climate,
        temperature,
        carbon,
        escape,
        erosion,
        EARTH_RADIUS,
    );
    planet.track_cover_cohort_from(cli.cover_cohort);
    Ok(planet)
}

/// Runs the simulation, writing snapshots and calling `on_step` with the initial state and after
/// every step, and returns the planet at the end. The simulation stops early, without a final
/// snapshot, if `on_step` breaks. `on_step` also gets the time since its previous call (`None`
/// for the initial state): the time of the step, with the previous update and snapshot, i.e.
/// the pace at which the view gets new states.
fn simulate(
    planet: Planet,
    cli: &Cli,
    mut on_step: impl FnMut(&Planet, Option<Duration>) -> ControlFlow<()>,
) -> anyhow::Result<Planet> {
    let mut run = Run::new(planet, cli)?;
    if on_step(&run.planet, None).is_break() {
        info!("Simulation stopped at the start");
        return Ok(run.planet);
    }
    while let Some(step_time) = run.advance(cli) {
        if on_step(&run.planet, Some(step_time)).is_break() {
            info!(time = run.planet.tectonics().time(), "Simulation stopped");
            return Ok(run.planet);
        }
        run.finish_step(cli)?;
    }
    run.log_finished();
    Ok(run.planet)
}

/// Whether a run of `duration` Myr in steps of `dt` is complete at `time`: it takes
/// `round(duration / dt)` steps (see [`Run`]).
fn is_last_step(time: f64, duration: f64, dt: f64) -> bool {
    time + 0.5 * dt >= (duration / dt).round() * dt
}

/// A simulation run, step by step: [`simulate`] runs it in one loop; the desktop thread of the 3D
/// view and the web worker run it part by part ([`Run::advance_part`]), so that they can take
/// requests of the view in between (see [`pausing`]).
struct Run {
    planet: Planet,
    /// The number of steps of the run and of the last one taken.
    steps: u64,
    step: u64,
    snapshot_every: u64,
    start: Instant,
    previous_ledger: Option<PreviousSnapshot>,
    previous_update: Instant,
    /// The step in progress, if a part of it was taken.
    current: Option<planet::StepInProgress>,
}

impl Run {
    /// Starts a run with the snapshot of the initial state.
    fn new(planet: Planet, cli: &Cli) -> anyhow::Result<Self> {
        let start = Instant::now();
        let mut previous_ledger: Option<PreviousSnapshot> = None;
        #[cfg(not(target_arch = "wasm32"))]
        if cli.plate_log.is_some() {
            for name in ["plate_maps.csv", "plate_sections.csv"] {
                let path = cli.output.join(name);
                if path.exists() {
                    std::fs::remove_file(&path)
                        .with_context(|| format!("removing {}", path.display()))?;
                }
            }
            append_plate_map(&planet, &cli.output.join("plate_maps.csv"))?;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if cli.lake_log_from.is_some() {
            // A new run starts a new log.
            let path = cli.output.join("lakes.csv");
            if path.exists() {
                std::fs::remove_file(&path)
                    .with_context(|| format!("removing {}", path.display()))?;
            }
        }
        snapshot(&planet, cli, &mut previous_ledger)?;
        Ok(Self {
            planet,
            steps: (cli.run_duration() / cli.dt).round() as u64,
            step: 0,
            snapshot_every: ((cli.snapshot_interval / cli.dt).round() as u64).max(1),
            start,
            previous_ledger,
            previous_update: Instant::now(),
            current: None,
        })
    }

    /// Takes the next step and returns the time since the previous one (or since the start),
    /// or `None` if the run is complete.
    fn advance(&mut self, cli: &Cli) -> Option<Duration> {
        loop {
            if let Some(step_time) = self.advance_part(cli)? {
                return Some(step_time);
            }
        }
    }

    /// Takes the next part of a step (see [`planet::Planet::continue_step`]), starting the next
    /// step if none is in progress. Returns `None` if the run is complete, `Some(None)` if the
    /// step is not complete yet, and once it is, the time since the previous step (or since the
    /// start).
    fn advance_part(&mut self, cli: &Cli) -> Option<Option<Duration>> {
        let mut step = match self.current.take() {
            Some(step) => step,
            None if self.is_complete() => return None,
            None => self.planet.begin_step(cli.dt),
        };
        if !self.planet.continue_step(&mut step) {
            self.current = Some(step);
            return Some(None);
        }
        self.step += 1;
        let now = Instant::now();
        Some(Some(
            now - std::mem::replace(&mut self.previous_update, now),
        ))
    }

    /// Whether a step is in progress: the planet is part-way through it.
    fn in_step(&self) -> bool {
        self.current.is_some()
    }

    /// Whether the last step was taken.
    fn is_complete(&self) -> bool {
        self.step >= self.steps
    }

    /// Writes the snapshot of the step just taken if one is due; after the step's update.
    fn finish_step(&mut self, cli: &Cli) -> anyhow::Result<()> {
        if self.step.is_multiple_of(self.snapshot_every) || self.step == self.steps {
            snapshot(&self.planet, cli, &mut self.previous_ledger)?;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(interval) = cli.plate_log {
            let path = cli.output.join("plate_sections.csv");
            append_plate_sections(&self.planet, &path)
                .with_context(|| format!("writing {}", path.display()))?;
            let every = ((interval / cli.dt).round() as u64).max(1);
            if self.step.is_multiple_of(every) || self.step == self.steps {
                let path = cli.output.join("plate_maps.csv");
                append_plate_map(&self.planet, &path)
                    .with_context(|| format!("writing {}", path.display()))?;
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(from) = cli.lake_log_from
            && self.planet.tectonics().time() >= from - 1e-9
        {
            let path = cli.output.join("lakes.csv");
            append_lake_log(&self.planet, &path)
                .with_context(|| format!("writing {}", path.display()))?;
        }
        Ok(())
    }

    fn log_finished(&self) {
        info!("Finished in {:.1?}", self.start.elapsed());
    }
}

/// Logs the composition of the crust (#263): the felsic mass fraction of the crust of
/// continental origin and of the other non-oceanic crust (visible cells, mass-weighted), and the
/// eclogite foundering from continental crust since the last snapshot.
fn log_composition(
    simulation: &tectonics::Simulation,
    statistics: &tectonics::Statistics,
    previous: &MassLedger,
    cell_area: f64,
    years: f64,
) {
    // (felsic mass, mass) of continental-origin and of transitional crust.
    let (mut continental, mut transitional) = ((0.0, 0.0), (0.0, 0.0));
    for cell in 0..simulation.mesh().len() as u32 {
        let crust = simulation.surface_crust(cell);
        let part = if crust.is_continental_origin() {
            &mut continental
        } else if !crust.is_oceanic() {
            &mut transitional
        } else {
            continue;
        };
        part.0 += crust.felsic_mass();
        part.1 += crust.thickness * crust.density;
    }
    let fraction = |(felsic, mass): (f64, f64)| felsic / f64::max(mass, 1e-9);
    info!(
        "    composition: felsic fraction of continental crust {:.3}, of transitional crust \
         {:.3} | eclogite foundering from continental crust {:.2} Gt/yr | arc cumulates \
         foundered (implied) {:.2} Gt/yr | continental crust {:.4e} Gt",
        fraction(continental),
        fraction(transitional),
        (statistics.ledger.foundered_continental - previous.foundered_continental) * cell_area
            / 1e12
            / years,
        (statistics.ledger.arc_cumulates - previous.arc_cumulates) * cell_area / 1e12 / years,
        continental.1 * cell_area / 1e12,
    );
    // The layers of continental crust (#267): mass-weighted felsic fraction of the top and
    // bottom layers and the top layer's share, the mean Moho temperature, and the melt and
    // foundering since the last snapshot.
    let (mut top, mut bottom, mut share, mut moho, mut mass) = (0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut bottom_mass, mut depletion, mut restite, mut source) = (0.0, 0.0, 0.0, 0.0);
    let mut thick_moho = (0.0, 0.0);
    for cell in 0..simulation.mesh().len() as u32 {
        let crust = simulation.surface_crust(cell);
        if !crust.is_continental_origin() {
            continue;
        }
        let m = crust.thickness * crust.density;
        let layers = &crust.layers;
        let upper = layers.share(0);
        top += m * upper * layers.top_felsic();
        share += m * upper;
        let lower = if layers.count() > 1 {
            layers.share(layers.count() - 1)
        } else {
            0.0
        };
        bottom += m * lower * layers.bottom_felsic();
        bottom_mass += m * lower;
        let index = layers.count() - 1;
        restite += m * lower * layers.restite_of(index);
        // The degree of the bottom layers' restite as a whole: melt given up over the source.
        depletion += m * lower * layers.extracted_of(index);
        source += m * lower * (layers.restite_of(index) + layers.extracted_of(index));
        mass += m;
        if crust.moho_temperature.is_finite() {
            moho += m * crust.moho_temperature;
            if crust.thickness > 50e3 {
                thick_moho.0 += crust.moho_temperature;
                thick_moho.1 += 1.0;
            }
        }
    }
    let rate = |now: f64, before: f64| (now - before) * cell_area / 1e12 / years;
    let ledger = &statistics.ledger;
    let bins: Vec<String> = ledger
        .foundered_by_thickness
        .iter()
        .zip(previous.foundered_by_thickness)
        .map(|(now, before)| format!("{:.2}", rate(*now, before)))
        .collect();
    // The mean Moho temperature of continental crust thicker than 50 km, or "none" when there
    // is no such crust (it printed 0 °C before).
    let thick_moho = if thick_moho.1 > 0.0 {
        format!(
            "{:.0} °C ({} cells)",
            thick_moho.0 / thick_moho.1,
            thick_moho.1
        )
    } else {
        "none".to_string()
    };
    info!(
        "    layers: continental top layer felsic {:.3} ({:.2} of the mass), bottom layer felsic \
         {:.3}, restite {:.3}, depletion {:.3} | Moho {:.0} °C, > 50 km {} | felsic melt up {:.2} Gt/yr \
         ({:.2} at the largest melt fraction, {:.2} from restite), mafic melt {:.2} Gt/yr, felsic melt heat ×{:.2} new crust | foundered by column thickness < 40/40–45/45–50/50–55/55–65/> 65 km: {} \
         Gt/yr",
        top / f64::max(share, 1e-9),
        share / f64::max(mass, 1e-9),
        bottom / f64::max(bottom_mass, 1e-9),
        restite / f64::max(bottom_mass, 1e-9),
        depletion / f64::max(source, 1e-30),
        moho / f64::max(mass, 1e-9),
        thick_moho,
        rate(ledger.felsic_melt, previous.felsic_melt),
        rate(ledger.felsic_melt_full, previous.felsic_melt_full),
        rate(ledger.felsic_melt_restite, previous.felsic_melt_restite),
        rate(ledger.mafic_melt, previous.mafic_melt),
        (ledger.felsic_melt_heat - previous.felsic_melt_heat)
            / f64::max(ledger.felsic_melt - previous.felsic_melt, 1e-30),
        bins.join("/"),
    );
    // The lower crust (#277): the lowest share of the mass of continental columns that is
    // Rudnick & Gao's lower crust, and the underplating by decompression melts.
    let (mut lower_felsic, mut lower_restite) = (0.0, 0.0);
    for cell in 0..simulation.mesh().len() as u32 {
        let crust = simulation.surface_crust(cell);
        if !crust.is_continental_origin() {
            continue;
        }
        let m = crust.thickness * crust.density;
        let (felsic, restite) = crust.layers.lower_part(LOWER_CRUST_SHARE);
        lower_felsic += m * felsic;
        lower_restite += m * restite;
    }
    info!(
        "    lower crust (#277): continental lowest {:.1}% of the mass felsic {:.3}, restite {:.3} | \
         underplating {:.2} Gt/yr (rifts {:.2}, foundered roots {:.2}), heat at the Moho {:.3} TW",
        LOWER_CRUST_SHARE * 100.0,
        lower_felsic / f64::max(mass, 1e-9),
        lower_restite / f64::max(mass, 1e-9),
        rate(ledger.underplating, previous.underplating),
        rate(ledger.underplating_rift, previous.underplating_rift),
        rate(
            ledger.underplating_delamination,
            previous.underplating_delamination
        ),
        (ledger.underplating_heat - previous.underplating_heat) * cell_area
            / (years * SECONDS_PER_YEAR)
            / 1e12,
    );
}

/// Share of the mass of continental crust that is its lower crust (Rudnick & Gao 2003: 38.7%),
/// for the lower-crust diagnostic of #277.
const LOWER_CRUST_SHARE: f64 = 0.387;

/// Logs the magmatic volume rates by source since the last snapshot (#106): new sea floor at
/// ridges, arc crust, LIPs and plume tails (km³/yr of crust, gross), and the LIPs emplaced.
fn log_magmatism(
    statistics: &tectonics::Statistics,
    previous: &MassLedger,
    previous_time: f64,
    cell_area: f64,
    years: f64,
) {
    let ledger = &statistics.ledger;
    let rate =
        |now: f64, before: f64, density: f64| (now - before) * cell_area / density / 1e9 / years;
    let lips: Vec<_> = statistics
        .volcanism
        .lips
        .iter()
        .filter(|lip| lip.time > previous_time)
        .collect();
    let volumes: Vec<String> = lips
        .iter()
        .map(|lip| {
            format!(
                "{:.1e}{}",
                lip.volume,
                if lip.continental {
                    " (continental)"
                } else {
                    ""
                }
            )
        })
        .collect();
    info!(
        "    magmatism (km³/yr): ridges {:.2}, arcs {:.2}, LIPs {:.3}, plume tails {:.3} | {} LIPs \
         since the last snapshot{}{} | {} LIPs so far, {:.2e} km³ LIP and {:.2e} km³ tail crust",
        rate(
            ledger.new_sea_floor,
            previous.new_sea_floor,
            OCEANIC_DENSITY
        ),
        rate(ledger.arcs, previous.arcs, ARC_DENSITY),
        rate(ledger.lips, previous.lips, PLUME_CRUST_DENSITY),
        rate(
            ledger.plume_tails,
            previous.plume_tails,
            PLUME_CRUST_DENSITY
        ),
        lips.len(),
        if lips.is_empty() { "" } else { " (km³): " },
        volumes.join(", "),
        statistics.volcanism.lips.len(),
        statistics.volcanism.lip_volume,
        statistics.volcanism.tail_volume,
    );
}

fn snapshot(
    planet: &Planet,
    cli: &Cli,
    previous_ledger: &mut Option<PreviousSnapshot>,
) -> anyhow::Result<()> {
    let simulation = planet.tectonics();
    let planet_statistics = planet.statistics();
    let statistics = &planet_statistics.tectonics;
    let largest_plate = statistics.plate_areas.iter().max().copied().unwrap_or(0);
    let living_plates = statistics.plate_areas.iter().filter(|&&a| a > 0).count();
    info!(
        "t = {:6.1} Myr | continental {:5.1}% | land {:5.1}% | mean ocean age {:5.1} Myr | \
         elevation {:6.0} m ..{:6.0} m, land mean {:5.0} m | mean speed {:4.1} cm/yr | \
         {} plates ({} born, {} gone), largest {:4.1}%, {} plumes",
        statistics.time,
        100.0 * statistics.continental_fraction,
        100.0 * statistics.land_fraction,
        statistics.mean_oceanic_age,
        statistics.min_elevation,
        statistics.max_elevation,
        statistics.mean_land_elevation,
        // rad/Myr × m → cm/yr
        statistics.mean_speed * EARTH_RADIUS * 100.0 / 1e6,
        living_plates,
        statistics.events.births(),
        statistics.events.deaths(),
        100.0 * largest_plate as f64 / simulation.mesh().len() as f64,
        statistics.plumes,
    );
    // rad/Myr × m → cm/yr
    let cm_per_year = EARTH_RADIUS * 100.0 / 1e6;
    info!(
        "    ocean age median {:4.0}, 90% {:4.0}, max {:4.0} Myr | deeper than 6 km {:4.1}%, \
         ocean older than 150 Myr {:4.1}% | \
         speed oceanic {:4.1}, continental {:4.1}, max {:5.1}, 99% {:4.1}, \
         RMS of plates > 1% {:4.1} cm/yr",
        statistics.oceanic_age_percentiles[0],
        statistics.oceanic_age_percentiles[1],
        statistics.oceanic_age_percentiles[2],
        100.0 * statistics.deep_fraction,
        100.0 * statistics.old_ocean_fraction,
        statistics.mean_oceanic_speed * cm_per_year,
        statistics.mean_continental_speed * cm_per_year,
        statistics.max_speed * cm_per_year,
        statistics.speed_p99 * cm_per_year,
        statistics.rms_plate_speed * cm_per_year,
    );
    info!(
        "    sea level {:+.0} m (dry offset; changes by tectonics {:+.0} m, surface processes \
         {:+.0} m; sediment part {:+.0} m) | ocean volume {:.3e} km³ | crust of continental origin {:.1}% of the surface, \
         {:.0}% flooded, freeboard {:.0} m, thickness {:.0}/{:.0}/{:.0} km (10/50/90%), \
         {:.0}% > 50 km",
        statistics.sea_level,
        statistics.sea_level_budget.tectonics,
        statistics.sea_level_budget.total() - statistics.sea_level_budget.tectonics,
        statistics.sediment_sea_level,
        statistics.ocean_volume,
        100.0 * statistics.continental_origin_fraction,
        100.0 * statistics.flooded_continental_fraction,
        statistics.freeboard,
        statistics.continental_thickness[0],
        statistics.continental_thickness[1],
        statistics.continental_thickness[2],
        100.0 * statistics.thick_continental_fraction,
    );
    info!(
        "    boundary motion: relative speed median {:.1} cm/yr, {:.0}% slower than 2 cm/yr | \
         mean |cos| {:.2}, opening/closing {:.0}%, strike-slip {:.0}% | shear/slab-pull power \
         {:.3}",
        statistics.median_relative_speed * cm_per_year,
        100.0 * statistics.slow_boundary_fraction,
        statistics.mean_obliquity_cos,
        100.0 * statistics.normal_motion_fraction,
        100.0 * statistics.strike_slip_fraction,
        statistics.shear_power_ratio,
    );
    let histogram: Vec<String> = statistics
        .age_histogram
        .iter()
        .map(|fraction| format!("{:.0}", 100.0 * fraction))
        .collect();
    info!(
        "    ocean area by age (% per 20 Myr): {} | ≥ 200 Myr {:.1}% ({:.0}% at continents) | \
         sea floor: mean age {:.1} Myr, ≥ 200 Myr {:.2}%, filled ≥ 200 Myr {:.2}% of the surface, \
         oceanic without ridge crust {:.2}% | plates > 1%: {}, \
         boundary ratio {:.2} | old passive margins {:.0} km, {:.3} initiations/Myr, \
         induced {:.3}/Myr",
        histogram.join(" "),
        100.0 * statistics.ancient_ocean_fraction,
        100.0 * statistics.ancient_ocean_at_continents,
        statistics.sea_floor_mean_age,
        100.0 * statistics.ancient_sea_floor_fraction,
        100.0 * statistics.ancient_filled_fraction,
        100.0 * statistics.oceanic_without_floor,
        statistics.plates_above_one_percent,
        statistics.boundary_ratio,
        statistics.old_margin_length,
        statistics.initiation_rate,
        statistics.induced_rate,
    );
    info!(
        "    trenches {:.0} km, ridges {:.0} km, collisions {:.0} km ({:.0} converging, {:.0} diverging) | slab pull {:.2e} N, ridge push {:.2e} N | \
         initiations {}, breakups {}, induced {}, reversals {}, sutures {}, captures {} (+ {} pieces of {} cells; {} cells broke up), consumed {}, merge loss {:.0} km·cells, \
         blocked splits {}, terranes {} ({} cells, {} slab break-offs) | continental contacts made by initiations {:.0} km ({:.0} far) | \
         initiation splits along weak zones {} ({} cut again, {} along the coast), along great circles {}, boundary deviation from a great circle {:.0} km | \
         fracture-zone initiations {}, failed initiations (no division/overriding/subducting part too small) {}/{}/{}, \
         undone initiations (suture/capture/piece/terrane) {}/{}/{}/{}",
        statistics.trench_length,
        statistics.ridge_length,
        statistics.collision_length,
        statistics.collision_converging_length,
        statistics.collision_diverging_length,
        statistics.slab_pull,
        statistics.ridge_push,
        statistics.events.initiations,
        statistics.events.breakups,
        statistics.events.induced_subductions,
        statistics.events.polarity_reversals,
        statistics.events.sutures,
        statistics.events.captures,
        statistics.events.piece_captures,
        statistics.events.captured_piece_cells,
        statistics.events.breakup_cells,
        statistics.events.consumed,
        statistics.events.merge_lost_continental_volume / 1000.0,
        statistics.events.blocked_splits,
        statistics.events.terrane_accretions,
        statistics.events.accreted_terrane_cells,
        statistics.events.slab_breakoffs,
        statistics.events.initiation_contact_km,
        statistics.events.initiation_far_contact_km,
        statistics.events.weak_zone_splits,
        statistics.events.recut_splits,
        statistics.events.coastal_splits,
        statistics.events.great_circle_splits,
        statistics.events.split_deviation_km / statistics.events.measured_splits.max(1) as f64,
        statistics.events.fracture_zone_initiations,
        statistics.events.failed_initiation_reasons[0],
        statistics.events.failed_initiation_reasons[1],
        statistics.events.failed_initiation_reasons[2],
        statistics.events.undone_initiations[0],
        statistics.events.undone_initiations[1],
        statistics.events.undone_initiations[2],
        statistics.events.undone_initiations[3],
    );
    let events = &statistics.events;
    {
        let tallies: Vec<String> = tectonics::SplitCause::ALL
            .iter()
            .zip(&events.splits_by_cause)
            .map(|(cause, tally)| {
                format!(
                    "{} {} ({}/{} at plumes, {}/{} at antipodes, mean distance {:.3}/{:.3} rad; \
                     boundary {}/{}/{}/{}, plates {}/{}/{}/{})",
                    cause.name(),
                    tally.count,
                    tally.near_plume[0],
                    tally.near_plume[1],
                    tally.near_antipode[0],
                    tally.near_antipode[1],
                    tally.plume_distance / tally.count.max(1) as f64,
                    tally.antipode_distance / tally.count.max(1) as f64,
                    tally.boundary[0],
                    tally.boundary[1],
                    tally.boundary[2],
                    tally.boundary[3],
                    tally.plates[0],
                    tally.plates[1],
                    tally.plates[2],
                    tally.plates[3],
                )
            })
            .collect();
        info!(
            "    splits by cause (within {:.3}/{:.3} rad of a plume; continental cells all/belts/fabric/interior fabric): {}",
            tectonics::PLUME_SPLIT_DISTANCES[0],
            tectonics::PLUME_SPLIT_DISTANCES[1],
            tallies.join(" | "),
        );
    }
    {
        // Extension fabric (#54): continental cells marked at least as much as a weak belt,
        // near coasts and margins or deep inside continents (failed rifts, aulacogens).
        let (mut continental, mut margin, mut interior, mut sum) = (0usize, 0usize, 0usize, 0.0);
        for cell in 0..simulation.mesh().len() as u32 {
            let crust = simulation.surface_crust(cell);
            if !crust.is_continental_origin() {
                continue;
            }
            continental += 1;
            sum += crust.rifted;
            if crust.rifted >= tectonics::WEAK_BELT_THRESHOLD {
                if simulation.deep_in_continent(cell) {
                    interior += 1;
                } else {
                    margin += 1;
                }
            }
        }
        let sheet = simulation.sheet_statistics();
        info!(
            "    extension fabric: mean {:.3} on continental crust, ≥ {} on {:.1}% near margins and \
             {:.1}% deep inside continents (of the continental cells) | sheet shortening on fabric \
             {:.1}% of {:.3e}",
            sum / continental.max(1) as f64,
            tectonics::WEAK_BELT_THRESHOLD,
            100.0 * margin as f64 / continental.max(1) as f64,
            100.0 * interior as f64 / continental.max(1) as f64,
            100.0 * sheet.shortening.1 / sheet.shortening.0.max(f64::MIN_POSITIVE),
            sheet.shortening.0,
        );
    }
    log_sediment_reservoirs(&planet_statistics);
    {
        let field = simulation.dynamic_topography();
        let (mut low, mut high) = (0.0f64, 0.0f64);
        let (mut continental, mut oceanic, mut continental_abs) =
            ((0.0, 0usize), (0.0, 0usize), 0.0);
        for (cell, &h) in field.iter().enumerate() {
            low = low.min(h);
            high = high.max(h);
            if simulation
                .surface_crust(cell as u32)
                .is_continental_origin()
            {
                continental.0 += h;
                continental.1 += 1;
                continental_abs += h.abs();
            } else {
                oceanic.0 += h;
                oceanic.1 += 1;
            }
        }
        info!(
            "    dynamic topography (m, dry): {low:+.0} .. {high:+.0} | mean on continental crust \
             {:+.0} (|h| {:.0}), elsewhere {:+.0}",
            continental.0 / continental.1.max(1) as f64,
            continental_abs / continental.1.max(1) as f64,
            oceanic.0 / oceanic.1.max(1) as f64,
        );
    }
    {
        // The mantle's thermal state (#208 phase 3) and the sea floor it makes.
        let flow = simulation.heat_flow();
        let time = simulation.time();
        let (mut oceanic, mut young, mut ridge, mut old) =
            ((0.0, 0usize), (0.0, 0usize), (0.0, 0usize), (0.0, 0usize));
        for cell in 0..simulation.mesh().len() as u32 {
            let crust = simulation.surface_crust(cell);
            if !crust.is_oceanic() {
                continue;
            }
            let age = crust.age(time);
            let depth = simulation.surface_elevation(cell);
            oceanic.0 += crust.thickness;
            oceanic.1 += 1;
            if age < 10.0 {
                young.0 += crust.thickness;
                young.1 += 1;
            }
            if age < 5.0 {
                ridge.0 += depth;
                ridge.1 += 1;
            } else if age >= 100.0 {
                old.0 += depth;
                old.1 += 1;
            }
        }
        let mean = |(sum, count): (f64, usize)| sum / count.max(1) as f64;
        info!(
            "    mantle: T_p {:.1} °C | radiogenic heat mantle {:.1} TW, crust {:.1} TW (×{:.2} \
             today's), core {:.1} TW | loss oceanic {:.1} TW, continental {:.1} TW, Urey ratio \
             {:.2} | surface heat flow {:.1} TW, {:.1} mW/m² | oceanic crust {:.2} km (< 10 Myr \
             {:.2} km), depth < 5 Myr {:.0} m, ≥ 100 Myr {:.0} m",
            simulation.mantle_temperature(),
            flow.mantle_production / 1e12,
            flow.crust / 1e12,
            tectonics::radiogenic_factor(time),
            flow.core / 1e12,
            flow.oceanic / 1e12,
            flow.continental / 1e12,
            flow.urey_ratio(),
            flow.surface() / 1e12,
            flow.mean_surface() * 1e3,
            mean(oceanic) / 1e3,
            mean(young) / 1e3,
            mean(ridge),
            mean(old),
        );
        // The crust's heat production by composition and epoch (#268) and the surface heat
        // flow of continental and other crust (over a 1 Myr window, as in the cell dumps).
        let factors = simulation.crust_heat_factors();
        let flows = simulation.surface_heat_flows(1.0);
        let (mut continental, mut other) = ((0.0, 0usize), (0.0, 0usize));
        for (cell, &q) in flows.iter().enumerate() {
            let sum = if simulation
                .surface_crust(cell as u32)
                .is_continental_origin()
            {
                &mut continental
            } else {
                &mut other
            };
            sum.0 += q;
            sum.1 += 1;
        }
        info!(
            "    crust heat: felsic ×{:.3}, mafic ×{:.3} today's | withheld in the mantle {:.2} TW \
             | surface heat flow continental {:.1} mW/m², other {:.1} mW/m²",
            factors.felsic,
            factors.mafic,
            flow.withheld / 1e12,
            mean(continental) * 1e3,
            mean(other) * 1e3,
        );
        log_layer_heat(simulation);
        log_sediment_elements(simulation, &flow);
        let lithosphere = simulation.lithosphere_diagnostics();
        info!(
            "    lithosphere: viscosity ×{:.3} | strength ×{:.2} | slab resistance ×{:.2} (20 \
             Myr), ×{:.2} (80 Myr) [mantle ×{:.3}, bending ×{:.2}, ×{:.2}, drag ×{:.3}] | \
             thermal pull ×{:.3} | unreacted slab ×{:.2} | arc melt ×{:.2} | trenches {} cells, buoyant {:.1}%, mean slab buoyancy {:.3} | lower-plate \
             cells {}, resisting {:.1}%, absolute {:.1}% | megathrust capped {:.1}% of the \
             bending trench cells, pair {:.1}% of the bending | bending {:.1}% of the resisting \
             power | net rotation {:.2} cm/yr",
            lithosphere.viscosity,
            lithosphere.lid_strength,
            lithosphere.bending_young,
            lithosphere.bending_old,
            lithosphere.slab_mantle,
            lithosphere.bend_young,
            lithosphere.bend_old,
            lithosphere.drag,
            lithosphere.thermal,
            lithosphere.unreacted,
            lithosphere.arc_melt,
            lithosphere.trenches,
            100.0 * lithosphere.buoyant_trenches,
            lithosphere.mean_slab_buoyancy,
            lithosphere.lower_plate_cells,
            100.0 * lithosphere.resisting,
            100.0 * lithosphere.resisting_absolute,
            100.0 * lithosphere.megathrust_capped,
            100.0 * lithosphere.megathrust_pair,
            100.0 * lithosphere.bending_power_share,
            lithosphere.net_rotation,
        );
        let suction = simulation.suction_diagnostics();
        if suction.cells > 0 {
            info!(
                "    trench suction: {} cells, mean {:.2e} N/m, net {:.2e} N/m (less resistance \
                 and megathrust pair), rollback {:.2} cm/yr",
                suction.cells, suction.mean_force, suction.mean_net, suction.rollback,
            );
        }
    }
    // Crust mass budget since the last snapshot, in Gt/yr.
    let cell_area =
        4.0 * std::f64::consts::PI * EARTH_RADIUS * EARTH_RADIUS / simulation.mesh().len() as f64;
    let new_crust_cells = statistics.gaps.new_crust_cells;
    let budget = simulation.material_budget();
    if let Some(PreviousSnapshot {
        time: previous_time,
        ledger: previous,
        new_crust_cells: previous_cells,
        opened_area: previous_opened,
        continental_opened_area: previous_continental_opened,
        stretched_cells: previous_stretched,
        budget: previous_budget,
        collision_inflow: previous_inflow,
        trench_sediment: previous_trench,
        wave_erosion: previous_wave,
        sediment_delivered: previous_delivered,
        cover_turnover: previous_cover,
        cover_export: previous_export,
        cover_budget: previous_cover_budget,
        cover_masses: previous_cover_masses,
        sea_level_budget: previous_sea_level,
        metamorphosed: previous_metamorphosed,
        carbonate: previous_carbonate,
    }) = previous_ledger.as_ref()
    {
        let years = (statistics.time - previous_time) * 1e6;
        let sea_level_budget = &statistics.sea_level_budget;
        let terms = [
            (
                "tectonics",
                sea_level_budget.tectonics,
                previous_sea_level.tectonics,
            ),
            (
                "fluvial",
                sea_level_budget.fluvial,
                previous_sea_level.fluvial,
            ),
            (
                "coastal",
                sea_level_budget.coastal,
                previous_sea_level.coastal,
            ),
            (
                "sharing",
                sea_level_budget.sharing,
                previous_sea_level.sharing,
            ),
            (
                "metamorphism",
                sea_level_budget.metamorphism,
                previous_sea_level.metamorphism,
            ),
            ("mantle", sea_level_budget.mantle, previous_sea_level.mantle),
            ("lakes", sea_level_budget.lakes, previous_sea_level.lakes),
            ("escape", sea_level_budget.escape, previous_sea_level.escape),
        ];
        // The water exchanged with the mantle (#235), when it is.
        let mantle_water = (
            "mantle water",
            sea_level_budget.mantle_water,
            previous_sea_level.mantle_water,
        );
        let parts: Vec<String> = terms
            .iter()
            .chain((mantle_water.1 != 0.0).then_some(&mantle_water))
            .map(|(name, now, before)| {
                format!("{name} {now:+.1} | {:+.1}", (now - before) / years * 1e8)
            })
            .collect();
        info!(
            "    sea-level budget (m so far | m per 100 Myr since the last snapshot): {} | \
             total {:+.1} | {:+.1}, unexplained {:+.4} m",
            parts.join(", "),
            sea_level_budget.total(),
            (sea_level_budget.total() - previous_sea_level.total()) / years * 1e8,
            statistics.sea_level_residual,
        );
        let wave = &planet_statistics.wave_erosion;
        let rate = |now: f64, before: f64| (now - before) / years;
        let rivers = rate(planet_statistics.sediment_delivered, *previous_delivered);
        let cliff_bedrock = rate(wave.cliff_bedrock, previous_wave.cliff_bedrock);
        info!(
            "    wave erosion (Gt/yr): cliff sediment {:.3}, cliff bedrock {:.3}, reworked {:.3}, \
             stayed {:.3} | rivers to the sea {:.2}, cliff bedrock {:.1}% of it",
            rate(wave.cliff_sediment, previous_wave.cliff_sediment),
            cliff_bedrock,
            rate(wave.reworked, previous_wave.reworked),
            rate(wave.stayed, previous_wave.stayed),
            rivers,
            100.0 * cliff_bedrock / rivers.max(1e-9),
        );
        log_regolith(planet);
        log_carbonate(planet, previous_carbonate, years);
        log_altered_crust(planet, previous_carbonate, years);
        log_marble(planet, previous_carbonate, years);
        log_mantle(planet);
        let trench = &statistics.trench_sediment;
        info!(
            "    sediment turned into crust (Gt/yr): burial metamorphism {:.2} on continental \
             crust, {:.2} on other crust | trench accretion {:.2} | collision stacking {:.2} | \
             metasediment at trenches: accreted {:.2}, subducted {:.2}",
            (statistics.metamorphosed.0 - previous_metamorphosed.0) / years,
            (statistics.metamorphosed.1 - previous_metamorphosed.1) / years,
            (trench.accreted - previous_trench.accreted) / years,
            (trench.stacked - previous_trench.stacked) / years,
            (trench.metasediment_accreted - previous_trench.metasediment_accreted) / years,
            (trench.metasediment_subducted - previous_trench.metasediment_subducted) / years,
        );
        // Turnover of the continental sedimentary cover: its stock over what leaves it (gross
        // removal by surface processes, net per cell and step, and burial metamorphism).
        let cover = &planet_statistics.cover_turnover;
        let cover_eroded = rate(cover.eroded, previous_cover.eroded);
        let cover_burial = (statistics.metamorphosed.0 - previous_metamorphosed.0) / years;
        let cover_stock = planet_statistics.sediment_stock[0];
        info!(
            "    continental cover: stock {:.3e} Gt | surface processes (net per cell and step, a lower \
             bound of the gross turnover) eroded {:.2}, deposited \
             {:.2} Gt/yr | turnover half-life {:.0} Myr",
            cover_stock,
            cover_eroded,
            rate(cover.deposited, previous_cover.deposited),
            std::f64::consts::LN_2 * cover_stock / (cover_eroded + cover_burial).max(1e-9) / 1e6,
        );
        log_cover_export(
            &planet_statistics.cover_export.since(previous_export),
            &planet_statistics.cover_budget.since(previous_cover_budget),
            planet_statistics.cover_masses[0] - previous_cover_masses[0],
            years,
        );
        if let Some(cohort) = &planet_statistics.cover_cohort {
            log_cover_cohort(cohort, statistics.time);
        }
        info!(
            "    collision stacking (Gt/yr): {:.1} stacked, {:.1} carried in by convergence",
            (statistics.ledger.collision_stacked - previous.collision_stacked) * cell_area
                / 1e12
                / years,
            (statistics.collision_inflow - previous_inflow) / years,
        );
        if let (Some(budget), Some(previous_budget)) = (budget, previous_budget) {
            log_material_budget(&budget, previous_budget, cell_area, years);
        }
        info!(
            "    sea floor production (km²/yr): kinematic {:.2}, created {:.2} | continental \
             opening: kinematic {:.3}, stretched {:.3}",
            (statistics.opened_area - previous_opened) / years,
            (new_crust_cells - previous_cells) as f64 * cell_area / 1e6 / years,
            (statistics.continental_opened_area - previous_continental_opened) / years,
            (statistics.gaps.stretched_cells - previous_stretched) as f64 * cell_area / 1e6 / years,
        );
        let rates: Vec<String> = statistics
            .ledger
            .terms()
            .iter()
            .zip(previous.terms())
            .filter(|((name, _), _)| *name != "total")
            .map(|((name, now), (_, before))| (name, (now - before) * cell_area / 1e12 / years))
            .filter(|(_, rate)| rate.abs() >= 0.005)
            .map(|(name, rate)| format!("{name} {rate:+.2}"))
            .collect();
        info!("    crust mass budget (Gt/yr): {}", rates.join(", "));
        info!(
            "    thickness cap: {} additions did not fit below it since the last snapshot, {} \
             so far | {} additions without receiving crust, {} so far",
            statistics.ledger.additions_lost_events - previous.additions_lost_events,
            statistics.ledger.additions_lost_events,
            statistics.ledger.additions_unplaced_events - previous.additions_unplaced_events,
            statistics.ledger.additions_unplaced_events,
        );
        log_composition(simulation, statistics, previous, cell_area, years);
        log_magmatism(statistics, previous, *previous_time, cell_area, years);
        let trench = &statistics.trench_sediment;
        let arrived: f64 = trench.by_thickness.iter().sum::<f64>()
            - previous_trench.by_thickness.iter().sum::<f64>();
        let shares: Vec<String> = trench
            .by_thickness
            .iter()
            .zip(&previous_trench.by_thickness)
            .map(|(now, before)| format!("{:.0}%", 100.0 * (now - before) / arrived.max(1e-9)))
            .collect();
        info!(
            "    trench sediment {:.1} Gt/yr, {:.0}% accreted, {:.0}% on continental margins, {:.0}% \
             at accretionary margins ({:.0}% of the trench length) | by column (≤ 1, 1–3, 3–5, \
             5–8, > 8 km): {} | upper plates accreted to buoyant arrivals {:.2} Gt/yr",
            arrived / years,
            100.0 * (trench.accreted - previous_trench.accreted) / arrived.max(1e-9),
            100.0 * (trench.on_continental_margins - previous_trench.on_continental_margins)
                / arrived.max(1e-9),
            100.0 * (trench.at_accretionary_margins - previous_trench.at_accretionary_margins)
                / arrived.max(1e-9),
            100.0 * statistics.accretionary_trench_length / statistics.trench_length.max(1e-9),
            shares.join(" "),
            (trench.upper_plate_accreted - previous_trench.upper_plate_accreted) / years,
        );
    }
    *previous_ledger = Some(PreviousSnapshot {
        time: statistics.time,
        ledger: statistics.ledger.clone(),
        new_crust_cells,
        opened_area: statistics.opened_area,
        continental_opened_area: statistics.continental_opened_area,
        stretched_cells: statistics.gaps.stretched_cells,
        budget,
        collision_inflow: statistics.collision_inflow,
        trench_sediment: statistics.trench_sediment.clone(),
        sea_level_budget: statistics.sea_level_budget,
        metamorphosed: statistics.metamorphosed,
        wave_erosion: planet_statistics.wave_erosion,
        sediment_delivered: planet_statistics.sediment_delivered,
        cover_turnover: planet_statistics.cover_turnover,
        cover_export: planet_statistics.cover_export,
        cover_budget: planet_statistics.cover_budget,
        cover_masses: planet_statistics.cover_masses,
        carbonate: carbonate_snapshot(planet),
    });
    let segments = &statistics.segment_events;
    info!(
        "    segments {} ({} with slab; slab at trenches {:.0} km; incipient trenches {:.0} km converging at {:.1} cm/yr, others at {:.1} cm/yr; diffuse zones {:.0} km \
         converging at {:.2} cm/yr; {} shortened, mean {:.0} km, max {:.0} km) | created {}, merged {}, expired {}, \
         flips {}, continental overrides {}, initiation segments {} ({} grew to 300 km), \
         failed initiations {}, resumed subductions {}, localisations {} (stacked before so far {:.0} Gt), \
         subducted at diffuse zones so far {:.0} Gt, weak thrusts {} | unsettled velocity solves {}",
        statistics.segments,
        statistics.slab_segments,
        statistics.mean_slab_length,
        statistics.incipient_trench_length,
        statistics.incipient_convergence,
        statistics.mature_convergence,
        statistics.diffuse_length,
        statistics.diffuse_convergence,
        statistics.shortened_segments,
        statistics.mean_shortening,
        statistics.max_shortening,
        segments.created,
        segments.merged,
        segments.expired,
        segments.flips,
        segments.continental_overrides,
        segments.initiation_segments,
        segments.successful_initiation_segments,
        statistics.events.failed_initiations,
        segments.resumed_subductions,
        segments.localisations,
        segments.transient_stacked * cell_area / 1e12,
        segments.diffuse_subducted * cell_area / 1e12,
        statistics.weak_thrust_segments,
        statistics.unsettled_solves,
    );
    info!(
        "    crust mass (Gt): continental {:.3e}, transitional {:.3e}, oceanic {:.3e}, \
         sediment {:.3e}, felsic {:.3e}, hidden {:.3e} | sediment overfill {:.0} km·cells (terminal fans and \
         deltas {:.0} km·cells), metamorphosed {:.3e} (on other crust {:.3e})",
        statistics.continental_mass,
        statistics.transitional_mass,
        statistics.oceanic_mass,
        statistics.sediment_mass,
        statistics.felsic_mass,
        statistics.hidden_mass,
        planet_statistics.sediment_overfill / 1000.0,
        planet_statistics.terminal_fans / 1000.0,
        statistics.metamorphosed.0 + statistics.metamorphosed.1,
        statistics.metamorphosed.1,
    );
    let sheet = simulation.sheet_statistics();
    info!(
        "    deformation: strain rate ≥ 1e-16/s {:.1}% of the surface (continental {:.1}%, {:.1}% of \
         the continental crust; plate interiors {:.1}%), ≥ 1e-15/s {:.1}% | weak samples {}, \
         blocks {}, speed rms {:.2} max {:.2} cm/yr | solve {} iterations (residual {:.1e}; \
         {:.1} per solve, {} unconverged; {:.1} s solve, {:.1} s transport) | fronts vacated {}, grown {} | splits {} | moved \
         {:.3e} Gt, ledger {:+.3e} Gt | collisions converge at {:.2} cm/yr by the plates' \
         rotations, {:.2} cm/yr at the boundary",
        100.0 * sheet.area_1e16,
        100.0 * sheet.continental_area_1e16,
        100.0 * sheet.continental_share_1e16,
        100.0 * sheet.interior_area_1e16,
        100.0 * sheet.area_1e15,
        sheet.weak_samples,
        sheet.blocks,
        sheet.rms_speed,
        sheet.max_speed,
        sheet.iterations,
        sheet.residual,
        sheet.total_iterations as f64 / sheet.solves.max(1) as f64,
        sheet.unconverged,
        sheet.solve_seconds,
        sheet.transport_seconds,
        sheet.vacated,
        sheet.grown,
        sheet.splits,
        sheet.moved * cell_area / 1e12,
        statistics.ledger.deformation * cell_area / 1e12,
        sheet.collision_convergence.0,
        sheet.collision_convergence.1,
    );
    let breakup = simulation.breakup_statistics();
    info!(
        "    breakup by stress: {} plates broken ({} cells; {} opening, {} closing, the others \
         sliding; {} through a plume), plume sections by overload (< 0.25, < 0.5, < 1, ≥ 1) {:?}, \
         {} plates overloaded at the last analysis (largest overload {:.2}), {:.1} s | plume \
         rifts {} (by the plume's age at onset < 20, < 50, < 100, older: {:?}), rift sections by \
         overload {:?}, {} plates with a propagating rift | creep strain {:.1}",
        breakup.splits,
        breakup.split_cells,
        breakup.opening_splits,
        breakup.closing_splits,
        breakup.plume_splits,
        breakup.plume_overloads,
        breakup.overloaded,
        breakup.max_overload,
        breakup.seconds,
        breakup.rift_splits,
        breakup.rift_onsets,
        breakup.rift_overloads,
        breakup.propagating,
        breakup.creep_strain,
    );
    info!(
        "    plate matching: {} incremental, {} full scans, {:.1} cells searched per plate and \
         cell, {} mismatches | distinct samples: {} cells shared a sample, {:.1}% of them got \
         their own ({:.2} chain steps each), {:.1} s",
        statistics.matching.incremental,
        statistics.matching.full_scans,
        statistics.matching.searched_cells as f64
            / ((statistics.matching.incremental + statistics.matching.full_scans).max(1) as f64
                * simulation.mesh().len() as f64),
        statistics.matching.mismatches,
        statistics.matching.shared,
        100.0 * statistics.matching.separated as f64 / statistics.matching.shared.max(1) as f64,
        statistics.matching.chain_steps as f64 / statistics.matching.separated.max(1) as f64,
        statistics.matching.distinct_seconds,
    );
    info!(
        "    gaps filled: {} new sea floor (so far: mean thickness {:.2} km, {:.2}% thinner than 5 km, \
         {:.3}% thinner than 2 km), {} stretched, {} revealed, {} filled holes, {} shared ({} \
         inside plates), {} holes, {} freed",
        statistics.gaps.new_crust_cells,
        statistics.gaps.new_sea_floor_thickness / statistics.gaps.new_sea_floor_area.max(1.0) / 1e3,
        100.0 * statistics.gaps.new_sea_floor_below_5km
            / statistics.gaps.new_sea_floor_area.max(1.0),
        100.0 * statistics.gaps.new_sea_floor_below_2km
            / statistics.gaps.new_sea_floor_area.max(1.0),
        statistics.gaps.stretched_cells,
        statistics.gaps.revealed_cells,
        statistics.gaps.enclosed_fills,
        statistics.gaps.shared_cells,
        statistics.gaps.interior_shared_cells,
        statistics.gaps.hole_cells,
        statistics.gaps.freed_cells,
    );
    info!(
        "    resampling: {:.1}% of cells show a duplicated sample (at most {} cells), {} enclosed \
         empty spots | continental {:.1}% of cells, {:.1}% by samples",
        100.0 * statistics.duplicated_cell_fraction,
        statistics.max_cells_per_sample,
        statistics.enclosed_empty,
        100.0 * statistics.continental_fraction,
        100.0 * statistics.continental_sample_fraction,
    );
    let sharing = simulation.surface_sharing();
    info!(
        "    surface changes of duplicated samples so far: {:.2}% of the gross change ({:.3e} Gt) \
         to hidden samples, {:.2}% kept (too few hidden samples), {:.3e} Gt found no bedrock",
        100.0 * sharing.to_hidden / sharing.gross.max(1e-30),
        sharing.gross,
        100.0 * sharing.kept / sharing.gross.max(1e-30),
        sharing.clamped,
    );
    let rates = simulation.shared_sample_rates();
    info!(
        "    duplicated samples act once so far: crustal flow {:.2}% of the per-cell request \
         ({:.3e} kg/m² per cell) | subduction erosion {:.0} events, {:.2}% on the eroded samples, \
         {:.2}% on their neighbours",
        100.0 * rates.flow_per_sample / rates.flow_per_cell.max(1e-30),
        rates.flow_per_cell,
        rates.erosion_events,
        100.0 * rates.erosion_per_sample / rates.erosion_events.max(1e-30),
        100.0 * rates.erosion_to_neighbours / rates.erosion_events.max(1e-30),
    );
    info!(
        "    land masses {} ({} specks, largest {:.0}%) | continental crust masses {} ({} specks, \
         largest {:.0}%)",
        statistics.land_masses.count,
        statistics.land_masses.specks,
        100.0 * statistics.land_masses.largest_share,
        statistics.continental_masses.count,
        statistics.continental_masses.specks,
        100.0 * statistics.continental_masses.largest_share,
    );
    info!(
        "    land precipitation {:4.2} m/yr (20–60° {:4.2} m/yr, {:.0}% of land below 0.25 m/yr), \
         runoff {:4.2} m/yr | global precipitation {:4.2}, evaporation {:4.2} m/yr (clipped {:.2}%) | ITCZ {:?}° | \
         largest river {:8.0} m³/s | \
         sediment to ocean {:5.1} km³/yr (shelf {:.1}, slope {:.1}, rise {:.1}, fan {:.1}) | \
         sediment stock (Gt) continental {:.3e}, transitional {:.3e}, oceanic {:.3e}",
        planet_statistics.mean_land_precipitation,
        planet_statistics.midlatitude_land_precipitation,
        100.0 * planet_statistics.arid_land_fraction,
        planet_statistics.land_runoff,
        planet_statistics.global_precipitation,
        planet_statistics.global_evaporation,
        100.0 * planet_statistics.clipped_precipitation,
        planet_statistics
            .itcz
            .iter()
            .map(|l| l.round() as i64)
            .collect::<Vec<_>>(),
        planet_statistics.largest_river / SECONDS_PER_YEAR,
        planet_statistics.sediment_flux / 1e9,
        planet_statistics.sediment_deposition[0] / 1e9,
        planet_statistics.sediment_deposition[1] / 1e9,
        planet_statistics.sediment_deposition[2] / 1e9,
        planet_statistics.sediment_deposition[3] / 1e9,
        planet_statistics.sediment_stock[0],
        planet_statistics.sediment_stock[1],
        planet_statistics.sediment_stock[2],
    );
    let hydrology = &planet_statistics.hydrology;
    let land_cells = hydrology.land_cells.max(1.0);
    let single_sample = planet.endorheic_single_sample_drainage();
    info!(
        "    hydrology: runoff {:.0} km³/yr, to the ocean {:.0} km³/yr, lake evaporation {:.0} \
         km³/yr (into the air {:.0}) | endorheic {:.1}% of land ({:.1}% into single-cell pits, \
         {:.1}% into single-sample depressions; ocean differs from the per-cell surface at {} \
         cells), lakes {:.1}% of land, lake potential evaporation {:.2} m/yr | depressions {}, \
         endorheic {}, with inner sills \
         {} | sediment trapped in lakes {:.2} km³/yr | all closed depressions {} ({:.1}% of \
         land), playas {} ({:.1}% of land)",
        hydrology.runoff / 1e9,
        hydrology.to_ocean / 1e9,
        hydrology.lake_evaporation / 1e9,
        planet_statistics.lake_evaporation_to_air / 1e9,
        100.0 * hydrology.endorheic_cells / land_cells,
        100.0 * hydrology.endorheic_pit_cells / land_cells,
        100.0 * single_sample / land_cells,
        planet.ocean_mismatch(),
        100.0 * hydrology.lake_cells / land_cells,
        hydrology.lake_potential_evaporation / hydrology.lake_cells.max(1e-9),
        hydrology.lakes,
        hydrology.endorheic_lakes,
        hydrology.nested_lakes,
        hydrology.lake_sediment / 1e9,
        hydrology.depressions,
        100.0 * hydrology.depression_cells as f64 / land_cells,
        hydrology.playas,
        100.0 * hydrology.playa_cells as f64 / land_cells,
    );
    // Metres of sea level per m³ of water over the ocean.
    let per_ocean_area = 1.0
        / (planet_statistics.ocean_fraction.max(1e-9) * cell_area * simulation.mesh().len() as f64);
    info!(
        "    inland: below sea level {:.2}% of the surface, ocean {:.2}% | closed depressions \
         below sea level {:.0} cells (lake water on {:.1}), depressions reaching below sea level \
         {} (dry {}) | lake water {:.0} km³ ({:.2} m of sea level) | sea level at a pass: \
         deficit {:.0} km³ ({:.2} m) | depression area changes {:.0} cells",
        100.0 * planet_statistics.below_sea_level_fraction,
        100.0 * planet_statistics.ocean_fraction,
        hydrology.inland_cells,
        hydrology.inland_water_cells,
        hydrology.inland_depressions,
        hydrology.dry_inland_depressions,
        hydrology.lake_volume / 1e9,
        hydrology.lake_volume * per_ocean_area,
        planet_statistics.sea_level_deficit / 1e9,
        planet_statistics.sea_level_deficit * per_ocean_area,
        planet_statistics.inland_change,
    );
    info!(
        "    spill: {} lakes in {} depressions holding water, {} of them with several \
         (inner sills) | sea-fed lakes {} ({:.1} cells covered, sea water {:.0} km³ = {:.2} m \
         of sea level, evaporation beyond their own inflow {:.0} km³/yr, endorheic land into \
         them {:.1}% of land) | poured over sills at the end of the step {:.0} km³ ({:.2} m)",
        hydrology.lake_bodies,
        hydrology.lakes,
        hydrology.split_lakes,
        hydrology.sea_fed_lakes,
        hydrology.sea_fed_cells,
        hydrology.sea_water / 1e9,
        hydrology.sea_water * per_ocean_area,
        hydrology.sea_fed_evaporation / 1e9,
        100.0 * hydrology.endorheic_sea_fed_cells / land_cells,
        hydrology.sea_spill_deficit / 1e9,
        hydrology.sea_spill_deficit * per_ocean_area,
    );
    info!(
        "    temperature global {:5.1} °C, equator {:5.1} °C, poles {:6.1} °C | \
         land seasonal range {:4.1} K | permanently frozen {:4.1}% | planetary albedo {:.4} | heat \
         transport {:+.1}/{:+.1} PW (ocean at 20°N {:+.1}, 20°S {:+.1}) | gyres {:.0} Sv | solar \
         constant {:.1} W/m² | day {:.2} h",
        planet_statistics.global_temperature,
        planet_statistics.equatorial_temperature,
        planet_statistics.polar_temperature,
        planet_statistics.land_seasonal_range,
        100.0 * planet_statistics.frozen_fraction,
        planet_statistics.planetary_albedo,
        planet_statistics.heat_transport[0],
        planet_statistics.heat_transport[1],
        planet_statistics.heat_transport[2],
        planet_statistics.heat_transport[3],
        planet_statistics.gyre_transport,
        planet_statistics.solar_constant,
        planet_statistics.day_length,
    );
    let deep = &planet_statistics.deep_ocean;
    info!(
        "    deep ocean: bottom water {:.2} °C | overturning {:.1} Sv (north {:.1}, south {:.1}) \
         | formation {:.2} / {:.2} °C, low latitudes {:.2} °C | thermocline {:.0} m",
        deep.temperature,
        deep.total_overturning(),
        deep.overturning[0],
        deep.overturning[1],
        deep.formation[0],
        deep.formation[1],
        deep.low_latitudes,
        deep.thermocline,
    );
    let snow = &planet_statistics.snow;
    info!(
        "    snow on land: cover north Jan/Apr/Jul/Oct {:.1}/{:.1}/{:.1}/{:.1}%, south \
         {:.1}/{:.1}/{:.1}/{:.1}% | perennial {:.1}% of land (ice sheet without it {:.1}%, \
         it without ice sheet {:.1}%) | reflects {:.2} W/m² | stored {:.0} km³ ({:.3} m of sea \
         level), snowfall {:.0}, melt {:.0}, glacier flow {:.0} km³/yr | warmest month < 0 °C \
         on {:.1}% of land, {:.0}% of it with ice < 0.5",
        100.0 * snow.cover_north[0],
        100.0 * snow.cover_north[1],
        100.0 * snow.cover_north[2],
        100.0 * snow.cover_north[3],
        100.0 * snow.cover_south[0],
        100.0 * snow.cover_south[1],
        100.0 * snow.cover_south[2],
        100.0 * snow.cover_south[3],
        100.0 * snow.perennial,
        100.0 * snow.ice_sheet_only,
        100.0 * snow.perennial_only,
        snow.radiative_effect,
        snow.storage,
        snow.storage_sea_level,
        snow.snowfall,
        snow.melt,
        snow.overflow,
        100.0 * snow.frozen_summer_land,
        100.0 * snow.frozen_summer_without_ice,
    );
    let sea_ice = &planet_statistics.sea_ice;
    info!(
        "    sea ice (#186): area {:.2}% of the ocean, extent north Mar/Sep {:.2}/{:.2}%, south \
         Mar/Sep {:.2}/{:.2}% | evaporation it prevents {:.4} m/yr | poleward of 60°: \
         precipitation {:.3}, evaporation {:.3} m/yr (ocean {:.3})",
        100.0 * sea_ice.area,
        100.0 * sea_ice.extent_north[0],
        100.0 * sea_ice.extent_north[1],
        100.0 * sea_ice.extent_south[0],
        100.0 * sea_ice.extent_south[1],
        sea_ice.suppressed_evaporation,
        sea_ice.polar_precipitation,
        sea_ice.polar_evaporation,
        sea_ice.polar_ocean_evaporation,
    );
    info!("    {}", planet_statistics.carbon.summary());
    info!("    {}", planet_statistics.aerosol.summary());
    if let Some(escape) = &planet_statistics.escape {
        info!("    {}", escape.summary());
    }

    let (groups, classes) = koppen::land_shares(&koppen::classes(planet));
    // The five most common classes, the more common first (ties by id).
    let mut common: Vec<(usize, f64)> = classes.iter().copied().enumerate().collect();
    common.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    info!(
        "    climate classes of land: A {:.1}%, B {:.1}%, C {:.1}%, D {:.1}%, E {:.1}% | most \
         common {}",
        100.0 * groups[0],
        100.0 * groups[1],
        100.0 * groups[2],
        100.0 * groups[3],
        100.0 * groups[4],
        common
            .iter()
            .take(5)
            .map(|&(index, share)| format!(
                "{} {:.1}%",
                koppen::KoppenClass::ALL[index].code(),
                100.0 * share
            ))
            .collect::<Vec<_>>()
            .join(", "),
    );

    if cli.lake_climate_contrast {
        let contrast = planet.lake_climate_contrast(10);
        let show = |name: &str, (cells, water, land): (usize, planet::SurfaceStats, planet::SurfaceStats)| {
            format!(
                "{name} {cells} cells: annual {:.1} / {:.1} °C, range {:.1} / {:.1} K, frozen {:.0} / {:.0}%",
                water.annual,
                land.annual,
                water.range,
                land.range,
                100.0 * water.frozen,
                100.0 * land.frozen,
            )
        };
        info!(
            "    lake climate (open water / land): {} | {} | {} | {}",
            show("lakes", contrast.lakes),
            show("large lakes", contrast.large_lakes),
            show("land next to large lakes", contrast.near),
            show("land 2-3 cells from them", contrast.around),
        );
    }
    info!("    state hash {:016x}", planet.state_hash());

    #[cfg(not(target_arch = "wasm32"))]
    write_snapshot_files(planet, cli)?;
    #[cfg(target_arch = "wasm32")]
    let _ = cli;
    Ok(())
}

/// Writes the snapshot images (and with `--cell-dump` the cell and mesh CSVs) into `--output`.
/// Not on the web, which has no file system.
#[cfg(not(target_arch = "wasm32"))]
fn write_snapshot_files(planet: &Planet, cli: &Cli) -> anyhow::Result<()> {
    let simulation = planet.tectonics();
    let time = simulation.time().round() as u64;
    if cli.cell_dump {
        let path = cli.output.join(format!("cells_{time:05}.csv"));
        write_cell_dump(planet, &path).with_context(|| format!("writing {}", path.display()))?;
        let path = cli.output.join(format!("boundaries_{time:05}.csv"));
        write_boundary_dump(simulation, &path)
            .with_context(|| format!("writing {}", path.display()))?;
        let path = cli.output.join("mesh.csv");
        if !path.exists() {
            write_mesh_dump(simulation.mesh(), &path)
                .with_context(|| format!("writing {}", path.display()))?;
        }
    }
    for (name, image) in [
        (
            "elevation",
            render::render_elevation(planet, cli.width, cli.river_threshold),
        ),
        ("plates", render::render_plates(simulation, cli.width)),
        (
            "precipitation",
            render::render_precipitation(planet, cli.width),
        ),
        (
            "temperature",
            render::render_temperature(planet, cli.width, &planet.temperature().annual_mean),
        ),
        (
            "temperature_january",
            render::render_temperature(planet, cli.width, &planet.temperature().monthly[0]),
        ),
        (
            "temperature_july",
            render::render_temperature(planet, cli.width, &planet.temperature().monthly[6]),
        ),
    ] {
        let path = cli.output.join(format!("{name}_{time:05}.png"));
        image
            .save(&path)
            .with_context(|| format!("writing {}", path.display()))?;
        debug!(path = %path.display(), "Wrote snapshot");
    }
    Ok(())
}

/// Appends the plate id of every cell to the plate map log (see `Cli::plate_log`).
#[cfg(not(target_arch = "wasm32"))]
fn append_plate_map(planet: &Planet, path: &std::path::Path) -> anyhow::Result<()> {
    use std::io::Write;
    let simulation = planet.tectonics();
    let mut file = std::io::BufWriter::new(
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?,
    );
    write!(file, "{}", simulation.time())?;
    for cell in 0..simulation.mesh().len() as u32 {
        write!(
            file,
            ",{}",
            simulation.plate_id(simulation.owner(cell).plate)
        )?;
    }
    writeln!(file)?;
    Ok(())
}

/// Appends the most overloaded section of every plate to the section log (see
/// `Cli::plate_log`).
#[cfg(not(target_arch = "wasm32"))]
fn append_plate_sections(planet: &Planet, path: &std::path::Path) -> anyhow::Result<()> {
    use std::io::Write;
    let simulation = planet.tectonics();
    let new = !path.exists();
    let mut file = std::io::BufWriter::new(
        std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)?,
    );
    if new {
        writeln!(
            file,
            "time,plate,cells,overload,level_overload,cut_overload,length_km,piece_cells,\
             strength,piece_continental,opening,residual,timer,through_plume,plume_overload,\
             rift_overload,rift_timer,rift_reach_km"
        )?;
    }
    for record in simulation.section_records() {
        writeln!(
            file,
            "{},{},{},{:.4},{:.4},{:.4},{:.0},{},{:.3},{:.3},{:.3},{:.3},{},{},{:.4},{:.4},{},{:.0}",
            simulation.time(),
            record.plate_id,
            record.cells,
            record.overload,
            record.level_overload,
            record.cut_overload,
            record.length_km,
            record.piece_cells,
            record.strength,
            record.piece_continental,
            record.opening,
            record.residual,
            record.timer,
            u8::from(record.through_plume),
            record.plume_overload,
            record.rift_overload,
            record.rift_timer,
            record.rift_reach_km,
        )?;
    }
    Ok(())
}

/// Logs where the material eroded from continental crust went, and the budget of the
/// continental cover by process, over the interval since the last snapshot (#35).
fn log_cover_export(export: &CoverExport, budget: &CoverBudget, stock_change: f64, years: f64) {
    let share = |part: f64| 100.0 * part / export.denudation.max(1e-12);
    let destinations: Vec<String> = EXPORT_DESTINATIONS
        .iter()
        .zip(export.to)
        .map(|(name, to)| format!("{name} {:.0}%", share(to)))
        .collect();
    info!(
        "    continental denudation {:.2} Gt/yr ({:.0}% reworked cover, net per cell and step): {} \
         | unaccounted {:+.1e} Gt/yr",
        export.denudation / years,
        share(export.reworked),
        destinations.join(", "),
        (export.denudation - export.to.iter().sum::<f64>()) / years,
    );
    let terms: Vec<String> = CoverTerm::ALL
        .iter()
        .map(|&term| format!("{} {:+.2}", term.name(), budget.term(term)[0] / years))
        .filter(|part| !part.ends_with(" +0.00") && !part.ends_with(" -0.00"))
        .collect();
    info!(
        "    continental cover budget (Gt/yr; other tectonics is the rest of the stock change): \
         {} | stock change {:+.2}",
        terms.join(", "),
        stock_change / years,
    );
}

/// Logs what is left of the cover cohort, its preservation half-life under both tracers (a lower
/// and an upper bound), and where the rest went (#34, #35).
fn log_cover_cohort(cohort: &CoverCohort, time: f64) {
    let elapsed = time - cohort.start;
    let initial = cohort.initial.max(1e-9);
    let half_life = |left: f64| {
        let left = left / initial;
        if elapsed > 0.0 && left < 1.0 {
            elapsed * std::f64::consts::LN_2 / -math::ln(left.max(1e-12))
        } else {
            f64::INFINITY
        }
    };
    let [mixed, lifo] = cohort.left.on_continents;
    info!(
        "    cover cohort of {:.0} Myr: {:.3e} Gt, left on continental crust {:.1}% well mixed, \
         {:.1}% youngest first ({:.1}% / {:.1}% as sediment anywhere) | preservation half-life \
         {:.0} Myr (well mixed, lower bound) to {:.0} Myr (youngest first, upper bound)",
        cohort.start,
        cohort.initial,
        100.0 * mixed / initial,
        100.0 * lifo / initial,
        100.0 * cohort.left.anywhere[0] / initial,
        100.0 * cohort.left.anywhere[1] / initial,
        half_life(mixed),
        half_life(lifo),
    );
    for (tracer, name) in ["well mixed", "youngest first"].into_iter().enumerate() {
        let fate = cohort_fate(cohort, tracer);
        let parts: Vec<String> = fate
            .iter()
            .map(|(name, mass)| format!("{name} {:.1}", 100.0 * mass / initial))
            .collect();
        info!(
            "    cover cohort fate ({name}, % of it; other tectonics is the rest): {}",
            parts.join(", "),
        );
    }
}

/// Where the cover cohort is now, under the tracer `tracer` (0 well mixed, 1 youngest first),
/// in Gt: it sums to the cohort's initial mass.
fn cohort_fate(cohort: &CoverCohort, tracer: usize) -> Vec<(&'static str, f64)> {
    let removed = |term: CoverTerm| -cohort.budget.term(term)[1 + tracer];
    let left = &cohort.left;
    let mut fate = vec![
        ("on continental crust", left.on_continents[tracer]),
        (
            "sediment on other crust",
            left.anywhere[tracer] - left.on_continents[tracer],
        ),
    ];
    let names = [
        "eroded to continental land",
        "eroded to closed depressions",
        "eroded to flooded continental crust",
        "eroded to ocean basins",
    ];
    fate.extend(names.into_iter().zip(cohort.export.cohort_to[tracer]));
    fate.extend([
        ("metamorphosed", removed(CoverTerm::Metamorphism)),
        ("subducted", removed(CoverTerm::Subducted)),
        ("accreted", removed(CoverTerm::Accreted)),
        ("collision", removed(CoverTerm::Collision)),
        ("subduction erosion", removed(CoverTerm::SubductionErosion)),
        ("other tectonics", removed(CoverTerm::Other)),
    ]);
    fate
}

/// Logs the rates of change of felsic crust and sediment per step phase since the last snapshot.
fn log_material_budget(
    budget: &MaterialBudget,
    previous_budget: &MaterialBudget,
    cell_area: f64,
    years: f64,
) {
    let rate = |now: (f64, f64, f64), before: (f64, f64, f64)| {
        (
            (now.0 - before.0) * cell_area / 1e12 / years,
            (now.1 - before.1) * cell_area / 1e12 / years,
            (now.2 - before.2) * cell_area / 1e12 / years,
        )
    };
    let phases = [
        ("substeps", rate(budget.substeps, previous_budget.substeps)),
        ("flow", rate(budget.flow, previous_budget.flow)),
        ("events", rate(budget.events, previous_budget.events)),
        ("deep", rate(budget.deep, previous_budget.deep)),
        ("surface", rate(budget.surface, previous_budget.surface)),
        (
            "metamorphism",
            rate(budget.metamorphism, previous_budget.metamorphism),
        ),
    ];
    let total = phases.iter().fold((0.0, 0.0, 0.0), |sum, (_, (f, s, fs))| {
        (sum.0 + f, sum.1 + s, sum.2 + fs)
    });
    let parts: Vec<String> = phases
        .iter()
        .map(|(name, (f, s, _))| format!("{name} {f:+.1}/{s:+.1}"))
        .collect();
    info!(
        "    felsic crust/sediment (Gt/yr): {} | net {:+.1}/{:+.1}, together {:+.1}",
        parts.join(", "),
        total.0,
        total.1,
        total.0 + total.1,
    );
    // Felsic crust plus felsic sediment (#267): changes only where mafic material turns felsic
    // or the reverse.
    let conversion: Vec<String> = phases
        .iter()
        .map(|(name, (f, _, fs))| format!("{name} {:+.2}", f + fs))
        .collect();
    info!(
        "    felsic crust + felsic sediment (Gt/yr): {} | net {:+.2}; in transit {:.3e} Gt",
        conversion.join(", "),
        total.0 + total.2,
        budget.transit * cell_area / 1e12,
    );
}

/// Cumulative values at the previous snapshot, for rates over the interval since.
struct PreviousSnapshot {
    time: f64,
    ledger: MassLedger,
    new_crust_cells: usize,
    opened_area: f64,
    continental_opened_area: f64,
    stretched_cells: usize,
    budget: Option<MaterialBudget>,
    collision_inflow: f64,
    trench_sediment: TrenchSediment,
    sea_level_budget: SeaLevelBudget,
    metamorphosed: (f64, f64),
    wave_erosion: WaveErosion,
    sediment_delivered: f64,
    cover_turnover: CoverTurnover,
    cover_export: CoverExport,
    cover_budget: CoverBudget,
    cover_masses: [f64; 3],
    carbonate: CarbonateSnapshot,
}

/// What the carbonate log line (#200) compares with the last snapshot: the precipitation so
/// far, the carbonate subducted so far and the sediment subducted (kg).
#[derive(Clone, Copy)]
struct CarbonateSnapshot {
    stats: crate::planet::CarbonateStats,
    subducted_carbonate: f64,
    subducted_sediment: f64,
    /// The carbon cycle's budget, the altered crust's flows (#234: placed by the sink, eroded,
    /// subducted, stacked; mol) and the subducted crust (kg).
    budget: crate::carbon::CarbonBudget,
    altered: [f64; 4],
    alteration: crate::planet::AlterationStats,
    subducted_crust: f64,
    /// The marble's flows (#233, mol).
    marble: crate::tectonics::MarbleFlows,
}

fn carbonate_snapshot(planet: &Planet) -> CarbonateSnapshot {
    let drivers = planet.tectonics().carbon_drivers();
    CarbonateSnapshot {
        stats: planet.carbonate().stats,
        // The sediment's carbonate (the drivers add the marble, #233).
        subducted_carbonate: planet.tectonics().carbonate_flows().1[0],
        subducted_sediment: drivers.subducted_sediment,
        marble: planet.tectonics().marble_flows(),
        budget: *planet.carbon_budget(),
        altered: {
            let (flows, subducted, stacked) = planet.tectonics().altered_carbon_flows();
            [planet.altered_placed(), flows.eroded, subducted, stacked]
        },
        alteration: planet.alteration_stats(),
        subducted_crust: drivers.subducted_crust,
    }
}

/// Logs the marble carried by the samples (#233) since the last snapshot: the reservoir, where
/// it formed, what heating again, subduction and erosion took from it, what was lost, and where
/// it sits.
fn log_marble(planet: &Planet, previous: &CarbonateSnapshot, years: f64) {
    let marble = planet.marble_partition();
    let Some(inventory) = marble.inventory else {
        return;
    };
    let (now, before) = (planet.tectonics().marble_flows(), &previous.marble);
    let tmol = |now: f64, before: f64| (now - before) / years / 1e12;
    let simulation = planet.tectonics();
    // Marble (mol) and crystalline mass (kg/m²) on crust of continental origin and on other
    // crust; the largest concentration.
    let (mut continental, mut other, mut max) = ([0.0; 2], [0.0; 2], 0.0f64);
    for crust in simulation.crust_samples() {
        max = max.max(crust.carbon.marble);
        let bin = if crust.is_continental_origin() {
            &mut continental
        } else {
            &mut other
        };
        bin[0] += crust.marble_carbon();
        bin[1] += crust.thickness * crust.density;
    }
    // Carbonate mass fraction of the bedrock at the land surface (cells above sea level).
    let (mut land, mut land_cells) = (0.0, 0.0f64);
    for cell in 0..simulation.mesh().len() as u32 {
        if simulation.surface_elevation(cell) >= 0.0 {
            land += simulation.surface_crust(cell).carbon.marble
                * crate::carbonate::CARBONATE_MOLAR_MASS;
            land_cells += 1.0;
        }
    }
    let p = planet.carbon_partition();
    info!(
        "    marble (#233): reservoir {:.3}e18 mol ({:.0}% on crust of continental origin; {:.0}% \
         of the crust's carbonate), lost {:.4}e18 | formed {:.3} Tmol/yr (burial {:.3}, \
         collisions {:.3}, wedges {:.3}) | heated again in collisions {:.3}, decarbonated {:.3} \
         | subducted {:.3}, eroded {:.3} | mol/kg: continental {:.4}, other {:.4}, max sample \
         {:.3}; carbonate in land bedrock {:.3}%",
        inventory / 1e18,
        100.0 * continental[0] / (continental[0] + other[0]).max(1e-30),
        100.0 * p.crust / (p.crust + p.sediment).max(1e-30),
        marble.lost / 1e18,
        tmol(now.formed(), before.formed()),
        tmol(now.burial, before.burial),
        tmol(now.collision, before.collision),
        tmol(now.accretion, before.accretion),
        tmol(now.stacked, before.stacked),
        tmol(now.decarbonated, before.decarbonated),
        tmol(now.subducted, before.subducted),
        tmol(now.eroded, before.eroded),
        continental[0] / continental[1].max(1e-30),
        other[0] / other[1].max(1e-30),
        max,
        100.0 * land / land_cells.max(1.0),
    );
}

/// Logs the carbon of the altered oceanic crust carried by the samples (#234) since the last
/// snapshot: the reservoir, its flows, the arc degassing by origin and the concentrations.
fn log_altered_crust(planet: &Planet, previous: &CarbonateSnapshot, years: f64) {
    if !planet.carbon_params().altered_crust_samples {
        return;
    }
    let now = carbonate_snapshot(planet);
    let tmol = |now: f64, before: f64| (now - before) / years / 1e12;
    let (a, b) = (&now.budget, &previous.budget);
    let altered = planet.altered_partition();
    let inventory = altered.inventory.unwrap_or(0.0);
    let subducted = now.altered[2] - previous.altered[2];
    let crust = now.subducted_crust - previous.subducted_crust;
    // Concentrations (mol/kg) of the samples: the largest, and the mass-weighted mean of the
    // oceanic crust by age (< 20, 20–60, ≥ 60 Myr).
    let simulation = planet.tectonics();
    let time = simulation.time();
    let mut max = 0.0f64;
    let mut by_age = [[0.0; 2]; 3];
    for crust in simulation.crust_samples() {
        max = max.max(crust.carbon.altered);
        if crust.is_oceanic() {
            let age = crust.age(time);
            let bin = if age < 20.0 {
                0
            } else if age < 60.0 {
                1
            } else {
                2
            };
            by_age[bin][0] += crust.altered_carbon();
            by_age[bin][1] += crust.thickness * crust.density;
        }
    }
    let mean = |bin: [f64; 2]| bin[0] / bin[1].max(1e-30);
    info!(
        "    altered sea floor (#234): reservoir {:.3}e18 mol (initial {:.3}e18, lost {:.4}e18) | \
         uptake {:.3} Tmol/yr, eroded {:.4}, subducted {:.3} ({:.4} mol/kg of {:.1} Gt/yr \
         crust), stacked {:.4} | arcs: wedge {:.3}, sediment carbonate {:.3}, altered crust {:.3} \
         Tmol/yr; altered crust to the mantle {:.3} | oceanic crust mol/kg: < 20 Myr {:.4}, \
         20–60 {:.4}, ≥ 60 {:.4}, max sample {:.4}",
        inventory / 1e18,
        altered.initial / 1e18,
        altered.lost / 1e18,
        tmol(now.altered[0], previous.altered[0]),
        tmol(now.altered[1], previous.altered[1]),
        subducted / years / 1e12,
        subducted / crust.max(1e-30),
        crust / years / 1e12,
        tmol(now.altered[3], previous.altered[3]),
        tmol(a.wedge_arcs, b.wedge_arcs),
        tmol(a.carbonate_arcs, b.carbonate_arcs),
        tmol(a.altered_arcs, b.altered_arcs),
        tmol(a.altered_to_mantle, b.altered_to_mantle),
        mean(by_age[0]),
        mean(by_age[1]),
        mean(by_age[2]),
        max,
    );
    // Per m² (#240): the mean of the oceanic samples by age, the largest, and the fullest
    // sample against its capacity at the current alteration depth.
    let params = planet.carbon_params();
    let depth = planet.carbon_state().alteration_depth;
    let mut per_area = [[0.0; 2]; 3];
    let (mut max_area, mut fullest) = (0.0f64, 0.0f64);
    for crust in simulation.crust_samples() {
        if !crust.is_oceanic() {
            continue;
        }
        let carbon = crust.altered_carbon();
        max_area = max_area.max(carbon);
        let capacity = params.alteration_capacity(depth, crust.density, crust.thickness);
        if capacity > 0.0 {
            fullest = fullest.max(carbon / capacity);
        }
        let age = crust.age(time);
        let bin = if age < 20.0 {
            0
        } else if age < 60.0 {
            1
        } else {
            2
        };
        per_area[bin][0] += carbon;
        per_area[bin][1] += 1.0;
    }
    let (s, t) = (&now.alteration, &previous.alteration);
    info!(
        "    altered sea floor per m² (#240): oceanic crust 10⁶ mol/m²: < 20 Myr {:.4}, 20–60 \
         {:.4}, ≥ 60 {:.4}, max sample {:.4}; fullest sample {:.3} of its capacity (alteration depth {:.0} \
         m) | since the last snapshot: spilled {:.3e} mol in {} of {} steps, left in the \
         reservoir {:.3e} mol in {} steps, samples thinner than the alteration depth in {} steps",
        mean(per_area[0]) / 1e6,
        mean(per_area[1]) / 1e6,
        mean(per_area[2]) / 1e6,
        max_area / 1e6,
        fullest,
        depth,
        s.spilled - t.spilled,
        s.spill_steps - t.spill_steps,
        s.steps - t.steps,
        s.unplaced - t.unplaced,
        s.unplaced_steps - t.unplaced_steps,
        s.thin_steps - t.thin_steps,
    );
}

/// Logs the carbonate sediment (#200): its precipitation since the last snapshot by depth,
/// latitude and crust, the saturation, the dissolved load, the carbonate share of the sediment
/// and of what subducted, and the carbon reservoirs with their closure.
fn log_carbonate(planet: &Planet, previous: &CarbonateSnapshot, years: f64) {
    if !planet.carbon_params().carbonate_sediment {
        return;
    }
    let now = carbonate_snapshot(planet);
    let (a, b) = (&now.stats, &previous.stats);
    let to_gt = |kg: f64| kg / 1e12 / years;
    let total = a.new - b.new + a.recycled - b.recycled;
    let share = |x: f64, y: f64| 100.0 * (x - y) / total.max(1e-30);
    let depth: Vec<String> = (0..5)
        .map(|i| format!("{:.0}", share(a.by_depth[i], b.by_depth[i])))
        .collect();
    let latitude: Vec<String> = (0..4)
        .map(|i| format!("{:.0}", share(a.by_latitude[i], b.by_latitude[i])))
        .collect();
    let simulation = planet.tectonics();
    // Carbonate share of the visible sediment by crust.
    let mut fractions = [[0.0; 2]; 3];
    for cell in 0..simulation.mesh().len() as u32 {
        let crust = simulation.surface_crust(cell);
        let class = if crust.is_continental_origin() {
            0
        } else if crust.is_oceanic() {
            2
        } else {
            1
        };
        fractions[class][0] += crust.carbonate();
        fractions[class][1] += crust.sediment;
    }
    let percent = |f: [f64; 2]| 100.0 * f[0] / f[1].max(1e-30);
    let all = [
        fractions.iter().map(|f| f[0]).sum::<f64>(),
        fractions.iter().map(|f| f[1]).sum::<f64>(),
    ];
    let p = planet.carbon_partition();
    let fields = planet.carbonate();
    info!(
        "    carbonate (#200): precipitated {:.3} Gt/yr (new {:.3}, recycled {:.3}) | depth < 20 / \
         20–200 / 200–1000 / 1000–3000 / ≥ 3000 m: {}% | |lat| < 20 / 20–40 / 40–60 / ≥ 60°: {}% \
         | on continental crust {:.0}% | Ω mean {:.2}, max {:.2} (last step), overflow {:.3} | \
         dissolved load {:.3} Gt/yr, unmatched {:.2e} | carbonate in sediment: all {:.1}%, \
         continental {:.1}%, transitional {:.1}%, oceanic {:.1}% | subducted {:.3} Gt/yr of {:.2} \
         Gt/yr sediment ({:.1}%)",
        to_gt(total),
        to_gt(a.new - b.new),
        to_gt(a.recycled - b.recycled),
        depth.join(" / "),
        latitude.join(" / "),
        share(a.on_continental, b.on_continental),
        (a.omega_mass - b.omega_mass) / total.max(1e-30),
        fields.max_omega,
        to_gt(a.overflow - b.overflow),
        to_gt(a.clastic_removed - b.clastic_removed),
        to_gt(a.unmatched - b.unmatched),
        percent(all),
        percent(fractions[0]),
        percent(fractions[1]),
        percent(fractions[2]),
        to_gt(now.subducted_carbonate - previous.subducted_carbonate),
        to_gt(now.subducted_sediment - previous.subducted_sediment),
        100.0 * (now.subducted_carbonate - previous.subducted_carbonate)
            / (now.subducted_sediment - previous.subducted_sediment).max(1e-30),
    );
    let e18 = |mol: f64| mol / 1e18;
    info!(
        "    carbon reservoirs (10¹⁸ mol): exogenic {:.3}, sediment carbonate {:.3}, altered sea \
         floor {:.3}, in crust (marble, wedges) {:.3}, source buffers {:.4} | since the start: \
         from the mantle {:.3}, into the mantle {:.3} (lost with crust {:.4}), reduced gases \
         {:.4}, decarbonation CO₂ {:.3e} kg | closure residual {:.2e} mol ({:.1e} \
         of the reservoirs)",
        e18(p.exogenic),
        e18(p.sediment),
        e18(p.altered_crust),
        e18(p.crust),
        e18(p.buffers),
        e18(p.mantle_degassing),
        e18(p.to_mantle),
        e18(p.lost),
        e18(p.reduced_gases),
        p.decarbonated_co2,
        p.residual,
        p.residual / (p.exogenic + p.sediment + p.altered_crust.abs() + p.crust).max(1e-30),
    );
}

/// The mantle's carbon of the last step (#235), with `mantle.carbon`.
fn log_mantle(planet: &Planet) {
    let params = &planet.carbon_params().mantle;
    if !params.carbon {
        return;
    }
    let state = planet.carbon_state();
    let reference = params.reference_carbon(planet.carbon_params().ridge_carbon);
    let partition = planet.carbon_partition();
    let mantle_temperature = planet.tectonics().mantle_temperature();
    let sources = &state.sources;
    let from_mantle = sources.ridges + state.arc_wedge + sources.plumes;
    info!(
        "    mantle carbon (#235): {:.4e} mol ({:.3} of N_ref {:.3e}; start {:.3e}) | from the \
         mantle {:.2} Tmol/yr, into it {:.2} (net ingassing {:+.2}) | survived decarbonation: \
         altered crust {:.3}, carbonate {:.3} (Höning et al.'s global φ at T_p {:.0} °C: {:.3}) \
         | processed mantle {:.3e} kg/yr | partition: mantle {:.4e} mol",
        state.mantle_carbon,
        state.mantle_carbon / reference,
        reference,
        partition.mantle_initial,
        from_mantle / 1e12,
        state.deep_ingassing / 1e12,
        (state.deep_ingassing - from_mantle) / 1e12,
        state.survived_altered,
        state.survived_carbonate,
        mantle_temperature,
        crate::mantle::honing_share(params, mantle_temperature),
        state.processed_mantle,
        partition.mantle,
    );
}

/// Writes one CSV row per cell: latitude (°), surface elevation (m), rock-equivalent and bulk
/// sediment thickness (m), crust thickness (m), density, felsic fraction and metasediment
/// thickness (m), crust class (0 continental origin, 1 transitional, 2 oceanic), plate, age (Myr),
/// number of cells showing the same sample, whether the cell is at a coast, precipitation (m/yr),
/// discharge (m³/yr), longitude (°), the annual mean, January and July surface temperatures
/// (°C), evaporation or evapotranspiration (m/yr), and January and July precipitation (m/yr),
/// …, the lake depth (m, relative to the end-of-step surface as the erosion sees it), the plate-local index of the
/// crust sample shown, the sample surface (m; what the erosion sees with
/// `erosion.sample_surface`, written whether or not it is on) and the permanent ice cover (sea
/// ice, lake ice or ice sheet, 0 to 1).
#[cfg(not(target_arch = "wasm32"))]
fn write_cell_dump(planet: &Planet, path: &std::path::Path) -> anyhow::Result<()> {
    use std::io::Write;
    let simulation = planet.tectonics();
    let mesh = simulation.mesh();
    let cell_count = mesh.len() as u32;
    let elevation = simulation.surface_elevations();
    // The surface as the erosion sees it (cells showing one sample at one level, #112 b).
    let drain = simulation.sample_surface_elevations();
    let ocean = sea::ocean_mask(
        mesh,
        &elevation,
        simulation.min_sea_fraction(),
        planet.open_sills(),
    );
    // With the load of the water that actually stands on each cell (#127).
    let elevation = planet.surface_elevations();
    let temperature = planet.temperature();
    // Precipitation of the solved month nearest to `month` (0 = January).
    let cycle = planet.water_cycle();
    let month_precipitation = |month: usize, cell: u32| {
        let solved = cycle.monthly_precipitation.len().max(1);
        let slot = (month * solved / 12).min(solved - 1);
        cycle
            .monthly_precipitation
            .get(slot)
            .map_or(0.0, |p| p[cell as usize])
    };
    let regolith = planet.regolith();
    // Surface heat flow (W/m², #208 phase 3) over a 1 Myr window.
    let heat_flow = simulation.surface_heat_flows(1.0);
    // The crust's radiogenic heat of the step, for the felsic heat per layer (#278).
    let heat_params = simulation.eclogite_heat_params();
    let mut shown = hash::HashMap::default();
    for cell in 0..cell_count {
        *shown.entry(simulation.owner(cell)).or_insert(0u32) += 1;
    }
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    writeln!(
        file,
        "cell,lat,elev,sed,bulk,thick,dens,felsic,meta,cls,plate,age,dup,coast,precip,discharge,\
             lon,t_annual,t_jan,t_jul,evap,p_jan,p_jul,orogeny,dyn,orogenic,rifted,strength_age,strength,ocean,strain,dil,u_east,u_north,lake,lake_evap,lake_air,sample,drain,ice,\
             regolith,bare,production,bed_erosion,carbonate,carb_dep,floor_age,top_felsic,bottom_felsic,\
             upper_share,layers,moho_t,sed_mafic,bottom_share,bottom_depl,bottom_restite,layer_parts,\
             craton,heat_flow,excess_melt,layer_heat,sed_hp"
    )?;
    for cell in 0..cell_count {
        let crust = simulation.surface_crust(cell);
        let class = if crust.is_continental_origin() {
            0
        } else if crust.is_oceanic() {
            2
        } else {
            1
        };
        let e = elevation[cell as usize];
        let marine = ocean[cell as usize];
        let coast = mesh
            .neighbors(cell)
            .iter()
            .any(|&m| ocean[m as usize] != marine);
        // Deformation velocity (cm/yr) east and north.
        let r = mesh.vertex(cell);
        let east = glam::DVec3::Z.cross(r).normalize_or_zero();
        let north = r.cross(east);
        let u = simulation.deformation_velocity(cell) * (EARTH_RADIUS * 100.0 / 1e6);
        let (strain, dilatation) = simulation.strain_rate(cell);
        writeln!(
            file,
            "{cell},{:.3},{e:.1},{:.1},{:.1},{:.1},{:.1},{:.3},{:.1},{class},{},{:.1},{},{},{:.4},{:.4e},\
             {:.3},{:.2},{:.2},{:.2},{:.4},{:.4},{:.4},{},{:.1},{:.3},{:.3},{:.1},{:.3},{},{:.3e},{:.3e},\
             {:.3},{:.3},{:.1},{:.4},{:.4},{},{:.1},{:.3},{:.3},{:.3},{:.3e},{:.3e},{:.4},{:.3},{},\
             {:.4},{:.4},{:.4},{},{:.1},{:.4},{:.4},{:.4},{:.4},{},{:.3},{:.4},{:.4},{},{:.4}",
            math::asin(mesh.vertex(cell).z).to_degrees(),
            crust.sediment,
            isostasy::sediment_bulk_thickness(crust.sediment),
            crust.thickness,
            crust.density,
            crust.felsic(),
            crust.metasediment_thickness(),
            simulation.owner(cell).plate,
            crust.age(simulation.time()),
            shown[&simulation.owner(cell)],
            u8::from(coast),
            planet.precipitation()[cell as usize],
            planet.discharge()[cell as usize],
            math::atan2(mesh.vertex(cell).y, mesh.vertex(cell).x).to_degrees(),
            temperature.annual_mean[cell as usize],
            temperature.monthly[0][cell as usize],
            temperature.monthly[6][cell as usize],
            planet.water_cycle().evaporation[cell as usize],
            month_precipitation(0, cell),
            month_precipitation(6, cell),
            if crust.orogeny > tectonics::NO_OROGENY {
                format!("{:.1}", crust.orogeny)
            } else {
                String::new()
            },
            simulation.dynamic_topography()[cell as usize],
            crust.orogenic,
            crust.rifted,
            crust.strength_age(simulation.time()).min(1e4),
            simulation.lithosphere_strength(cell),
            u8::from(marine),
            strain,
            dilatation,
            u.dot(east),
            u.dot(north),
            planet
                .surface_water()
                .lake_depth
                .get(cell as usize)
                .copied()
                .unwrap_or(0.0),
            planet
                .surface_water()
                .lake_evaporation
                .get(cell as usize)
                .copied()
                .unwrap_or(0.0),
            planet
                .water_cycle()
                .lake_evaporation
                .get(cell as usize)
                .copied()
                .unwrap_or(0.0),
            simulation.owner(cell).local,
            drain[cell as usize],
            temperature.ice[cell as usize],
            regolith.thickness[cell as usize],
            regolith.bare[cell as usize],
            regolith.production[cell as usize],
            regolith.bedrock_erosion[cell as usize],
            crust.cohort.carbonate,
            planet.carbonate().deposit[cell as usize],
            crust
                .sea_floor_age(simulation.time())
                .map_or(String::new(), |age| format!("{age:.1}")),
            crust.layers.top_felsic(),
            crust.layers.bottom_felsic(),
            crust.layers.share(0),
            crust.layers.count(),
            crust.moho_temperature,
            crust.cohort.mafic,
            crust.layers.share(crust.layers.count() - 1),
            crust.layers.bottom_depletion(),
            crust.layers.bottom_restite(),
            layer_parts(&crust.layers),
            crust.craton,
            heat_flow[cell as usize],
            crust.excess_melt,
            layer_heat(&heat_params, &crust),
            // The sediment's heat production (#285, µW/m³ of compacted sediment at the grain
            // density; 0 without its element state).
            if crust.sediment > 0.0 {
                simulation.sediment_heat(&crust) * 1e6 * isostasy::SEDIMENT_GRAIN_DENSITY
                    / (crust.sediment * isostasy::SEDIMENT_ROCK_DENSITY)
            } else {
                0.0
            },
        )?;
    }
    file.flush()?;
    Ok(())
}

/// Logs where the felsic heat sits in continental crust (#278): the share of the columns'
/// felsic heat in their top layer, the heat production of the top and bottom layers, the
/// temperature in the middle of the bottom layer (linear geotherm to the lagged Moho), and the
/// heat per felsic mass of the top layer (what erosion takes) and of the whole crust relative to
/// new felsic crust of the epoch.
fn log_layer_heat(simulation: &tectonics::Simulation) {
    let params = simulation.eclogite_heat_params();
    let fresh = params.felsic_heat_production;
    let (mut top, mut all, mut top_thickness, mut bottom, mut bottom_thickness) =
        (0.0, 0.0, 0.0, 0.0, 0.0);
    let (mut top_felsic, mut felsic) = (0.0, 0.0);
    let (mut temperature, mut temperature_weight) = (0.0, 0.0);
    // #284: layer count per column, and the bottom layer's felsic and restite fraction and
    // depletion (by thickness).
    let (mut columns, mut layer_count) = (0.0, 0.0);
    let (mut bottom_felsic, mut bottom_restite, mut bottom_depletion) = (0.0, 0.0, 0.0);
    for cell in 0..simulation.mesh().len() as u32 {
        let crust = simulation.surface_crust(cell);
        if !crust.is_continental_origin() {
            continue;
        }
        let heat = tectonics::felsic_heat_by_layer(&params, &crust);
        let layers = &crust.layers;
        let last = layers.count() - 1;
        let h = crust.thickness;
        columns += 1.0;
        layer_count += layers.count() as f64;
        top += heat[0];
        all += heat.iter().sum::<f64>();
        top_thickness += layers.share(0) * h;
        top_felsic += layers.share(0) * h * layers.felsic_of(0);
        felsic += h * crust.felsic();
        if last > 0 {
            bottom += heat[last];
            bottom_thickness += layers.share(last) * h;
            let weight = layers.share(last) * h;
            bottom_felsic += weight * layers.felsic_of(last);
            bottom_restite += weight * layers.restite_of(last);
            bottom_depletion += weight * layers.depletion_of(last);
        }
        let moho = crust.moho_temperature;
        if moho.is_finite() && h > 0.0 {
            let middle = 1.0 - 0.5 * layers.share(last);
            let weight = layers.share(last) * h;
            temperature += weight * (10.0 + (moho - 10.0) * middle);
            temperature_weight += weight;
        }
    }
    let ratio = |a: f64, b: f64| if b > 0.0 { a / b } else { f64::NAN };
    info!(
        "    crust heat layers: continental top layer {:.3} of the felsic heat, heat production \
         top {:.3} µW/m³, bottom {:.3} µW/m³ (ratio {:.2}) | bottom layer middle {:.0} °C | \
         heat per felsic mass vs new crust: top layer {:.3}, crust {:.3}",
        ratio(top, all),
        ratio(top, top_thickness) * 1e6,
        ratio(bottom, bottom_thickness) * 1e6,
        ratio(ratio(top, top_thickness), ratio(bottom, bottom_thickness)),
        ratio(temperature, temperature_weight),
        ratio(top, top_felsic * fresh),
        ratio(all, felsic * fresh),
    );
    let (merges, changed) = tectonics::take_merge_counts();
    info!(
        "    crust layer merges: continental {:.2} layers per column, bottom layer felsic {:.3}, \
         restite {:.3}, depletion {:.3} | heat-aware merges since the last log {} (pair changed \
         by the heat {:.3})",
        ratio(layer_count, columns),
        ratio(bottom_felsic, bottom_thickness),
        ratio(bottom_restite, bottom_thickness),
        ratio(bottom_depletion, bottom_thickness),
        merges,
        changed,
    );
}

/// Logs the heat-producing elements of the sediment (#285): its heat (TW), that of the
/// continental cells' sediment per volume of compacted sediment (µW/m³, at the grain density)
/// and per felsic mass relative to new felsic crust of the epoch, the mantle's complement held
/// for the sediment and the transit, the felsic sediment mass, and the books (cumulative,
/// as heat at the step's production, TW) with each element's residual relative to what erosion
/// brought in. Only with the sediment's element state.
fn log_sediment_elements(simulation: &tectonics::Simulation, flow: &tectonics::HeatFlow) {
    if !simulation.params().thermal.sediment_elements_active() {
        return;
    }
    let fresh = simulation.eclogite_heat_params().felsic_heat_production;
    let area = simulation.cell_area();
    let (mut heat, mut grains, mut felsic) = (0.0, 0.0, 0.0);
    let mut felsic_all = 0.0;
    for cell in 0..simulation.mesh().len() as u32 {
        let crust = simulation.surface_crust(cell);
        felsic_all += crust.felsic_sediment_mass();
        if !crust.is_continental_origin() {
            continue;
        }
        heat += simulation.sediment_heat(&crust);
        grains +=
            crust.sediment * isostasy::SEDIMENT_ROCK_DENSITY / isostasy::SEDIMENT_GRAIN_DENSITY;
        felsic += crust.felsic_sediment_mass();
    }
    let ratio = |a: f64, b: f64| if b > 0.0 { a / b } else { f64::NAN };
    let books = simulation.sediment_element_budget();
    let tw = |values: [f64; 3]| simulation.element_heat(values) / 1e12;
    let residual: Vec<String> = (0..3)
        .map(|j| format!("{:.2e}", ratio(books.residual[j], books.eroded[j])))
        .collect();
    info!(
        "    sediment elements (#285): sediment heat {:.3} TW | continental sediment {:.3} \
         µW/m³, heat per felsic mass vs new crust {:.3} | withheld for sediment {:.3} TW | felsic \
         sediment {:.3}e9 Gt | books (TW as heat): inventory {:.4}, transit {:.4}, eroded {:.4}, \
         buried {:.4}, stacked {:.4}, accreted {:.4}, subducted {:.4}, subduction-eroded {:.4}, \
         lost {:.4} | residual of eroded U/Th/K {}",
        flow.sediment / 1e12,
        ratio(heat, grains) * 1e6,
        ratio(heat * tectonics::SEDIMENT_HEAT_DENSITY, felsic * fresh),
        flow.withheld_sediment / 1e12,
        felsic_all * area / 1e21,
        tw(books.inventory),
        tw(books.transit),
        tw(books.eroded),
        tw(books.buried),
        tw(books.stacked),
        tw(books.accreted),
        tw(books.subducted),
        tw(books.subduction_eroded),
        tw(books.lost),
        residual.join("/"),
    );
}

/// The felsic heat production of each layer (µW/m³, top first, `;`-separated) for the cell dump
/// (#278; see [`tectonics::felsic_heat_by_layer`]).
fn layer_heat(params: &tectonics::EclogiteParams, crust: &tectonics::Crust) -> String {
    let heat = tectonics::felsic_heat_by_layer(params, crust);
    (0..crust.layers.count())
        .map(|i| {
            let thickness = crust.layers.share(i) * crust.thickness;
            let production = if thickness > 0.0 {
                heat[i] / thickness
            } else {
                0.0
            };
            format!("{:.4}", production * 1e6)
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// The layers of a column for the cell dump (#267): per layer, top first,
/// `share:felsic:restite:extracted`, separated by `;`.
fn layer_parts(layers: &tectonics::Layers) -> String {
    (0..layers.count())
        .map(|i| {
            format!(
                "{:.4}:{:.4}:{:.4}:{:.4}",
                layers.share(i),
                layers.felsic_of(i),
                layers.restite_of(i),
                layers.extracted_of(i)
            )
        })
        .collect::<Vec<_>>()
        .join(";")
}

/// Logs the regolith of the last step (#197): thickness and bare fraction on eroding and
/// accumulating land by climate, the regimes and the bedrock lowering.
fn log_regolith(planet: &Planet) {
    let regolith = planet.regolith();
    let stats = &regolith.stats;
    if stats.land_cells == 0 {
        return;
    }
    let temperature = &planet.temperature().annual_mean;
    let runoff = &planet.water_cycle().runoff;
    let ocean = &planet.surface_water().ocean;
    let quantiles = |filter: &dyn Fn(usize) -> bool| -> String {
        let mut values: Vec<f64> = (0..ocean.len())
            .filter(|&cell| !ocean[cell] && filter(cell))
            .map(|cell| regolith.thickness[cell])
            .collect();
        if values.is_empty() {
            return "-".to_string();
        }
        values.sort_by(f64::total_cmp);
        let at = |q: f64| values[((values.len() - 1) as f64 * q) as usize];
        format!(
            "{:.2}/{:.2}/{:.2} (n {})",
            at(0.1),
            at(0.5),
            at(0.9),
            values.len()
        )
    };
    let total = stats.transport_limited_bedrock
        + stats.weathering_limited_bedrock
        + stats.untransported_bedrock;
    info!(
        "    regolith (rock-equivalent m, 10/50/90%) on land: cold < 0 °C {}, 0–15 °C dry \
         (runoff < 0.1 m/yr) {}, 0–15 °C wet {}, warm ≥ 15 °C dry {}, warm wet {} | cells \
         eroding: transport-limited {}, weathering-limited {} of {} land cells | bedrock \
         lowered (m/Myr per eroding cell): transport-limited {:.1}, weathering-limited {:.1}; \
         share of all bedrock lowering {:.0}% / {:.0}% / {:.0}% under cover or flat",
        quantiles(&|c| temperature[c] < 0.0),
        quantiles(&|c| (0.0..15.0).contains(&temperature[c]) && runoff[c] < 0.1),
        quantiles(&|c| (0.0..15.0).contains(&temperature[c]) && runoff[c] >= 0.1),
        quantiles(&|c| temperature[c] >= 15.0 && runoff[c] < 0.1),
        quantiles(&|c| temperature[c] >= 15.0 && runoff[c] >= 0.1),
        stats.transport_limited_cells,
        stats.weathering_limited_cells,
        stats.land_cells,
        1e6 * stats.transport_limited_bedrock / stats.transport_limited_cells.max(1) as f64,
        1e6 * stats.weathering_limited_bedrock / stats.weathering_limited_cells.max(1) as f64,
        100.0 * stats.transport_limited_bedrock / total.max(1e-30),
        100.0 * stats.weathering_limited_bedrock / total.max(1e-30),
        100.0 * stats.untransported_bedrock / total.max(1e-30),
    );
}

/// Appends the closed depressions of the current step to `path`: the time, then
/// `cell:lake:spill` of every cell in a depression, with the depth (m) of lake water over its
/// floor (zero if dry) and the depth of its floor below the spill level.
#[cfg(not(target_arch = "wasm32"))]
fn append_lake_log(planet: &Planet, path: &std::path::Path) -> anyhow::Result<()> {
    use std::fmt::Write as _;
    use std::io::Write as _;
    let mut line = format!("{:.1}", planet.tectonics().time());
    let water = planet.surface_water();
    for (cell, &spill) in water.spill_depth.iter().enumerate() {
        if water.depression[cell] {
            write!(line, ",{cell}:{:.1}:{spill:.1}", water.lake_depth[cell])?;
        }
    }
    // Cells that were in a depression at the start of the step (before its deposition).
    for (cell, &start) in water.depression_at_start.iter().enumerate() {
        if start {
            write!(line, ",s{cell}")?;
        }
    }
    // Depressions filled to their spill level by sediment in the step, and their cells.
    let hydrology = planet.hydrology();
    write!(
        line,
        ",f:{}:{}",
        hydrology.filled_depressions, hydrology.filled_depression_cells
    )?;
    let mut file = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    writeln!(file, "{line}")?;
    Ok(())
}

/// Writes the plate boundaries as CSV, for analysis: one line per boundary cell and neighbouring
/// plate (see [`tectonics::BoundaryRecord`]), with the angular velocity (rad/Myr) of the cell's
/// plate.
fn write_boundary_dump(
    simulation: &tectonics::Simulation,
    path: &std::path::Path,
) -> anyhow::Result<()> {
    use std::io::Write;
    let omega = simulation.plate_angular_velocities();
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    writeln!(
        file,
        "cell,plate,other,kind,conv,strike,segment,overriding,slab_km,age,oceanic,continental,wx,wy,wz"
    )?;
    let optional = |value: Option<u32>| value.map_or(String::new(), |value| value.to_string());
    for record in simulation.boundary_records() {
        let w = omega[record.plate as usize];
        writeln!(
            file,
            "{},{},{},{},{:.3},{:.3},{},{},{:.0},{:.1},{},{},{:.6},{:.6},{:.6}",
            record.cell,
            record.plate,
            record.other,
            record.kind,
            record.convergence,
            record.strike_slip,
            optional(record.segment),
            optional(record.overriding),
            record.slab_length / 1000.0,
            record.age,
            u8::from(record.oceanic),
            u8::from(record.continental),
            w.x,
            w.y,
            w.z,
        )?;
    }
    Ok(())
}

/// Writes the mesh (cell, position, neighbours separated by `;`) for analysing cell dumps.
#[cfg(not(target_arch = "wasm32"))]
fn write_mesh_dump(mesh: &sphere::SphereMesh, path: &std::path::Path) -> anyhow::Result<()> {
    use std::io::Write;
    let mut file = std::io::BufWriter::new(std::fs::File::create(path)?);
    writeln!(file, "cell,x,y,z,neighbors")?;
    for cell in 0..mesh.len() as u32 {
        let r = mesh.vertex(cell);
        let neighbors: Vec<String> = mesh.neighbors(cell).iter().map(u32::to_string).collect();
        writeln!(
            file,
            "{cell},{:.6},{:.6},{:.6},{}",
            r.x,
            r.y,
            r.z,
            neighbors.join(";")
        )?;
    }
    file.flush()?;
    Ok(())
}

/// Logs where the sediment sits: its parts of the sea level, shelves and low land.
fn log_sediment_reservoirs(statistics: &PlanetStatistics) {
    let r = &statistics.sediment_reservoirs;
    info!(
        "    sediment part of the sea level (m): all {:+.1}, marine {:+.1} | continental land \
         {:+.1}, continental flooded {:+.1}, transitional {:+.1}, oceanic {:+.1}, filled basins \
         {:+.1} ({:.1}% of the surface; metasediment basins {:.1}%), above wave base {:+.1} | \
         with run-formed metasediment \
         {:+.1} | solver/total sediment {:.1}% | metasediment (Gt) on continental basement \
         {:.3e}, on other {:.3e}",
        r.all,
        r.marine,
        r.continental_land,
        r.continental_flooded,
        r.transitional,
        r.oceanic,
        r.filled_basins,
        100.0 * r.filled_basin_fraction,
        100.0 * r.metasediment_basin_fraction,
        r.above_wave_base,
        r.with_metasediment,
        100.0 * r.solver_ratio,
        r.metasediment.0,
        r.metasediment.1,
    );
    if !(0.97..=1.03).contains(&r.solver_ratio) {
        warn!(
            "    the sea-level solve sees {:.1}% of the sediment (hidden and shared samples)",
            100.0 * r.solver_ratio
        );
    }
    info!(
        "    land lower than 10 m {:.1}% of land | shelves (0 to -200 m) {:.1}% of the surface, \
         mean sediment {:.2} km, {:.1}% on oceanic crust, {:.1}% on filled basins",
        100.0 * r.low_land_fraction,
        100.0 * r.shelf_fraction,
        r.shelf_sediment / 1000.0,
        100.0 * r.shelf_on_oceanic,
        100.0 * r.shelf_on_filled_basins,
    );
}

/// Test-only overrides for a start with land at t = 0 (#245): today's ocean instead of the
/// start's 1.25 times as much, under which the continents start mostly flooded, on an altered sea
/// floor, with the CO₂ of the forcing that offsets the faint Sun (+61.8 W/m², ~0.5 bar) instead
/// of the start's inventory, as the removed `--present-day-start` gave (without its generated
/// sediment cover), and today's mantle (1350 °C, #208 phase 3: the start's hot mantle makes thick
/// sea floor that stands higher and floods the continents). For tests of the view that need land
/// or lakes at once; not a start of the simulation. The mantle's carbon (#235) is not a
/// reservoir: its sources are the coefficients' (today's mantle).
#[cfg(test)]
pub(crate) const TODAY_LIKE_START: [&str; 12] = [
    "--set",
    "ocean_volume=1.335e18",
    "--set",
    "thermal.start_temperature=1350",
    "--set",
    "carbon.start_carbon=0",
    "--set",
    "temperature.greenhouse_forcing=61.76337115072935",
    "--set",
    "carbon.unaltered_start=0",
    "--set",
    "mantle.carbon=0",
];

/// The options `args` with [`TODAY_LIKE_START`] after them.
#[cfg(test)]
pub(crate) fn today_like_cli(args: &[&str]) -> Cli {
    Cli::parse_from(
        std::iter::once("world-simulator")
            .chain(args.iter().copied())
            .chain(TODAY_LIKE_START),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs end at 1.2 S₀, 5904 Myr after the start (#212): a time step past it is refused,
    /// a longer run shortened.
    #[test]
    fn a_time_step_longer_than_a_run_is_refused() {
        let cli = Cli::parse_from(["world-simulator", "--dt=6000"]);
        let message = cli.check().unwrap_err().to_string();
        assert!(message.contains("time step"), "{message}");
        let long = Cli::parse_from(["world-simulator", "--duration=7000"]);
        assert_eq!(long.run_duration(), 5904.0);
    }

    /// The start has 1.25 times today's ocean (#208), 40% continental crust and its exogenic
    /// carbon (1.884e21 mol); `--continental-fraction` and `--set` override them, e.g. the
    /// test-only start with today's ocean ([`TODAY_LIKE_START`]).
    #[test]
    fn the_start_and_its_overrides() {
        let start = |args: &[&str]| {
            let cli = Cli::parse_from([&["world-simulator"], args].concat());
            let (parameters, _) = cli.parameters().unwrap();
            (
                parameters.tectonics.continental_fraction,
                parameters.tectonics.ocean_volume / 1.335e18,
            )
        };
        let close =
            |(a, b): (f64, f64), (c, d): (f64, f64)| (a - c).abs() < 1e-12 && (b - d).abs() < 1e-12;
        assert!(close(start(&[]), (0.4, 1.25)));
        let (parameters, _) = Cli::parse_from(["world-simulator"]).parameters().unwrap();
        assert_eq!(parameters.carbon.start_carbon, presets::START_CARBON);
        assert!(parameters.carbon.unaltered_start);
        assert!(close(start(&TODAY_LIKE_START), (0.4, 1.0)));
        let today_like = today_like_cli(&[]);
        let (parameters, _) = today_like.parameters().unwrap();
        assert!(!parameters.carbon.unaltered_start);
        assert_eq!(parameters.carbon.start_carbon, 0.0);
        assert!(close(
            start(&["--continental-fraction", "0.3"]),
            (0.3, 1.25)
        ));
        assert!(close(
            start(&["--set", "ocean_volume=1.335e18"]),
            (0.4, 1.0)
        ));
    }
}
