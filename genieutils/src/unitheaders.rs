use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::task::RgeTask;
use crate::versions::Version;

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeTaskList {
    #[br(temp)]
    #[bw(try_calc = list.len().try_into())]
    list_size: i16,

    #[br(count = list_size, args { inner: (version,) })]
    #[bw(args(version,))]
    pub list: Vec<RgeTask>,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct UnitHeaders {
    pub exists: u8,

    #[br(if(exists != 0, None))]
    #[bw(if(*exists != 0))]
    #[brw(args(version))]
    pub task_list: Option<RgeTaskList>,
}

#[cfg(feature = "pyo3")]
pub mod python {
    use super::RgeTaskList;

    use super::UnitHeaders;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyAny;
    use pyo3::types::PyList;

    #[pyclass(name = "RgeTaskList", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeTaskList {
        list: Py<PyList>,
    }

    impl_from_python!(RgeTaskList, PyRgeTaskList { list });

    impl<'py> IntoPyObject<'py> for RgeTaskList {
        type Target = PyRgeTaskList;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeTaskList {
                list: self.list.into_pyobject(py)?.cast_into()?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "UnitHeaders", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyUnitHeaders {
        exists: u8,
        task_list: Py<PyAny>,
    }

    impl_from_python!(UnitHeaders, PyUnitHeaders { exists, task_list });
    impl<'py> IntoPyObject<'py> for UnitHeaders {
        type Target = PyUnitHeaders;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyUnitHeaders {
                exists: self.exists,
                task_list: self.task_list.into_pyobject(py)?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
