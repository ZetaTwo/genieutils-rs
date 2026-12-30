use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::common::{read_string_id, write_since, write_string_id, DebugString, UnitType};
use crate::task::Task;
use crate::versions::Version;

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ResourceStorage {
    pub storage_type: i16,
    pub amount: f32,
    pub flag: u8,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DamageGraphic {
    pub graphic_id: i16,
    pub damage_percent: u8,
    /// The game writes `damage_percent` as 16 bits, so this holds a stray copy of `apply_mode`
    /// or 0. Unused, and only kept to save files unchanged.
    pub padding: u8,
    pub apply_mode: u8,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct DeadFish {
    pub walking_graphic: i16,
    pub running_graphic: i16,
    pub rotation_speed: f32,
    pub old_size_class: u8,
    pub tracking_unit: i16,
    pub tracking_unit_mode: u8,
    pub tracking_unit_density: f32,
    pub old_move_algorithm: u8,
    pub turn_radius: f32,
    pub turn_radius_speed: f32,
    pub max_yaw_per_second_moving: f32,
    pub stationary_yaw_revolution_time: f32,
    pub max_yaw_per_second_stationary: f32,

    /// Stored since 7.1, 1.0 before that
    #[br(if(version >= Version::Ver71, 1.0))]
    #[bw(write_with = write_since, args(version, Version::Ver71, "min_collision_size_multiplier", 1.0))]
    pub min_collision_size_multiplier: f32,
}

/// The number of drop sites of every unit before 7.8
fn fixed_drop_sites(version: Version) -> i16 {
    if version >= Version::Ver72 {
        3
    } else {
        2
    }
}

#[binrw]
#[br(import(version: Version))]
#[bw(import(version: Version))]
#[bw(assert(version >= Version::Ver78 || drop_sites.len() == fixed_drop_sites(version) as usize, "version {} stores exactly {} drop sites per unit, got {}", version, fixed_drop_sites(version), drop_sites.len()))]
#[bw(assert(version >= Version::Ver72 || tasks.is_empty(), "version {} does not store tasks per unit", version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Bird {
    pub default_task_id: i16,
    pub search_radius: f32,
    pub work_rate: f32,

    #[br(temp)]
    #[br(if(version >= Version::Ver78, fixed_drop_sites(version)))]
    #[bw(if(version >= Version::Ver78))]
    #[bw(try_calc = drop_sites.len().try_into())]
    drop_sites_size: i16,

    /// Exactly 2 entries before 7.2 and 3 before 7.8
    #[br(count = drop_sites_size)]
    pub drop_sites: Vec<i16>,

    pub task_swap_group: u8,
    pub attack_sound: i16,
    pub move_sound: i16,
    pub wwise_attack_sound_id: i32,
    pub wwise_move_sound_id: i32,
    pub run_pattern: u8,

    #[br(temp, if(version >= Version::Ver72))]
    #[bw(if(version >= Version::Ver72), try_calc = tasks.len().try_into())]
    tasks_size: i16,

    /// Stored since 7.2, see [`crate::UnitHeaders`] for earlier versions
    #[br(count = tasks_size, args { inner: (version,) })]
    #[bw(args(version,))]
    pub tasks: Vec<Task>,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AttackOrArmor {
    pub attribute_class: i16,
    pub amount: i16,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Type50 {
    pub base_armor: i16,

    #[br(temp)]
    #[bw(try_calc = attacks.len().try_into())]
    attack_count: i16,

    #[br(count = attack_count)]
    pub attacks: Vec<AttackOrArmor>,

    #[br(temp)]
    #[bw(try_calc = armours.len().try_into())]
    armour_count: i16,

    #[br(count = armour_count)]
    pub armours: Vec<AttackOrArmor>,

    pub defense_terrain_bonus: i16,

    /// Stored since 7.3, 0.0 before that
    #[br(if(version >= Version::Ver73, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver73, "bonus_damage_resistance", 0.0))]
    pub bonus_damage_resistance: f32,

    pub max_range: f32,
    pub blast_width: f32,
    pub reload_time: f32,
    pub projectile_unit_id: i16,
    pub accuracy_percent: i16,
    pub break_off_combat: u8,
    pub frame_delay: i16,
    pub graphic_displacement: (f32, f32, f32),
    pub blast_attack_level: u8,
    pub min_range: f32,
    pub accuracy_dispersion: f32,
    pub attack_graphic: i16,
    pub displayed_melee_armour: i16,
    pub displayed_attack: i16,
    pub displayed_range: f32,
    pub displayed_reload_time: f32,

    /// Stored since 7.7, 0.0 before that
    #[br(if(version >= Version::Ver77, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver77, "blast_damage", 0.0))]
    pub blast_damage: f32,

    /// Stored since 7.9, 0.0 before that
    #[br(if(version >= Version::Ver79, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver79, "damage_reflection", 0.0))]
    pub damage_reflection: f32,

    /// Stored since 7.9, 1.0 before that
    #[br(if(version >= Version::Ver79, 1.0))]
    #[bw(write_with = write_since, args(version, Version::Ver79, "friendly_fire_damage", 1.0))]
    pub friendly_fire_damage: f32,

    /// Stored since 8.4, -1 before that
    #[br(if(version >= Version::Ver84, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver84, "interrupt_frame", -1))]
    pub interrupt_frame: i16,

    /// Stored since 8.4, 0.0 before that
    #[br(if(version >= Version::Ver84, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver84, "garrison_firepower", 0.0))]
    pub garrison_firepower: f32,

    /// Stored since 8.4, -1 before that
    #[br(if(version >= Version::Ver84, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver84, "attack_graphic_2", -1))]
    pub attack_graphic_2: i16,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Projectile {
    pub projectile_type: u8,
    pub smart_mode: u8,
    pub hit_mode: u8,
    pub vanish_mode: u8,
    pub area_effect_specials: u8,
    pub projectile_arc: f32,
}
#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct ResourceCost {
    pub cost_type: i16,
    pub amount: i16,
    pub flag: i16,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TrainLocation {
    pub train_time: i16,
    pub unit_id: i16,
    pub button_id: u8,

    /// Stored since 8.7, 16_000 before that, see [`Unit::hot_key`] for those versions
    #[br(if(version >= Version::Ver87, 16_000))]
    #[bw(write_with = write_since, args(version, Version::Ver87, "hot_key_id", 16_000))]
    pub hot_key_id: i32,
}

#[binrw]
#[brw(import(version: Version))]
#[bw(assert(version >= Version::Ver86 || train_locations.len() == 1, "version {} stores exactly one train location per unit, got {}", version, train_locations.len()))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Creatable {
    pub resource_costs: (ResourceCost, ResourceCost, ResourceCost),

    #[br(temp, if(version >= Version::Ver86, 1))]
    #[bw(if(version >= Version::Ver86), try_calc = train_locations.len().try_into())]
    train_location_count: i16,

    /// Exactly one entry before 8.6
    #[br(count = train_location_count, args { inner: (version,) })]
    #[bw(args(version,))]
    pub train_locations: Vec<TrainLocation>,

    pub rear_attack_modifier: f32,
    pub flank_attack_modifier: f32,
    pub creatable_type: u8,
    pub hero_mode: u8,
    pub garrison_graphic: i32,

    /// Stored since 7.1, -1 before that
    #[br(if(version >= Version::Ver71, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver71, "spawning_graphic", -1))]
    pub spawning_graphic: i16,

    /// Stored since 7.1, -1 before that
    #[br(if(version >= Version::Ver71, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver71, "upgrade_graphic", -1))]
    pub upgrade_graphic: i16,

    /// Stored since 7.4, -1 before that
    #[br(if(version >= Version::Ver74, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver74, "hero_glow_graphic", -1))]
    pub hero_glow_graphic: i16,

    /// Stored since 8.3, -1 before that
    #[br(if(version >= Version::Ver83, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver83, "idle_attack_graphic", -1))]
    pub idle_attack_graphic: i16,

    /// Stored since 7.3, 0.0 before that
    #[br(if(version >= Version::Ver73, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver73, "max_charge", 0.0))]
    pub max_charge: f32,

    /// Stored since 7.3, 0.0 before that
    #[br(if(version >= Version::Ver73, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver73, "recharge_rate", 0.0))]
    pub recharge_rate: f32,

    /// Stored since 7.3, 0 before that
    #[br(if(version >= Version::Ver73, 0))]
    #[bw(write_with = write_since, args(version, Version::Ver73, "charge_event", 0))]
    pub charge_event: i16,

    /// Stored since 7.3, 0 before that
    #[br(if(version >= Version::Ver73, 0))]
    #[bw(write_with = write_since, args(version, Version::Ver73, "charge_type", 0))]
    pub charge_type: i16,

    /// Stored since 8.0, 0 before that
    #[br(if(version >= Version::Ver80, 0))]
    #[bw(write_with = write_since, args(version, Version::Ver80, "charge_target", 0))]
    pub charge_target: i16,

    /// Stored since 8.2, -1 before that
    #[br(if(version >= Version::Ver82, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver82, "charge_projectile_unit", -1))]
    pub charge_projectile_unit: i32,

    /// Stored since 8.2, 0 before that
    #[br(if(version >= Version::Ver82, 0))]
    #[bw(write_with = write_since, args(version, Version::Ver82, "attack_priority", 0))]
    pub attack_priority: u8,

    /// Stored since 8.2, 0.0 before that
    #[br(if(version >= Version::Ver82, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver82, "invulnerability_level", 0.0))]
    pub invulnerability_level: f32,

    /// Stored since 8.1, -1 before that
    #[br(if(version >= Version::Ver81, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver81, "button_icon_id", -1))]
    pub button_icon_id: i16,

    /// Stored since 8.1, -1 before that
    #[br(if(version >= Version::Ver81, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver81, "button_short_tooltip_id", -1))]
    pub button_short_tooltip_id: i32,

    /// Stored since 8.1, -1 before that
    #[br(if(version >= Version::Ver81, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver81, "button_extended_tooltip_id", -1))]
    pub button_extended_tooltip_id: i32,

    /// Stored since 8.1, -1 before that
    #[br(if(version >= Version::Ver81, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver81, "button_hotkey_action", -1))]
    pub button_hotkey_action: i16,

    /// Stored since 7.6, 0.0 before that
    #[br(if(version >= Version::Ver76, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver76, "min_conversion_time_mod", 0.0))]
    pub min_conversion_time_mod: f32,

    /// Stored since 7.6, 0.0 before that
    #[br(if(version >= Version::Ver76, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver76, "max_conversion_time_mod", 0.0))]
    pub max_conversion_time_mod: f32,

    /// Stored since 7.6, 0.0 before that
    #[br(if(version >= Version::Ver76, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver76, "conversion_chance_mod", 0.0))]
    pub conversion_chance_mod: f32,

    pub total_projectiles: f32,
    pub max_total_projectiles: u8,
    pub projectile_spawning_area: (f32, f32, f32),
    pub secondary_projectile_unit: i32,
    pub special_graphic: i32,
    pub special_ability: u8,
    pub displayed_pierce_armor: i16,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BuildingAnnex {
    pub unit_id: i16,
    pub misplacement_x: f32,
    pub misplacement_y: f32,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Building {
    pub construction_graphic_id: i16,
    pub snow_graphic_id: i16,

    /// Stored since 7.1, -1 before that
    #[br(if(version >= Version::Ver71, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver71, "destruction_graphic_id", -1))]
    pub destruction_graphic_id: i16,

    /// Stored since 7.1, -1 before that
    #[br(if(version >= Version::Ver71, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver71, "destruction_rubble_graphic_id", -1))]
    pub destruction_rubble_graphic_id: i16,

    /// Stored since 7.1, -1 before that
    #[br(if(version >= Version::Ver71, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver71, "researching_graphic", -1))]
    pub researching_graphic: i16,

    /// Stored since 7.1, -1 before that
    #[br(if(version >= Version::Ver71, -1))]
    #[bw(write_with = write_since, args(version, Version::Ver71, "research_completed_graphic", -1))]
    pub research_completed_graphic: i16,

    pub adjacent_mode: u8,
    pub graphics_angle: i16,
    pub disappears_when_built: u8,
    pub stack_unit_id: i16,
    pub foundation_terrain_id: i16,
    pub old_overlap_id: i16,
    pub tech_id: i16,
    pub can_burn: u8,
    pub annexes: (BuildingAnnex, BuildingAnnex, BuildingAnnex, BuildingAnnex),
    pub head_unit: i16,
    pub transform_unit: i16,
    pub transform_sound: i16,
    pub construction_sound: i16,
    pub wwise_transform_sound_id: i32,
    pub wwise_construction_sound_id: i32,
    pub garrison_type: u8,
    pub garrison_heal_rate: f32,
    pub garrison_repair_rate: f32,
    pub pile_unit: i16,
    pub looting_table: (u8, u8, u8, u8, u8, u8),
}

/// Unit types are cumulative, except for AoeTrees which has none of the optional sections
fn has_section(unit_type: u8, first_type: UnitType) -> bool {
    unit_type >= first_type && unit_type != UnitType::AoeTrees
}

#[binrw]
#[br(import(version: Version))]
#[bw(import(version: Version))]
#[bw(assert(hot_key.is_some() == (version < Version::Ver87), "unit {}: hot_key must be set before version 8.7, and in the train locations instead since then, but the version is {}", id, version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct Unit {
    pub unit_type: u8,
    pub id: i16,

    /// 16 bits wide before 7.2
    #[br(parse_with = read_string_id, args(version >= Version::Ver72))]
    #[bw(write_with = write_string_id, args(version >= Version::Ver72))]
    pub language_dll_name: i32,

    /// 16 bits wide before 7.2
    #[br(parse_with = read_string_id, args(version >= Version::Ver72))]
    #[bw(write_with = write_string_id, args(version >= Version::Ver72))]
    pub language_dll_creation: i32,

    pub unit_class: i16,
    pub standing_graphic: (i16, i16),
    pub dying_graphic: i16,
    pub undead_graphic: i16,
    pub undead_mode: u8,
    pub hit_points: i16,
    pub line_of_sight: f32,
    pub garrison_capacity: u8,
    pub collision_size_x: f32,
    pub collision_size_y: f32,
    pub collision_size_z: f32,
    pub train_sound: i16,
    pub damage_sound: i16,
    pub dead_unit_id: i16,
    pub blood_unit_id: i16,
    pub sort_number: u8,
    pub can_be_built_on: u8,
    pub icon_id: i16,
    pub hide_in_editor: u8,
    pub old_portrait_pict: i16,
    pub enabled: u8,
    pub disabled: u8,
    pub placement_side_terrain: (i16, i16),
    pub placement_terrain: (i16, i16),
    pub clearance_size: (f32, f32),
    pub hill_mode: u8,
    pub fog_visibility: u8,
    pub terrain_restriction: i16,
    pub fly_mode: u8,
    pub resource_capacity: i16,
    pub resource_decay: f32,
    pub blast_defense_level: u8,
    pub combat_level: u8,
    pub interation_mode: u8,
    pub minimap_mode: u8,
    pub interface_kind: u8,
    pub multiple_attribute_mode: f32,
    pub minimap_color: u8,
    pub language_dll_help: i32,
    pub language_dll_hotkey_text: i32,

    /// `Some` before 8.7, moved to [`TrainLocation::hot_key_id`] since
    #[br(if(version < Version::Ver87))]
    pub hot_key: Option<i32>,

    pub recyclable: u8,
    pub enable_auto_gather: u8,
    pub create_doppelganger_on_death: u8,
    pub resource_gather_group: u8,
    pub occlusion_mode: u8,
    pub obstruction_type: u8,
    pub obstruction_class: u8,
    pub unit_trait: u8,
    pub civilization: u8,
    pub nothing: i16,
    pub selection_effect: u8,
    pub editor_selection_colour: u8,
    pub outline_size_x: f32,
    pub outline_size_y: f32,
    pub outline_size_z: f32,
    pub scenario_triggers_1: i32,
    pub scenario_triggers_2: i32,
    pub resource_storages: (ResourceStorage, ResourceStorage, ResourceStorage),

    #[br(temp)]
    #[bw(try_calc = damage_graphics.len().try_into())]
    damage_graphic_size: u8,

    #[br(count = damage_graphic_size)]
    pub damage_graphics: Vec<DamageGraphic>,

    pub selection_sound: i16,
    pub dying_sound: i16,
    pub wwise_train_sound_id: i32,
    pub wwise_damage_sound_id: i32,
    pub wwise_selection_sound_id: i32,
    pub wwise_dying_sound_id: i32,
    pub old_attack_reaction: u8,
    pub convert_terrain: u8,
    pub name: DebugString,
    pub copy_id: i16,
    pub base_id: i16,

    #[br(if(has_section(unit_type, UnitType::Flag)))]
    #[bw(if(has_section(*unit_type, UnitType::Flag)))]
    pub speed: Option<f32>,

    #[br(if(has_section(unit_type, UnitType::DeadFish)))]
    #[bw(if(has_section(*unit_type, UnitType::DeadFish)))]
    #[brw(args(version))]
    pub dead_fish: Option<DeadFish>,

    #[br(if(has_section(unit_type, UnitType::Bird)))]
    #[bw(if(has_section(*unit_type, UnitType::Bird)))]
    #[bw(args(version))]
    #[br(args(version))]
    pub bird: Option<Bird>,

    #[br(if(has_section(unit_type, UnitType::Combatant)))]
    #[bw(if(has_section(*unit_type, UnitType::Combatant)))]
    #[brw(args(version))]
    pub type_50: Option<Type50>,

    #[br(if(unit_type == UnitType::Projectile))]
    #[bw(if(*unit_type == UnitType::Projectile))]
    pub projectile: Option<Projectile>,

    #[br(if(has_section(unit_type, UnitType::Creatable)))]
    #[bw(if(has_section(*unit_type, UnitType::Creatable)))]
    #[brw(args(version))]
    pub creatable: Option<Creatable>,

    #[br(if(unit_type == UnitType::Building))]
    #[bw(if(*unit_type == UnitType::Building))]
    #[brw(args(version))]
    pub building: Option<Building>,
}

#[cfg(feature = "pyo3")]
mod python {
    use super::AttackOrArmor;
    use super::Bird;
    use super::Building;
    use super::BuildingAnnex;
    use super::Creatable;
    use super::DamageGraphic;
    use super::DeadFish;
    use super::Projectile;
    use super::ResourceCost;
    use super::ResourceStorage;
    use super::TrainLocation;
    use super::Type50;
    use super::Unit;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyAny;
    use pyo3::types::PyList;
    use pyo3::types::PyString;
    use pyo3::types::PyTuple;

    #[pyclass(name = "ResourceStorage", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyResourceStorage {
        storage_type: i16,
        amount: f32,
        flag: u8,
    }

    impl_from_python!(
        ResourceStorage,
        PyResourceStorage {
            storage_type,
            amount,
            flag
        }
    );

    impl<'py> IntoPyObject<'py> for ResourceStorage {
        type Target = PyResourceStorage;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyResourceStorage {
                storage_type: self.storage_type,
                amount: self.amount,
                flag: self.flag,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "DamageGraphic", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyDamageGraphic {
        graphic_id: i16,
        damage_percent: u8,
        padding: u8,
        apply_mode: u8,
    }

    impl_from_python!(
        DamageGraphic,
        PyDamageGraphic {
            graphic_id,
            damage_percent,
            padding,
            apply_mode
        }
    );

    impl<'py> IntoPyObject<'py> for DamageGraphic {
        type Target = PyDamageGraphic;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyDamageGraphic {
                graphic_id: self.graphic_id,
                damage_percent: self.damage_percent,
                padding: self.padding,
                apply_mode: self.apply_mode,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "DeadFish", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyDeadFish {
        walking_graphic: i16,
        running_graphic: i16,
        rotation_speed: f32,
        old_size_class: u8,
        tracking_unit: i16,
        tracking_unit_mode: u8,
        tracking_unit_density: f32,
        old_move_algorithm: u8,
        turn_radius: f32,
        turn_radius_speed: f32,
        max_yaw_per_second_moving: f32,
        stationary_yaw_revolution_time: f32,
        max_yaw_per_second_stationary: f32,
        min_collision_size_multiplier: f32,
    }

    impl_from_python!(
        DeadFish,
        PyDeadFish {
            walking_graphic,
            running_graphic,
            rotation_speed,
            old_size_class,
            tracking_unit,
            tracking_unit_mode,
            tracking_unit_density,
            old_move_algorithm,
            turn_radius,
            turn_radius_speed,
            max_yaw_per_second_moving,
            stationary_yaw_revolution_time,
            max_yaw_per_second_stationary,
            min_collision_size_multiplier
        }
    );

    impl<'py> IntoPyObject<'py> for DeadFish {
        type Target = PyDeadFish;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyDeadFish {
                walking_graphic: self.walking_graphic,
                running_graphic: self.running_graphic,
                rotation_speed: self.rotation_speed,
                old_size_class: self.old_size_class,
                tracking_unit: self.tracking_unit,
                tracking_unit_mode: self.tracking_unit_mode,
                tracking_unit_density: self.tracking_unit_density,
                old_move_algorithm: self.old_move_algorithm,
                turn_radius: self.turn_radius,
                turn_radius_speed: self.turn_radius_speed,
                max_yaw_per_second_moving: self.max_yaw_per_second_moving,
                stationary_yaw_revolution_time: self.stationary_yaw_revolution_time,
                max_yaw_per_second_stationary: self.max_yaw_per_second_stationary,
                min_collision_size_multiplier: self.min_collision_size_multiplier,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "Bird", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyBird {
        default_task_id: i16,
        search_radius: f32,
        work_rate: f32,
        drop_sites: Py<PyList>,
        task_swap_group: u8,
        attack_sound: i16,
        move_sound: i16,
        wwise_attack_sound_id: i32,
        wwise_move_sound_id: i32,
        run_pattern: u8,
        tasks: Py<PyList>,
    }

    impl_from_python!(
        Bird,
        PyBird {
            default_task_id,
            search_radius,
            work_rate,
            drop_sites,
            task_swap_group,
            attack_sound,
            move_sound,
            wwise_attack_sound_id,
            wwise_move_sound_id,
            run_pattern,
            tasks
        }
    );

    impl<'py> IntoPyObject<'py> for Bird {
        type Target = PyBird;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyBird {
                default_task_id: self.default_task_id,
                search_radius: self.search_radius,
                work_rate: self.work_rate,
                drop_sites: self.drop_sites.into_pyobject(py)?.cast_into()?.unbind(),
                task_swap_group: self.task_swap_group,
                attack_sound: self.attack_sound,
                move_sound: self.move_sound,
                wwise_attack_sound_id: self.wwise_attack_sound_id,
                wwise_move_sound_id: self.wwise_move_sound_id,
                run_pattern: self.run_pattern,
                tasks: self.tasks.into_pyobject(py)?.cast_into()?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "AttackOrArmor", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyAttackOrArmor {
        attribute_class: i16,
        amount: i16,
    }

    impl_from_python!(
        AttackOrArmor,
        PyAttackOrArmor {
            attribute_class,
            amount
        }
    );

    impl<'py> IntoPyObject<'py> for AttackOrArmor {
        type Target = PyAttackOrArmor;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyAttackOrArmor {
                attribute_class: self.attribute_class,
                amount: self.amount,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "Type50", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyType50 {
        base_armor: i16,
        attacks: Py<PyList>,
        armours: Py<PyList>,
        defense_terrain_bonus: i16,
        bonus_damage_resistance: f32,
        max_range: f32,
        blast_width: f32,
        reload_time: f32,
        projectile_unit_id: i16,
        accuracy_percent: i16,
        break_off_combat: u8,
        frame_delay: i16,
        graphic_displacement: Py<PyTuple>,
        blast_attack_level: u8,
        min_range: f32,
        accuracy_dispersion: f32,
        attack_graphic: i16,
        displayed_melee_armour: i16,
        displayed_attack: i16,
        displayed_range: f32,
        displayed_reload_time: f32,
        blast_damage: f32,
        damage_reflection: f32,
        friendly_fire_damage: f32,
        interrupt_frame: i16,
        garrison_firepower: f32,
        attack_graphic_2: i16,
    }

    impl_from_python!(
        Type50,
        PyType50 {
            base_armor,
            attacks,
            armours,
            defense_terrain_bonus,
            bonus_damage_resistance,
            max_range,
            blast_width,
            reload_time,
            projectile_unit_id,
            accuracy_percent,
            break_off_combat,
            frame_delay,
            graphic_displacement,
            blast_attack_level,
            min_range,
            accuracy_dispersion,
            attack_graphic,
            displayed_melee_armour,
            displayed_attack,
            displayed_range,
            displayed_reload_time,
            blast_damage,
            damage_reflection,
            friendly_fire_damage,
            interrupt_frame,
            garrison_firepower,
            attack_graphic_2
        }
    );

    impl<'py> IntoPyObject<'py> for Type50 {
        type Target = PyType50;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyType50 {
                base_armor: self.base_armor,
                attacks: self.attacks.into_pyobject(py)?.cast_into()?.unbind(),
                armours: self.armours.into_pyobject(py)?.cast_into()?.unbind(),
                defense_terrain_bonus: self.defense_terrain_bonus,
                bonus_damage_resistance: self.bonus_damage_resistance,
                max_range: self.max_range,
                blast_width: self.blast_width,
                reload_time: self.reload_time,
                projectile_unit_id: self.projectile_unit_id,
                accuracy_percent: self.accuracy_percent,
                break_off_combat: self.break_off_combat,
                frame_delay: self.frame_delay,
                graphic_displacement: self.graphic_displacement.into_pyobject(py)?.unbind(),
                blast_attack_level: self.blast_attack_level,
                min_range: self.min_range,
                accuracy_dispersion: self.accuracy_dispersion,
                attack_graphic: self.attack_graphic,
                displayed_melee_armour: self.displayed_melee_armour,
                displayed_attack: self.displayed_attack,
                displayed_range: self.displayed_range,
                displayed_reload_time: self.displayed_reload_time,
                blast_damage: self.blast_damage,
                damage_reflection: self.damage_reflection,
                friendly_fire_damage: self.friendly_fire_damage,
                interrupt_frame: self.interrupt_frame,
                garrison_firepower: self.garrison_firepower,
                attack_graphic_2: self.attack_graphic_2,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "Projectile", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyProjectile {
        projectile_type: u8,
        smart_mode: u8,
        hit_mode: u8,
        vanish_mode: u8,
        area_effect_specials: u8,
        projectile_arc: f32,
    }

    impl_from_python!(
        Projectile,
        PyProjectile {
            projectile_type,
            smart_mode,
            hit_mode,
            vanish_mode,
            area_effect_specials,
            projectile_arc
        }
    );

    impl<'py> IntoPyObject<'py> for Projectile {
        type Target = PyProjectile;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyProjectile {
                projectile_type: self.projectile_type,
                smart_mode: self.smart_mode,
                hit_mode: self.hit_mode,
                vanish_mode: self.vanish_mode,
                area_effect_specials: self.area_effect_specials,
                projectile_arc: self.projectile_arc,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "ResourceCost", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyResourceCost {
        cost_type: i16,
        amount: i16,
        flag: i16,
    }

    impl_from_python!(
        ResourceCost,
        PyResourceCost {
            cost_type,
            amount,
            flag
        }
    );

    impl<'py> IntoPyObject<'py> for ResourceCost {
        type Target = PyResourceCost;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyResourceCost {
                cost_type: self.cost_type,
                amount: self.amount,
                flag: self.flag,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "TrainLocation", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyTrainLocation {
        train_time: i16,
        unit_id: i16,
        button_id: u8,
        hot_key_id: i32,
    }

    impl_from_python!(
        TrainLocation,
        PyTrainLocation {
            train_time,
            unit_id,
            button_id,
            hot_key_id
        }
    );

    impl<'py> IntoPyObject<'py> for TrainLocation {
        type Target = PyTrainLocation;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTrainLocation {
                train_time: self.train_time,
                unit_id: self.unit_id,
                button_id: self.button_id,
                hot_key_id: self.hot_key_id,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "Creatable", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyCreatable {
        resource_costs: Py<PyTuple>,
        train_locations: Py<PyList>,
        rear_attack_modifier: f32,
        flank_attack_modifier: f32,
        creatable_type: u8,
        hero_mode: u8,
        garrison_graphic: i32,
        spawning_graphic: i16,
        upgrade_graphic: i16,
        hero_glow_graphic: i16,
        idle_attack_graphic: i16,
        max_charge: f32,
        recharge_rate: f32,
        charge_event: i16,
        charge_type: i16,
        charge_target: i16,
        charge_projectile_unit: i32,
        attack_priority: u8,
        invulnerability_level: f32,
        button_icon_id: i16,
        button_short_tooltip_id: i32,
        button_extended_tooltip_id: i32,
        button_hotkey_action: i16,
        min_conversion_time_mod: f32,
        max_conversion_time_mod: f32,
        conversion_chance_mod: f32,
        total_projectiles: f32,
        max_total_projectiles: u8,
        projectile_spawning_area: Py<PyTuple>,
        secondary_projectile_unit: i32,
        special_graphic: i32,
        special_ability: u8,
        displayed_pierce_armor: i16,
    }

    impl_from_python!(
        Creatable,
        PyCreatable {
            resource_costs,
            train_locations,
            rear_attack_modifier,
            flank_attack_modifier,
            creatable_type,
            hero_mode,
            garrison_graphic,
            spawning_graphic,
            upgrade_graphic,
            hero_glow_graphic,
            idle_attack_graphic,
            max_charge,
            recharge_rate,
            charge_event,
            charge_type,
            charge_target,
            charge_projectile_unit,
            attack_priority,
            invulnerability_level,
            button_icon_id,
            button_short_tooltip_id,
            button_extended_tooltip_id,
            button_hotkey_action,
            min_conversion_time_mod,
            max_conversion_time_mod,
            conversion_chance_mod,
            total_projectiles,
            max_total_projectiles,
            projectile_spawning_area,
            secondary_projectile_unit,
            special_graphic,
            special_ability,
            displayed_pierce_armor
        }
    );

    impl<'py> IntoPyObject<'py> for Creatable {
        type Target = PyCreatable;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyCreatable {
                resource_costs: self.resource_costs.into_pyobject(py)?.unbind(),
                train_locations: self
                    .train_locations
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                rear_attack_modifier: self.rear_attack_modifier,
                flank_attack_modifier: self.flank_attack_modifier,
                creatable_type: self.creatable_type,
                hero_mode: self.hero_mode,
                garrison_graphic: self.garrison_graphic,
                spawning_graphic: self.spawning_graphic,
                upgrade_graphic: self.upgrade_graphic,
                hero_glow_graphic: self.hero_glow_graphic,
                idle_attack_graphic: self.idle_attack_graphic,
                max_charge: self.max_charge,
                recharge_rate: self.recharge_rate,
                charge_event: self.charge_event,
                charge_type: self.charge_type,
                charge_target: self.charge_target,
                charge_projectile_unit: self.charge_projectile_unit,
                attack_priority: self.attack_priority,
                invulnerability_level: self.invulnerability_level,
                button_icon_id: self.button_icon_id,
                button_short_tooltip_id: self.button_short_tooltip_id,
                button_extended_tooltip_id: self.button_extended_tooltip_id,
                button_hotkey_action: self.button_hotkey_action,
                min_conversion_time_mod: self.min_conversion_time_mod,
                max_conversion_time_mod: self.max_conversion_time_mod,
                conversion_chance_mod: self.conversion_chance_mod,
                total_projectiles: self.total_projectiles,
                max_total_projectiles: self.max_total_projectiles,
                projectile_spawning_area: self.projectile_spawning_area.into_pyobject(py)?.unbind(),
                secondary_projectile_unit: self.secondary_projectile_unit,
                special_graphic: self.special_graphic,
                special_ability: self.special_ability,
                displayed_pierce_armor: self.displayed_pierce_armor,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "BuildingAnnex", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyBuildingAnnex {
        unit_id: i16,
        misplacement_x: f32,
        misplacement_y: f32,
    }

    impl_from_python!(
        BuildingAnnex,
        PyBuildingAnnex {
            unit_id,
            misplacement_x,
            misplacement_y
        }
    );

    impl<'py> IntoPyObject<'py> for BuildingAnnex {
        type Target = PyBuildingAnnex;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyBuildingAnnex {
                unit_id: self.unit_id,
                misplacement_x: self.misplacement_x,
                misplacement_y: self.misplacement_y,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "Building", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyBuilding {
        construction_graphic_id: i16,
        snow_graphic_id: i16,
        destruction_graphic_id: i16,
        destruction_rubble_graphic_id: i16,
        researching_graphic: i16,
        research_completed_graphic: i16,
        adjacent_mode: u8,
        graphics_angle: i16,
        disappears_when_built: u8,
        stack_unit_id: i16,
        foundation_terrain_id: i16,
        old_overlap_id: i16,
        tech_id: i16,
        can_burn: u8,
        annexes: Py<PyTuple>,
        head_unit: i16,
        transform_unit: i16,
        transform_sound: i16,
        construction_sound: i16,
        wwise_transform_sound_id: i32,
        wwise_construction_sound_id: i32,
        garrison_type: u8,
        garrison_heal_rate: f32,
        garrison_repair_rate: f32,
        pile_unit: i16,
        looting_table: Py<PyTuple>,
    }

    impl_from_python!(
        Building,
        PyBuilding {
            construction_graphic_id,
            snow_graphic_id,
            destruction_graphic_id,
            destruction_rubble_graphic_id,
            researching_graphic,
            research_completed_graphic,
            adjacent_mode,
            graphics_angle,
            disappears_when_built,
            stack_unit_id,
            foundation_terrain_id,
            old_overlap_id,
            tech_id,
            can_burn,
            annexes,
            head_unit,
            transform_unit,
            transform_sound,
            construction_sound,
            wwise_transform_sound_id,
            wwise_construction_sound_id,
            garrison_type,
            garrison_heal_rate,
            garrison_repair_rate,
            pile_unit,
            looting_table
        }
    );

    impl<'py> IntoPyObject<'py> for Building {
        type Target = PyBuilding;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyBuilding {
                construction_graphic_id: self.construction_graphic_id,
                snow_graphic_id: self.snow_graphic_id,
                destruction_graphic_id: self.destruction_graphic_id,
                destruction_rubble_graphic_id: self.destruction_rubble_graphic_id,
                researching_graphic: self.researching_graphic,
                research_completed_graphic: self.research_completed_graphic,
                adjacent_mode: self.adjacent_mode,
                graphics_angle: self.graphics_angle,
                disappears_when_built: self.disappears_when_built,
                stack_unit_id: self.stack_unit_id,
                foundation_terrain_id: self.foundation_terrain_id,
                old_overlap_id: self.old_overlap_id,
                tech_id: self.tech_id,
                can_burn: self.can_burn,
                annexes: self.annexes.into_pyobject(py)?.unbind(),
                head_unit: self.head_unit,
                transform_unit: self.transform_unit,
                transform_sound: self.transform_sound,
                construction_sound: self.construction_sound,
                wwise_transform_sound_id: self.wwise_transform_sound_id,
                wwise_construction_sound_id: self.wwise_construction_sound_id,
                garrison_type: self.garrison_type,
                garrison_heal_rate: self.garrison_heal_rate,
                garrison_repair_rate: self.garrison_repair_rate,
                pile_unit: self.pile_unit,
                looting_table: self.looting_table.into_pyobject(py)?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "Unit", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyUnit {
        unit_type: u8,
        id: i16,
        language_dll_name: i32,
        language_dll_creation: i32,
        unit_class: i16,
        standing_graphic: Py<PyTuple>,
        dying_graphic: i16,
        undead_graphic: i16,
        undead_mode: u8,
        hit_points: i16,
        line_of_sight: f32,
        garrison_capacity: u8,
        collision_size_x: f32,
        collision_size_y: f32,
        collision_size_z: f32,
        train_sound: i16,
        damage_sound: i16,
        dead_unit_id: i16,
        blood_unit_id: i16,
        sort_number: u8,
        can_be_built_on: u8,
        icon_id: i16,
        hide_in_editor: u8,
        old_portrait_pict: i16,
        enabled: u8,
        disabled: u8,
        placement_side_terrain: Py<PyTuple>,
        placement_terrain: Py<PyTuple>,
        clearance_size: Py<PyTuple>,
        hill_mode: u8,
        fog_visibility: u8,
        terrain_restriction: i16,
        fly_mode: u8,
        resource_capacity: i16,
        resource_decay: f32,
        blast_defense_level: u8,
        combat_level: u8,
        interation_mode: u8,
        minimap_mode: u8,
        interface_kind: u8,
        multiple_attribute_mode: f32,
        minimap_color: u8,
        language_dll_help: i32,
        language_dll_hotkey_text: i32,
        hot_key: Option<i32>,
        recyclable: u8,
        enable_auto_gather: u8,
        create_doppelganger_on_death: u8,
        resource_gather_group: u8,
        occlusion_mode: u8,
        obstruction_type: u8,
        obstruction_class: u8,
        unit_trait: u8,
        civilization: u8,
        nothing: i16,
        selection_effect: u8,
        editor_selection_colour: u8,
        outline_size_x: f32,
        outline_size_y: f32,
        outline_size_z: f32,
        scenario_triggers_1: i32,
        scenario_triggers_2: i32,
        resource_storages: Py<PyTuple>,
        damage_graphics: Py<PyList>,
        selection_sound: i16,
        dying_sound: i16,
        wwise_train_sound_id: i32,
        wwise_damage_sound_id: i32,
        wwise_selection_sound_id: i32,
        wwise_dying_sound_id: i32,
        old_attack_reaction: u8,
        convert_terrain: u8,
        name: Py<PyString>,
        copy_id: i16,
        base_id: i16,
        speed: Option<f32>,
        dead_fish: Py<PyAny>,
        bird: Py<PyAny>,
        type_50: Py<PyAny>,
        projectile: Py<PyAny>,
        creatable: Py<PyAny>,
        building: Py<PyAny>,
    }

    impl_from_python!(
        Unit,
        PyUnit {
            unit_type,
            id,
            language_dll_name,
            language_dll_creation,
            unit_class,
            standing_graphic,
            dying_graphic,
            undead_graphic,
            undead_mode,
            hit_points,
            line_of_sight,
            garrison_capacity,
            collision_size_x,
            collision_size_y,
            collision_size_z,
            train_sound,
            damage_sound,
            dead_unit_id,
            blood_unit_id,
            sort_number,
            can_be_built_on,
            icon_id,
            hide_in_editor,
            old_portrait_pict,
            enabled,
            disabled,
            placement_side_terrain,
            placement_terrain,
            clearance_size,
            hill_mode,
            fog_visibility,
            terrain_restriction,
            fly_mode,
            resource_capacity,
            resource_decay,
            blast_defense_level,
            combat_level,
            interation_mode,
            minimap_mode,
            interface_kind,
            multiple_attribute_mode,
            minimap_color,
            language_dll_help,
            language_dll_hotkey_text,
            hot_key,
            recyclable,
            enable_auto_gather,
            create_doppelganger_on_death,
            resource_gather_group,
            occlusion_mode,
            obstruction_type,
            obstruction_class,
            unit_trait,
            civilization,
            nothing,
            selection_effect,
            editor_selection_colour,
            outline_size_x,
            outline_size_y,
            outline_size_z,
            scenario_triggers_1,
            scenario_triggers_2,
            resource_storages,
            damage_graphics,
            selection_sound,
            dying_sound,
            wwise_train_sound_id,
            wwise_damage_sound_id,
            wwise_selection_sound_id,
            wwise_dying_sound_id,
            old_attack_reaction,
            convert_terrain,
            name,
            copy_id,
            base_id,
            speed,
            dead_fish,
            bird,
            type_50,
            projectile,
            creatable,
            building
        }
    );

    impl<'py> IntoPyObject<'py> for Unit {
        type Target = PyUnit;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyUnit {
                unit_type: self.unit_type,
                id: self.id,
                language_dll_name: self.language_dll_name,
                language_dll_creation: self.language_dll_creation,
                unit_class: self.unit_class,
                standing_graphic: self.standing_graphic.into_pyobject(py)?.unbind(),
                dying_graphic: self.dying_graphic,
                undead_graphic: self.undead_graphic,
                undead_mode: self.undead_mode,
                hit_points: self.hit_points,
                line_of_sight: self.line_of_sight,
                garrison_capacity: self.garrison_capacity,
                collision_size_x: self.collision_size_x,
                collision_size_y: self.collision_size_y,
                collision_size_z: self.collision_size_z,
                train_sound: self.train_sound,
                damage_sound: self.damage_sound,
                dead_unit_id: self.dead_unit_id,
                blood_unit_id: self.blood_unit_id,
                sort_number: self.sort_number,
                can_be_built_on: self.can_be_built_on,
                icon_id: self.icon_id,
                hide_in_editor: self.hide_in_editor,
                old_portrait_pict: self.old_portrait_pict,
                enabled: self.enabled,
                disabled: self.disabled,
                placement_side_terrain: self.placement_side_terrain.into_pyobject(py)?.unbind(),
                placement_terrain: self.placement_terrain.into_pyobject(py)?.unbind(),
                clearance_size: self.clearance_size.into_pyobject(py)?.unbind(),
                hill_mode: self.hill_mode,
                fog_visibility: self.fog_visibility,
                terrain_restriction: self.terrain_restriction,
                fly_mode: self.fly_mode,
                resource_capacity: self.resource_capacity,
                resource_decay: self.resource_decay,
                blast_defense_level: self.blast_defense_level,
                combat_level: self.combat_level,
                interation_mode: self.interation_mode,
                minimap_mode: self.minimap_mode,
                interface_kind: self.interface_kind,
                multiple_attribute_mode: self.multiple_attribute_mode,
                minimap_color: self.minimap_color,
                language_dll_help: self.language_dll_help,
                language_dll_hotkey_text: self.language_dll_hotkey_text,
                hot_key: self.hot_key,
                recyclable: self.recyclable,
                enable_auto_gather: self.enable_auto_gather,
                create_doppelganger_on_death: self.create_doppelganger_on_death,
                resource_gather_group: self.resource_gather_group,
                occlusion_mode: self.occlusion_mode,
                obstruction_type: self.obstruction_type,
                obstruction_class: self.obstruction_class,
                unit_trait: self.unit_trait,
                civilization: self.civilization,
                nothing: self.nothing,
                selection_effect: self.selection_effect,
                editor_selection_colour: self.editor_selection_colour,
                outline_size_x: self.outline_size_x,
                outline_size_y: self.outline_size_y,
                outline_size_z: self.outline_size_z,
                scenario_triggers_1: self.scenario_triggers_1,
                scenario_triggers_2: self.scenario_triggers_2,
                resource_storages: self.resource_storages.into_pyobject(py)?.unbind(),
                damage_graphics: self
                    .damage_graphics
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                selection_sound: self.selection_sound,
                dying_sound: self.dying_sound,
                wwise_train_sound_id: self.wwise_train_sound_id,
                wwise_damage_sound_id: self.wwise_damage_sound_id,
                wwise_selection_sound_id: self.wwise_selection_sound_id,
                wwise_dying_sound_id: self.wwise_dying_sound_id,
                old_attack_reaction: self.old_attack_reaction,
                convert_terrain: self.convert_terrain,
                name: self.name.into_pyobject(py)?.unbind(),
                copy_id: self.copy_id,
                base_id: self.base_id,
                speed: self.speed,
                dead_fish: self.dead_fish.into_pyobject(py)?.unbind(),
                bird: self.bird.into_pyobject(py)?.unbind(),
                type_50: self.type_50.into_pyobject(py)?.unbind(),
                projectile: self.projectile.into_pyobject(py)?.unbind(),
                creatable: self.creatable.into_pyobject(py)?.unbind(),
                building: self.building.into_pyobject(py)?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
