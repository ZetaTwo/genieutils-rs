use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeExtraTerrainTable {
    pub exit_tile_sprite_id: i32,
    pub enter_tile_sprite_id: i32,
    pub walk_tile_sprite_id: i32,
    pub walk_sprite_rate: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[br(import(terrain_count: usize))]
#[bw(assert(passable_buildable_dmg_multiplier.len() == extra_terrain_info.len(), "terrain restriciton lists lengths unmatched: {} != {}", passable_buildable_dmg_multiplier.len(), extra_terrain_info.len()))]
pub struct TerrainRestriction {
    #[br(count = terrain_count)]
    pub passable_buildable_dmg_multiplier: Vec<f32>,
    #[br(count = terrain_count)]
    pub extra_terrain_info: Vec<RgeExtraTerrainTable>,
}

#[cfg(feature = "pyo3")]
pub mod python {
    use super::RgeExtraTerrainTable;
    use super::TerrainRestriction;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyList;

    #[pyclass(name = "RgeExtraTerrainTable", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeExtraTerrainTable {
        pub exit_tile_sprite_id: i32,
        pub enter_tile_sprite_id: i32,
        pub walk_tile_sprite_id: i32,
        pub walk_sprite_rate: i32,
    }

    impl_from_python!(
        RgeExtraTerrainTable,
        PyRgeExtraTerrainTable {
            exit_tile_sprite_id,
            enter_tile_sprite_id,
            walk_tile_sprite_id,
            walk_sprite_rate
        }
    );

    impl<'py> IntoPyObject<'py> for RgeExtraTerrainTable {
        type Target = PyRgeExtraTerrainTable;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeExtraTerrainTable {
                exit_tile_sprite_id: self.exit_tile_sprite_id,
                enter_tile_sprite_id: self.enter_tile_sprite_id,
                walk_tile_sprite_id: self.walk_tile_sprite_id,
                walk_sprite_rate: self.walk_sprite_rate,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "TerrainRestriction", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTerrainRestriction {
        pub passable_buildable_dmg_multiplier: Py<PyList>,
        pub extra_terrain_info: Py<PyList>,
    }

    impl_from_python!(
        TerrainRestriction,
        PyTerrainRestriction {
            passable_buildable_dmg_multiplier,
            extra_terrain_info
        }
    );

    impl<'py> IntoPyObject<'py> for TerrainRestriction {
        type Target = PyTerrainRestriction;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTerrainRestriction {
                passable_buildable_dmg_multiplier: self
                    .passable_buildable_dmg_multiplier
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                extra_terrain_info: self
                    .extra_terrain_info
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
