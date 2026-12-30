use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeObjectDataEntry {
    pub obj_id: i32,
    pub terrain: i32,
    pub group_flag: u8,
    pub scale_flag: u8,
    pub padding_1: i16,
    pub object_number_per_group: i32,
    pub object_number_varience: i32,
    pub number_of_groups: i32,
    pub group_area: i32,
    pub player_id: i32,
    pub land_id: i32,
    pub land_inner_radius: i32,
    pub land_outer_radius: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeTerrainDataEntry {
    pub terrain_percent: i32,
    pub terrain_type: i32,
    pub clumps: i32,
    pub spacing: i32,
    pub base_terrain_type: i32,
    pub clumpiness_factor: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeLandDataEntry {
    pub land_id: i32,
    pub terrain_type: u32,
    pub land_avoidance_tiles: i32,
    pub base_square_radius: i32,
    pub zone: u8,
    pub placement_type: u8,

    #[br(ignore)]
    #[bw(calc = 0)]
    padding_1: i16,

    pub x: i32,
    pub y: i32,
    pub amount_of_land_used_percent: u8,
    pub by_player_flag: u8,

    #[br(ignore)]
    #[bw(calc = 0)]
    padding_2: i16,

    pub radius: i32,
    pub fade: i32,
    pub clumpiness_factor: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeElevationDataEntry {
    pub elevation_percent: i32,
    pub elevation: i32,
    pub clumps: i32,
    pub spacing: i32,
    pub base_terrain_type: i32,
    pub base_elevation_type: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeMapDataEntry {
    pub map_id: i32,
    pub map_edge_buffer1: i32,
    pub map_edge_buffer2: i32,
    pub map_edge_buffer3: i32,
    pub map_edge_buffer4: i32,
    pub map_edge_fade: i32,
    pub land_placement_edge: i32,
    pub base_terrain: i32,
    pub grown_land_percent: i32,
    pub id: i32,

    #[br(temp)]
    #[bw(try_calc = land.len().try_into())]
    land_size: u32,
    land_ptr: i32,
    #[br(count = land_size)]
    pub land: Vec<RgeLandDataEntry>,

    #[br(temp)]
    #[bw(try_calc = terrain.len().try_into())]
    terrain_size: u32,
    terrain_ptr: i32,
    #[br(count = terrain_size)]
    pub terrain: Vec<RgeTerrainDataEntry>,

    #[br(temp)]
    #[bw(try_calc = objects.len().try_into())]
    objects_size: u32,
    objects_ptr: i32,
    #[br(count = objects_size)]
    pub objects: Vec<RgeObjectDataEntry>,

    #[br(temp)]
    #[bw(try_calc = elevation.len().try_into())]
    elevation_size: u32,
    elevation_ptr: i32,
    #[br(count = elevation_size)]
    pub elevation: Vec<RgeElevationDataEntry>,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[bw(assert(map_info_1.len() == map_info_2.len(), "map_info lists lengths unmatched: {} != {}", map_info_1.len(), map_info_2.len()))]
pub struct RgeMapData {
    #[br(temp)]
    #[bw(try_calc = map_info_1.len().try_into())]
    random_map_count: u32,
    pub random_maps_ptr: i32,
    #[br(count = random_map_count)]
    pub map_info_1: Vec<RgeMapDataEntry>,
    #[br(count = random_map_count)]
    pub map_info_2: Vec<RgeMapDataEntry>,
}

#[cfg(feature = "pyo3")]
pub mod python {
    use super::RgeElevationDataEntry;
    use super::RgeLandDataEntry;
    use super::RgeMapData;
    use super::RgeMapDataEntry;
    use super::RgeObjectDataEntry;
    use super::RgeTerrainDataEntry;
    use crate::common::python::impl_python_conversions;
    use pyo3::prelude::*;
    use pyo3::types::PyList;

    #[pyclass(
        name = "RgeObjectDataEntry",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeObjectDataEntry {
        obj_id: i32,
        terrain: i32,
        group_flag: u8,
        scale_flag: u8,
        padding_1: i16,
        object_number_per_group: i32,
        object_number_varience: i32,
        number_of_groups: i32,
        group_area: i32,
        player_id: i32,
        land_id: i32,
        land_inner_radius: i32,
        land_outer_radius: i32,
    }

    impl_python_conversions!(
        RgeObjectDataEntry,
        PyRgeObjectDataEntry {
            obj_id,
            terrain,
            group_flag,
            scale_flag,
            padding_1,
            object_number_per_group,
            object_number_varience,
            number_of_groups,
            group_area,
            player_id,
            land_id,
            land_inner_radius,
            land_outer_radius
        }
    );

    #[pyclass(
        name = "RgeTerrainDataEntry",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeTerrainDataEntry {
        terrain_percent: i32,
        terrain_type: i32,
        clumps: i32,
        spacing: i32,
        base_terrain_type: i32,
        clumpiness_factor: i32,
    }

    impl_python_conversions!(
        RgeTerrainDataEntry,
        PyRgeTerrainDataEntry {
            terrain_percent,
            terrain_type,
            clumps,
            spacing,
            base_terrain_type,
            clumpiness_factor
        }
    );

    #[pyclass(
        name = "RgeLandDataEntry",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeLandDataEntry {
        land_id: i32,
        terrain_type: u32,
        land_avoidance_tiles: i32,
        base_square_radius: i32,
        zone: u8,
        placement_type: u8,
        x: i32,
        y: i32,
        amount_of_land_used_percent: u8,
        by_player_flag: u8,
        radius: i32,
        fade: i32,
        clumpiness_factor: i32,
    }

    impl_python_conversions!(
        RgeLandDataEntry,
        PyRgeLandDataEntry {
            land_id,
            terrain_type,
            land_avoidance_tiles,
            base_square_radius,
            zone,
            placement_type,
            x,
            y,
            amount_of_land_used_percent,
            by_player_flag,
            radius,
            fade,
            clumpiness_factor
        }
    );

    #[pyclass(
        name = "RgeElevationDataEntry",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeElevationDataEntry {
        elevation_percent: i32,
        elevation: i32,
        clumps: i32,
        spacing: i32,
        base_terrain_type: i32,
        base_elevation_type: i32,
    }

    impl_python_conversions!(
        RgeElevationDataEntry,
        PyRgeElevationDataEntry {
            elevation_percent,
            elevation,
            clumps,
            spacing,
            base_terrain_type,
            base_elevation_type
        }
    );

    #[pyclass(
        name = "RgeMapDataEntry",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeMapDataEntry {
        map_id: i32,
        map_edge_buffer1: i32,
        map_edge_buffer2: i32,
        map_edge_buffer3: i32,
        map_edge_buffer4: i32,
        map_edge_fade: i32,
        land_placement_edge: i32,
        base_terrain: i32,
        grown_land_percent: i32,
        id: i32,

        land_ptr: i32,
        land: Py<PyList>,

        terrain_ptr: i32,
        terrain: Py<PyList>,

        objects_ptr: i32,
        objects: Py<PyList>,

        elevation_ptr: i32,
        elevation: Py<PyList>,
    }

    impl_python_conversions!(
        RgeMapDataEntry,
        PyRgeMapDataEntry {
            map_id,
            map_edge_buffer1,
            map_edge_buffer2,
            map_edge_buffer3,
            map_edge_buffer4,
            map_edge_fade,
            land_placement_edge,
            base_terrain,
            grown_land_percent,
            id,
            land_ptr,
            land,
            terrain_ptr,
            terrain,
            objects_ptr,
            objects,
            elevation_ptr,
            elevation
        }
    );

    #[pyclass(
        name = "RgeMapData",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeMapData {
        random_maps_ptr: i32,
        map_info_1: Py<PyList>,
        map_info_2: Py<PyList>,
    }

    impl_python_conversions!(
        RgeMapData,
        PyRgeMapData {
            random_maps_ptr,
            map_info_1,
            map_info_2
        }
    );
}
