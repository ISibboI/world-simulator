//! The compact form of a frame: quantised cell attributes in byte planes ([`Planes`]), and the
//! encoding of a frame as a keyframe or as the difference to the previous one, compressed with
//! lz4 ([`encode`], [`decode`]).
//!
//! Each attribute of [`CellInfo`] becomes a channel of 1 or 2 bytes per cell (76 bytes per cell
//! instead of 204, see [`CHANNELS`]). A 2-byte channel is stored as two planes, the low bytes of
//! all cells and then the high bytes, so that the high bytes, which rarely change, form long runs.
//! A delta frame is the byte-wise difference (wrapping) of its planes to those of the previous
//! frame: zero where nothing changed. lz4 then compresses the runs.

use super::super::{CellInfo, GlobalStatus, PlateInfo};

/// The quantisation of one attribute.
#[derive(Debug, Clone, Copy)]
enum Code {
    /// Signed fixed point with this step, 2 bytes; `i16::MIN` is NaN.
    Signed(f32),
    /// Unsigned fixed point with this step, 2 bytes; `u16::MAX` is NaN.
    Unsigned(f32),
    /// Signed fixed point with this step, 1 byte; `i8::MIN` is NaN.
    Signed8(f32),
    /// A share from 0 to 1 in steps of 1/254, 1 byte; 255 is NaN.
    Share,
    /// A non-negative value up to this maximum on a square-root axis in 254 steps, 1 byte; 255
    /// is NaN. Fine near zero, coarser for large values (relative error of about 0.8 % of
    /// `sqrt(max / value)`).
    Root(f32),
    /// ln(1 + value) with this step, 2 bytes, for values spanning many orders of magnitude;
    /// `u16::MAX` is NaN.
    Logarithmic(f32),
    /// A non-negative value on a logarithmic axis from `10^low` over `decades` decades in 253
    /// steps, 1 byte: 0 is zero (and anything below `10^low`), 255 is NaN; for values that span
    /// many orders of magnitude and are zero in most cells (#110).
    Decades { low: f32, decades: f32 },
    /// An integer of up to 16 bits.
    Integer16,
    /// An integer of up to 8 bits (the low 8 bits are kept).
    Integer8,
}

impl Code {
    const fn bytes(self) -> usize {
        match self {
            Code::Share
            | Code::Root(_)
            | Code::Signed8(_)
            | Code::Decades { .. }
            | Code::Integer8 => 1,
            _ => 2,
        }
    }
}

/// The channels in the order of the planes: the attributes of [`CellInfo`] in its order, except
/// the melt term of the strength (#216), which follows the sea-floor age.
const CHANNELS: [Code; 51] = [
    // Elevation: 1 m, ±32 km.
    Code::Signed(1.0),
    // Crust thickness: 10 m, up to 655 km.
    Code::Unsigned(10.0),
    // Lithosphere age: 0.25 Myr, up to 16 Gyr.
    Code::Unsigned(0.25),
    // Sediment: 1 m, up to 65 km.
    Code::Unsigned(1.0),
    // Orogenic share.
    Code::Share,
    // Time since the last orogeny: 0.25 Myr.
    Code::Unsigned(0.25),
    // Thermal and continental terms of the lithosphere strength (shares; the combined strength
    // is good to ~0.005, against a range of 0.05 to 1).
    Code::Share,
    Code::Share,
    // Temperatures (annual, January, July): 0.1 °C.
    Code::Signed(0.1),
    Code::Signed(0.1),
    Code::Signed(0.1),
    // Precipitation (annual, January, July) and potential evaporation: 1 mm/yr, up to 65 m/yr.
    Code::Unsigned(0.001),
    Code::Unsigned(0.001),
    Code::Unsigned(0.001),
    Code::Unsigned(0.001),
    // Evaporation (annual, January, July): 1 byte on a square-root axis up to 8 m/yr (monthly
    // rates of land reach about 6 m/yr in summer): steps of 4 mm/yr at 30 mm/yr (deserts),
    // 11 mm/yr at 0.25 m/yr, 22 mm/yr at 1 m/yr, 31 mm/yr at 2 m/yr. P − E so keeps a few mm/yr
    // where it is small on land, far below a colour step of its scale, and a few per cent over
    // the ocean.
    Code::Root(8.0),
    Code::Root(8.0),
    Code::Root(8.0),
    // Ice share.
    Code::Share,
    // Lake ice of January and July (shares; NaN off the lakes, so zero in the deltas there).
    Code::Share,
    Code::Share,
    // Discharge: 0.6 % relative (the widget shows 3 digits), up to 10^38 m³/yr.
    Code::Logarithmic(1.0 / 170.0),
    // Lake depth: 0.1 % relative (1 mm at 1 m); whether a depression holds a lake is a bit of
    // the drainage.
    Code::Logarithmic(1.0 / 1000.0),
    // Ocean current (east, north): 0.05 m²/s (0.005 Sv per 100 km; the interior of the gyres
    // carries 0.5–2 m²/s), ±1638 m²/s.
    Code::Signed(0.05),
    Code::Signed(0.05),
    // Gyre streamfunction: 0.05 Sv, ±1638 Sv.
    Code::Signed(0.05),
    // Heating by the gyres: 1 W/m², ±32 kW/m².
    Code::Signed(1.0),
    // Wind (annual mean, January, July; east and north): 0.25 m/s, ±31.75 m/s. The climate
    // model's low-level winds reach about 8 m/s (18 m/s with the thermally driven winds), and
    // a quarter of a metre per second is 3 % of the longest arrow.
    Code::Signed8(0.25),
    Code::Signed8(0.25),
    Code::Signed8(0.25),
    Code::Signed8(0.25),
    Code::Signed8(0.25),
    Code::Signed8(0.25),
    // Extension fabric share.
    Code::Share,
    // Plate (clamped to 16 bits), the low 16 bits of the flags, the drainage and the climate
    // class. The flags take 9 bits, so most of their high byte is zero and costs next to nothing
    // after the delta and lz4.
    Code::Integer16,
    Code::Integer16,
    Code::Integer8,
    Code::Integer8,
    // Seismic moment rate (#110): 10⁶ to 10¹⁸ N·m yr⁻¹ km⁻² in steps of 0.047 decades (11 %,
    // against colour classes of a decade).
    Code::Decades {
        low: 6.0,
        decades: 12.0,
    },
    // Magma supply: 10⁻⁶ to 10² mm/yr in steps of 0.032 decades (8 %).
    Code::Decades {
        low: -6.0,
        decades: 8.0,
    },
    // Eruption rate: as the magma supply.
    Code::Decades {
        low: -6.0,
        decades: 8.0,
    },
    // The dominant sources of the three (12 bits).
    Code::Integer16,
    // Sea-floor age: 0.25 Myr, as the lithosphere age.
    Code::Unsigned(0.25),
    // Melt term of the lithosphere strength (#216; a share, as the other terms).
    Code::Share,
    // Felsic fraction of the top and bottom crust layers (#267).
    Code::Share,
    Code::Share,
    // Moho temperature: 0.5 K, ±16000 °C.
    Code::Signed(0.5),
    // Depletion of the bottom crust layer (#267).
    Code::Share,
    // Restite fraction of the bottom crust layer (#267).
    Code::Share,
    // Felsic heat production of the bottom crust layer (#278): 0.001 µW/m³, up to 65.
    Code::Unsigned(0.001),
    // Depth of the dry lithosphere's base (#274): 10 m, up to 655 km, as the crust thickness.
    Code::Unsigned(10.0),
];

/// The channels of the integer attributes: plate, flags, drainage and climate class.
const PLATE: usize = 34;
const FLAGS: usize = 35;
const DRAINAGE: usize = 36;
const CLIMATE_CLASS: usize = 37;
const ACTIVITY: usize = 41;

/// The value of an integer channel of a cell.
fn integer(channel: usize, cell: &CellInfo) -> u16 {
    match channel {
        PLATE => cell.plate.min(u32::from(u16::MAX)) as u16,
        FLAGS => (cell.flags & 0xFFFF) as u16,
        DRAINAGE => (cell.drainage & 0xFF) as u16,
        CLIMATE_CLASS => cell.climate_class.min(0xFF) as u16,
        ACTIVITY => (cell.activity & 0xFFFF) as u16,
        _ => unreachable!("not an integer channel"),
    }
}

/// Bytes per cell of the quantised attributes.
pub const BYTES_PER_CELL: usize = {
    let mut bytes = 0;
    let mut index = 0;
    while index < CHANNELS.len() {
        bytes += CHANNELS[index].bytes();
        index += 1;
    }
    bytes
};

/// The attributes of a cell as the channel values.
fn attributes(cell: &CellInfo) -> [f32; CHANNELS.len()] {
    [
        cell.elevation,
        cell.crust_thickness,
        cell.age,
        cell.sediment,
        cell.orogenic,
        cell.since_orogeny,
        cell.strength_thermal,
        cell.strength_continental,
        cell.temperature,
        cell.temperature_january,
        cell.temperature_july,
        cell.precipitation,
        cell.precipitation_january,
        cell.precipitation_july,
        cell.potential_evaporation,
        cell.evaporation,
        cell.evaporation_january,
        cell.evaporation_july,
        cell.ice,
        cell.lake_ice_january,
        cell.lake_ice_july,
        cell.discharge,
        cell.lake_depth,
        cell.current_east,
        cell.current_north,
        cell.streamfunction,
        cell.gyre_heating,
        cell.wind_east,
        cell.wind_north,
        cell.wind_january_east,
        cell.wind_january_north,
        cell.wind_july_east,
        cell.wind_july_north,
        cell.rifted,
        0.0,
        0.0,
        0.0,
        0.0,
        cell.seismicity,
        cell.magma_supply,
        cell.eruptions,
        0.0,
        cell.sea_floor_age,
        cell.strength_melt,
        cell.top_felsic,
        cell.bottom_felsic,
        cell.moho_temperature,
        cell.bottom_depletion,
        cell.bottom_restite,
        cell.bottom_heat,
        cell.dry_base,
    ]
}

fn quantise(code: Code, value: f32) -> u16 {
    match code {
        Code::Signed(step) => {
            if value.is_nan() {
                return i16::MIN as u16;
            }
            let mut steps = (value / step).round();
            // Below zero stays below zero: an ocean cell just under sea level is not land.
            if value < 0.0 && steps == 0.0 {
                steps = -1.0;
            }
            steps.clamp(-f32::from(i16::MAX), f32::from(i16::MAX)) as i16 as u16
        }
        Code::Unsigned(step) => {
            if value.is_nan() {
                return u16::MAX;
            }
            (value / step).round().clamp(0.0, f32::from(u16::MAX - 1)) as u16
        }
        Code::Signed8(step) => {
            if value.is_nan() {
                return i8::MIN as u8 as u16;
            }
            (value / step)
                .round()
                .clamp(-f32::from(i8::MAX), f32::from(i8::MAX)) as i8 as u8 as u16
        }
        Code::Share => {
            if value.is_nan() {
                return 255;
            }
            (value * 254.0).round().clamp(0.0, 254.0) as u16
        }
        Code::Root(max) => {
            if value.is_nan() {
                return 255;
            }
            ((value.max(0.0) / max).sqrt() * 254.0)
                .round()
                .clamp(0.0, 254.0) as u16
        }
        Code::Logarithmic(step) => {
            if value.is_nan() {
                return u16::MAX;
            }
            // Up to e^88, about the largest f32.
            (value.max(0.0).ln_1p() / step)
                .round()
                .clamp(0.0, (88.0 / step).floor().min(f32::from(u16::MAX - 1))) as u16
        }
        Code::Decades { low, decades } => {
            if value.is_nan() {
                return 255;
            }
            if value <= 0.0 {
                return 0;
            }
            let position = (value.log10() - low) / decades;
            if position < 0.0 {
                0
            } else {
                (1.0 + position * 253.0).round().clamp(1.0, 254.0) as u16
            }
        }
        Code::Integer16 | Code::Integer8 => unreachable!("integers are not quantised"),
    }
}

fn dequantise(code: Code, value: u16) -> f32 {
    match code {
        Code::Signed(step) => {
            let value = value as i16;
            if value == i16::MIN {
                f32::NAN
            } else {
                f32::from(value) * step
            }
        }
        Code::Unsigned(step) => {
            if value == u16::MAX {
                f32::NAN
            } else {
                f32::from(value) * step
            }
        }
        Code::Signed8(step) => {
            let value = value as u8 as i8;
            if value == i8::MIN {
                f32::NAN
            } else {
                f32::from(value) * step
            }
        }
        Code::Share => {
            if value == 255 {
                f32::NAN
            } else {
                f32::from(value) / 254.0
            }
        }
        Code::Root(max) => {
            if value == 255 {
                f32::NAN
            } else {
                (f32::from(value) / 254.0).powi(2) * max
            }
        }
        Code::Logarithmic(step) => {
            if value == u16::MAX {
                f32::NAN
            } else {
                (f32::from(value) * step).exp_m1()
            }
        }
        Code::Decades { low, decades } => match value {
            0 => 0.0,
            255 => f32::NAN,
            _ => 10f32.powf(low + (f32::from(value) - 1.0) / 253.0 * decades),
        },
        Code::Integer16 | Code::Integer8 => unreachable!("integers are not quantised"),
    }
}

/// The quantised attributes of every cell of a frame, plane by plane.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Planes {
    cells: usize,
    bytes: Vec<u8>,
}

impl Planes {
    /// Quantises the attributes of the cells.
    pub fn new(cells: &[CellInfo]) -> Self {
        let count = cells.len();
        let mut bytes = vec![0u8; count * BYTES_PER_CELL];
        for (index, cell) in cells.iter().enumerate() {
            let values = attributes(cell);
            let mut plane = 0;
            for (channel, code) in CHANNELS.iter().enumerate() {
                let value = match code {
                    Code::Integer16 | Code::Integer8 => integer(channel, cell),
                    _ => quantise(*code, values[channel]),
                };
                for byte in 0..code.bytes() {
                    bytes[(plane + byte) * count + index] = (value >> (8 * byte)) as u8;
                }
                plane += code.bytes();
            }
        }
        Self {
            cells: count,
            bytes,
        }
    }

    /// Bytes of the quantised attributes.
    pub fn size(&self) -> usize {
        self.bytes.len()
    }

    /// The attributes of the cells, as far as the quantisation keeps them.
    pub fn cell_infos(&self) -> Vec<CellInfo> {
        let count = self.cells;
        (0..count)
            .map(|index| {
                let mut values = [0u16; CHANNELS.len()];
                let mut plane = 0;
                for (channel, code) in CHANNELS.iter().enumerate() {
                    for byte in 0..code.bytes() {
                        values[channel] |=
                            u16::from(self.bytes[(plane + byte) * count + index]) << (8 * byte);
                    }
                    plane += code.bytes();
                }
                let value = |channel: usize| dequantise(CHANNELS[channel], values[channel]);
                CellInfo {
                    elevation: value(0),
                    crust_thickness: value(1),
                    age: value(2),
                    sediment: value(3),
                    orogenic: value(4),
                    since_orogeny: value(5),
                    strength_thermal: value(6),
                    strength_continental: value(7),
                    temperature: value(8),
                    temperature_january: value(9),
                    temperature_july: value(10),
                    precipitation: value(11),
                    precipitation_january: value(12),
                    precipitation_july: value(13),
                    potential_evaporation: value(14),
                    evaporation: value(15),
                    evaporation_january: value(16),
                    evaporation_july: value(17),
                    ice: value(18),
                    lake_ice_january: value(19),
                    lake_ice_july: value(20),
                    discharge: value(21),
                    lake_depth: value(22),
                    current_east: value(23),
                    current_north: value(24),
                    streamfunction: value(25),
                    gyre_heating: value(26),
                    wind_east: value(27),
                    wind_north: value(28),
                    wind_january_east: value(29),
                    wind_january_north: value(30),
                    wind_july_east: value(31),
                    wind_july_north: value(32),
                    rifted: value(33),
                    climate_class: u32::from(values[CLIMATE_CLASS]),
                    plate: u32::from(values[PLATE]),
                    flags: u32::from(values[FLAGS]),
                    drainage: u32::from(values[DRAINAGE]),
                    seismicity: value(38),
                    magma_supply: value(39),
                    eruptions: value(40),
                    activity: u32::from(values[ACTIVITY]),
                    sea_floor_age: value(42),
                    strength_melt: value(43),
                    top_felsic: value(44),
                    bottom_felsic: value(45),
                    moho_temperature: value(46),
                    bottom_depletion: value(47),
                    bottom_restite: value(48),
                    bottom_heat: value(49),
                    dry_base: value(50),
                }
            })
            .collect()
    }
}

/// Whether a frame stands alone or is the difference to the previous one.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Key,
    Delta,
}

/// The state of a frame as the history keeps it: its time, the global state of the planet
/// (#209), the quantised cells and the angular velocity of every plate (rad/Myr, by plate id).
#[derive(Debug, Clone, PartialEq)]
pub struct State {
    pub time: f64,
    pub global: GlobalStatus,
    pub planes: Planes,
    pub plates: Vec<PlateInfo>,
}

/// Version of the format, the first byte of every frame (21: channel 7 holds the continental
/// strength term of #214 instead of the thinning term; 22: channel 43, the melt term of #216;
/// 23: channels 44–48, the crust layers and the Moho temperature of #267; 24: channel 49, the
/// bottom layer's heat production of #278; 25: channel 50, the dry lithosphere's base of #274).
const VERSION: u8 = 25;
/// Bytes per plate: its rotation (angular velocity), id and orientation.
pub const PLATE_BYTES: usize = 32;
/// Bytes before the compressed part: version, kind, time, cells, plates and the global state
/// (uncompressed, so that the history reads it without decoding the frame, #209).
const HEADER: usize = 2 + 8 + 4 + 4 + GlobalStatus::BYTES;

/// Encodes a frame: as the difference to `previous` (the state of the frame before it, of the
/// same cells), or as a keyframe if there is none.
pub fn encode(state: &State, previous: Option<&State>) -> Vec<u8> {
    let previous = previous.filter(|previous| previous.planes.cells == state.planes.cells);
    let kind = if previous.is_some() {
        Kind::Delta
    } else {
        Kind::Key
    };
    let mut body = Vec::with_capacity(state.plates.len() * PLATE_BYTES + state.planes.bytes.len());
    // Plates are few and their rotations change every step: as they are.
    for plate in &state.plates {
        for component in plate.rotation {
            body.extend_from_slice(&component.to_le_bytes());
        }
        body.extend_from_slice(&plate.id.to_le_bytes());
        for component in plate.orientation {
            body.extend_from_slice(&component.to_le_bytes());
        }
    }
    match previous {
        Some(previous) => body.extend(
            state
                .planes
                .bytes
                .iter()
                .zip(&previous.planes.bytes)
                .map(|(byte, before)| byte.wrapping_sub(*before)),
        ),
        None => body.extend_from_slice(&state.planes.bytes),
    }
    let compressed = lz4_flex::compress(&body);
    let mut frame = Vec::with_capacity(HEADER + compressed.len());
    frame.push(VERSION);
    frame.push(match kind {
        Kind::Key => 0,
        Kind::Delta => 1,
    });
    frame.extend_from_slice(&state.time.to_le_bytes());
    frame.extend_from_slice(&(state.planes.cells as u32).to_le_bytes());
    frame.extend_from_slice(&(state.plates.len() as u32).to_le_bytes());
    frame.extend_from_slice(&state.global.to_bytes());
    frame.extend_from_slice(&compressed);
    frame
}

/// The kind of an encoded frame.
pub fn kind(frame: &[u8]) -> Result<Kind, String> {
    match frame.get(..2) {
        Some([VERSION, 0]) => Ok(Kind::Key),
        Some([VERSION, 1]) => Ok(Kind::Delta),
        _ => Err("not a frame of this version".to_owned()),
    }
}

/// What the header of a frame says: its kind, its time, its size before compression (the
/// plates and the quantised cells) and the global state.
pub fn header(frame: &[u8]) -> Result<(Kind, f64, usize, GlobalStatus), String> {
    let kind = kind(frame)?;
    let header = frame.get(..HEADER).ok_or("truncated frame")?;
    let number = |range: std::ops::Range<usize>| {
        u32::from_le_bytes(header[range].try_into().expect("4 bytes")) as usize
    };
    let time = f64::from_le_bytes(header[2..10].try_into().expect("8 bytes"));
    if !time.is_finite() {
        return Err("a frame without a valid time".to_owned());
    }
    let raw = number(14..18)
        .checked_mul(PLATE_BYTES)
        .zip(number(10..14).checked_mul(BYTES_PER_CELL))
        .and_then(|(plates, cells)| plates.checked_add(cells))
        .ok_or("a frame of an impossible size")?;
    Ok((kind, time, raw, global(header)?))
}

/// The global state in a header.
fn global(header: &[u8]) -> Result<GlobalStatus, String> {
    GlobalStatus::from_bytes(&header[18..HEADER]).ok_or_else(|| "truncated frame".to_owned())
}

/// Decodes a frame: a keyframe alone, a delta frame on the state of the frame before it.
pub fn decode(frame: &[u8], previous: Option<&State>) -> Result<State, String> {
    let kind = kind(frame)?;
    let header = frame.get(..HEADER).ok_or("truncated frame")?;
    let number = |range: std::ops::Range<usize>| {
        u32::from_le_bytes(header[range].try_into().expect("4 bytes")) as usize
    };
    let time = f64::from_le_bytes(header[2..10].try_into().expect("8 bytes"));
    let cells = number(10..14);
    let plates = number(14..18);
    let plate_bytes = plates * PLATE_BYTES;
    let size = plate_bytes + cells * BYTES_PER_CELL;
    let body = lz4_flex::decompress(&frame[HEADER..], size)
        .map_err(|error| format!("corrupt frame: {error}"))?;
    if body.len() != size {
        return Err("frame of the wrong size".to_owned());
    }
    let plates = body[..plate_bytes]
        .as_chunks::<PLATE_BYTES>()
        .0
        .iter()
        .map(|chunk| {
            let word = |at: usize| chunk[at..at + 4].try_into().expect("4 bytes");
            let component = |at: usize| f32::from_le_bytes(word(at));
            PlateInfo {
                rotation: [component(0), component(4), component(8)],
                id: u32::from_le_bytes(word(12)),
                orientation: [component(16), component(20), component(24), component(28)],
            }
        })
        .collect();
    let mut bytes = body[plate_bytes..].to_vec();
    if kind == Kind::Delta {
        let previous = previous
            .filter(|previous| previous.planes.cells == cells)
            .ok_or("a delta frame without the frame before it")?;
        for (byte, before) in bytes.iter_mut().zip(&previous.planes.bytes) {
            *byte = byte.wrapping_add(*before);
        }
    }
    Ok(State {
        time,
        global: global(header)?,
        planes: Planes { cells, bytes },
        plates,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cell(index: usize, time: f32) -> CellInfo {
        let x = index as f32;
        CellInfo {
            elevation: (x * 0.37).sin() * 6000.0 + time,
            crust_thickness: 7000.0 + x * 3.0,
            age: x * 0.1 + time,
            sediment: x * 0.5,
            orogenic: (x * 0.01).fract(),
            rifted: (x * 0.017).fract(),
            since_orogeny: if index.is_multiple_of(3) {
                f32::NAN
            } else {
                x * 0.25
            },
            strength_thermal: (x * 0.013).fract(),
            strength_continental: 1.0 - (x * 0.007).fract(),
            strength_melt: 1.0 - (x * 0.003).fract() * 0.7,
            temperature: (x * 0.1).cos() * 30.0,
            temperature_january: f32::NAN,
            temperature_july: -12.34,
            precipitation: x * 0.001,
            precipitation_january: x * 0.0013,
            precipitation_july: if index.is_multiple_of(4) {
                f32::NAN
            } else {
                x * 0.0007
            },
            potential_evaporation: (x * 0.05).sin().abs() * 2.0,
            evaporation: (x * 0.03).cos().abs() * 2.5,
            evaporation_january: x * 0.004,
            evaporation_july: if index.is_multiple_of(4) {
                f32::NAN
            } else {
                (x * 0.07).sin().abs() * 3.0
            },
            ice: if index.is_multiple_of(5) { 1.0 } else { 0.0 },
            // Lake ice on a third of the cells (NaN on the others), with partial covers.
            lake_ice_january: if index.is_multiple_of(3) {
                (x * 0.017 + time * 0.01).fract()
            } else {
                f32::NAN
            },
            lake_ice_july: if index.is_multiple_of(3) {
                (x * 0.029 + time * 0.01).fract() * 0.5
            } else {
                f32::NAN
            },
            discharge: if index.is_multiple_of(7) {
                0.0
            } else {
                1.0e8 * x
            },
            lake_depth: if index.is_multiple_of(3) {
                0.0
            } else {
                (x * 0.11).sin().abs() * 3000.0
            },
            current_east: if index.is_multiple_of(6) {
                f32::NAN
            } else {
                (x * 0.3).sin() * 80.0
            },
            current_north: (x * 0.2).cos() * 40.0,
            streamfunction: (x * 0.01).sin() * 60.0,
            gyre_heating: (x * 0.07).cos() * 150.0,
            wind_east: (x * 0.11).sin() * 9.0,
            wind_north: (x * 0.13).cos() * 0.7,
            wind_january_east: if index.is_multiple_of(4) {
                f32::NAN
            } else {
                -(x * 0.05).sin() * 50.0
            },
            wind_january_north: (x * 0.17).sin() * 3.0,
            wind_july_east: (x * 0.19).cos() * 7.0,
            wind_july_north: -0.1,
            climate_class: (index % 31) as u32,
            plate: (index % 13) as u32,
            // All flag bits the history keeps (the oceanic bit 6, the felsic bit 7 and the
            // metasediment bit 8 among them).
            flags: (index * 37 % 512) as u32,
            // Every receiver slot (7 is none) and every combination of the bits.
            drainage: (index % 64) as u32,
            seismicity: if index.is_multiple_of(5) {
                0.0
            } else {
                10f32.powf(8.0 + (x * 0.07).sin().abs() * 8.0)
            },
            magma_supply: if index.is_multiple_of(4) {
                0.0
            } else {
                10f32.powf(-4.0 + (x * 0.09).cos().abs() * 5.0)
            },
            eruptions: if index.is_multiple_of(3) {
                0.0
            } else {
                10f32.powf(-5.0 + (x * 0.05).sin().abs() * 5.0)
            },
            activity: (index * 11 % 4096) as u32,
            sea_floor_age: if index.is_multiple_of(3) {
                f32::NAN
            } else {
                x * 0.37 % 600.0
            },
            top_felsic: (index % 11) as f32 / 10.0,
            bottom_felsic: (index % 5) as f32 / 4.0,
            bottom_depletion: (index % 7) as f32 / 6.0,
            bottom_restite: (index % 9) as f32 / 8.0,
            bottom_heat: (index % 11) as f32 * 0.37,
            moho_temperature: if index.is_multiple_of(4) {
                f32::NAN
            } else {
                300.0 + 1.3 * x
            },
            dry_base: if index.is_multiple_of(5) {
                f32::NAN
            } else {
                (x * 731.0) % 300e3
            },
        }
    }

    fn cells(count: usize, time: f32) -> Vec<CellInfo> {
        (0..count).map(|index| cell(index, time)).collect()
    }

    /// Half a step of `Code::Root(8.0)` at a value (bounded by the steps either side of it).
    fn root_tolerance(value: f32) -> f32 {
        let step = (value.max(0.0) / 8.0).sqrt() * 254.0;
        let at = |q: f32| (q.clamp(0.0, 254.0) / 254.0).powi(2) * 8.0;
        0.5 * (at(step.ceil() + 1.0) - at(step.floor() - 1.0)) / 2.0
    }

    /// Whether `decoded` is `original` within the resolution of the quantisation.
    fn assert_close(original: &CellInfo, decoded: &CellInfo) {
        let pairs = [
            (original.elevation, decoded.elevation, 1.0),
            (original.crust_thickness, decoded.crust_thickness, 5.0),
            (original.age, decoded.age, 0.125),
            (original.sea_floor_age, decoded.sea_floor_age, 0.125),
            (original.top_felsic, decoded.top_felsic, 0.5 / 254.0),
            (original.bottom_felsic, decoded.bottom_felsic, 0.5 / 254.0),
            (
                original.bottom_depletion,
                decoded.bottom_depletion,
                0.5 / 254.0,
            ),
            (original.bottom_restite, decoded.bottom_restite, 0.5 / 254.0),
            (original.bottom_heat, decoded.bottom_heat, 0.0005),
            (original.moho_temperature, decoded.moho_temperature, 0.25),
            (original.dry_base, decoded.dry_base, 5.0),
            (original.sediment, decoded.sediment, 0.5),
            (original.orogenic, decoded.orogenic, 0.5 / 254.0),
            (original.rifted, decoded.rifted, 0.5 / 254.0),
            (original.since_orogeny, decoded.since_orogeny, 0.125),
            (
                original.strength_thermal,
                decoded.strength_thermal,
                0.5 / 254.0,
            ),
            (
                original.strength_continental,
                decoded.strength_continental,
                0.5 / 254.0,
            ),
            (original.temperature, decoded.temperature, 0.05),
            (
                original.temperature_january,
                decoded.temperature_january,
                0.05,
            ),
            (original.temperature_july, decoded.temperature_july, 0.05),
            (original.precipitation, decoded.precipitation, 0.0005),
            (
                original.precipitation_january,
                decoded.precipitation_january,
                0.0005,
            ),
            (
                original.precipitation_july,
                decoded.precipitation_july,
                0.0005,
            ),
            (
                original.potential_evaporation,
                decoded.potential_evaporation,
                0.0005,
            ),
            // Half a step of the square-root code at the value.
            (
                original.evaporation,
                decoded.evaporation,
                root_tolerance(original.evaporation),
            ),
            (
                original.evaporation_january,
                decoded.evaporation_january,
                root_tolerance(original.evaporation_january),
            ),
            (
                original.evaporation_july,
                decoded.evaporation_july,
                root_tolerance(original.evaporation_july),
            ),
            (original.ice, decoded.ice, 0.5 / 254.0),
            (
                original.lake_ice_january,
                decoded.lake_ice_january,
                0.5 / 254.0,
            ),
            (original.lake_ice_july, decoded.lake_ice_july, 0.5 / 254.0),
            // A full step: small negative values keep their sign (one step below zero).
            (original.current_east, decoded.current_east, 0.05),
            (original.current_north, decoded.current_north, 0.05),
            (original.streamfunction, decoded.streamfunction, 0.05),
            (original.gyre_heating, decoded.gyre_heating, 1.0),
            (original.wind_east, decoded.wind_east, 0.125),
            (original.wind_north, decoded.wind_north, 0.125),
            // Beyond the range: clamped.
            (
                original.wind_january_east.clamp(-31.75, 31.75),
                decoded.wind_january_east,
                0.125,
            ),
            (
                original.wind_january_north,
                decoded.wind_january_north,
                0.125,
            ),
            (original.wind_july_east, decoded.wind_july_east, 0.125),
            (original.wind_july_north, decoded.wind_july_north, 0.125),
        ];
        for (index, (a, b, tolerance)) in pairs.into_iter().enumerate() {
            if a.is_nan() {
                assert!(b.is_nan(), "attribute {index}: {a} → {b}");
            } else {
                assert!(
                    (a - b).abs() <= tolerance * 1.001,
                    "attribute {index}: {a} → {b}"
                );
            }
        }
        let relative = (original.discharge - decoded.discharge).abs() / original.discharge.max(1.0);
        assert!(
            relative < 5e-3,
            "{} → {}",
            original.discharge,
            decoded.discharge
        );
        let relative =
            (original.lake_depth - decoded.lake_depth).abs() / original.lake_depth.max(1.0);
        assert!(
            relative < 6e-4,
            "{} → {}",
            original.lake_depth,
            decoded.lake_depth
        );
        assert_eq!(original.plate, decoded.plate);
        assert_eq!(original.flags, decoded.flags);
        assert_eq!(original.climate_class, decoded.climate_class);
        assert_eq!(original.drainage, decoded.drainage);
        assert_eq!(original.activity, decoded.activity);
        // Half a step of the logarithmic codes: 0.024 and 0.016 decades; zero stays zero.
        for (a, b, step) in [
            (original.seismicity, decoded.seismicity, 12.0 / 253.0),
            (original.magma_supply, decoded.magma_supply, 8.0 / 253.0),
            (original.eruptions, decoded.eruptions, 8.0 / 253.0),
        ] {
            if a == 0.0 {
                assert_eq!(b, 0.0);
            } else {
                assert!(
                    (a.log10() - b.log10()).abs() <= 0.5 * step * 1.01,
                    "{a} → {b}"
                );
            }
        }
        // Land stays land and sea stays sea, lakes stay lakes (#128).
        assert_eq!(original.elevation >= 0.0, decoded.elevation >= 0.0);
        assert_eq!(original.is_sea(), decoded.is_sea());
        assert_eq!(original.is_water(), decoded.is_water());
    }

    #[test]
    fn quantisation_keeps_the_attributes_within_their_resolution() {
        let original = cells(500, 0.0);
        let decoded = Planes::new(&original).cell_infos();
        assert_eq!(decoded.len(), original.len());
        for (original, decoded) in original.iter().zip(&decoded) {
            assert_close(original, decoded);
        }
        assert_eq!(BYTES_PER_CELL, 76);
    }

    #[test]
    fn extremes_are_clamped_and_sea_level_is_kept() {
        let mut extreme = cell(1, 0.0);
        extreme.elevation = -0.2;
        extreme.crust_thickness = 1e9;
        extreme.precipitation = -1.0;
        extreme.discharge = f32::INFINITY;
        extreme.evaporation = 12.0;
        extreme.evaporation_january = -0.1;
        extreme.evaporation_july = 1e-7;
        let decoded = Planes::new(&[extreme]).cell_infos()[0];
        assert_eq!(decoded.evaporation, 8.0);
        assert_eq!(decoded.evaporation_january, 0.0);
        assert_eq!(decoded.evaporation_july, 0.0);
        assert!(decoded.elevation < 0.0);
        assert_eq!(decoded.crust_thickness, 10.0 * f32::from(u16::MAX - 1));
        assert_eq!(decoded.precipitation, 0.0);
        assert!(decoded.discharge.is_finite() && decoded.discharge > 1e16);
        let mut zero = extreme;
        zero.elevation = 0.0;
        assert_eq!(Planes::new(&[zero]).cell_infos()[0].elevation, 0.0);
    }

    #[test]
    fn frames_round_trip_as_keyframes_and_deltas() {
        let states: Vec<State> = (0..5)
            .map(|step| State {
                time: f64::from(step),
                global: GlobalStatus {
                    temperature: 14.0 + step as f32,
                    ..crate::viewer::global::example()
                },
                planes: Planes::new(&cells(300, step as f32)),
                plates: vec![
                    PlateInfo {
                        rotation: [0.01 * step as f32, 0.0, -0.02],
                        id: step as u32 * 3,
                        orientation: [0.1, -0.2, 0.3 * step as f32, 0.9],
                    };
                    4
                ],
            })
            .collect();
        let mut previous: Option<State> = None;
        for state in &states {
            let frame = encode(state, previous.as_ref());
            assert_eq!(
                kind(&frame).unwrap(),
                if previous.is_some() {
                    Kind::Delta
                } else {
                    Kind::Key
                }
            );
            let decoded = decode(&frame, previous.as_ref()).unwrap();
            assert_eq!(&decoded, state);
            // The header carries the time and the global state.
            let (_, time, _, global) = header(&frame).unwrap();
            assert_eq!((time, global), (state.time, state.global));
            // A delta frame cannot be decoded alone.
            if previous.is_some() {
                assert!(decode(&frame, None).is_err());
            }
            previous = Some(decoded);
        }
        // Another number of cells (a restart) starts with a keyframe.
        let other = State {
            time: 0.0,
            global: crate::viewer::global::example(),
            planes: Planes::new(&cells(10, 0.0)),
            plates: Vec::new(),
        };
        let frame = encode(&other, previous.as_ref());
        assert_eq!(kind(&frame).unwrap(), Kind::Key);
        assert!(decode(&frame[..frame.len() - 1], None).is_err());
        assert!(decode(&[], None).is_err());
    }

    #[test]
    fn unchanged_frames_compress_to_almost_nothing() {
        let state = State {
            time: 1.0,
            global: crate::viewer::global::example(),
            planes: Planes::new(&cells(10_000, 0.0)),
            plates: vec![
                PlateInfo {
                    rotation: [0.0; 3],
                    id: 1,
                    orientation: [0.0, 0.0, 0.0, 1.0],
                };
                12
            ],
        };
        let key = encode(&state, None);
        let delta = encode(&state, Some(&state));
        // lz4 compresses runs of zeros at most about 255:1.
        assert!(
            delta.len() < 10_000 * BYTES_PER_CELL / 200,
            "{} bytes",
            delta.len()
        );
        assert!(key.len() > delta.len());
    }

    /// Measures the sizes of real frames (`cargo test --release frame_sizes -- --ignored
    /// --nocapture`, with `FRAME_SIZES_SUBDIVISIONS` and `FRAME_SIZES_STEPS`): raw, keyframe,
    /// delta frames, and the compressed size of each channel's delta, for `results.md`.
    #[test]
    #[ignore]
    fn frame_sizes() {
        use clap::Parser;
        let variable = |name: &str, default: u32| {
            std::env::var(name)
                .ok()
                .and_then(|value| value.parse().ok())
                .unwrap_or(default)
        };
        let subdivisions = variable("FRAME_SIZES_SUBDIVISIONS", 5);
        let steps = variable("FRAME_SIZES_STEPS", 100);
        let cli = crate::Cli::parse_from([
            "world-simulator".to_owned(),
            format!("--subdivisions={subdivisions}"),
        ]);
        let mut planet = crate::build_planet(&cli).unwrap();
        let state = |planet: &crate::planet::Planet| {
            let cells = crate::viewer::cell_infos(planet);
            let plates = crate::viewer::fields::plate_infos(planet);
            State {
                time: planet.tectonics().time(),
                global: GlobalStatus::of(planet, &cells, &plates),
                planes: Planes::new(&cells),
                plates,
            }
        };
        let mut previous = state(&planet);
        let cells = previous.planes.cells;
        let raw = cells * BYTES_PER_CELL + previous.plates.len() * PLATE_BYTES;
        let mut keys = vec![encode(&previous, None).len()];
        let mut deltas = Vec::new();
        let mut channels = vec![0usize; CHANNELS.len()];
        let (mut encode_seconds, mut decode_seconds) = (0.0, 0.0);
        for step in 1..=steps {
            planet.step(cli.dt);
            let current = state(&planet);
            keys.push(encode(&current, None).len());
            let start = std::time::Instant::now();
            let delta = encode(&current, Some(&previous));
            encode_seconds += start.elapsed().as_secs_f64();
            let start = std::time::Instant::now();
            let decoded = decode(&delta, Some(&previous)).unwrap();
            let _ = decoded.planes.cell_infos();
            decode_seconds += start.elapsed().as_secs_f64();
            deltas.push(delta.len());
            if step > steps / 2 {
                let mut plane = 0;
                for (channel, code) in CHANNELS.iter().enumerate() {
                    let range = plane * cells..(plane + code.bytes()) * cells;
                    let delta: Vec<u8> = current.planes.bytes[range.clone()]
                        .iter()
                        .zip(&previous.planes.bytes[range])
                        .map(|(a, b)| a.wrapping_sub(*b))
                        .collect();
                    channels[channel] += lz4_flex::compress(&delta).len();
                    plane += code.bytes();
                }
            }
            previous = current;
        }
        let mean = |values: &[usize]| values.iter().sum::<usize>() as f64 / values.len() as f64;
        let late = |values: &[usize]| mean(&values[values.len() / 2..]);
        eprintln!(
            "subdivisions {subdivisions}, {cells} cells, {} plates at the end, {steps} steps",
            previous.plates.len()
        );
        eprintln!(
            "raw (quantised) {raw} B/frame; CellInfo {} B/frame",
            cells * std::mem::size_of::<CellInfo>()
        );
        eprintln!(
            "keyframe: first {} B, mean {:.0} B, second half {:.0} B",
            keys[0],
            mean(&keys),
            late(&keys)
        );
        eprintln!(
            "delta: first {} B, mean {:.0} B, second half {:.0} B",
            deltas[0],
            mean(&deltas),
            late(&deltas)
        );
        eprintln!(
            "delta frame: encode {:.2} ms, decode (with the cells) {:.2} ms",
            encode_seconds * 1e3 / f64::from(steps),
            decode_seconds * 1e3 / f64::from(steps)
        );
        let per_frame = (late(&keys) + (super::super::KEY_INTERVAL as f64 - 1.0) * late(&deltas))
            / super::super::KEY_INTERVAL as f64;
        eprintln!(
            "stored per frame (1 key in {}): {per_frame:.0} B",
            super::super::KEY_INTERVAL
        );
        let counted = (steps - steps / 2) as f64;
        for (channel, bytes) in channels.iter().enumerate() {
            eprintln!(
                "channel {channel:2}: delta {:.0} B/frame",
                *bytes as f64 / counted
            );
        }
    }
}
