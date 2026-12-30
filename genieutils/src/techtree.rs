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
    use crate::common::python::impl_python_conversions;
    use pyo3::prelude::*;
    use pyo3::types::PyList;

    #[pyclass(
        name = "TribePreregs",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyTribePreregs {
        pub number_preregs: i32,
        pub id: (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
        pub prereg_type: (i32, i32, i32, i32, i32, i32, i32, i32, i32, i32),
    }

    impl_python_conversions!(
        TribePreregs,
        PyTribePreregs {
            number_preregs,
            id,
            prereg_type
        }
    );

    #[pyclass(
        name = "TribeAges",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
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

    impl_python_conversions!(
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

    #[pyclass(
        name = "TribeBuildings",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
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

    impl_python_conversions!(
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

    #[pyclass(
        name = "TribeUnits",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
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

    impl_python_conversions!(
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

    #[pyclass(
        name = "TribeTechnologies",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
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

    impl_python_conversions!(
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

    #[pyclass(
        name = "TribeTechTree",
        module = "genieutils_rs",
        get_all,
        set_all,
        new = "from_fields"
    )]
    pub struct PyTribeTechTree {
        pub number_grps: i32,
        pub tech_tree_ages: Py<PyList>,
        pub tech_tree_buildings: Py<PyList>,
        pub tech_tree_units: Py<PyList>,
        pub tech_tree_techs: Py<PyList>,
    }

    impl_python_conversions!(
        TribeTechTree,
        PyTribeTechTree {
            number_grps,
            tech_tree_ages,
            tech_tree_buildings,
            tech_tree_units,
            tech_tree_techs
        }
    );
}
