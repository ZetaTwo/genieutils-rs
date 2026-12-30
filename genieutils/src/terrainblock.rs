use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::common::TERRAIN_COUNT;
use crate::common::TERRAIN_UNITS_SIZE;
use crate::common::TILE_TYPE_COUNT;
use crate::common::{write_since, DebugString};
use crate::versions::Version;

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeTobPicts {
    pub count: i16,
    pub animations: i16,
    pub shape_index: i16,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeTileSet {
    pub loaded: u8,
    pub random: u8,
    pub is_water: u8,
    pub hide_in_editor: u8,
    pub string_id: i32,
    pub name: DebugString,
    pub pict_name: DebugString,
    pub resource_id: i32,
    pub shape: i32,
    pub sound: i32,

    /// Stored since 7.1, 0 before that
    #[br(if(version >= Version::Ver71, 0))]
    #[bw(write_with = write_since, args(version, Version::Ver71, "wwise_sound_id", 0))]
    pub wwise_sound_id: u32,

    pub wwise_sound_stop_id: u32,
    pub draw_level: i32,
    pub draw_class: i32,
    pub overlay_mask_name: DebugString,
    /// Originally `map_hi_color`, `map_med_color`, `map_low_color`
    pub map_color: (u8, u8, u8),
    /// Originally `map_lt_cliff_color`, `map_rt_cliff_color`
    pub map_cliff_color: (u8, u8),
    pub passable_terrain: u8,
    pub impassable_terrain: u8,
    pub is_animated: u8,
    pub animation_frames: i16,
    pub pause_frames: i16,
    pub interval: f32,
    pub pause_between_loops: f32,
    pub frame: i16,
    pub draw_frame: i16,
    pub animate_last: f32,
    pub frame_changed: u8,
    pub drawn: u8,

    #[br(count = TILE_TYPE_COUNT)]
    pub frame_data: Vec<RgeTobPicts>,
    pub terrain_to_draw: i16,
    /// Originally `rows`, `cols`
    pub rows_cols: (i16, i16),

    #[br(count = TERRAIN_UNITS_SIZE)]
    pub terrain_unit_masked_density: Vec<i16>,
    #[br(count = TERRAIN_UNITS_SIZE)]
    pub obj_types: Vec<i16>,
    #[br(count = TERRAIN_UNITS_SIZE)]
    pub obj_density: Vec<i16>,
    #[br(count = TERRAIN_UNITS_SIZE)]
    pub obj_placement_flag: Vec<u8>,

    pub num_obj_type: i16,
    pub phantom: i16,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeTileSize {
    pub width: i16,
    pub height: i16,
    pub y_delta: i16,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeMap {
    pub virtual_function_ptr: u32,
    pub map: u32,
    pub map_width: i32,
    pub map_height: i32,
    pub world_width: i32,
    pub world_height: i32,

    #[br(count = TILE_TYPE_COUNT)]
    pub tilesizes: Vec<RgeTileSize>,
    padding_ts: i16,
    #[br(count = TERRAIN_COUNT, args { inner: (version,) })]
    #[bw(args(version,))]
    pub terrain_types: Vec<RgeTileSet>,
    pub map_min_x: f32,
    pub map_min_y: f32,
    pub map_max_x: f32,
    pub map_max_y: f32,
    pub map_max_xplus1: f32,
    pub map_max_yplus1: f32,
    pub num_terrain: i16,
    pub num_borders: i16,
    pub max_terrain: i16,
    pub tile_width: i16,
    pub tile_height: i16,
    pub tile_half_height: i16,
    pub tile_half_width: i16,
    pub elev_height: i16,
    pub cur_row: i16,
    pub cur_col: i16,
    pub block_beg_row: i16,
    pub block_end_row: i16,
    pub block_beg_col: i16,
    pub block_end_col: i16,

    pub search_map: u32,
    pub search_map_rows: u32,
    pub any_frame_change: u8,
    pub map_visible_flag: u8,
    pub fog_flag: u8,
}

#[cfg(feature = "pyo3")]
pub mod python {
    use super::RgeMap;
    use super::RgeTileSet;
    use super::RgeTileSize;
    use super::RgeTobPicts;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyList;
    use pyo3::types::PyString;
    use pyo3::types::PyTuple;

    #[pyclass(name = "RgeTobPicts", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeTobPicts {
        count: i16,
        animations: i16,
        shape_index: i16,
    }

    impl_from_python!(
        RgeTobPicts,
        PyRgeTobPicts {
            count,
            animations,
            shape_index
        }
    );
    impl<'py> IntoPyObject<'py> for RgeTobPicts {
        type Target = PyRgeTobPicts;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeTobPicts {
                count: self.count,
                animations: self.animations,
                shape_index: self.shape_index,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeTileSet", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeTileSet {
        loaded: u8,
        random: u8,
        is_water: u8,
        hide_in_editor: u8,
        string_id: i32,
        name: Py<PyString>,
        pict_name: Py<PyString>,
        resource_id: i32,
        shape: i32,
        sound: i32,
        wwise_sound_id: u32,
        wwise_sound_stop_id: u32,
        draw_level: i32,
        draw_class: i32,
        overlay_mask_name: Py<PyString>,
        map_color: (u8, u8, u8),
        map_cliff_color: (u8, u8),
        passable_terrain: u8,
        impassable_terrain: u8,
        is_animated: u8,
        animation_frames: i16,
        pause_frames: i16,
        interval: f32,
        pause_between_loops: f32,
        frame: i16,
        draw_frame: i16,
        animate_last: f32,
        frame_changed: u8,
        drawn: u8,
        frame_data: Py<PyList>,
        terrain_to_draw: i16,
        rows_cols: Py<PyTuple>,
        terrain_unit_masked_density: Py<PyList>,
        obj_types: Py<PyList>,
        obj_density: Py<PyList>,
        obj_placement_flag: Py<PyList>,
        num_obj_type: i16,
        phantom: i16,
    }

    impl_from_python!(
        RgeTileSet,
        PyRgeTileSet {
            loaded,
            random,
            is_water,
            hide_in_editor,
            string_id,
            name,
            pict_name,
            resource_id,
            shape,
            sound,
            wwise_sound_id,
            wwise_sound_stop_id,
            draw_level,
            draw_class,
            overlay_mask_name,
            map_color,
            map_cliff_color,
            passable_terrain,
            impassable_terrain,
            is_animated,
            animation_frames,
            pause_frames,
            interval,
            pause_between_loops,
            frame,
            draw_frame,
            animate_last,
            frame_changed,
            drawn,
            frame_data,
            terrain_to_draw,
            rows_cols,
            terrain_unit_masked_density,
            obj_types,
            obj_density,
            obj_placement_flag,
            num_obj_type,
            phantom
        }
    );
    impl<'py> IntoPyObject<'py> for RgeTileSet {
        type Target = PyRgeTileSet;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeTileSet {
                loaded: self.loaded,
                random: self.random,
                is_water: self.is_water,
                hide_in_editor: self.hide_in_editor,
                string_id: self.string_id,
                name: self.name.into_pyobject(py)?.unbind(),
                pict_name: self.pict_name.into_pyobject(py)?.unbind(),
                resource_id: self.resource_id,
                shape: self.shape,
                sound: self.sound,
                wwise_sound_id: self.wwise_sound_id,
                wwise_sound_stop_id: self.wwise_sound_stop_id,
                draw_level: self.draw_level,
                draw_class: self.draw_class,
                overlay_mask_name: self.overlay_mask_name.into_pyobject(py)?.unbind(),
                map_color: self.map_color,
                map_cliff_color: self.map_cliff_color,
                passable_terrain: self.passable_terrain,
                impassable_terrain: self.impassable_terrain,
                is_animated: self.is_animated,
                animation_frames: self.animation_frames,
                pause_frames: self.pause_frames,
                interval: self.interval,
                pause_between_loops: self.pause_between_loops,
                frame: self.frame,
                draw_frame: self.draw_frame,
                animate_last: self.animate_last,
                frame_changed: self.frame_changed,
                drawn: self.drawn,
                frame_data: self.frame_data.into_pyobject(py)?.cast_into()?.unbind(),
                terrain_to_draw: self.terrain_to_draw,
                rows_cols: self.rows_cols.into_pyobject(py)?.unbind(),
                terrain_unit_masked_density: self
                    .terrain_unit_masked_density
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                obj_types: self.obj_types.into_pyobject(py)?.cast_into()?.unbind(),
                obj_density: self.obj_density.into_pyobject(py)?.cast_into()?.unbind(),
                obj_placement_flag: self
                    .obj_placement_flag
                    .into_iter()
                    .map(|x| x as u16)
                    .collect::<Vec<u16>>() // Needed to avoid Vec<u8> -> bytes conversion
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                num_obj_type: self.num_obj_type,
                phantom: self.phantom,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeTileSize", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeTileSize {
        width: i16,
        height: i16,
        y_delta: i16,
    }

    impl_from_python!(
        RgeTileSize,
        PyRgeTileSize {
            width,
            height,
            y_delta
        }
    );
    impl<'py> IntoPyObject<'py> for RgeTileSize {
        type Target = PyRgeTileSize;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeTileSize {
                width: self.width,
                height: self.height,
                y_delta: self.y_delta,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeMap", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeMap {
        virtual_function_ptr: u32,
        map: u32,
        map_width: i32,
        map_height: i32,
        world_width: i32,
        world_height: i32,
        tilesizes: Py<PyList>,
        padding_ts: i16,
        terrain_types: Py<PyList>,
        map_min_x: f32,
        map_min_y: f32,
        map_max_x: f32,
        map_max_y: f32,
        map_max_xplus1: f32,
        map_max_yplus1: f32,
        num_terrain: i16,
        num_borders: i16,
        max_terrain: i16,
        tile_width: i16,
        tile_height: i16,
        tile_half_height: i16,
        tile_half_width: i16,
        elev_height: i16,
        cur_row: i16,
        cur_col: i16,
        block_beg_row: i16,
        block_end_row: i16,
        block_beg_col: i16,
        block_end_col: i16,
        search_map: u32,
        search_map_rows: u32,
        any_frame_change: u8,
        map_visible_flag: u8,
        fog_flag: u8,
    }

    impl_from_python!(
        RgeMap,
        PyRgeMap {
            virtual_function_ptr,
            map,
            map_width,
            map_height,
            world_width,
            world_height,
            tilesizes,
            padding_ts,
            terrain_types,
            map_min_x,
            map_min_y,
            map_max_x,
            map_max_y,
            map_max_xplus1,
            map_max_yplus1,
            num_terrain,
            num_borders,
            max_terrain,
            tile_width,
            tile_height,
            tile_half_height,
            tile_half_width,
            elev_height,
            cur_row,
            cur_col,
            block_beg_row,
            block_end_row,
            block_beg_col,
            block_end_col,
            search_map,
            search_map_rows,
            any_frame_change,
            map_visible_flag,
            fog_flag
        }
    );
    impl<'py> IntoPyObject<'py> for RgeMap {
        type Target = PyRgeMap;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeMap {
                virtual_function_ptr: self.virtual_function_ptr,
                map: self.map,
                map_width: self.map_width,
                map_height: self.map_height,
                world_width: self.world_width,
                world_height: self.world_height,
                tilesizes: self.tilesizes.into_pyobject(py)?.cast_into()?.unbind(),
                padding_ts: self.padding_ts,
                terrain_types: self.terrain_types.into_pyobject(py)?.cast_into()?.unbind(),
                map_min_x: self.map_min_x,
                map_min_y: self.map_min_y,
                map_max_x: self.map_max_x,
                map_max_y: self.map_max_y,
                map_max_xplus1: self.map_max_xplus1,
                map_max_yplus1: self.map_max_yplus1,
                num_terrain: self.num_terrain,
                num_borders: self.num_borders,
                max_terrain: self.max_terrain,
                tile_width: self.tile_width,
                tile_height: self.tile_height,
                tile_half_height: self.tile_half_height,
                tile_half_width: self.tile_half_width,
                elev_height: self.elev_height,
                cur_row: self.cur_row,
                cur_col: self.cur_col,
                block_beg_row: self.block_beg_row,
                block_end_row: self.block_end_row,
                block_beg_col: self.block_beg_col,
                block_end_col: self.block_end_col,
                search_map: self.search_map,
                search_map_rows: self.search_map_rows,
                any_frame_change: self.any_frame_change,
                map_visible_flag: self.map_visible_flag,
                fog_flag: self.fog_flag,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
