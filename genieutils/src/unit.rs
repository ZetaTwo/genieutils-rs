use binrw::binrw;

#[cfg(feature = "serde")]
use serde::{Deserialize, Serialize};

use crate::common::{read_string_id, write_since, write_string_id, DebugString, UnitType};
use crate::task::RgeTask;
use crate::versions::Version;

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AttributeHeld {
    pub storage_type: i16,
    pub amount: f32,
    pub flag: u8,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeDamageSpriteInfo {
    pub sprite: i16,
    pub damage_percent: u8,
    /// The game writes `damage_percent` as 16 bits, so this holds a stray copy of `apply_mode`
    /// or 0. Unused, and only kept to save files unchanged.
    pub padding: u8,
    pub flag: u8,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeMasterMovingObject {
    pub move_sprite: i16,
    pub run_sprite: i16,
    pub turn_speed: f32,
    pub size_class: u8,
    pub obj_trail_id: i16,
    pub obj_trail_options: u8,
    pub obj_trail_spacing: f32,
    pub move_algorithem: u8,
    pub turn_radius: f32,
    pub turn_radius_speed: f32,
    pub maximum_yaw_per_second_moving: f32,
    pub stationary_yaw_revolution_time: f32,
    pub maximum_yaw_per_second_stationary: f32,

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
#[bw(assert(version >= Version::Ver78 || drop_site.len() == fixed_drop_sites(version) as usize, "version {} stores exactly {} drop sites per unit, got {}", version, fixed_drop_sites(version), drop_site.len()))]
#[bw(assert(version >= Version::Ver72 || tasks.is_empty(), "version {} does not store tasks per unit", version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeMasterActionObject {
    pub default_task: i16,
    pub search_radius: f32,
    pub work_rate: f32,

    #[br(temp)]
    #[br(if(version >= Version::Ver78, fixed_drop_sites(version)))]
    #[bw(if(version >= Version::Ver78))]
    #[bw(try_calc = drop_site.len().try_into())]
    drop_site_size: i16,

    /// Exactly 2 entries before 7.2 and 3 before 7.8
    #[br(count = drop_site_size)]
    /// Originally `drop_site`, `backup_drop_site`
    pub drop_site: Vec<i16>,

    pub task_by_group: u8,
    pub command_sound: i16,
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
    pub tasks: Vec<RgeTask>,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeArmorWeaponInfo {
    /// Originally `type`
    pub armor_weapon_type: i16,
    pub value: i16,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeMasterCombatObject {
    pub base_armor: i16,

    #[br(temp)]
    #[bw(try_calc = weapon.len().try_into())]
    weapon_count: i16,

    #[br(count = weapon_count)]
    pub weapon: Vec<RgeArmorWeaponInfo>,

    #[br(temp)]
    #[bw(try_calc = armor.len().try_into())]
    armor_count: i16,

    #[br(count = armor_count)]
    pub armor: Vec<RgeArmorWeaponInfo>,

    pub defense_terrain_bonus: i16,

    /// Stored since 7.3, 0.0 before that
    #[br(if(version >= Version::Ver73, 0.0))]
    #[bw(write_with = write_since, args(version, Version::Ver73, "bonus_damage_resistance", 0.0))]
    pub bonus_damage_resistance: f32,

    pub weapon_range: f32,
    pub area_effect_range: f32,
    pub speed_of_attack: f32,
    pub missile_id: i16,
    pub base_hit_chance: i16,
    pub break_off_combat: u8,
    pub fire_missile_at_frame: i16,
    /// Originally `weapon_offset_x`, `weapon_offset_y`, `weapon_offset_z`
    pub weapon_offset: (f32, f32, f32),
    pub area_effect_level: u8,
    pub minimum_weapon_range: f32,
    pub missed_missile_spread: f32,
    pub fight_sprite: i16,
    pub orig_armor: i16,
    pub orig_weapon: i16,
    pub orig_weapon_range: f32,
    pub orig_speed_of_attack: f32,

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
pub struct RgeMasterMissileObject {
    pub missile_type: u8,
    pub targetting_type: u8,
    pub missile_hit_info: u8,
    pub missile_die_info: u8,
    pub area_effect_specials: u8,
    pub ballistics_ratio: f32,
}
#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct AttributeCost {
    pub cost_type: i16,
    pub amount: i16,
    pub flag: i16,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TrainLocation {
    pub build_pts_required: i16,
    pub id_of_building_obj: i16,
    pub button_location: u8,

    /// Stored since 8.7, 16_000 before that, see [`RgeMasterStaticObject::hotkey_id`] for those versions
    #[br(if(version >= Version::Ver87, 16_000))]
    #[bw(write_with = write_since, args(version, Version::Ver87, "hotkey_id", 16_000))]
    pub hotkey_id: i32,
}

#[binrw]
#[brw(import(version: Version))]
#[bw(assert(version >= Version::Ver86 || train_locations.len() == 1, "version {} stores exactly one train location per unit, got {}", version, train_locations.len()))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TribeMasterCombatObject {
    pub build_inventory: (AttributeCost, AttributeCost, AttributeCost),

    #[br(temp, if(version >= Version::Ver86, 1))]
    #[bw(if(version >= Version::Ver86), try_calc = train_locations.len().try_into())]
    train_location_count: i16,

    /// Exactly one entry before 8.6
    #[br(count = train_location_count, args { inner: (version,) })]
    #[bw(args(version,))]
    pub train_locations: Vec<TrainLocation>,

    pub rear_attack_modifier: f32,
    pub flank_attack_modifier: f32,
    pub tribe_unit_type: u8,
    pub hero_flag: u8,
    pub garrison_sprite: i32,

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

    pub volley_fire_amount: f32,
    pub max_attacks_in_volley: u8,
    /// Originally `volley_x_spread`, `volley_y_spread`, `volley_start_spread_adjustment`
    pub volley_spread: (f32, f32, f32),
    pub volley_missile_id: i32,
    pub special_attack_sprite_id: i32,
    pub special_attack_flag: u8,
    pub orig_pierce_armor: i16,
}

#[binrw]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct BuildingAnnex {
    pub linked_id: i16,
    pub misplacement_x: f32,
    pub misplacement_y: f32,
}

#[binrw]
#[brw(import(version: Version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct TribeMasterBuildingObject {
    pub construction_sprite: i16,
    pub snow_sprite: i16,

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

    pub building_connect_flag: u8,
    pub building_facet: i16,
    pub build_and_go_away: u8,
    pub on_build_make_obj: i16,
    pub on_build_make_tile: i16,
    pub on_build_make_overlay: i16,
    pub on_build_make_tech: i16,
    pub can_burn: u8,
    pub annexes: (BuildingAnnex, BuildingAnnex, BuildingAnnex, BuildingAnnex),
    pub construction_id: i16,
    pub open_close_id: i16,
    pub open_close_sound: i16,
    pub construction_sound: i16,
    pub wwise_transform_sound_id: i32,
    pub wwise_construction_sound_id: i32,
    pub garrison_units: u8,
    pub garrison_heal_rate: f32,
    pub garrison_repair_rate: f32,
    pub salvage_id: i16,
    pub pillage_attr: (u8, u8, u8, u8, u8, u8),
}

/// Unit types are cumulative, except for TribeTreeOld which has none of the optional sections
fn has_section(unit_type: u8, first_type: UnitType) -> bool {
    unit_type >= first_type && unit_type != UnitType::TribeTreeOld
}

#[binrw]
#[br(import(version: Version))]
#[bw(import(version: Version))]
#[bw(assert(hotkey_id.is_some() == (version < Version::Ver87), "unit {}: hotkey_id must be set before version 8.7, and in the train locations instead since then, but the version is {}", id, version))]
#[cfg_attr(feature = "serde", derive(Serialize, Deserialize))]
pub struct RgeMasterStaticObject {
    pub master_type: u8,
    pub id: i16,

    /// 16 bits wide before 7.2
    #[br(parse_with = read_string_id, args(version >= Version::Ver72))]
    #[bw(write_with = write_string_id, args(version >= Version::Ver72))]
    pub string_id: i32,

    /// 16 bits wide before 7.2
    #[br(parse_with = read_string_id, args(version >= Version::Ver72))]
    #[bw(write_with = write_string_id, args(version >= Version::Ver72))]
    pub string_id2: i32,

    pub object_group: i16,
    /// Originally `sprite`, `sprite2`
    pub sprite: (i16, i16),
    pub death_sprite: i16,
    pub undead_sprite: i16,
    pub undead_flag: u8,
    pub hp: i16,
    pub los: f32,
    pub obj_max: u8,
    pub radius_x: f32,
    pub radius_y: f32,
    pub radius_z: f32,
    pub created_sound: i16,
    pub damage_sound: i16,
    pub death_spawn_obj_id: i16,
    pub blood_unit_id: i16,
    pub sort_number: u8,
    pub can_be_built_on: u8,
    pub button_pict: i16,
    pub hide_in_scenario_editor: u8,
    pub portrait_pict: i16,
    pub available: u8,
    pub disabled: u8,
    /// Originally `tile_req1`, `tile_req2`
    pub tile_req: (i16, i16),
    /// Originally `center_tile_req1`, `center_tile_req2`
    pub center_tile_req: (i16, i16),
    /// Originally `construction_radius_x`, `construction_radius_y`
    pub construction_radius: (f32, f32),
    pub elevation_flag: u8,
    pub fog_flag: u8,
    pub terrain: i16,
    pub movement_type: u8,
    pub attribute_max_amount: i16,
    pub attribute_rot: f32,
    pub area_effect_object_level: u8,
    pub combat_level: u8,
    pub select_level: u8,
    pub map_draw_level: u8,
    pub unit_level: u8,
    pub multiple_attribute_mod: f32,
    pub map_color: u8,
    pub help_string_id: i32,
    pub help_page_id: i32,

    /// `Some` before 8.7, moved to [`TrainLocation::hotkey_id`] since
    #[br(if(version < Version::Ver87))]
    pub hotkey_id: Option<i32>,

    pub recyclable: u8,
    pub track_as_resource: u8,
    pub create_doppleganger_on_death: u8,
    pub resource_group: u8,
    pub occlusion_flag: u8,
    pub obstruction_type: u8,
    pub obstruction_class: u8,
    pub object_flags: u32,
    pub draw_flag: u8,
    pub draw_color: u8,
    pub outline_radius_x: f32,
    pub outline_radius_y: f32,
    pub outline_radius_z: f32,
    pub scenario_triggers_1: i32,
    pub scenario_triggers_2: i32,
    /// Originally `attribute_type_held`, `attribute_amount_held`, `attribute_flag`
    pub attribute_held: (AttributeHeld, AttributeHeld, AttributeHeld),

    #[br(temp)]
    #[bw(try_calc = damage_sprites.len().try_into())]
    damage_sprites_size: u8,

    #[br(count = damage_sprites_size)]
    pub damage_sprites: Vec<RgeDamageSpriteInfo>,

    pub selected_sound: i16,
    pub death_sound: i16,
    pub wwise_train_sound_id: i32,
    pub wwise_damage_sound_id: i32,
    pub wwise_selection_sound_id: i32,
    pub wwise_dying_sound_id: i32,
    pub attack_reaction: u8,
    pub convert_terrain_flag: u8,
    pub name: DebugString,
    pub copy_id: i16,
    pub base_id: i16,

    #[br(if(has_section(master_type, UnitType::Animated)))]
    #[bw(if(has_section(*master_type, UnitType::Animated)))]
    pub speed: Option<f32>,

    #[br(if(has_section(master_type, UnitType::Moving)))]
    #[bw(if(has_section(*master_type, UnitType::Moving)))]
    #[brw(args(version))]
    pub moving: Option<RgeMasterMovingObject>,

    #[br(if(has_section(master_type, UnitType::Action)))]
    #[bw(if(has_section(*master_type, UnitType::Action)))]
    #[bw(args(version))]
    #[br(args(version))]
    pub action: Option<RgeMasterActionObject>,

    #[br(if(has_section(master_type, UnitType::Combat)))]
    #[bw(if(has_section(*master_type, UnitType::Combat)))]
    #[brw(args(version))]
    pub combat: Option<RgeMasterCombatObject>,

    #[br(if(master_type == UnitType::Missile))]
    #[bw(if(*master_type == UnitType::Missile))]
    pub missile: Option<RgeMasterMissileObject>,

    #[br(if(has_section(master_type, UnitType::TribeCombat)))]
    #[bw(if(has_section(*master_type, UnitType::TribeCombat)))]
    #[brw(args(version))]
    pub tribe_combat: Option<TribeMasterCombatObject>,

    #[br(if(master_type == UnitType::TribeBuilding))]
    #[bw(if(*master_type == UnitType::TribeBuilding))]
    #[brw(args(version))]
    pub tribe_building: Option<TribeMasterBuildingObject>,
}

#[cfg(feature = "pyo3")]
mod python {
    use super::AttributeCost;
    use super::AttributeHeld;
    use super::BuildingAnnex;
    use super::RgeArmorWeaponInfo;
    use super::RgeDamageSpriteInfo;
    use super::RgeMasterActionObject;
    use super::RgeMasterCombatObject;
    use super::RgeMasterMissileObject;
    use super::RgeMasterMovingObject;
    use super::RgeMasterStaticObject;
    use super::TrainLocation;
    use super::TribeMasterBuildingObject;
    use super::TribeMasterCombatObject;
    use crate::common::python::impl_from_python;
    use pyo3::prelude::*;
    use pyo3::types::PyAny;
    use pyo3::types::PyList;
    use pyo3::types::PyString;
    use pyo3::types::PyTuple;

    #[pyclass(name = "AttributeHeld", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]
    pub struct PyAttributeHeld {
        storage_type: i16,
        amount: f32,
        flag: u8,
    }

    impl_from_python!(
        AttributeHeld,
        PyAttributeHeld {
            storage_type,
            amount,
            flag
        }
    );

    impl<'py> IntoPyObject<'py> for AttributeHeld {
        type Target = PyAttributeHeld;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyAttributeHeld {
                storage_type: self.storage_type,
                amount: self.amount,
                flag: self.flag,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeDamageSpriteInfo", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyRgeDamageSpriteInfo {
        sprite: i16,
        damage_percent: u8,
        padding: u8,
        flag: u8,
    }

    impl_from_python!(
        RgeDamageSpriteInfo,
        PyRgeDamageSpriteInfo {
            sprite,
            damage_percent,
            padding,
            flag
        }
    );

    impl<'py> IntoPyObject<'py> for RgeDamageSpriteInfo {
        type Target = PyRgeDamageSpriteInfo;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeDamageSpriteInfo {
                sprite: self.sprite,
                damage_percent: self.damage_percent,
                padding: self.padding,
                flag: self.flag,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeMasterMovingObject", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyRgeMasterMovingObject {
        move_sprite: i16,
        run_sprite: i16,
        turn_speed: f32,
        size_class: u8,
        obj_trail_id: i16,
        obj_trail_options: u8,
        obj_trail_spacing: f32,
        move_algorithem: u8,
        turn_radius: f32,
        turn_radius_speed: f32,
        maximum_yaw_per_second_moving: f32,
        stationary_yaw_revolution_time: f32,
        maximum_yaw_per_second_stationary: f32,
        min_collision_size_multiplier: f32,
    }

    impl_from_python!(
        RgeMasterMovingObject,
        PyRgeMasterMovingObject {
            move_sprite,
            run_sprite,
            turn_speed,
            size_class,
            obj_trail_id,
            obj_trail_options,
            obj_trail_spacing,
            move_algorithem,
            turn_radius,
            turn_radius_speed,
            maximum_yaw_per_second_moving,
            stationary_yaw_revolution_time,
            maximum_yaw_per_second_stationary,
            min_collision_size_multiplier
        }
    );

    impl<'py> IntoPyObject<'py> for RgeMasterMovingObject {
        type Target = PyRgeMasterMovingObject;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeMasterMovingObject {
                move_sprite: self.move_sprite,
                run_sprite: self.run_sprite,
                turn_speed: self.turn_speed,
                size_class: self.size_class,
                obj_trail_id: self.obj_trail_id,
                obj_trail_options: self.obj_trail_options,
                obj_trail_spacing: self.obj_trail_spacing,
                move_algorithem: self.move_algorithem,
                turn_radius: self.turn_radius,
                turn_radius_speed: self.turn_radius_speed,
                maximum_yaw_per_second_moving: self.maximum_yaw_per_second_moving,
                stationary_yaw_revolution_time: self.stationary_yaw_revolution_time,
                maximum_yaw_per_second_stationary: self.maximum_yaw_per_second_stationary,
                min_collision_size_multiplier: self.min_collision_size_multiplier,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeMasterActionObject", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyRgeMasterActionObject {
        default_task: i16,
        search_radius: f32,
        work_rate: f32,
        drop_site: Py<PyList>,
        task_by_group: u8,
        command_sound: i16,
        move_sound: i16,
        wwise_attack_sound_id: i32,
        wwise_move_sound_id: i32,
        run_pattern: u8,
        tasks: Py<PyList>,
    }

    impl_from_python!(
        RgeMasterActionObject,
        PyRgeMasterActionObject {
            default_task,
            search_radius,
            work_rate,
            drop_site,
            task_by_group,
            command_sound,
            move_sound,
            wwise_attack_sound_id,
            wwise_move_sound_id,
            run_pattern,
            tasks
        }
    );

    impl<'py> IntoPyObject<'py> for RgeMasterActionObject {
        type Target = PyRgeMasterActionObject;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeMasterActionObject {
                default_task: self.default_task,
                search_radius: self.search_radius,
                work_rate: self.work_rate,
                drop_site: self.drop_site.into_pyobject(py)?.cast_into()?.unbind(),
                task_by_group: self.task_by_group,
                command_sound: self.command_sound,
                move_sound: self.move_sound,
                wwise_attack_sound_id: self.wwise_attack_sound_id,
                wwise_move_sound_id: self.wwise_move_sound_id,
                run_pattern: self.run_pattern,
                tasks: self.tasks.into_pyobject(py)?.cast_into()?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeArmorWeaponInfo", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyRgeArmorWeaponInfo {
        armor_weapon_type: i16,
        value: i16,
    }

    impl_from_python!(
        RgeArmorWeaponInfo,
        PyRgeArmorWeaponInfo {
            armor_weapon_type,
            value
        }
    );

    impl<'py> IntoPyObject<'py> for RgeArmorWeaponInfo {
        type Target = PyRgeArmorWeaponInfo;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeArmorWeaponInfo {
                armor_weapon_type: self.armor_weapon_type,
                value: self.value,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeMasterCombatObject", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyRgeMasterCombatObject {
        base_armor: i16,
        weapon: Py<PyList>,
        armor: Py<PyList>,
        defense_terrain_bonus: i16,
        bonus_damage_resistance: f32,
        weapon_range: f32,
        area_effect_range: f32,
        speed_of_attack: f32,
        missile_id: i16,
        base_hit_chance: i16,
        break_off_combat: u8,
        fire_missile_at_frame: i16,
        weapon_offset: Py<PyTuple>,
        area_effect_level: u8,
        minimum_weapon_range: f32,
        missed_missile_spread: f32,
        fight_sprite: i16,
        orig_armor: i16,
        orig_weapon: i16,
        orig_weapon_range: f32,
        orig_speed_of_attack: f32,
        blast_damage: f32,
        damage_reflection: f32,
        friendly_fire_damage: f32,
        interrupt_frame: i16,
        garrison_firepower: f32,
        attack_graphic_2: i16,
    }

    impl_from_python!(
        RgeMasterCombatObject,
        PyRgeMasterCombatObject {
            base_armor,
            weapon,
            armor,
            defense_terrain_bonus,
            bonus_damage_resistance,
            weapon_range,
            area_effect_range,
            speed_of_attack,
            missile_id,
            base_hit_chance,
            break_off_combat,
            fire_missile_at_frame,
            weapon_offset,
            area_effect_level,
            minimum_weapon_range,
            missed_missile_spread,
            fight_sprite,
            orig_armor,
            orig_weapon,
            orig_weapon_range,
            orig_speed_of_attack,
            blast_damage,
            damage_reflection,
            friendly_fire_damage,
            interrupt_frame,
            garrison_firepower,
            attack_graphic_2
        }
    );

    impl<'py> IntoPyObject<'py> for RgeMasterCombatObject {
        type Target = PyRgeMasterCombatObject;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeMasterCombatObject {
                base_armor: self.base_armor,
                weapon: self.weapon.into_pyobject(py)?.cast_into()?.unbind(),
                armor: self.armor.into_pyobject(py)?.cast_into()?.unbind(),
                defense_terrain_bonus: self.defense_terrain_bonus,
                bonus_damage_resistance: self.bonus_damage_resistance,
                weapon_range: self.weapon_range,
                area_effect_range: self.area_effect_range,
                speed_of_attack: self.speed_of_attack,
                missile_id: self.missile_id,
                base_hit_chance: self.base_hit_chance,
                break_off_combat: self.break_off_combat,
                fire_missile_at_frame: self.fire_missile_at_frame,
                weapon_offset: self.weapon_offset.into_pyobject(py)?.unbind(),
                area_effect_level: self.area_effect_level,
                minimum_weapon_range: self.minimum_weapon_range,
                missed_missile_spread: self.missed_missile_spread,
                fight_sprite: self.fight_sprite,
                orig_armor: self.orig_armor,
                orig_weapon: self.orig_weapon,
                orig_weapon_range: self.orig_weapon_range,
                orig_speed_of_attack: self.orig_speed_of_attack,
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

    #[pyclass(name = "RgeMasterMissileObject", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyRgeMasterMissileObject {
        missile_type: u8,
        targetting_type: u8,
        missile_hit_info: u8,
        missile_die_info: u8,
        area_effect_specials: u8,
        ballistics_ratio: f32,
    }

    impl_from_python!(
        RgeMasterMissileObject,
        PyRgeMasterMissileObject {
            missile_type,
            targetting_type,
            missile_hit_info,
            missile_die_info,
            area_effect_specials,
            ballistics_ratio
        }
    );

    impl<'py> IntoPyObject<'py> for RgeMasterMissileObject {
        type Target = PyRgeMasterMissileObject;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeMasterMissileObject {
                missile_type: self.missile_type,
                targetting_type: self.targetting_type,
                missile_hit_info: self.missile_hit_info,
                missile_die_info: self.missile_die_info,
                area_effect_specials: self.area_effect_specials,
                ballistics_ratio: self.ballistics_ratio,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "AttributeCost", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyAttributeCost {
        cost_type: i16,
        amount: i16,
        flag: i16,
    }

    impl_from_python!(
        AttributeCost,
        PyAttributeCost {
            cost_type,
            amount,
            flag
        }
    );

    impl<'py> IntoPyObject<'py> for AttributeCost {
        type Target = PyAttributeCost;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyAttributeCost {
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
        build_pts_required: i16,
        id_of_building_obj: i16,
        button_location: u8,
        hotkey_id: i32,
    }

    impl_from_python!(
        TrainLocation,
        PyTrainLocation {
            build_pts_required,
            id_of_building_obj,
            button_location,
            hotkey_id
        }
    );

    impl<'py> IntoPyObject<'py> for TrainLocation {
        type Target = PyTrainLocation;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTrainLocation {
                build_pts_required: self.build_pts_required,
                id_of_building_obj: self.id_of_building_obj,
                button_location: self.button_location,
                hotkey_id: self.hotkey_id,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "TribeMasterCombatObject", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyTribeMasterCombatObject {
        build_inventory: Py<PyTuple>,
        train_locations: Py<PyList>,
        rear_attack_modifier: f32,
        flank_attack_modifier: f32,
        tribe_unit_type: u8,
        hero_flag: u8,
        garrison_sprite: i32,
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
        volley_fire_amount: f32,
        max_attacks_in_volley: u8,
        volley_spread: Py<PyTuple>,
        volley_missile_id: i32,
        special_attack_sprite_id: i32,
        special_attack_flag: u8,
        orig_pierce_armor: i16,
    }

    impl_from_python!(
        TribeMasterCombatObject,
        PyTribeMasterCombatObject {
            build_inventory,
            train_locations,
            rear_attack_modifier,
            flank_attack_modifier,
            tribe_unit_type,
            hero_flag,
            garrison_sprite,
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
            volley_fire_amount,
            max_attacks_in_volley,
            volley_spread,
            volley_missile_id,
            special_attack_sprite_id,
            special_attack_flag,
            orig_pierce_armor
        }
    );

    impl<'py> IntoPyObject<'py> for TribeMasterCombatObject {
        type Target = PyTribeMasterCombatObject;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTribeMasterCombatObject {
                build_inventory: self.build_inventory.into_pyobject(py)?.unbind(),
                train_locations: self
                    .train_locations
                    .into_pyobject(py)?
                    .cast_into()?
                    .unbind(),
                rear_attack_modifier: self.rear_attack_modifier,
                flank_attack_modifier: self.flank_attack_modifier,
                tribe_unit_type: self.tribe_unit_type,
                hero_flag: self.hero_flag,
                garrison_sprite: self.garrison_sprite,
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
                volley_fire_amount: self.volley_fire_amount,
                max_attacks_in_volley: self.max_attacks_in_volley,
                volley_spread: self.volley_spread.into_pyobject(py)?.unbind(),
                volley_missile_id: self.volley_missile_id,
                special_attack_sprite_id: self.special_attack_sprite_id,
                special_attack_flag: self.special_attack_flag,
                orig_pierce_armor: self.orig_pierce_armor,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "BuildingAnnex", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyBuildingAnnex {
        linked_id: i16,
        misplacement_x: f32,
        misplacement_y: f32,
    }

    impl_from_python!(
        BuildingAnnex,
        PyBuildingAnnex {
            linked_id,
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
                linked_id: self.linked_id,
                misplacement_x: self.misplacement_x,
                misplacement_y: self.misplacement_y,
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "TribeMasterBuildingObject", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyTribeMasterBuildingObject {
        construction_sprite: i16,
        snow_sprite: i16,
        destruction_graphic_id: i16,
        destruction_rubble_graphic_id: i16,
        researching_graphic: i16,
        research_completed_graphic: i16,
        building_connect_flag: u8,
        building_facet: i16,
        build_and_go_away: u8,
        on_build_make_obj: i16,
        on_build_make_tile: i16,
        on_build_make_overlay: i16,
        on_build_make_tech: i16,
        can_burn: u8,
        annexes: Py<PyTuple>,
        construction_id: i16,
        open_close_id: i16,
        open_close_sound: i16,
        construction_sound: i16,
        wwise_transform_sound_id: i32,
        wwise_construction_sound_id: i32,
        garrison_units: u8,
        garrison_heal_rate: f32,
        garrison_repair_rate: f32,
        salvage_id: i16,
        pillage_attr: Py<PyTuple>,
    }

    impl_from_python!(
        TribeMasterBuildingObject,
        PyTribeMasterBuildingObject {
            construction_sprite,
            snow_sprite,
            destruction_graphic_id,
            destruction_rubble_graphic_id,
            researching_graphic,
            research_completed_graphic,
            building_connect_flag,
            building_facet,
            build_and_go_away,
            on_build_make_obj,
            on_build_make_tile,
            on_build_make_overlay,
            on_build_make_tech,
            can_burn,
            annexes,
            construction_id,
            open_close_id,
            open_close_sound,
            construction_sound,
            wwise_transform_sound_id,
            wwise_construction_sound_id,
            garrison_units,
            garrison_heal_rate,
            garrison_repair_rate,
            salvage_id,
            pillage_attr
        }
    );

    impl<'py> IntoPyObject<'py> for TribeMasterBuildingObject {
        type Target = PyTribeMasterBuildingObject;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyTribeMasterBuildingObject {
                construction_sprite: self.construction_sprite,
                snow_sprite: self.snow_sprite,
                destruction_graphic_id: self.destruction_graphic_id,
                destruction_rubble_graphic_id: self.destruction_rubble_graphic_id,
                researching_graphic: self.researching_graphic,
                research_completed_graphic: self.research_completed_graphic,
                building_connect_flag: self.building_connect_flag,
                building_facet: self.building_facet,
                build_and_go_away: self.build_and_go_away,
                on_build_make_obj: self.on_build_make_obj,
                on_build_make_tile: self.on_build_make_tile,
                on_build_make_overlay: self.on_build_make_overlay,
                on_build_make_tech: self.on_build_make_tech,
                can_burn: self.can_burn,
                annexes: self.annexes.into_pyobject(py)?.unbind(),
                construction_id: self.construction_id,
                open_close_id: self.open_close_id,
                open_close_sound: self.open_close_sound,
                construction_sound: self.construction_sound,
                wwise_transform_sound_id: self.wwise_transform_sound_id,
                wwise_construction_sound_id: self.wwise_construction_sound_id,
                garrison_units: self.garrison_units,
                garrison_heal_rate: self.garrison_heal_rate,
                garrison_repair_rate: self.garrison_repair_rate,
                salvage_id: self.salvage_id,
                pillage_attr: self.pillage_attr.into_pyobject(py)?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }

    #[pyclass(name = "RgeMasterStaticObject", module = "genieutils_rspy")]
    #[pyo3(get_all, set_all)]

    pub struct PyRgeMasterStaticObject {
        master_type: u8,
        id: i16,
        string_id: i32,
        string_id2: i32,
        object_group: i16,
        sprite: Py<PyTuple>,
        death_sprite: i16,
        undead_sprite: i16,
        undead_flag: u8,
        hp: i16,
        los: f32,
        obj_max: u8,
        radius_x: f32,
        radius_y: f32,
        radius_z: f32,
        created_sound: i16,
        damage_sound: i16,
        death_spawn_obj_id: i16,
        blood_unit_id: i16,
        sort_number: u8,
        can_be_built_on: u8,
        button_pict: i16,
        hide_in_scenario_editor: u8,
        portrait_pict: i16,
        available: u8,
        disabled: u8,
        tile_req: Py<PyTuple>,
        center_tile_req: Py<PyTuple>,
        construction_radius: Py<PyTuple>,
        elevation_flag: u8,
        fog_flag: u8,
        terrain: i16,
        movement_type: u8,
        attribute_max_amount: i16,
        attribute_rot: f32,
        area_effect_object_level: u8,
        combat_level: u8,
        select_level: u8,
        map_draw_level: u8,
        unit_level: u8,
        multiple_attribute_mod: f32,
        map_color: u8,
        help_string_id: i32,
        help_page_id: i32,
        hotkey_id: Option<i32>,
        recyclable: u8,
        track_as_resource: u8,
        create_doppleganger_on_death: u8,
        resource_group: u8,
        occlusion_flag: u8,
        obstruction_type: u8,
        obstruction_class: u8,
        object_flags: u32,
        draw_flag: u8,
        draw_color: u8,
        outline_radius_x: f32,
        outline_radius_y: f32,
        outline_radius_z: f32,
        scenario_triggers_1: i32,
        scenario_triggers_2: i32,
        attribute_held: Py<PyTuple>,
        damage_sprites: Py<PyList>,
        selected_sound: i16,
        death_sound: i16,
        wwise_train_sound_id: i32,
        wwise_damage_sound_id: i32,
        wwise_selection_sound_id: i32,
        wwise_dying_sound_id: i32,
        attack_reaction: u8,
        convert_terrain_flag: u8,
        name: Py<PyString>,
        copy_id: i16,
        base_id: i16,
        speed: Option<f32>,
        moving: Py<PyAny>,
        action: Py<PyAny>,
        combat: Py<PyAny>,
        missile: Py<PyAny>,
        tribe_combat: Py<PyAny>,
        tribe_building: Py<PyAny>,
    }

    impl_from_python!(
        RgeMasterStaticObject,
        PyRgeMasterStaticObject {
            master_type,
            id,
            string_id,
            string_id2,
            object_group,
            sprite,
            death_sprite,
            undead_sprite,
            undead_flag,
            hp,
            los,
            obj_max,
            radius_x,
            radius_y,
            radius_z,
            created_sound,
            damage_sound,
            death_spawn_obj_id,
            blood_unit_id,
            sort_number,
            can_be_built_on,
            button_pict,
            hide_in_scenario_editor,
            portrait_pict,
            available,
            disabled,
            tile_req,
            center_tile_req,
            construction_radius,
            elevation_flag,
            fog_flag,
            terrain,
            movement_type,
            attribute_max_amount,
            attribute_rot,
            area_effect_object_level,
            combat_level,
            select_level,
            map_draw_level,
            unit_level,
            multiple_attribute_mod,
            map_color,
            help_string_id,
            help_page_id,
            hotkey_id,
            recyclable,
            track_as_resource,
            create_doppleganger_on_death,
            resource_group,
            occlusion_flag,
            obstruction_type,
            obstruction_class,
            object_flags,
            draw_flag,
            draw_color,
            outline_radius_x,
            outline_radius_y,
            outline_radius_z,
            scenario_triggers_1,
            scenario_triggers_2,
            attribute_held,
            damage_sprites,
            selected_sound,
            death_sound,
            wwise_train_sound_id,
            wwise_damage_sound_id,
            wwise_selection_sound_id,
            wwise_dying_sound_id,
            attack_reaction,
            convert_terrain_flag,
            name,
            copy_id,
            base_id,
            speed,
            moving,
            action,
            combat,
            missile,
            tribe_combat,
            tribe_building
        }
    );

    impl<'py> IntoPyObject<'py> for RgeMasterStaticObject {
        type Target = PyRgeMasterStaticObject;
        type Output = Bound<'py, Self::Target>;
        type Error = PyErr;

        fn into_pyobject(self, py: Python<'py>) -> Result<Self::Output, Self::Error> {
            let res = PyRgeMasterStaticObject {
                master_type: self.master_type,
                id: self.id,
                string_id: self.string_id,
                string_id2: self.string_id2,
                object_group: self.object_group,
                sprite: self.sprite.into_pyobject(py)?.unbind(),
                death_sprite: self.death_sprite,
                undead_sprite: self.undead_sprite,
                undead_flag: self.undead_flag,
                hp: self.hp,
                los: self.los,
                obj_max: self.obj_max,
                radius_x: self.radius_x,
                radius_y: self.radius_y,
                radius_z: self.radius_z,
                created_sound: self.created_sound,
                damage_sound: self.damage_sound,
                death_spawn_obj_id: self.death_spawn_obj_id,
                blood_unit_id: self.blood_unit_id,
                sort_number: self.sort_number,
                can_be_built_on: self.can_be_built_on,
                button_pict: self.button_pict,
                hide_in_scenario_editor: self.hide_in_scenario_editor,
                portrait_pict: self.portrait_pict,
                available: self.available,
                disabled: self.disabled,
                tile_req: self.tile_req.into_pyobject(py)?.unbind(),
                center_tile_req: self.center_tile_req.into_pyobject(py)?.unbind(),
                construction_radius: self.construction_radius.into_pyobject(py)?.unbind(),
                elevation_flag: self.elevation_flag,
                fog_flag: self.fog_flag,
                terrain: self.terrain,
                movement_type: self.movement_type,
                attribute_max_amount: self.attribute_max_amount,
                attribute_rot: self.attribute_rot,
                area_effect_object_level: self.area_effect_object_level,
                combat_level: self.combat_level,
                select_level: self.select_level,
                map_draw_level: self.map_draw_level,
                unit_level: self.unit_level,
                multiple_attribute_mod: self.multiple_attribute_mod,
                map_color: self.map_color,
                help_string_id: self.help_string_id,
                help_page_id: self.help_page_id,
                hotkey_id: self.hotkey_id,
                recyclable: self.recyclable,
                track_as_resource: self.track_as_resource,
                create_doppleganger_on_death: self.create_doppleganger_on_death,
                resource_group: self.resource_group,
                occlusion_flag: self.occlusion_flag,
                obstruction_type: self.obstruction_type,
                obstruction_class: self.obstruction_class,
                object_flags: self.object_flags,
                draw_flag: self.draw_flag,
                draw_color: self.draw_color,
                outline_radius_x: self.outline_radius_x,
                outline_radius_y: self.outline_radius_y,
                outline_radius_z: self.outline_radius_z,
                scenario_triggers_1: self.scenario_triggers_1,
                scenario_triggers_2: self.scenario_triggers_2,
                attribute_held: self.attribute_held.into_pyobject(py)?.unbind(),
                damage_sprites: self.damage_sprites.into_pyobject(py)?.cast_into()?.unbind(),
                selected_sound: self.selected_sound,
                death_sound: self.death_sound,
                wwise_train_sound_id: self.wwise_train_sound_id,
                wwise_damage_sound_id: self.wwise_damage_sound_id,
                wwise_selection_sound_id: self.wwise_selection_sound_id,
                wwise_dying_sound_id: self.wwise_dying_sound_id,
                attack_reaction: self.attack_reaction,
                convert_terrain_flag: self.convert_terrain_flag,
                name: self.name.into_pyobject(py)?.unbind(),
                copy_id: self.copy_id,
                base_id: self.base_id,
                speed: self.speed,
                moving: self.moving.into_pyobject(py)?.unbind(),
                action: self.action.into_pyobject(py)?.unbind(),
                combat: self.combat.into_pyobject(py)?.unbind(),
                missile: self.missile.into_pyobject(py)?.unbind(),
                tribe_combat: self.tribe_combat.into_pyobject(py)?.unbind(),
                tribe_building: self.tribe_building.into_pyobject(py)?.unbind(),
            };

            Ok(Py::new(py, res)?.into_bound(py))
        }
    }
}
