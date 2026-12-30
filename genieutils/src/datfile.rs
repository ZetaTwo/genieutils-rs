use std::io::Read;

use binrw::helpers::args_iter_with;
use binrw::{binrw, BinResult};
use binrw::{BinRead, BinWrite};
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use flate2::Compression;
use std::io::prelude::*;
use std::io::Cursor;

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

impl DatFile {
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
    use crate::common::python::impl_from_python;
    use crate::randommaps::python::PyRgeMapData;
    use crate::techtree::python::PyTribeTechTree;
    use crate::terrainblock::python::PyRgeMap;

    use pyo3::exceptions::PyValueError;
    use pyo3::prelude::*;
    use pyo3::types::PyList;

    #[pyclass(name = "DatFile", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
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

    impl_from_python!(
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

    #[pyclass(name = "PyDatFileWrapper", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyDatFileWrapper {
        datfile: Py<PyDatFile>,
    }

    impl<'py> IntoPyObject<'py> for DatFile {
        type Target = PyDatFile;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyDatFile {
                version: self.version.into_pyobject(py)?.unbind(),
                float_ptr_terrain_tables: self
                    .float_ptr_terrain_tables
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                extra_terrain_info_pointers: self
                    .extra_terrain_info_pointers
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                terrains: self.terrains.into_pyobject(py)?.cast_into()?.unbind(),
                color_tables: self.color_tables.into_pyobject(py)?.cast_into()?.unbind(),
                sounds: self.sounds.into_pyobject(py)?.cast_into()?.unbind(),
                sprite_pointers: self
                    .sprite_pointers
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                sprites: self.sprites.into_pyobject(py)?.cast_into()?.unbind(),
                map: self.map.into_pyobject(py)?.unbind(),
                random_map: self.random_map.into_pyobject(py)?.unbind(),
                effects: self.effects.into_pyobject(py)?.cast_into()?.unbind(),
                tasks: self.tasks.into_pyobject(py)?.cast_into()?.unbind(),
                master_players: self.master_players.into_pyobject(py)?.cast_into()?.unbind(),
                tech_tree: self.tech_tree.into_pyobject(py)?.cast_into()?.unbind(),
                time_slice: self.time_slice,
                unit_kill_rate: self.unit_kill_rate,
                unit_kill_total: self.unit_kill_total,
                unit_hit_point_rate: self.unit_hit_point_rate,
                unit_hit_point_total: self.unit_hit_point_total,
                razing_kill_rate: self.razing_kill_rate,
                razing_kill_total: self.razing_kill_total,
                tech_tree_help: self.tech_tree_help.into_pyobject(py)?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
    #[pymethods]
    impl PyDatFile {
        #[staticmethod]
        #[pyo3(name = "parse_compressed")]
        fn parse_compressed(py: Python<'_>, data: &[u8]) -> PyResult<Py<Self>> {
            let datfile = DatFile::parse_compressed(data)
                .map_err(|err| PyValueError::new_err(err.to_string()))?;
            Ok(datfile.into_pyobject(py)?.unbind())
        }

        #[staticmethod]
        #[pyo3(name = "parse")]
        fn parse(py: Python<'_>, data: &[u8]) -> PyResult<Py<Self>> {
            let datfile =
                DatFile::parse(data).map_err(|err| PyValueError::new_err(err.to_string()))?;
            Ok(datfile.into_pyobject(py)?.unbind())
        }

        #[staticmethod]
        #[pyo3(name = "decompress")]
        fn decompress(data: &[u8]) -> PyResult<Vec<u8>> {
            let data =
                DatFile::decompress(data).map_err(|err| PyValueError::new_err(err.to_string()))?;
            Ok(data)
        }

        #[pyo3(name = "serialize")]
        fn serialize(data: &Bound<'_, PyDatFile>) -> PyResult<Vec<u8>> {
            let datfile: DatFile = data.extract()?;
            let data = datfile
                .serialize()
                .map_err(|err| PyValueError::new_err(err.to_string()))?;
            Ok(data)
        }

        #[pyo3(name = "pack")]
        fn pack(data: &Bound<'_, PyDatFile>) -> PyResult<Vec<u8>> {
            let datfile: DatFile = data.extract()?;
            let data = datfile
                .pack()
                .map_err(|err| PyValueError::new_err(err.to_string()))?;
            Ok(data)
        }
    }
}
