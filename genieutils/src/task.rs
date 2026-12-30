use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::common::write_since;
use crate::versions::Version;

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Task {
    pub task_type: i16,
    pub id: i16,
    pub is_default: u8,
    pub action_type: i16,
    pub class_id: i16,
    pub unit_id: i16,
    pub terrain_id: i16,
    pub resource_in: i16,
    pub resource_multiplier: i16,
    pub resource_out: i16,
    pub unused_resource: i16,
    pub work_value_1: f32,
    pub work_value_2: f32,
    pub work_range: f32,
    pub auto_search_targets: u8,
    pub search_wait_time: f32,
    pub enable_targeting: u8,
    pub combat_level_flag: u8,
    pub gather_type: i16,
    pub work_flag_2: i16,
    pub target_diplomacy: u8,
    pub carry_check: u8,
    pub pick_for_construction: u8,
    pub moving_graphic_id: i16,
    pub proceeding_graphic_id: i16,
    pub working_graphic_id: i16,
    pub carrying_graphic_id: i16,
    pub resource_gathering_sound_id: i16,
    pub resource_deposit_sound_id: i16,
    pub wwise_resource_gathering_sound_id: i32,
    pub wwise_resource_deposit_sound_id: i32,

    /// Stored since 8.5, -1 before that
    #[br(if(version >= Version::Ver85, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver85, "enabled", -1))]
    pub enabled: i16,
}

#[cfg(feature = "pyo3")]
mod python {
    use super::Task;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;

    #[pyclass(name = "Task", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTask {
        task_type: i16,
        id: i16,
        is_default: u8,
        action_type: i16,
        class_id: i16,
        unit_id: i16,
        terrain_id: i16,
        resource_in: i16,
        resource_multiplier: i16,
        resource_out: i16,
        unused_resource: i16,
        work_value_1: f32,
        work_value_2: f32,
        work_range: f32,
        auto_search_targets: u8,
        search_wait_time: f32,
        enable_targeting: u8,
        combat_level_flag: u8,
        gather_type: i16,
        work_flag_2: i16,
        target_diplomacy: u8,
        carry_check: u8,
        pick_for_construction: u8,
        moving_graphic_id: i16,
        proceeding_graphic_id: i16,
        working_graphic_id: i16,
        carrying_graphic_id: i16,
        resource_gathering_sound_id: i16,
        resource_deposit_sound_id: i16,
        wwise_resource_gathering_sound_id: i32,
        wwise_resource_deposit_sound_id: i32,
        enabled: i16,
    }

    impl_from_python!(
        Task,
        PyTask {
            task_type,
            id,
            is_default,
            action_type,
            class_id,
            unit_id,
            terrain_id,
            resource_in,
            resource_multiplier,
            resource_out,
            unused_resource,
            work_value_1,
            work_value_2,
            work_range,
            auto_search_targets,
            search_wait_time,
            enable_targeting,
            combat_level_flag,
            gather_type,
            work_flag_2,
            target_diplomacy,
            carry_check,
            pick_for_construction,
            moving_graphic_id,
            proceeding_graphic_id,
            working_graphic_id,
            carrying_graphic_id,
            resource_gathering_sound_id,
            resource_deposit_sound_id,
            wwise_resource_gathering_sound_id,
            wwise_resource_deposit_sound_id,
            enabled
        }
    );

    impl<'py> IntoPyObject<'py> for Task {
        type Target = PyTask;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTask {
                task_type: self.task_type,
                id: self.id,
                is_default: self.is_default,
                action_type: self.action_type,
                class_id: self.class_id,
                unit_id: self.unit_id,
                terrain_id: self.terrain_id,
                resource_in: self.resource_in,
                resource_multiplier: self.resource_multiplier,
                resource_out: self.resource_out,
                unused_resource: self.unused_resource,
                work_value_1: self.work_value_1,
                work_value_2: self.work_value_2,
                work_range: self.work_range,
                auto_search_targets: self.auto_search_targets,
                search_wait_time: self.search_wait_time,
                enable_targeting: self.enable_targeting,
                combat_level_flag: self.combat_level_flag,
                gather_type: self.gather_type,
                work_flag_2: self.work_flag_2,
                target_diplomacy: self.target_diplomacy,
                carry_check: self.carry_check,
                pick_for_construction: self.pick_for_construction,
                moving_graphic_id: self.moving_graphic_id,
                proceeding_graphic_id: self.proceeding_graphic_id,
                working_graphic_id: self.working_graphic_id,
                carrying_graphic_id: self.carrying_graphic_id,
                resource_gathering_sound_id: self.resource_gathering_sound_id,
                resource_deposit_sound_id: self.resource_deposit_sound_id,
                wwise_resource_gathering_sound_id: self.wwise_resource_gathering_sound_id,
                wwise_resource_deposit_sound_id: self.wwise_resource_deposit_sound_id,
                enabled: self.enabled,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use binrw::{BinRead, BinWrite};
    use std::io::Cursor;

    #[test]
    fn unsupported_fields_must_have_their_default() {
        let write = |task: &Task, version| {
            let mut out = Cursor::new(Vec::new());
            task.write_le_args(&mut out, (version,))
                .map(|()| out.into_inner().len())
        };
        let mut task = Task::read_le_args(&mut Cursor::new([0; 100]), (Version::Ver84,)).unwrap();
        assert_eq!(task.enabled, -1);
        let size = write(&task, Version::Ver84).unwrap();

        task.enabled = 1;
        assert_eq!(write(&task, Version::Ver85).unwrap(), size + 2);
        let err = write(&task, Version::Ver84).unwrap_err().to_string();
        assert!(err.contains("enabled is 1"), "{err}");
    }
}
