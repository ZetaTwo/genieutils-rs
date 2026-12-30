use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MapUnit {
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
pub struct MapTerrain {
    pub terrain_percent: i32,
    pub terrain_type: i32,
    pub clumps: i32,
    pub spacing: i32,
    pub base_terrain_type: i32,
    pub clumpiness_factor: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MapLand {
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
pub struct MapElevation {
    pub elevation_percent: i32,
    pub elevation: i32,
    pub clumps: i32,
    pub spacing: i32,
    pub base_terrain_type: i32,
    pub base_elevation_type: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct MapInfo {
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
    pub land: Vec<MapLand>,

    #[br(temp)]
    #[bw(try_calc = terrain.len().try_into())]
    terrain_size: u32,
    terrain_ptr: i32,
    #[br(count = terrain_size)]
    pub terrain: Vec<MapTerrain>,

    #[br(temp)]
    #[bw(try_calc = objects.len().try_into())]
    objects_size: u32,
    objects_ptr: i32,
    #[br(count = objects_size)]
    pub objects: Vec<MapUnit>,

    #[br(temp)]
    #[bw(try_calc = elevation.len().try_into())]
    elevation_size: u32,
    elevation_ptr: i32,
    #[br(count = elevation_size)]
    pub elevation: Vec<MapElevation>,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
#[bw(assert(map_info_1.len() == map_info_2.len(), "map_info lists lengths unmatched: {} != {}", map_info_1.len(), map_info_2.len()))]
pub struct RandomMaps {
    #[br(temp)]
    #[bw(try_calc = map_info_1.len().try_into())]
    random_map_count: u32,
    pub random_maps_ptr: i32,
    #[br(count = random_map_count)]
    pub map_info_1: Vec<MapInfo>,
    #[br(count = random_map_count)]
    pub map_info_2: Vec<MapInfo>,
}

#[cfg(feature = "pyo3")]
pub mod python {
    use super::MapElevation;
    use super::MapInfo;
    use super::MapLand;
    use super::MapTerrain;
    use super::MapUnit;
    use super::RandomMaps;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyList;

    #[pyclass(name = "MapUnit", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyMapUnit {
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

    impl_from_python!(
        MapUnit,
        PyMapUnit {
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
    impl<'py> IntoPyObject<'py> for MapUnit {
        type Target = PyMapUnit;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyMapUnit {
                obj_id: self.obj_id,
                terrain: self.terrain,
                group_flag: self.group_flag,
                scale_flag: self.scale_flag,
                padding_1: self.padding_1,
                object_number_per_group: self.object_number_per_group,
                object_number_varience: self.object_number_varience,
                number_of_groups: self.number_of_groups,
                group_area: self.group_area,
                player_id: self.player_id,
                land_id: self.land_id,
                land_inner_radius: self.land_inner_radius,
                land_outer_radius: self.land_outer_radius,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "MapTerrain", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyMapTerrain {
        terrain_percent: i32,
        terrain_type: i32,
        clumps: i32,
        spacing: i32,
        base_terrain_type: i32,
        clumpiness_factor: i32,
    }

    impl_from_python!(
        MapTerrain,
        PyMapTerrain {
            terrain_percent,
            terrain_type,
            clumps,
            spacing,
            base_terrain_type,
            clumpiness_factor
        }
    );

    impl<'py> IntoPyObject<'py> for MapTerrain {
        type Target = PyMapTerrain;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyMapTerrain {
                terrain_percent: self.terrain_percent,
                terrain_type: self.terrain_type,
                clumps: self.clumps,
                spacing: self.spacing,
                base_terrain_type: self.base_terrain_type,
                clumpiness_factor: self.clumpiness_factor,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "MapLand", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyMapLand {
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

    impl_from_python!(
        MapLand,
        PyMapLand {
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

    impl<'py> IntoPyObject<'py> for MapLand {
        type Target = PyMapLand;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyMapLand {
                land_id: self.land_id,
                terrain_type: self.terrain_type,
                land_avoidance_tiles: self.land_avoidance_tiles,
                base_square_radius: self.base_square_radius,
                zone: self.zone,
                placement_type: self.placement_type,
                x: self.x,
                y: self.y,
                amount_of_land_used_percent: self.amount_of_land_used_percent,
                by_player_flag: self.by_player_flag,
                radius: self.radius,
                fade: self.fade,
                clumpiness_factor: self.clumpiness_factor,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "MapElevation", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyMapElevation {
        elevation_percent: i32,
        elevation: i32,
        clumps: i32,
        spacing: i32,
        base_terrain_type: i32,
        base_elevation_type: i32,
    }

    impl_from_python!(
        MapElevation,
        PyMapElevation {
            elevation_percent,
            elevation,
            clumps,
            spacing,
            base_terrain_type,
            base_elevation_type
        }
    );

    impl<'py> IntoPyObject<'py> for MapElevation {
        type Target = PyMapElevation;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyMapElevation {
                elevation_percent: self.elevation_percent,
                elevation: self.elevation,
                clumps: self.clumps,
                spacing: self.spacing,
                base_terrain_type: self.base_terrain_type,
                base_elevation_type: self.base_elevation_type,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "MapInfo", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyMapInfo {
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

    impl_from_python!(
        MapInfo,
        PyMapInfo {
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

    impl<'py> IntoPyObject<'py> for MapInfo {
        type Target = PyMapInfo;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyMapInfo {
                map_id: self.map_id,
                map_edge_buffer2: self.map_edge_buffer2,
                map_edge_buffer1: self.map_edge_buffer1,
                map_edge_buffer3: self.map_edge_buffer3,
                map_edge_buffer4: self.map_edge_buffer4,
                map_edge_fade: self.map_edge_fade,
                land_placement_edge: self.land_placement_edge,
                base_terrain: self.base_terrain,
                grown_land_percent: self.grown_land_percent,
                id: self.id,
                land_ptr: self.land_ptr,
                land: self.land.into_pyobject(py)?.cast_into()?.unbind(),
                terrain_ptr: self.terrain_ptr,
                terrain: self.terrain.into_pyobject(py)?.cast_into()?.unbind(),
                objects_ptr: self.objects_ptr,
                objects: self.objects.into_pyobject(py)?.cast_into()?.unbind(),
                elevation_ptr: self.elevation_ptr,
                elevation: self.elevation.into_pyobject(py)?.cast_into()?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RandomMaps", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRandomMaps {
        random_maps_ptr: i32,
        map_info_1: Py<PyList>,
        map_info_2: Py<PyList>,
    }

    impl_from_python!(
        RandomMaps,
        PyRandomMaps {
            random_maps_ptr,
            map_info_1,
            map_info_2
        }
    );

    impl<'py> IntoPyObject<'py> for RandomMaps {
        type Target = PyRandomMaps;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRandomMaps {
                random_maps_ptr: self.random_maps_ptr,
                map_info_1: self.map_info_1.into_pyobject(py)?.cast_into()?.unbind(),
                map_info_2: self.map_info_2.into_pyobject(py)?.cast_into()?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
