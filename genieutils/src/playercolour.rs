use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeColorTable {
    pub id: i32,
    pub color_transform_base: i32,
    pub unit_outline_color: i32,
    pub selection_color1: i32,
    pub selection_color2: i32,
    pub mini_map_color1: i32,
    pub mini_map_color2: i32,
    pub mini_map_color3: i32,
    pub reference_id: i32,
}

#[cfg(feature = "pyo3")]
mod python {
    use super::RgeColorTable;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;

    #[pyclass(name = "RgeColorTable", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeColorTable {
        pub id: i32,
        pub color_transform_base: i32,
        pub unit_outline_color: i32,
        pub selection_color1: i32,
        pub selection_color2: i32,
        pub mini_map_color1: i32,
        pub mini_map_color2: i32,
        pub mini_map_color3: i32,
        pub reference_id: i32,
    }

    impl_from_python!(
        RgeColorTable,
        PyRgeColorTable {
            id,
            color_transform_base,
            unit_outline_color,
            selection_color1,
            selection_color2,
            mini_map_color1,
            mini_map_color2,
            mini_map_color3,
            reference_id
        }
    );

    impl<'py> IntoPyObject<'py> for RgeColorTable {
        type Target = PyRgeColorTable;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeColorTable {
                id: self.id,
                color_transform_base: self.color_transform_base,
                unit_outline_color: self.unit_outline_color,
                selection_color1: self.selection_color1,
                selection_color2: self.selection_color2,
                mini_map_color1: self.mini_map_color1,
                mini_map_color2: self.mini_map_color2,
                mini_map_color3: self.mini_map_color3,
                reference_id: self.reference_id,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
