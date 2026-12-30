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
    /// The building that researches the tech
    pub build_obj_id: i16,
    /// Seconds needed to research the tech
    pub research: i16,
    pub button_location: u8,
    pub hotkey_id: i32,
}

#[binrw]
#[brw(import(version: Version))]
#[bw(assert(version >= Version::Ver88 || research_locations.len() == 1, "version {} stores exactly one research location per tech, got {}", version, research_locations.len()))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Tech {
    pub pre_reqs: (i16, i16, i16, i16, i16, i16),
    /// Originally `attribute`, `attribute_cost`, `attribute_used`
    pub attribute_cost: (
        ResearchResourceCost,
        ResearchResourceCost,
        ResearchResourceCost,
    ),
    pub pre_reqs_required: i16,
    pub pre_req_civ: i16,
    pub pre_req_civ_ignore_full_tech_flag: i16,

    #[br(temp, if(version < Version::Ver88))]
    #[bw(if(version < Version::Ver88), calc = research_locations.first().map_or(0, |l| l.build_obj_id))]
    build_obj_id: i16,

    /// 16 bits wide before 7.5
    #[br(parse_with = read_string_id, args(version >= Version::Ver75))]
    #[bw(write_with = write_string_id, args(version >= Version::Ver75))]
    pub string_id: i32,

    /// 16 bits wide before 7.5
    #[br(parse_with = read_string_id, args(version >= Version::Ver75))]
    #[bw(write_with = write_string_id, args(version >= Version::Ver75))]
    pub string_id2: i32,

    #[br(temp, if(version < Version::Ver88))]
    #[bw(if(version < Version::Ver88), calc = research_locations.first().map_or(0, |l| l.research))]
    research: i16,

    pub effect: i16,
    pub track: i16,
    pub icon: i16,

    #[br(temp, if(version < Version::Ver88))]
    #[bw(if(version < Version::Ver88), calc = research_locations.first().map_or(0, |l| l.button_location))]
    button_location: u8,

    pub help_string_id: i32,
    pub help_page_id: i32,

    #[br(temp, if(version < Version::Ver88))]
    #[bw(if(version < Version::Ver88), calc = research_locations.first().map_or(0, |l| l.hotkey_id))]
    hotkey_id: i32,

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
        build_obj_id,
        research,
        button_location,
        hotkey_id,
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
        build_obj_id: i16,
        research: i16,
        button_location: u8,
        hotkey_id: i32,
    }

    impl_from_python!(
        ResearchLocation,
        PyResearchLocation {
            build_obj_id,
            research,
            button_location,
            hotkey_id
        }
    );

    impl<'py> IntoPyObject<'py> for ResearchLocation {
        type Target = PyResearchLocation;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyResearchLocation {
                build_obj_id: self.build_obj_id,
                research: self.research,
                button_location: self.button_location,
                hotkey_id: self.hotkey_id,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "Tech", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTech {
        pre_reqs: (i16, i16, i16, i16, i16, i16),
        attribute_cost: Py<PyTuple>,
        pre_reqs_required: i16,
        pre_req_civ: i16,
        pre_req_civ_ignore_full_tech_flag: i16,
        string_id: i32,
        string_id2: i32,
        effect: i16,
        track: i16,
        icon: i16,
        help_string_id: i32,
        help_page_id: i32,
        name: Py<PyString>,
        repeatable: u8,
        research_locations: Py<PyList>,
    }

    impl_from_python!(
        Tech,
        PyTech {
            pre_reqs,
            attribute_cost,
            pre_reqs_required,
            pre_req_civ,
            pre_req_civ_ignore_full_tech_flag,
            string_id,
            string_id2,
            effect,
            track,
            icon,
            help_string_id,
            help_page_id,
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
                pre_reqs: self.pre_reqs,
                attribute_cost: self.attribute_cost.into_pyobject(py)?.unbind(),
                pre_reqs_required: self.pre_reqs_required,
                pre_req_civ: self.pre_req_civ,
                pre_req_civ_ignore_full_tech_flag: self.pre_req_civ_ignore_full_tech_flag,
                string_id: self.string_id,
                string_id2: self.string_id2,
                effect: self.effect,
                track: self.track,
                icon: self.icon,
                help_string_id: self.help_string_id,
                help_page_id: self.help_page_id,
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
