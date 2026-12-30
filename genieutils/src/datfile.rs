use binrw::error::{Backtrace, BacktraceFrame};
use binrw::helpers::args_iter_with;
use binrw::io::NoSeek;
use binrw::{binrw, BinResult, Error};
use binrw::{BinRead, BinWrite};
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::io::prelude::*;
use std::io::{BufReader, BufWriter, Cursor};

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::civ::RgeMasterPlayer;
use crate::effect::RgeEffect;
use crate::graphic::RgeSprite;
use crate::playercolour::RgeColorTable;
use crate::randommaps::RgeMapData;
use crate::sound::RgeSound;
use crate::tech::TechTree;
use crate::techtree::TribeTechTree;
use crate::terrainblock::RgeMap;
use crate::terrainrestrictions::TerrainRestriction;
use crate::unitheaders::UnitHeaders;
use crate::versions::Version;

#[binrw]
#[brw(little)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[bw(assert(float_ptr_terrain_tables.len() == extra_terrain_info_pointers.len() && extra_terrain_info_pointers.len() == terrains.len(), "terrain_tables lists lengths unmatched: {} != {} != {}", float_ptr_terrain_tables.len(), extra_terrain_info_pointers.len(), terrains.len()))]
/// A dat file containing various data objects for the Genie engine
pub struct DatFile {
    pub version: Version,

    #[br(temp)]
    #[bw(try_calc = float_ptr_terrain_tables.len().try_into())]
    pub terrains_size: i16,

    #[br(temp)]
    #[br(try_map = |x: i16| x.try_into())]
    // TODO: is this truly correct?
    #[bw(calc = {
        terrains
          .first()
          .map(|restriction: &TerrainRestriction| restriction.passable_buildable_dmg_multiplier.len())
          .unwrap_or(0)
    })]
    #[bw(try_map = |x: usize| TryInto::<i16>::try_into(x))]
    pub terrain_size: usize,

    #[br(count = terrains_size)]
    pub float_ptr_terrain_tables: Vec<u32>,

    #[br(count = terrains_size)]
    pub extra_terrain_info_pointers: Vec<u32>,

    #[br(
        count = terrains_size,
        args { inner: (terrain_size,)  }
    )]
    pub terrains: Vec<TerrainRestriction>,

    #[br(temp)]
    #[bw(try_calc = color_tables.len().try_into())]
    color_tables_size: i16,
    #[br(count = color_tables_size)]
    pub color_tables: Vec<RgeColorTable>,

    #[br(temp)]
    #[bw(try_calc = sounds.len().try_into())]
    sounds_size: i16,
    #[br(count = sounds_size, args { inner: (version,) })]
    #[bw(args(*version,))]
    pub sounds: Vec<RgeSound>,

    #[br(temp)]
    #[bw(try_calc = sprite_pointers.len().try_into())]
    sprites_size: i16,

    #[br(count = sprites_size)]
    sprite_pointers: Vec<i32>,
    #[br(parse_with = args_iter_with(&sprite_pointers,
    |reader, endian, &pointer| {
        if pointer == 0 {
            Ok(None)
        } else {
            <RgeSprite as BinRead>::read_options(reader, endian, ()).map(Some)
        }
    }
    ))]
    pub sprites: Vec<Option<RgeSprite>>,

    #[br(args(version))]
    #[bw(args(*version))]
    pub map: RgeMap,
    pub random_map: RgeMapData,

    #[br(temp)]
    #[bw(try_calc = effects.len().try_into())]
    effects_size: i32,
    #[br(count = effects_size)]
    pub effects: Vec<RgeEffect>,

    #[br(temp)]
    #[bw(try_calc = tasks.len().try_into())]
    tasks_size: i32,
    #[br(count = tasks_size, args { inner: (version,) })]
    #[bw(args(*version,))]
    pub tasks: Vec<UnitHeaders>,

    #[br(temp)]
    #[bw(try_calc = master_players.len().try_into())]
    master_players_size: i16,

    #[br(
        count = master_players_size,
        args { inner: (version,)  }
    )]
    #[bw(args (*version,))]
    pub master_players: Vec<RgeMasterPlayer>,

    #[br(temp)]
    #[bw(try_calc = tech_tree.len().try_into())]
    tech_tree_size: i16,
    #[br(count = tech_tree_size, args { inner: (version,) })]
    #[bw(args(*version,))]
    pub tech_tree: Vec<TechTree>,

    pub time_slice: u32,
    pub unit_kill_rate: u32,
    pub unit_kill_total: u32,
    pub unit_hit_point_rate: u32,
    pub unit_hit_point_total: u32,
    pub razing_kill_rate: u32,
    pub razing_kill_total: u32,

    #[br(args(version))]
    #[bw(args(*version))]
    pub tech_tree_help: TribeTechTree,
}

/// When parsing fails, binrw rewinds the reader. If that fails too, it reports that error and
/// moves the original one into the backtrace, once for every rewind. This restores it.
fn original_error(err: Error) -> Error {
    let Error::Backtrace(mut backtrace) = err else {
        return err;
    };
    let is_error =
        |frame: &BacktraceFrame| matches!(frame, BacktraceFrame::Custom(err) if err.is::<Error>());
    if let Some(index) = backtrace.frames.iter().rposition(is_error) {
        let context = backtrace.frames.split_off(index + 1);
        if let Some(BacktraceFrame::Custom(err)) = backtrace.frames.pop() {
            if let Ok(err) = err.downcast::<Error>() {
                return Error::Backtrace(Backtrace::new(*err, context));
            }
        }
    }
    Error::Backtrace(backtrace)
}

impl DatFile {
    /// Reads a compressed dat file, without keeping all of its contents in memory like
    /// [`DatFile::parse_compressed`]
    pub fn from_reader(reader: impl Read) -> BinResult<Self> {
        let inflated = BufReader::new(DeflateDecoder::new(reader));
        Self::read(&mut NoSeek::new(inflated)).map_err(original_error)
    }

    /// Writes a compressed dat file
    pub fn to_writer(&self, writer: impl Write) -> BinResult<()> {
        let deflated = DeflateEncoder::new(writer, Compression::default());
        let mut buffered = NoSeek::new(BufWriter::new(deflated));
        self.write(&mut buffered)?;
        let deflated = buffered
            .into_inner()
            .into_inner()
            .map_err(|err| err.into_error())?;
        deflated.finish()?.flush()?;
        Ok(())
    }

    pub fn parse_compressed(data: &[u8]) -> BinResult<Self> {
        let deflated = Self::decompress(data)?;
        let mut stream = Cursor::new(deflated);
        Self::read(&mut stream)
    }

    pub fn parse(data: &[u8]) -> BinResult<Self> {
        let mut stream = Cursor::new(data);
        Self::read(&mut stream)
    }

    pub fn decompress(data: &[u8]) -> Result<Vec<u8>, binrw::Error> {
        let mut deflater = DeflateDecoder::new(data);
        let mut deflated: Vec<u8> = Vec::new();
        deflater.read_to_end(&mut deflated)?;
        Ok(deflated)
    }

    pub fn serialize(&self) -> Result<Vec<u8>, binrw::Error> {
        let mut writer = Cursor::new(Vec::new());
        self.write(&mut writer)?;
        let serialized = writer.into_inner();
        Ok(serialized)
    }

    pub fn pack(&self) -> Result<Vec<u8>, binrw::Error> {
        let serialized = self.serialize()?;
        let mut inflater = DeflateEncoder::new(Vec::new(), Compression::default());
        inflater.write_all(&serialized)?;
        let inflated = inflater.finish()?;

        Ok(inflated)
    }
}

#[cfg(feature = "pyo3")]
pub mod python {
    use super::DatFile;
    use super::Version;
    use crate::common::python::impl_python_conversions;
    use crate::randommaps::python::PyRgeMapData;
    use crate::techtree::python::PyTribeTechTree;
    use crate::terrainblock::python::PyRgeMap;

    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;
    use pyo3::types::PyList;

    #[pyclass(
        name = "DatFile",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyDatFile {
        pub version: Py<Version>,
        pub float_ptr_terrain_tables: Py<PyList>,
        pub extra_terrain_info_pointers: Py<PyList>,
        pub terrains: Py<PyList>,
        pub color_tables: Py<PyList>,
        pub sounds: Py<PyList>,
        pub sprite_pointers: Py<PyList>,
        pub sprites: Py<PyList>,
        pub map: Py<PyRgeMap>,
        pub random_map: Py<PyRgeMapData>,
        pub effects: Py<PyList>,
        pub tasks: Py<PyList>,
        pub master_players: Py<PyList>,
        pub tech_tree: Py<PyList>,
        pub time_slice: u32,
        pub unit_kill_rate: u32,
        pub unit_kill_total: u32,
        pub unit_hit_point_rate: u32,
        pub unit_hit_point_total: u32,
        pub razing_kill_rate: u32,
        pub razing_kill_total: u32,
        pub tech_tree_help: Py<PyTribeTechTree>,
    }

    impl_python_conversions!(
        DatFile,
        PyDatFile {
            version,
            float_ptr_terrain_tables,
            extra_terrain_info_pointers,
            terrains,
            color_tables,
            sounds,
            sprite_pointers,
            sprites,
            map,
            random_map,
            effects,
            tasks,
            master_players,
            tech_tree,
            time_slice,
            unit_kill_rate,
            unit_kill_total,
            unit_hit_point_rate,
            unit_hit_point_total,
            razing_kill_rate,
            razing_kill_total,
            tech_tree_help
        }
    );

    fn value_error(err: binrw::Error) -> PyErr {
        PyValueError::new_err(err.to_string())
    }

    #[pymethods]
    impl PyDatFile {
        #[staticmethod]
        fn parse_compressed(data: &[u8]) -> PyResult<DatFile> {
            DatFile::parse_compressed(data).map_err(value_error)
        }

        #[staticmethod]
        fn parse(data: &[u8]) -> PyResult<DatFile> {
            DatFile::parse(data).map_err(value_error)
        }

        #[staticmethod]
        fn decompress(data: &[u8]) -> PyResult<Vec<u8>> {
            DatFile::decompress(data).map_err(value_error)
        }

        fn serialize(slf: &Bound<'_, Self>) -> PyResult<Vec<u8>> {
            slf.extract::<DatFile>()?.serialize().map_err(value_error)
        }

        fn pack(slf: &Bound<'_, Self>) -> PyResult<Vec<u8>> {
            slf.extract::<DatFile>()?.pack().map_err(value_error)
        }
    }
}
