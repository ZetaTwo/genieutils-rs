use binrw::binrw;

use crate::common::DebugString;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeEffectCommand {
    pub command: u8,
    pub change_num1: i16,
    pub change_num2: i16,
    pub change_num3: i16,
    pub change_amount: f32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeEffect {
    pub name: DebugString,

    #[br(temp)]
    #[bw(try_calc = effect_list.len().try_into())]
    effect_list_size: i16,

    #[br(count = effect_list_size)]
    pub effect_list: Vec<RgeEffectCommand>,
}

#[cfg(feature = "pyo3")]
pub mod python {
    use super::RgeEffect;
    use super::RgeEffectCommand;
    use crate::common::python::impl_python_conversions;
    use pyo3::prelude::*;
    use pyo3::types::PyList;
    use pyo3::types::PyString;

    #[pyclass(
        name = "RgeEffectCommand",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeEffectCommand {
        pub command: u8,
        pub change_num1: i16,
        pub change_num2: i16,
        pub change_num3: i16,
        pub change_amount: f32,
    }

    impl_python_conversions!(
        RgeEffectCommand,
        PyRgeEffectCommand {
            command,
            change_num1,
            change_num2,
            change_num3,
            change_amount
        }
    );

    #[pyclass(
        name = "RgeEffect",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyRgeEffect {
        name: Py<PyString>,
        effect_list: Py<PyList>,
    }

    impl_python_conversions!(RgeEffect, PyRgeEffect { name, effect_list });
}
