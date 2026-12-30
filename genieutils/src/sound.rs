use binrw::binrw;

use crate::common::{write_since, DebugString};
use crate::versions::Version;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeSoundInfo {
    pub name: DebugString,
    pub resource_id: i32,
    pub percent: i16,
    pub player_id: i16,
    pub culture: i16,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeSound {
    pub id: i16,
    pub play_at_update_count: i16,
    #[br(temp)]
    #[bw(try_calc = sounds.len().try_into())]
    sounds_size: i16,
    pub cache_time: i32,

    /// Stored since 7.1, 100 before that
    #[br(if(version >= Version::Ver71, 100))]
    #[bw(write_with = write_since, args(version, Version::Ver71, "total_probability", 100))]
    pub total_probability: i16,

    #[br(count = sounds_size)]
    pub sounds: Vec<RgeSoundInfo>,
}

#[cfg(feature = "pyo3")]
mod python {
    use super::RgeSound;
    use super::RgeSoundInfo;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyList;
    #[pyclass(name = "RgeSoundInfo", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeSoundInfo {
        pub name: String,
        pub resource_id: i32,
        pub percent: i16,
        pub player_id: i16,
        pub culture: i16,
    }

    impl_from_python!(
        RgeSoundInfo,
        PyRgeSoundInfo {
            name,
            resource_id,
            percent,
            player_id,
            culture
        }
    );

    impl<'py> IntoPyObject<'py> for RgeSoundInfo {
        type Target = PyRgeSoundInfo;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeSoundInfo {
                name: self.name.int_str,
                resource_id: self.resource_id,
                percent: self.percent,
                player_id: self.player_id,
                culture: self.culture,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeSound", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeSound {
        pub id: i16,
        pub play_at_update_count: i16,
        pub cache_time: i32,
        pub total_probability: i16,
        pub sounds: Py<PyList>,
    }

    impl_from_python!(
        RgeSound,
        PyRgeSound {
            id,
            play_at_update_count,
            cache_time,
            total_probability,
            sounds
        }
    );

    impl<'py> IntoPyObject<'py> for RgeSound {
        type Target = PyRgeSound;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeSound {
                id: self.id,
                play_at_update_count: self.play_at_update_count,
                cache_time: self.cache_time,
                total_probability: self.total_probability,
                sounds: self.sounds.into_pyobject(py)?.cast_into()?.unbind(),
            };
            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
