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
    use crate::common::python::impl_python_conversions;
    use pyo3::prelude::*;
    use pyo3::types::PyList;

    #[pyclass(
        name = "RgeExtraTerrainTable",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeExtraTerrainTable {
        pub exit_tile_sprite_id: i32,
        pub enter_tile_sprite_id: i32,
        pub walk_tile_sprite_id: i32,
        pub walk_sprite_rate: i32,
    }

    impl_python_conversions!(
        RgeExtraTerrainTable,
        PyRgeExtraTerrainTable {
            exit_tile_sprite_id,
            enter_tile_sprite_id,
            walk_tile_sprite_id,
            walk_sprite_rate
        }
    );

    #[pyclass(
        name = "TerrainRestriction",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyTerrainRestriction {
        pub passable_buildable_dmg_multiplier: Py<PyList>,
        pub extra_terrain_info: Py<PyList>,
    }

    impl_python_conversions!(
        TerrainRestriction,
        PyTerrainRestriction {
            passable_buildable_dmg_multiplier,
            extra_terrain_info
        }
    );
}
