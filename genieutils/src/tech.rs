use binrw::binrw;

use crate::common::{read_string_id, write_since, write_string_id, DebugString};
use crate::versions::Version;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ResearchResourceCost {
    pub cost_type: i16,
    pub amount: i16,
    pub flag: u8,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ResearchLocation {
    pub location_id: i16,
    pub research_time: i16,
    pub button_id: u8,
    pub hot_key_id: i32,
}

#[binrw]
#[brw(import(version: Version))]
#[bw(assert(version >= Version::Ver88 || research_locations.len() == 1, "version {} stores exactly one research location per tech, got {}", version, research_locations.len()))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Tech {
    pub required_techs: (i16, i16, i16, i16, i16, i16),
    pub resource_costs: (
        ResearchResourceCost,
        ResearchResourceCost,
        ResearchResourceCost,
    ),
    pub required_tech_count: i16,
    pub civ: i16,
    pub full_tech_mode: i16,

    #[br(temp, if(version < Version::Ver88))]
    #[bw(if(version < Version::Ver88), calc = research_locations.first().map_or(0, |l| l.location_id))]
    research_location: i16,

    /// 16 bits wide before 7.5
    #[br(parse_with = read_string_id, args(version >= Version::Ver75))]
    #[bw(write_with = write_string_id, args(version >= Version::Ver75))]
    pub language_dll_name: i32,

    /// 16 bits wide before 7.5
    #[br(parse_with = read_string_id, args(version >= Version::Ver75))]
    #[bw(write_with = write_string_id, args(version >= Version::Ver75))]
    pub language_dll_description: i32,

    #[br(temp, if(version < Version::Ver88))]
    #[bw(if(version < Version::Ver88), calc = research_locations.first().map_or(0, |l| l.research_time))]
    research_time: i16,

    pub effect_id: i16,
    pub tech_type: i16,
    pub icon_id: i16,

    #[br(temp, if(version < Version::Ver88))]
    #[bw(if(version < Version::Ver88), calc = research_locations.first().map_or(0, |l| l.button_id))]
    button_id: u8,

    pub language_dll_help: i32,
    pub language_dll_tech_tree: i32,

    #[br(temp, if(version < Version::Ver88))]
    #[bw(if(version < Version::Ver88), calc = research_locations.first().map_or(0, |l| l.hot_key_id))]
    hot_key: i32,

    pub name: DebugString,

    /// Stored since 7.2, 0 before that
    #[br(if(version >= Version::Ver72, 0))]
    #[bw(write_with = write_since, args(version, Version::Ver72, "repeatable", 0))]
    pub repeatable: u8,

    #[br(temp, if(version >= Version::Ver88))]
    #[bw(if(version >= Version::Ver88), try_calc = research_locations.len().try_into())]
    research_location_count: i16,

    /// Exactly one entry before 8.8
    #[br(if(version >= Version::Ver88, vec![ResearchLocation {
        location_id: research_location,
        research_time,
        button_id,
        hot_key_id: hot_key,
    }]))]
    #[br(count = research_location_count)]
    #[bw(if(version >= Version::Ver88))]
    pub research_locations: Vec<ResearchLocation>,
}

#[cfg(feature = "pyo3")]
mod python {
    use super::ResearchLocation;
    use super::ResearchResourceCost;
    use super::Tech;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyList;
    use pyo3::types::PyString;
    use pyo3::types::PyTuple;

    #[pyclass(name = "ResearchResourceCost", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyResearchResourceCost {
        cost_type: i16,
        amount: i16,
        flag: u8,
    }

    impl_from_python!(
        ResearchResourceCost,
        PyResearchResourceCost {
            cost_type,
            amount,
            flag
        }
    );

    impl<'py> IntoPyObject<'py> for ResearchResourceCost {
        type Target = PyResearchResourceCost;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyResearchResourceCost {
                cost_type: self.cost_type,
                amount: self.amount,
                flag: self.flag,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "ResearchLocation", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyResearchLocation {
        location_id: i16,
        research_time: i16,
        button_id: u8,
        hot_key_id: i32,
    }

    impl_from_python!(
        ResearchLocation,
        PyResearchLocation {
            location_id,
            research_time,
            button_id,
            hot_key_id
        }
    );

    impl<'py> IntoPyObject<'py> for ResearchLocation {
        type Target = PyResearchLocation;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyResearchLocation {
                location_id: self.location_id,
                research_time: self.research_time,
                button_id: self.button_id,
                hot_key_id: self.hot_key_id,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "Tech", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTech {
        required_techs: (i16, i16, i16, i16, i16, i16),
        resource_costs: Py<PyTuple>,
        required_tech_count: i16,
        civ: i16,
        full_tech_mode: i16,
        language_dll_name: i32,
        language_dll_description: i32,
        effect_id: i16,
        tech_type: i16,
        icon_id: i16,
        language_dll_help: i32,
        language_dll_tech_tree: i32,
        name: Py<PyString>,
        repeatable: u8,
        research_locations: Py<PyList>,
    }

    impl_from_python!(
        Tech,
        PyTech {
            required_techs,
            resource_costs,
            required_tech_count,
            civ,
            full_tech_mode,
            language_dll_name,
            language_dll_description,
            effect_id,
            tech_type,
            icon_id,
            language_dll_help,
            language_dll_tech_tree,
            name,
            repeatable,
            research_locations
        }
    );

    impl<'py> IntoPyObject<'py> for Tech {
        type Target = PyTech;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTech {
                required_techs: self.required_techs,
                resource_costs: self.resource_costs.into_pyobject(py)?.unbind(),
                required_tech_count: self.required_tech_count,
                civ: self.civ,
                full_tech_mode: self.full_tech_mode,
                language_dll_name: self.language_dll_name,
                language_dll_description: self.language_dll_description,
                effect_id: self.effect_id,
                tech_type: self.tech_type,
                icon_id: self.icon_id,
                language_dll_help: self.language_dll_help,
                language_dll_tech_tree: self.language_dll_tech_tree,
                name: self.name.into_pyobject(py)?.unbind(),
                repeatable: self.repeatable,
                research_locations: self
                    .research_locations
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
