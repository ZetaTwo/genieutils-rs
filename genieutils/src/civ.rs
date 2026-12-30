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
mod python {
    use super::RgeMasterPlayer;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyList;
    use pyo3::types::PyString;
    #[pyclass(name = "RgeMasterPlayer", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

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

    impl_from_python!(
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

    impl<'py> IntoPyObject<'py> for RgeMasterPlayer {
        type Target = PyRgeMasterPlayer;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeMasterPlayer {
                player_type: self.player_type,
                name: self.name.into_pyobject(py)?.unbind(),
                tribe_effect: self.tribe_effect,
                team_effect: self.team_effect,
                attributes: self.attributes.into_pyobject(py)?.cast_into()?.unbind(),
                culture: self.culture,
                master_object_pointers: self
                    .master_object_pointers
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                master_objects: self.master_objects.into_pyobject(py)?.cast_into()?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
