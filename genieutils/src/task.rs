use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::common::write_since;
use crate::versions::Version;

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeTask {
    pub task_type: i16,
    pub id: i16,
    pub is_default: u8,
    pub action_type: i16,
    pub object_group: i16,
    pub object_id: i16,
    pub terrain_id: i16,
    pub attribute_type: i16,
    pub attribute_type2: i16,
    pub attribute_type3: i16,
    pub attribute_type4: i16,
    pub work_val1: f32,
    pub work_val2: f32,
    pub work_range: f32,
    pub search_flag: u8,
    pub search_wait_time: f32,
    pub combat_level: u8,
    pub combat_level_flag: u8,
    pub work_flag: i16,
    pub work_flag2: i16,
    pub owner_type: u8,
    pub holding_attr: u8,
    pub state_building: u8,
    pub move_sprite: i16,
    pub work_sprite: i16,
    pub work_sprite2: i16,
    pub carry_sprite: i16,
    pub work_sound: i16,
    pub work_sound2: i16,
    pub wwise_resource_gathering_sound_id: i32,
    pub wwise_resource_deposit_sound_id: i32,

    /// Stored since 8.5, -1 before that
    #[br(if(version >= Version::Ver85, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver85, "enabled", -1))]
    pub enabled: i16,
}

#[cfg(feature = "pyo3")]
mod python {
    use super::RgeTask;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;

    #[pyclass(name = "RgeTask", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyRgeTask {
        task_type: i16,
        id: i16,
        is_default: u8,
        action_type: i16,
        object_group: i16,
        object_id: i16,
        terrain_id: i16,
        attribute_type: i16,
        attribute_type2: i16,
        attribute_type3: i16,
        attribute_type4: i16,
        work_val1: f32,
        work_val2: f32,
        work_range: f32,
        search_flag: u8,
        search_wait_time: f32,
        combat_level: u8,
        combat_level_flag: u8,
        work_flag: i16,
        work_flag2: i16,
        owner_type: u8,
        holding_attr: u8,
        state_building: u8,
        move_sprite: i16,
        work_sprite: i16,
        work_sprite2: i16,
        carry_sprite: i16,
        work_sound: i16,
        work_sound2: i16,
        wwise_resource_gathering_sound_id: i32,
        wwise_resource_deposit_sound_id: i32,
        enabled: i16,
    }

    impl_from_python!(
        RgeTask,
        PyRgeTask {
            task_type,
            id,
            is_default,
            action_type,
            object_group,
            object_id,
            terrain_id,
            attribute_type,
            attribute_type2,
            attribute_type3,
            attribute_type4,
            work_val1,
            work_val2,
            work_range,
            search_flag,
            search_wait_time,
            combat_level,
            combat_level_flag,
            work_flag,
            work_flag2,
            owner_type,
            holding_attr,
            state_building,
            move_sprite,
            work_sprite,
            work_sprite2,
            carry_sprite,
            work_sound,
            work_sound2,
            wwise_resource_gathering_sound_id,
            wwise_resource_deposit_sound_id,
            enabled
        }
    );

    impl<'py> IntoPyObject<'py> for RgeTask {
        type Target = PyRgeTask;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeTask {
                task_type: self.task_type,
                id: self.id,
                is_default: self.is_default,
                action_type: self.action_type,
                object_group: self.object_group,
                object_id: self.object_id,
                terrain_id: self.terrain_id,
                attribute_type: self.attribute_type,
                attribute_type2: self.attribute_type2,
                attribute_type3: self.attribute_type3,
                attribute_type4: self.attribute_type4,
                work_val1: self.work_val1,
                work_val2: self.work_val2,
                work_range: self.work_range,
                search_flag: self.search_flag,
                search_wait_time: self.search_wait_time,
                combat_level: self.combat_level,
                combat_level_flag: self.combat_level_flag,
                work_flag: self.work_flag,
                work_flag2: self.work_flag2,
                owner_type: self.owner_type,
                holding_attr: self.holding_attr,
                state_building: self.state_building,
                move_sprite: self.move_sprite,
                work_sprite: self.work_sprite,
                work_sprite2: self.work_sprite2,
                carry_sprite: self.carry_sprite,
                work_sound: self.work_sound,
                work_sound2: self.work_sound2,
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
        let write = |task: &RgeTask, version| {
            let mut out = Cursor::new(Vec::new());
            task.write_le_args(&mut out, (version,))
                .map(|()| out.into_inner().len())
        };
        let mut task =
            RgeTask::read_le_args(&mut Cursor::new([0; 100]), (Version::Ver84,)).unwrap();
        assert_eq!(task.enabled, -1);
        let size = write(&task, Version::Ver84).unwrap();

        task.enabled = 1;
        assert_eq!(write(&task, Version::Ver85).unwrap(), size + 2);
        let err = write(&task, Version::Ver84).unwrap_err().to_string();
        assert!(err.contains("enabled is 1"), "{err}");
    }
}
