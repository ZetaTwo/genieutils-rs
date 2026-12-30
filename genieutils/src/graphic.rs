use binrw::binrw;

use crate::common::DebugString;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgePictureList {
    pub picture_num: i16,
    pub padding_1: i16,
    pub sprite: i32,
    pub offset_x: i16,
    pub offset_y: i16,
    pub facet: i16,
    pub padding_2: i16,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeSoundList {
    pub frame: i16,
    pub sound: i16,
    pub wwise_sound_id: i32,
    pub frame2: i16,
    pub sound2: i16,
    pub wwise_sound_id_2: i32,
    pub frame3: i16,
    pub sound3: i16,
    pub wwise_sound_id_3: i32,
}

#[binrw]
#[brw(little)]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeSprite {
    pub name: DebugString,
    pub pict_name: DebugString,
    pub particle_effect_name: DebugString,
    pub resource_id: i32,
    pub loaded: u8,
    pub color_flag: u8,
    pub draw_level: u8,
    pub color_table: i16,
    pub transparent_picking_flag: u8,
    /// Originally `box_x1`, `box_y1`, `box_x2`, `box_y2`
    pub bounding_box: (i16, i16, i16, i16),

    #[br(temp)]
    #[bw(try_calc = draw_list.len().try_into())]
    draw_list_size: i16,

    pub main_sound: i16,
    pub wwise_sound_id: i32,
    pub micro_man_sound: u8,
    pub frame_num: i16,

    // TODO: Is this correct? Why is the count set even when unused?
    /*#[br(temp)]
    #[bw(try_calc = sound_list.len().try_into())]*/
    pub facet_num: i16,

    pub base_speed: f32,
    pub duration: f32,
    pub pause_between_loops: f32,
    pub flag: u8,
    pub id: i16,
    pub mirror_flag: u8,
    pub editor_flag: u8,

    #[br(count = draw_list_size)]
    pub draw_list: Vec<RgePictureList>,

    #[br(count = facet_num, if(micro_man_sound != 0))]
    pub sound_list: Vec<RgeSoundList>,
}

#[cfg(feature = "pyo3")]
pub mod python {
    use crate::common::python::impl_python_conversions;
    use pyo3::prelude::*;
    use pyo3::types::{PyList, PyString};

    use super::{RgePictureList, RgeSoundList, RgeSprite};

    #[pyclass(
        name = "RgePictureList",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgePictureList {
        picture_num: i16,
        padding_1: i16,
        sprite: i32,
        offset_x: i16,
        offset_y: i16,
        facet: i16,
        padding_2: i16,
    }

    impl_python_conversions!(
        RgePictureList,
        PyRgePictureList {
            picture_num,
            padding_1,
            sprite,
            offset_x,
            offset_y,
            facet,
            padding_2
        }
    );

    #[pyclass(
        name = "RgeSoundList",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeSoundList {
        frame: i16,
        sound: i16,
        wwise_sound_id: i32,
        frame2: i16,
        sound2: i16,
        wwise_sound_id_2: i32,
        frame3: i16,
        sound3: i16,
        wwise_sound_id_3: i32,
    }

    impl_python_conversions!(
        RgeSoundList,
        PyRgeSoundList {
            frame,
            sound,
            wwise_sound_id,
            frame2,
            sound2,
            wwise_sound_id_2,
            frame3,
            sound3,
            wwise_sound_id_3
        }
    );

    #[pyclass(
        name = "RgeSprite",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeSprite {
        name: Py<PyString>,
        pict_name: Py<PyString>,
        particle_effect_name: Py<PyString>,
        resource_id: i32,
        loaded: u8,
        color_flag: u8,
        draw_level: u8,
        color_table: i16,
        transparent_picking_flag: u8,
        bounding_box: (i16, i16, i16, i16),
        main_sound: i16,
        wwise_sound_id: i32,
        micro_man_sound: u8,
        frame_num: i16,
        facet_num: i16,
        base_speed: f32,
        duration: f32,
        pause_between_loops: f32,
        flag: u8,
        id: i16,
        mirror_flag: u8,
        editor_flag: u8,
        draw_list: Py<PyList>,
        sound_list: Py<PyList>,
    }

    impl_python_conversions!(
        RgeSprite,
        PyRgeSprite {
            name,
            pict_name,
            particle_effect_name,
            resource_id,
            loaded,
            color_flag,
            draw_level,
            color_table,
            transparent_picking_flag,
            bounding_box,
            main_sound,
            wwise_sound_id,
            micro_man_sound,
            frame_num,
            facet_num,
            base_speed,
            duration,
            pause_between_loops,
            flag,
            id,
            mirror_flag,
            editor_flag,
            draw_list,
            sound_list
        }
    );
}
