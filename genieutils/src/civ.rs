use binrw::binrw;
use binrw::helpers::args_iter_with;
use binrw::BinRead;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::common::DebugString;
use crate::unit::RgeMasterStaticObject;
use crate::versions::Version;

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
/// A structure representing a Genie engine civilization
pub struct RgeMasterPlayer {
    /// Originally `type`
    pub player_type: u8,
    pub name: DebugString,

    #[br(temp)]
    #[bw(try_calc = attributes.len().try_into())]
    attributes_size: i16,

    pub tribe_effect: i16,
    pub team_effect: i16,
    #[br(count = attributes_size)]
    pub attributes: Vec<f32>,
    pub culture: u8,

    #[br(temp)]
    #[bw(try_calc = master_object_pointers.len().try_into())]
    pub master_objects_size: i16,

    #[br(count = master_objects_size)]
    pub master_object_pointers: Vec<i32>,

    #[br(parse_with = args_iter_with(&master_object_pointers,
    |reader, endian, &pointer| {
        if pointer == 0 {
            Ok(None)
        } else {
            <RgeMasterStaticObject as BinRead>::read_options(reader, endian, (version,)).map(Some)
        }
    }
    ))]
    #[bw(args(version,))]
    pub master_objects: Vec<Option<RgeMasterStaticObject>>,
}

#[cfg(feature = "pyo3")]
pub mod python {
    use super::RgeMasterPlayer;
    use crate::common::python::impl_python_conversions;
    use pyo3::prelude::*;
    use pyo3::types::PyList;
    use pyo3::types::PyString;

    #[pyclass(
        name = "RgeMasterPlayer",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeMasterPlayer {
        player_type: u8,
        name: Py<PyString>,
        tribe_effect: i16,
        team_effect: i16,
        attributes: Py<PyList>,
        culture: u8,
        master_object_pointers: Py<PyList>,
        master_objects: Py<PyList>,
    }

    impl_python_conversions!(
        RgeMasterPlayer,
        PyRgeMasterPlayer {
            player_type,
            name,
            tribe_effect,
            team_effect,
            attributes,
            culture,
            master_object_pointers,
            master_objects
        }
    );
}
