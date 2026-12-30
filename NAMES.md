# Names

The names of types and fields are those of the original game code, as listed in [withmorten/genieutils](https://github.com/withmorten/genieutils/blob/master/rename/names.txt).
Most other tools, such as [genieutils-py](https://github.com/SiegeEngineers/genieutils-py), use names like those on the left.

Some names here differ from the original:

- They follow the usual Rust style, so `RGE_Sprite` is `RgeSprite` and `mTurnRadius` is `turn_radius`.
- `type` and `box` are reserved words in Rust. Fields called `type` have a prefix, such as `player_type`, and `box` is `bounding_box`.
- Some fields that are tuples here were several fields originally. Their documentation lists those.
- Fields added in the Definitive Edition have no original name, so they are not listed here.

## Civ → RgeMasterPlayer

| Other tools | Here |
|---|---|
| `tech_tree_id` | `tribe_effect` |
| `team_bonus_id` | `team_effect` |
| `resources` | `attributes` |
| `icon_set` | `culture` |
| `unit_pointers` | `master_object_pointers` |
| `units` | `master_objects` |

## DatFile

| Other tools | Here |
|---|---|
| `terrain_pass_graphic_pointers` | `extra_terrain_info_pointers` |
| `terrain_restrictions` | `terrains` |
| `player_colours` | `color_tables` |
| `graphic_pointers` | `sprite_pointers` |
| `graphics` | `sprites` |
| `terrain_block` | `map` |
| `random_maps` | `random_map` |
| `unit_headers` | `tasks` |
| `civs` | `master_players` |
| `techs` | `tech_tree` |
| `tech_tree` | `tech_tree_help` |

## EffectCommand → RgeEffectCommand

| Other tools | Here |
|---|---|
| `effect_type` | `command` |
| `a` | `change_num1` |
| `b` | `change_num2` |
| `c` | `change_num3` |
| `d` | `change_amount` |

## Effect → RgeEffect

| Other tools | Here |
|---|---|
| `effect_commands` | `effect_list` |

## GraphicDelta → RgePictureList

| Other tools | Here |
|---|---|
| `graphic_id` | `picture_num` |
| `sprite_ptr` | `sprite` |
| `display_angle` | `facet` |

## GraphicAngleSound → RgeSoundList

| Other tools | Here |
|---|---|
| `frame_num` | `frame` |
| `sound_id` | `sound` |
| `frame_num_2` | `frame2` |
| `sound_id_2` | `sound2` |
| `frame_num_3` | `frame3` |
| `sound_id_3` | `sound3` |

## Graphic → RgeSprite

| Other tools | Here |
|---|---|
| `file_name` | `pict_name` |
| `slp` | `resource_id` |
| `is_loaded` | `loaded` |
| `old_color_flag` | `color_flag` |
| `layer` | `draw_level` |
| `player_color` | `color_table` |
| `transparent_selection` | `transparent_picking_flag` |
| `coordinates` | `bounding_box` |
| `sound_id` | `main_sound` |
| `angle_sounds_used` | `micro_man_sound` |
| `frame_count` | `frame_num` |
| `angle_count` | `facet_num` |
| `speed_multiplier` | `base_speed` |
| `frame_duration` | `duration` |
| `replay_delay` | `pause_between_loops` |
| `sequence_type` | `flag` |
| `mirroring_mode` | `mirror_flag` |
| `deltas` | `draw_list` |
| `angle_sounds` | `sound_list` |

## PlayerColour → RgeColorTable

| Other tools | Here |
|---|---|
| `player_color_base` | `color_transform_base` |
| `unit_selection_color_1` | `selection_color1` |
| `unit_selection_color_2` | `selection_color2` |
| `minimap_color` | `mini_map_color1` |
| `minimap_color_2` | `mini_map_color2` |
| `minimap_color_3` | `mini_map_color3` |
| `statistics_text` | `reference_id` |

## MapUnit → RgeObjectDataEntry

| Other tools | Here |
|---|---|
| `unit` | `obj_id` |
| `host_terrain` | `terrain` |
| `group_placing` | `group_flag` |
| `objects_per_group` | `object_number_per_group` |
| `fluctuation` | `object_number_varience` |
| `groups_per_player` | `number_of_groups` |
| `group_arena` | `group_area` |
| `set_place_for_all_players` | `land_id` |
| `min_distance_to_players` | `land_inner_radius` |
| `max_distance_to_players` | `land_outer_radius` |

## MapTerrain → RgeTerrainDataEntry

| Other tools | Here |
|---|---|
| `proportion` | `terrain_percent` |
| `terrain` | `terrain_type` |
| `clump_count` | `clumps` |
| `edge_spacing` | `spacing` |
| `placement_terrain` | `base_terrain_type` |
| `clumpiness` | `clumpiness_factor` |

## MapLand → RgeLandDataEntry

| Other tools | Here |
|---|---|
| `terrain` | `terrain_type` |
| `land_spacing` | `land_avoidance_tiles` |
| `base_size` | `base_square_radius` |
| `base_x` | `x` |
| `base_y` | `y` |
| `land_proportion` | `amount_of_land_used_percent` |
| `start_area_radius` | `radius` |
| `terrain_edge_fade` | `fade` |
| `clumpiness` | `clumpiness_factor` |

## MapElevation → RgeElevationDataEntry

| Other tools | Here |
|---|---|
| `proportion` | `elevation_percent` |
| `terrain` | `elevation` |
| `clump_count` | `clumps` |
| `base_terrain` | `spacing` |
| `base_elevation` | `base_terrain_type` |
| `tile_spacing` | `base_elevation_type` |

## MapInfo → RgeMapDataEntry

| Other tools | Here |
|---|---|
| `border_south_west` | `map_edge_buffer1` |
| `border_north_west` | `map_edge_buffer2` |
| `border_north_east` | `map_edge_buffer3` |
| `border_south_east` | `map_edge_buffer4` |
| `border_usage` | `map_edge_fade` |
| `water_shape` | `land_placement_edge` |
| `land_coverage` | `grown_land_percent` |
| `unused_id` | `id` |
| `map_lands_ptr` | `land_ptr` |
| `map_lands` | `land` |
| `map_terrains_ptr` | `terrain_ptr` |
| `map_terrains` | `terrain` |
| `map_units_ptr` | `objects_ptr` |
| `map_units` | `objects` |
| `map_elevations_ptr` | `elevation_ptr` |
| `map_elevations` | `elevation` |

## RandomMaps → RgeMapData

## SoundItem → RgeSoundInfo

| Other tools | Here |
|---|---|
| `filename` | `name` |
| `probability` | `percent` |
| `civilization` | `player_id` |
| `icon_set` | `culture` |

## Sound → RgeSound

| Other tools | Here |
|---|---|
| `play_delay` | `play_at_update_count` |
| `items` | `sounds` |

## Task → RgeTask

| Other tools | Here |
|---|---|
| `class_id` | `object_group` |
| `unit_id` | `object_id` |
| `resource_in` | `attribute_type` |
| `resource_multiplier` | `attribute_type2` |
| `resource_out` | `attribute_type3` |
| `unused_resource` | `attribute_type4` |
| `work_value_1` | `work_val1` |
| `work_value_2` | `work_val2` |
| `auto_search_targets` | `search_flag` |
| `enable_targeting` | `combat_level` |
| `gather_type` | `work_flag` |
| `work_flag_2` | `work_flag2` |
| `target_diplomacy` | `owner_type` |
| `carry_check` | `holding_attr` |
| `pick_for_construction` | `state_building` |
| `moving_graphic_id` | `move_sprite` |
| `proceeding_graphic_id` | `work_sprite` |
| `working_graphic_id` | `work_sprite2` |
| `carrying_graphic_id` | `carry_sprite` |
| `resource_gathering_sound_id` | `work_sound` |
| `resource_deposit_sound_id` | `work_sound2` |

## ResearchResourceCost → TechAttributeCost

## ResearchLocation

| Other tools | Here |
|---|---|
| `location_id` | `build_obj_id` |
| `research_time` | `research` |
| `button_id` | `button_location` |
| `hot_key_id` | `hotkey_id` |

## Tech → TechTree

| Other tools | Here |
|---|---|
| `required_techs` | `pre_reqs` |
| `resource_costs` | `attribute_cost` |
| `required_tech_count` | `pre_reqs_required` |
| `civ` | `pre_req_civ` |
| `full_tech_mode` | `pre_req_civ_ignore_full_tech_flag` |
| `language_dll_name` | `string_id` |
| `language_dll_description` | `string_id2` |
| `effect_id` | `effect` |
| `tech_type` | `track` |
| `icon_id` | `icon` |
| `language_dll_help` | `help_string_id` |
| `language_dll_tech_tree` | `help_page_id` |

## Common → TribePreregs

| Other tools | Here |
|---|---|
| `slots_used` | `number_preregs` |
| `unit_research` | `id` |
| `mode` | `prereg_type` |

## TechTreeAge → TribeAges

| Other tools | Here |
|---|---|
| `id` | `age_id` |
| `status` | `age_status` |
| `buildings` | `dependent_building_ids` |
| `units` | `dependent_unit_ids` |
| `techs` | `dependent_tech_ids` |
| `common` | `age_preregs` |
| `buildings_per_zone` | `bld_per_zone` |
| `group_length_per_zone` | `grp_len_per_zone` |
| `max_age_length` | `max_age_len` |
| `line_mode` | `node_type` |

## BuildingConnection → TribeBuildings

| Other tools | Here |
|---|---|
| `id` | `building_id` |
| `status` | `building_status` |
| `buildings` | `dependent_building_ids` |
| `units` | `dependent_unit_ids` |
| `techs` | `dependent_tech_ids` |
| `common` | `building_preregs` |
| `location_in_age` | `level_no` |
| `units_techs_total` | `dep_units_tech_per_ages` |
| `units_techs_first` | `num_unit_tech_zones_per_ages` |
| `line_mode` | `node_type` |
| `enabling_research` | `inabling_tech_id` |

## UnitConnection → TribeUnits

| Other tools | Here |
|---|---|
| `id` | `unit_id` |
| `status` | `unit_status` |
| `upper_building` | `build_from` |
| `common` | `unit_preregs` |
| `vertical_line` | `grp_id` |
| `units` | `dependent_unit_ids` |
| `location_in_age` | `level_no` |
| `required_research` | `trigger_tech_id` |
| `line_mode` | `node_type` |
| `enabling_research` | `inabling_tech_id` |

## ResearchConnection → TribeTechnologies

| Other tools | Here |
|---|---|
| `id` | `tech_id` |
| `status` | `tech_status` |
| `upper_building` | `research_from` |
| `buildings` | `dependent_building_ids` |
| `units` | `dependent_units_ids` |
| `techs` | `dependent_tech_ids` |
| `common` | `tech_preregs` |
| `vertical_line` | `grp_id` |
| `location_in_age` | `level_no` |
| `line_mode` | `node_type` |

## TechTree → TribeTechTree

| Other tools | Here |
|---|---|
| `total_unit_tech_groups` | `number_grps` |
| `building_connections` | `tech_tree_buildings` |
| `unit_connections` | `tech_tree_units` |
| `research_connections` | `tech_tree_techs` |

## FrameData → RgeTobPicts

| Other tools | Here |
|---|---|
| `frame_count` | `count` |
| `angle_count` | `animations` |
| `shape_id` | `shape_index` |

## Terrain → RgeTileSet

| Other tools | Here |
|---|---|
| `enabled` | `loaded` |
| `name_2` | `pict_name` |
| `slp` | `resource_id` |
| `shape_ptr` | `shape` |
| `sound_id` | `sound` |
| `blend_priority` | `draw_level` |
| `blend_type` | `draw_class` |
| `colors` | `map_color` |
| `cliff_colors` | `map_cliff_color` |
| `terrain_dimensions` | `rows_cols` |
| `terrain_unit_id` | `obj_types` |
| `terrain_unit_density` | `obj_density` |
| `terrain_unit_centering` | `obj_placement_flag` |
| `number_of_terrain_units_used` | `num_obj_type` |

## TileSize → RgeTileSize

| Other tools | Here |
|---|---|
| `delta_y` | `y_delta` |

## TerrainBlock → RgeMap

| Other tools | Here |
|---|---|
| `map_pointer` | `map` |
| `tile_sizes` | `tilesizes` |
| `terrains` | `terrain_types` |
| `map_max_x_plus_1` | `map_max_xplus1` |
| `map_max_y_plus_1` | `map_max_yplus1` |
| `terrains_used_2` | `num_terrain` |
| `borders_used` | `num_borders` |
| `search_map_ptr` | `search_map` |
| `search_map_rows_ptr` | `search_map_rows` |

## TerrainPassGraphic → RgeExtraTerrainTable

## TerrainRestriction

| Other tools | Here |
|---|---|
| `terrain_pass_graphics` | `extra_terrain_info` |

## ResourceStorage → AttributeHeld

## DamageGraphic → RgeDamageSpriteInfo

| Other tools | Here |
|---|---|
| `graphic_id` | `sprite` |
| `apply_mode` | `flag` |

## DeadFish → RgeMasterMovingObject

| Other tools | Here |
|---|---|
| `walking_graphic` | `move_sprite` |
| `running_graphic` | `run_sprite` |
| `rotation_speed` | `turn_speed` |
| `old_size_class` | `size_class` |
| `tracking_unit` | `obj_trail_id` |
| `tracking_unit_mode` | `obj_trail_options` |
| `tracking_unit_density` | `obj_trail_spacing` |
| `old_move_algorithm` | `move_algorithem` |
| `max_yaw_per_second_moving` | `maximum_yaw_per_second_moving` |
| `max_yaw_per_second_stationary` | `maximum_yaw_per_second_stationary` |

## Bird → RgeMasterActionObject

| Other tools | Here |
|---|---|
| `default_task_id` | `default_task` |
| `drop_sites` | `drop_site` |
| `task_swap_group` | `task_by_group` |
| `attack_sound` | `command_sound` |

## AttackOrArmor → RgeArmorWeaponInfo

| Other tools | Here |
|---|---|
| `attribute_class` | `armor_weapon_type` |
| `amount` | `value` |

## Type50 → RgeMasterCombatObject

| Other tools | Here |
|---|---|
| `attacks` | `weapon` |
| `armours` | `armor` |
| `max_range` | `weapon_range` |
| `blast_width` | `area_effect_range` |
| `reload_time` | `speed_of_attack` |
| `projectile_unit_id` | `missile_id` |
| `accuracy_percent` | `base_hit_chance` |
| `frame_delay` | `fire_missile_at_frame` |
| `graphic_displacement` | `weapon_offset` |
| `blast_attack_level` | `area_effect_level` |
| `min_range` | `minimum_weapon_range` |
| `accuracy_dispersion` | `missed_missile_spread` |
| `attack_graphic` | `fight_sprite` |
| `displayed_melee_armour` | `orig_armor` |
| `displayed_attack` | `orig_weapon` |
| `displayed_range` | `orig_weapon_range` |
| `displayed_reload_time` | `orig_speed_of_attack` |

## Projectile → RgeMasterMissileObject

| Other tools | Here |
|---|---|
| `projectile_type` | `missile_type` |
| `smart_mode` | `targetting_type` |
| `hit_mode` | `missile_hit_info` |
| `vanish_mode` | `missile_die_info` |
| `projectile_arc` | `ballistics_ratio` |

## ResourceCost → AttributeCost

## TrainLocation

| Other tools | Here |
|---|---|
| `train_time` | `build_pts_required` |
| `unit_id` | `id_of_building_obj` |
| `button_id` | `button_location` |
| `hot_key_id` | `hotkey_id` |

## Creatable → TribeMasterCombatObject

| Other tools | Here |
|---|---|
| `resource_costs` | `build_inventory` |
| `creatable_type` | `tribe_unit_type` |
| `hero_mode` | `hero_flag` |
| `garrison_graphic` | `garrison_sprite` |
| `total_projectiles` | `volley_fire_amount` |
| `max_total_projectiles` | `max_attacks_in_volley` |
| `projectile_spawning_area` | `volley_spread` |
| `secondary_projectile_unit` | `volley_missile_id` |
| `special_graphic` | `special_attack_sprite_id` |
| `special_ability` | `special_attack_flag` |
| `displayed_pierce_armor` | `orig_pierce_armor` |

## BuildingAnnex

| Other tools | Here |
|---|---|
| `unit_id` | `linked_id` |

## Building → TribeMasterBuildingObject

| Other tools | Here |
|---|---|
| `construction_graphic_id` | `construction_sprite` |
| `snow_graphic_id` | `snow_sprite` |
| `adjacent_mode` | `building_connect_flag` |
| `graphics_angle` | `building_facet` |
| `disappears_when_built` | `build_and_go_away` |
| `stack_unit_id` | `on_build_make_obj` |
| `foundation_terrain_id` | `on_build_make_tile` |
| `old_overlap_id` | `on_build_make_overlay` |
| `tech_id` | `on_build_make_tech` |
| `head_unit` | `construction_id` |
| `transform_unit` | `open_close_id` |
| `transform_sound` | `open_close_sound` |
| `garrison_type` | `garrison_units` |
| `pile_unit` | `salvage_id` |
| `looting_table` | `pillage_attr` |

## Unit → RgeMasterStaticObject

| Other tools | Here |
|---|---|
| `unit_type` | `master_type` |
| `language_dll_name` | `string_id` |
| `language_dll_creation` | `string_id2` |
| `unit_class` | `object_group` |
| `standing_graphic` | `sprite` |
| `dying_graphic` | `death_sprite` |
| `undead_graphic` | `undead_sprite` |
| `undead_mode` | `undead_flag` |
| `hit_points` | `hp` |
| `line_of_sight` | `los` |
| `garrison_capacity` | `obj_max` |
| `collision_size_x` | `radius_x` |
| `collision_size_y` | `radius_y` |
| `collision_size_z` | `radius_z` |
| `train_sound` | `created_sound` |
| `dead_unit_id` | `death_spawn_obj_id` |
| `icon_id` | `button_pict` |
| `hide_in_editor` | `hide_in_scenario_editor` |
| `old_portrait_pict` | `portrait_pict` |
| `enabled` | `available` |
| `placement_side_terrain` | `tile_req` |
| `placement_terrain` | `center_tile_req` |
| `clearance_size` | `construction_radius` |
| `hill_mode` | `elevation_flag` |
| `fog_visibility` | `fog_flag` |
| `terrain_restriction` | `terrain` |
| `fly_mode` | `movement_type` |
| `resource_capacity` | `attribute_max_amount` |
| `resource_decay` | `attribute_rot` |
| `blast_defense_level` | `area_effect_object_level` |
| `interation_mode` | `select_level` |
| `minimap_mode` | `map_draw_level` |
| `interface_kind` | `unit_level` |
| `multiple_attribute_mode` | `multiple_attribute_mod` |
| `minimap_color` | `map_color` |
| `language_dll_help` | `help_string_id` |
| `language_dll_hotkey_text` | `help_page_id` |
| `hot_key` | `hotkey_id` |
| `enable_auto_gather` | `track_as_resource` |
| `create_doppelganger_on_death` | `create_doppleganger_on_death` |
| `resource_gather_group` | `resource_group` |
| `occlusion_mode` | `occlusion_flag` |
| `selection_effect` | `draw_flag` |
| `editor_selection_colour` | `draw_color` |
| `outline_size_x` | `outline_radius_x` |
| `outline_size_y` | `outline_radius_y` |
| `outline_size_z` | `outline_radius_z` |
| `resource_storages` | `attribute_held` |
| `damage_graphics` | `damage_sprites` |
| `selection_sound` | `selected_sound` |
| `dying_sound` | `death_sound` |
| `old_attack_reaction` | `attack_reaction` |
| `convert_terrain` | `convert_terrain_flag` |
| `dead_fish` | `moving` |
| `bird` | `action` |
| `type_50` | `combat` |
| `projectile` | `missile` |
| `creatable` | `tribe_combat` |
| `building` | `tribe_building` |
| `unit_trait`, `civilization`, `nothing` | `object_flags` |

## TaskList → RgeTaskList

| Other tools | Here |
|---|---|
| `task_list` | `list` |

## UnitType

| Other tools | Here |
|---|---|
| `EyeCandy` | `Static` |
| `Trees` | `TribeTree` |
| `Flag` | `Animated` |
| `DeadFish` | `Moving` |
| `Bird` | `Action` |
| `Combatant` | `Combat` |
| `Projectile` | `Missile` |
| `Creatable` | `TribeCombat` |
| `Building` | `TribeBuilding` |
| `AoeTrees` | `TribeTreeOld` |
