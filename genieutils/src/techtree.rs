use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::versions::Version;

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TribePreregs {
    pub number_preregs: i32,
    pub id: (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    /// Originally `type`
    pub prereg_type: (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TribeAges {
    pub age_id: i32,
    pub age_status: u8,

    #[br(temp)]
    #[bw(try_calc = dependent_building_ids.len().try_into())]
    dependent_building_ids_count: u8,
    #[br(count = dependent_building_ids_count)]
    pub dependent_building_ids: Vec<i32>,

    #[br(temp)]
    #[bw(try_calc = dependent_unit_ids.len().try_into())]
    dependent_unit_ids_count: u8,
    #[br(count = dependent_unit_ids_count)]
    pub dependent_unit_ids: Vec<i32>,

    #[br(temp)]
    #[bw(try_calc = dependent_tech_ids.len().try_into())]
    dependent_tech_ids_count: u8,
    #[br(count = dependent_tech_ids_count)]
    pub dependent_tech_ids: Vec<i32>,

    pub age_preregs: TribePreregs,
    pub num_building_levels: u8,
    pub bld_per_zone: (u8, u8, u8, u8, u8, u8, u8, u8, u8, u8),
    pub grp_len_per_zone: (u8, u8, u8, u8, u8, u8, u8, u8, u8, u8),
    pub max_age_len: u8,
    pub node_type: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TribeBuildings {
    pub building_id: i32,
    pub building_status: u8,
    #[br(temp)]
    #[bw(try_calc = dependent_building_ids.len().try_into())]
    dependent_building_ids_count: u8,
    #[br(count = dependent_building_ids_count)]
    pub dependent_building_ids: Vec<i32>,

    #[br(temp)]
    #[bw(try_calc = dependent_unit_ids.len().try_into())]
    dependent_unit_ids_count: u8,
    #[br(count = dependent_unit_ids_count)]
    pub dependent_unit_ids: Vec<i32>,

    #[br(temp)]
    #[bw(try_calc = dependent_tech_ids.len().try_into())]
    dependent_tech_ids_count: u8,
    #[br(count = dependent_tech_ids_count)]
    pub dependent_tech_ids: Vec<i32>,
    pub building_preregs: TribePreregs,
    pub level_no: u8,
    pub dep_units_tech_per_ages: (u8, u8, u8, u8, u8),
    pub num_unit_tech_zones_per_ages: (u8, u8, u8, u8, u8),
    pub node_type: i32,
    pub inabling_tech_id: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TribeUnits {
    pub unit_id: i32,
    pub unit_status: u8,
    pub build_from: i32,
    pub unit_preregs: TribePreregs,
    pub grp_id: i32,
    #[br(temp)]
    #[bw(try_calc = dependent_unit_ids.len().try_into())]
    dependent_unit_ids_count: u8,
    #[br(count = dependent_unit_ids_count)]
    pub dependent_unit_ids: Vec<i32>,
    pub level_no: i32,
    pub trigger_tech_id: i32,
    pub node_type: i32,
    pub inabling_tech_id: i32,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TribeTechnologies {
    pub tech_id: i32,
    pub tech_status: u8,
    pub research_from: i32,
    #[br(temp)]
    #[bw(try_calc = dependent_building_ids.len().try_into())]
    dependent_building_ids_count: u8,
    #[br(count = dependent_building_ids_count)]
    pub dependent_building_ids: Vec<i32>,

    #[br(temp)]
    #[bw(try_calc = dependent_units_ids.len().try_into())]
    dependent_units_ids_count: u8,
    #[br(count = dependent_units_ids_count)]
    pub dependent_units_ids: Vec<i32>,

    #[br(temp)]
    #[bw(try_calc = dependent_tech_ids.len().try_into())]
    dependent_tech_ids_count: u8,
    #[br(count = dependent_tech_ids_count)]
    pub dependent_tech_ids: Vec<i32>,
    pub tech_preregs: TribePreregs,
    pub grp_id: i32,
    pub level_no: i32,
    pub node_type: i32,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TribeTechTree {
    #[br(temp)]
    #[bw(try_calc = tech_tree_ages.len().try_into())]
    age_count: u8,
    #[br(temp)]
    #[bw(try_calc = tech_tree_buildings.len().try_into())]
    building_count: u8,
    #[br(temp, if(version < Version::Ver89))]
    #[bw(if(version < Version::Ver89), try_calc = tech_tree_units.len().try_into())]
    unit_count_u8: u8,
    #[br(temp, if(version >= Version::Ver89))]
    #[bw(if(version >= Version::Ver89), try_calc = tech_tree_units.len().try_into())]
    unit_count_u16: u16,
    #[br(temp)]
    #[bw(try_calc = tech_tree_techs.len().try_into())]
    research_count: u8,

    pub number_grps: i32,

    #[br(count = age_count)]
    pub tech_tree_ages: Vec<TribeAges>,
    #[br(count = building_count)]
    pub tech_tree_buildings: Vec<TribeBuildings>,
    #[br(count = unit_count_u16.max(unit_count_u8.into()))]
    pub tech_tree_units: Vec<TribeUnits>,
    #[br(count = research_count)]
    pub tech_tree_techs: Vec<TribeTechnologies>,
}

#[cfg(feature = "pyo3")]
pub mod python {
    use super::TribeAges;
    use super::TribeBuildings;
    use super::TribePreregs;
    use super::TribeTechTree;
    use super::TribeTechnologies;
    use super::TribeUnits;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyList;
    #[pyclass(name = "TribePreregs", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTribePreregs {
        pub number_preregs: i32,
        pub id: (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
        pub prereg_type: (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    }

    impl_from_python!(
        TribePreregs,
        PyTribePreregs {
            number_preregs,
            id,
            prereg_type
        }
    );

    impl<'py> IntoPyObject<'py> for TribePreregs {
        type Target = PyTribePreregs;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTribePreregs {
                number_preregs: self.number_preregs,
                id: self.id,
                prereg_type: self.prereg_type,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
    #[pyclass(name = "TribeAges", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTribeAges {
        age_id: i32,
        age_status: u8,
        dependent_building_ids: Py<PyList>,
        dependent_unit_ids: Py<PyList>,
        dependent_tech_ids: Py<PyList>,
        age_preregs: Py<PyTribePreregs>,
        num_building_levels: u8,
        bld_per_zone: (u8, u8, u8, u8, u8, u8, u8, u8, u8, u8),
        grp_len_per_zone: (u8, u8, u8, u8, u8, u8, u8, u8, u8, u8),
        max_age_len: u8,
        node_type: i32,
    }

    impl_from_python!(
        TribeAges,
        PyTribeAges {
            age_id,
            age_status,
            dependent_building_ids,
            dependent_unit_ids,
            dependent_tech_ids,
            age_preregs,
            num_building_levels,
            bld_per_zone,
            grp_len_per_zone,
            max_age_len,
            node_type
        }
    );
    impl<'py> IntoPyObject<'py> for TribeAges {
        type Target = PyTribeAges;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTribeAges {
                age_id: self.age_id,
                age_status: self.age_status,
                dependent_building_ids: self
                    .dependent_building_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                dependent_unit_ids: self
                    .dependent_unit_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                dependent_tech_ids: self
                    .dependent_tech_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                age_preregs: self.age_preregs.into_pyobject(py)?.unbind(),
                num_building_levels: self.num_building_levels,
                bld_per_zone: self.bld_per_zone,
                grp_len_per_zone: self.grp_len_per_zone,
                max_age_len: self.max_age_len,
                node_type: self.node_type,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
    #[pyclass(name = "TribeBuildings", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTribeBuildings {
        building_id: i32,
        building_status: u8,
        dependent_building_ids: Py<PyList>,
        dependent_unit_ids: Py<PyList>,
        dependent_tech_ids: Py<PyList>,
        building_preregs: Py<PyTribePreregs>,
        level_no: u8,
        dep_units_tech_per_ages: (u8, u8, u8, u8, u8),
        num_unit_tech_zones_per_ages: (u8, u8, u8, u8, u8),
        node_type: i32,
        inabling_tech_id: i32,
    }

    impl_from_python!(
        TribeBuildings,
        PyTribeBuildings {
            building_id,
            building_status,
            dependent_building_ids,
            dependent_unit_ids,
            dependent_tech_ids,
            building_preregs,
            level_no,
            dep_units_tech_per_ages,
            num_unit_tech_zones_per_ages,
            node_type,
            inabling_tech_id
        }
    );
    impl<'py> IntoPyObject<'py> for TribeBuildings {
        type Target = PyTribeBuildings;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTribeBuildings {
                building_id: self.building_id,
                building_status: self.building_status,
                dependent_building_ids: self
                    .dependent_building_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                dependent_unit_ids: self
                    .dependent_unit_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                dependent_tech_ids: self
                    .dependent_tech_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                building_preregs: self.building_preregs.into_pyobject(py)?.unbind(),
                level_no: self.level_no,
                dep_units_tech_per_ages: self.dep_units_tech_per_ages,
                num_unit_tech_zones_per_ages: self.num_unit_tech_zones_per_ages,
                node_type: self.node_type,
                inabling_tech_id: self.inabling_tech_id,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
    #[pyclass(name = "TribeUnits", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTribeUnits {
        unit_id: i32,
        unit_status: u8,
        build_from: i32,
        unit_preregs: Py<PyTribePreregs>,
        grp_id: i32,
        dependent_unit_ids: Py<PyList>,
        level_no: i32,
        trigger_tech_id: i32,
        node_type: i32,
        inabling_tech_id: i32,
    }

    impl_from_python!(
        TribeUnits,
        PyTribeUnits {
            unit_id,
            unit_status,
            build_from,
            unit_preregs,
            grp_id,
            dependent_unit_ids,
            level_no,
            trigger_tech_id,
            node_type,
            inabling_tech_id
        }
    );
    impl<'py> IntoPyObject<'py> for TribeUnits {
        type Target = PyTribeUnits;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTribeUnits {
                unit_id: self.unit_id,
                unit_status: self.unit_status,
                build_from: self.build_from,
                unit_preregs: self.unit_preregs.into_pyobject(py)?.unbind(),
                grp_id: self.grp_id,
                dependent_unit_ids: self
                    .dependent_unit_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                level_no: self.level_no,
                trigger_tech_id: self.trigger_tech_id,
                node_type: self.node_type,
                inabling_tech_id: self.inabling_tech_id,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
    #[pyclass(name = "TribeTechnologies", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTribeTechnologies {
        tech_id: i32,
        tech_status: u8,
        research_from: i32,
        dependent_building_ids: Py<PyList>,
        dependent_units_ids: Py<PyList>,
        dependent_tech_ids: Py<PyList>,
        tech_preregs: Py<PyTribePreregs>,
        grp_id: i32,
        level_no: i32,
        node_type: i32,
    }

    impl_from_python!(
        TribeTechnologies,
        PyTribeTechnologies {
            tech_id,
            tech_status,
            research_from,
            dependent_building_ids,
            dependent_units_ids,
            dependent_tech_ids,
            tech_preregs,
            grp_id,
            level_no,
            node_type
        }
    );
    impl<'py> IntoPyObject<'py> for TribeTechnologies {
        type Target = PyTribeTechnologies;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTribeTechnologies {
                tech_id: self.tech_id,
                tech_status: self.tech_status,
                research_from: self.research_from,
                dependent_building_ids: self
                    .dependent_building_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                dependent_units_ids: self
                    .dependent_units_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                dependent_tech_ids: self
                    .dependent_tech_ids
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                tech_preregs: self.tech_preregs.into_pyobject(py)?.unbind(),
                grp_id: self.grp_id,
                level_no: self.level_no,
                node_type: self.node_type,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
    #[pyclass(name = "TribeTechTree", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTribeTechTree {
        pub number_grps: i32,
        pub tech_tree_ages: Py<PyList>,
        pub tech_tree_buildings: Py<PyList>,
        pub tech_tree_units: Py<PyList>,
        pub tech_tree_techs: Py<PyList>,
    }

    impl_from_python!(
        TribeTechTree,
        PyTribeTechTree {
            number_grps,
            tech_tree_ages,
            tech_tree_buildings,
            tech_tree_units,
            tech_tree_techs
        }
    );
    impl<'py> IntoPyObject<'py> for TribeTechTree {
        type Target = PyTribeTechTree;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTribeTechTree {
                number_grps: self.number_grps,
                tech_tree_ages: self.tech_tree_ages.into_pyobject(py)?.cast_into()?.unbind(),
                tech_tree_buildings: self
                    .tech_tree_buildings
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                tech_tree_units: self
                    .tech_tree_units
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                tech_tree_techs: self
                    .tech_tree_techs
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
