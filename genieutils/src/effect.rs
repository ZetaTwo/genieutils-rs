use binrw::binrw;

use crate::common::DebugString;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct EffectCommand {
    pub effect_type: u8,
    pub a: i16,
    pub b: i16,
    pub c: i16,
    pub d: f32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Effect {
    pub name: DebugString,

    #[br(temp)]
    #[bw(try_calc = effect_commands.len().try_into())]
    effect_command_count: i16,

    #[br(count = effect_command_count)]
    pub effect_commands: Vec<EffectCommand>,
}

#[cfg(feature = "pyo3")]
mod python {
    use super::Effect;
    use super::EffectCommand;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyList;
    use pyo3::types::PyString;
    #[pyclass(name = "EffectCommand", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyEffectCommand {
        pub effect_type: u8,
        pub a: i16,
        pub b: i16,
        pub c: i16,
        pub d: f32,
    }

    impl_from_python!(
        EffectCommand,
        PyEffectCommand {
            effect_type,
            a,
            b,
            c,
            d
        }
    );

    impl<'py> IntoPyObject<'py> for EffectCommand {
        type Target = PyEffectCommand;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyEffectCommand {
                effect_type: self.effect_type,
                a: self.a,
                b: self.b,
                c: self.c,
                d: self.d,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
    #[pyclass(name = "Effect", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyEffect {
        name: Py<PyString>,
        effect_commands: Py<PyList>,
    }

    impl_from_python!(
        Effect,
        PyEffect {
            name,
            effect_commands
        }
    );

    impl<'py> IntoPyObject<'py> for Effect {
        type Target = PyEffect;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyEffect {
                name: self.name.into_pyobject(py)?.unbind(),
                effect_commands: self
                    .effect_commands
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
