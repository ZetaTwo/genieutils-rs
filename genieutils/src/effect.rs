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
mod python {
    use super::RgeEffect;
    use super::RgeEffectCommand;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyList;
    use pyo3::types::PyString;
    #[pyclass(name = "RgeEffectCommand", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeEffectCommand {
        pub command: u8,
        pub change_num1: i16,
        pub change_num2: i16,
        pub change_num3: i16,
        pub change_amount: f32,
    }

    impl_from_python!(
        RgeEffectCommand,
        PyRgeEffectCommand {
            command,
            change_num1,
            change_num2,
            change_num3,
            change_amount
        }
    );

    impl<'py> IntoPyObject<'py> for RgeEffectCommand {
        type Target = PyRgeEffectCommand;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeEffectCommand {
                command: self.command,
                change_num1: self.change_num1,
                change_num2: self.change_num2,
                change_num3: self.change_num3,
                change_amount: self.change_amount,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
    #[pyclass(name = "RgeEffect", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeEffect {
        name: Py<PyString>,
        effect_list: Py<PyList>,
    }

    impl_from_python!(RgeEffect, PyRgeEffect { name, effect_list });

    impl<'py> IntoPyObject<'py> for RgeEffect {
        type Target = PyRgeEffect;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeEffect {
                name: self.name.into_pyobject(py)?.unbind(),
                effect_list: self.effect_list.into_pyobject(py)?.cast_into()?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
