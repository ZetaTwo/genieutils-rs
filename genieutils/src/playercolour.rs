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
pub mod python {
    use super::RgeColorTable;
    use crate::common::python::impl_python_conversions;
    use pyo3::prelude::*;

    #[pyclass(
        name = "RgeColorTable",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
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

    impl_python_conversions!(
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
}
