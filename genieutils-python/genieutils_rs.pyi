from typing import List, Optional, Tuple

class Task:
    task_type: int
    id: int
    is_default: int
    action_type: int
    object_group: int
    object_id: int
    terrain_id: int
    attribute_type: int
    attribute_type2: int
    attribute_type3: int
    attribute_type4: int
    work_val1: float
    work_val2: float
    work_range: float
    search_flag: int
    search_wait_time: float
    combat_level: int
    combat_level_flag: int
    work_flag: int
    work_flag2: int
    owner_type: int
    holding_attr: int
    state_building: int
    move_sprite: int
    work_sprite: int
    work_sprite2: int
    carry_sprite: int
    work_sound: int
    work_sound2: int
    wwise_resource_gathering_sound_id: int
    wwise_resource_deposit_sound_id: int
    enabled: int

class ResourceStorage:
    storage_type: int
    amount: float
    flag: int

class DamageGraphic:
    sprite: int
    damage_percent: int
    padding: int
    flag: int

class DeadFish:
    move_sprite: int
    run_sprite: int
    turn_speed: float
    size_class: int
    obj_trail_id: int
    obj_trail_options: int
    obj_trail_spacing: float
    move_algorithem: int
    turn_radius: float
    turn_radius_speed: float
    maximum_yaw_per_second_moving: float
    stationary_yaw_revolution_time: float
    maximum_yaw_per_second_stationary: float
    min_collision_size_multiplier: float

class Bird:
    default_task: int
    search_radius: float
    work_rate: float
    drop_site: List[int]
    task_by_group: int
    command_sound: int
    move_sound: int
    wwise_attack_sound_id: int
    wwise_move_sound_id: int
    run_pattern: int
    tasks: List[Task]

class AttackOrArmor:
    armor_weapon_type: int
    value: int

class Type50:
    base_armor: int
    weapon: List[AttackOrArmor]
    armor: List[AttackOrArmor]
    defense_terrain_bonus: int
    bonus_damage_resistance: float
    weapon_range: float
    area_effect_range: float
    speed_of_attack: float
    missile_id: int
    base_hit_chance: int
    break_off_combat: int
    fire_missile_at_frame: int
    weapon_offset: Tuple[float, float, float]
    area_effect_level: int
    minimum_weapon_range: float
    missed_missile_spread: float
    fight_sprite: int
    orig_armor: int
    orig_weapon: int
    orig_weapon_range: float
    orig_speed_of_attack: float
    blast_damage: float
    damage_reflection: float
    friendly_fire_damage: float
    interrupt_frame: int
    garrison_firepower: float
    attack_graphic_2: int

class Projectile:
    missile_type: int
    targetting_type: int
    missile_hit_info: int
    missile_die_info: int
    area_effect_specials: int
    ballistics_ratio: float

class ResourceCost:
    cost_type: int
    amount: int
    flag: int

class TrainLocation:
    build_pts_required: int
    id_of_building_obj: int
    button_location: int
    hotkey_id: int

class Creatable:
    build_inventory: Tuple[ResourceCost, ResourceCost, ResourceCost]
    train_locations: List[TrainLocation]
    rear_attack_modifier: float
    flank_attack_modifier: float
    tribe_unit_type: int
    hero_flag: int
    garrison_sprite: int
    spawning_graphic: int
    upgrade_graphic: int
    hero_glow_graphic: int
    idle_attack_graphic: int
    max_charge: float
    recharge_rate: float
    charge_event: int
    charge_type: int
    charge_target: int
    charge_projectile_unit: int
    attack_priority: int
    invulnerability_level: float
    button_icon_id: int
    button_short_tooltip_id: int
    button_extended_tooltip_id: int
    button_hotkey_action: int
    min_conversion_time_mod: float
    max_conversion_time_mod: float
    conversion_chance_mod: float
    volley_fire_amount: float
    max_attacks_in_volley: int
    volley_spread: Tuple[float, float, float]
    volley_missile_id: int
    special_attack_sprite_id: int
    special_attack_flag: int
    orig_pierce_armor: int

class BuildingAnnex:
    linked_id: int
    misplacement_x: float
    misplacement_y: float

class Building:
    construction_sprite: int
    snow_sprite: int
    destruction_graphic_id: int
    destruction_rubble_graphic_id: int
    researching_graphic: int
    research_completed_graphic: int
    building_connect_flag: int
    building_facet: int
    build_and_go_away: int
    on_build_make_obj: int
    on_build_make_tile: int
    on_build_make_overlay: int
    on_build_make_tech: int
    can_burn: int
    annexes: Tuple[BuildingAnnex, BuildingAnnex, BuildingAnnex, BuildingAnnex]
    construction_id: int
    open_close_id: int
    open_close_sound: int
    construction_sound: int
    wwise_transform_sound_id: int
    wwise_construction_sound_id: int
    garrison_units: int
    garrison_heal_rate: float
    garrison_repair_rate: float
    salvage_id: int
    pillage_attr: Tuple[int, int, int, int, int, int]

class Unit:
    master_type: int
    id: int
    string_id: int
    string_id2: int
    object_group: int
    sprite: Tuple[int, int]
    death_sprite: int
    undead_sprite: int
    undead_flag: int
    hp: int
    los: float
    obj_max: int
    radius_x: float
    radius_y: float
    radius_z: float
    created_sound: int
    damage_sound: int
    death_spawn_obj_id: int
    blood_unit_id: int
    sort_number: int
    can_be_built_on: int
    button_pict: int
    hide_in_scenario_editor: int
    portrait_pict: int
    available: int
    disabled: int
    tile_req: Tuple[int, int]
    center_tile_req: Tuple[int, int]
    construction_radius: Tuple[float, float]
    elevation_flag: int
    fog_flag: int
    terrain: int
    movement_type: int
    attribute_max_amount: int
    attribute_rot: float
    area_effect_object_level: int
    combat_level: int
    select_level: int
    map_draw_level: int
    unit_level: int
    multiple_attribute_mod: float
    map_color: int
    help_string_id: int
    help_page_id: int
    hotkey_id: Optional[int]
    recyclable: int
    track_as_resource: int
    create_doppleganger_on_death: int
    resource_group: int
    occlusion_flag: int
    obstruction_type: int
    obstruction_class: int
    object_flags: int
    draw_flag: int
    draw_color: int
    outline_radius_x: float
    outline_radius_y: float
    outline_radius_z: float
    scenario_triggers_1: int
    scenario_triggers_2: int
    attribute_held: Tuple[ResourceStorage, ResourceStorage, ResourceStorage]
    damage_sprites: List[DamageGraphic]
    selected_sound: int
    death_sound: int
    wwise_train_sound_id: int
    wwise_damage_sound_id: int
    wwise_selection_sound_id: int
    wwise_dying_sound_id: int
    attack_reaction: int
    convert_terrain_flag: int
    name: str
    copy_id: int
    base_id: int
    speed: Optional[float]
    moving: Optional[DeadFish]
    action: Optional[Bird]
    combat: Optional[Type50]
    missile: Optional[Projectile]
    tribe_combat: Optional[Creatable]
    tribe_building: Optional[Building]

class Civ:
    player_type: int
    name: str
    tribe_effect: int
    team_effect: int
    attributes: List[float]
    culture: int
    master_object_pointers: List[int]
    master_objects: List[Optional[Unit]]

# TODO: enum
class Version:
    pass

class TerrainPassGraphic:
    exit_tile_sprite_id: int
    enter_tile_sprite_id: int
    walk_tile_sprite_id: int
    walk_sprite_rate: int

class TerrainRestriction:
    passable_buildable_dmg_multiplier: List[float]
    extra_terrain_info: List[TerrainPassGraphic]

class PlayerColour:
    id: int
    color_transform_base: int
    unit_outline_color: int
    selection_color1: int
    selection_color2: int
    mini_map_color1: int
    mini_map_color2: int
    mini_map_color3: int
    reference_id: int

class SoundItem:
    name: str
    resource_id: int
    percent: int
    player_id: int
    culture: int

class Sound:
    id: int
    play_at_update_count: int
    cache_time: int
    total_probability: int
    sounds: List[SoundItem]

class GraphicDelta:
    picture_num: int
    padding_1: int
    sprite: int
    offset_x: int
    offset_y: int
    facet: int
    padding_2: int

class GraphicAngleSound:
    frame: int
    sound: int
    wwise_sound_id: int
    frame2: int
    sound2: int
    wwise_sound_id_2: int
    frame3: int
    sound3: int
    wwise_sound_id_3: int

class Graphic:
    name: str
    pict_name: str
    particle_effect_name: str
    resource_id: int
    loaded: int
    color_flag: int
    draw_level: int
    color_table: int
    transparent_picking_flag: int
    bounding_box: Tuple[int, int, int, int]
    main_sound: int
    wwise_sound_id: int
    micro_man_sound: int
    frame_num: int
    facet_num: int
    base_speed: float
    duration: float
    pause_between_loops: float
    flag: int
    id: int
    mirror_flag: int
    editor_flag: int
    draw_list: List[GraphicDelta]
    sound_list: List[GraphicAngleSound]

class FrameData:
    count: int
    animations: int
    shape_index: int

class Terrain:
    loaded: int
    random: int
    is_water: int
    hide_in_editor: int
    string_id: int
    name: str
    pict_name: str
    resource_id: int
    shape: int
    sound: int
    wwise_sound_id: int
    wwise_sound_stop_id: int
    draw_level: int
    draw_class: int
    overlay_mask_name: str
    map_color: Tuple[int, int, int]
    map_cliff_color: Tuple[int, int]
    passable_terrain: int
    impassable_terrain: int
    is_animated: int
    animation_frames: int
    pause_frames: int
    interval: float
    pause_between_loops: float
    frame: int
    draw_frame: int
    animate_last: float
    frame_changed: int
    drawn: int
    frame_data: List[FrameData]
    terrain_to_draw: int
    rows_cols: Tuple[int, int]
    terrain_unit_masked_density: List[int]
    obj_types: List[int]
    obj_density: List[int]
    obj_placement_flag: List[int]
    num_obj_type: int
    phantom: int

class TileSize:
    width: int
    height: int
    y_delta: int

class TerrainBlock:
    virtual_function_ptr: int
    map: int
    map_width: int
    map_height: int
    world_width: int
    world_height: int
    tilesizes: List[TileSize]
    padding_ts: int
    terrain_types: List[Terrain]
    map_min_x: float
    map_min_y: float
    map_max_x: float
    map_max_y: float
    map_max_xplus1: float
    map_max_yplus1: float
    num_terrain: int
    num_borders: int
    max_terrain: int
    tile_width: int
    tile_height: int
    tile_half_height: int
    tile_half_width: int
    elev_height: int
    cur_row: int
    cur_col: int
    block_beg_row: int
    block_end_row: int
    block_beg_col: int
    block_end_col: int
    search_map: int
    search_map_rows: int
    any_frame_change: int
    map_visible_flag: int
    fog_flag: int

class MapUnit:
    obj_id: int
    terrain: int
    group_flag: int
    scale_flag: int
    padding_1: int
    object_number_per_group: int
    object_number_varience: int
    number_of_groups: int
    group_area: int
    player_id: int
    land_id: int
    land_inner_radius: int
    land_outer_radius: int

class MapTerrain:
    terrain_percent: int
    terrain_type: int
    clumps: int
    spacing: int
    base_terrain_type: int
    clumpiness_factor: int

class MapLand:
    land_id: int
    terrain_type: int
    land_avoidance_tiles: int
    base_square_radius: int
    zone: int
    placement_type: int
    x: int
    y: int
    amount_of_land_used_percent: int
    by_player_flag: int
    radius: int
    fade: int
    clumpiness_factor: int

class MapElevation:
    elevation_percent: int
    elevation: int
    clumps: int
    spacing: int
    base_terrain_type: int
    base_elevation_type: int

class MapInfo:
    map_id: int
    map_edge_buffer1: int
    map_edge_buffer2: int
    map_edge_buffer3: int
    map_edge_buffer4: int
    map_edge_fade: int
    land_placement_edge: int
    base_terrain: int
    grown_land_percent: int
    id: int
    land: List[MapLand]
    terrain: List[MapTerrain]
    objects: List[MapUnit]
    elevation: List[MapElevation]

class RandomMaps:
    random_maps_ptr: int
    map_info_1: List[MapInfo]
    map_info_2: List[MapInfo]

class EffectCommand:
    command: int
    change_num1: int
    change_num2: int
    change_num3: int
    change_amount: float

class Effect:
    name: str
    effect_list: List[EffectCommand]

class TaskList:
    list: List[Task]

class UnitHeaders:
    exists: int
    task_list: Optional[TaskList]

class ResearchResourceCost:
    cost_type: int
    amount: int
    flag: int

class ResearchLocation:
    build_obj_id: int
    research: int
    button_location: int
    hotkey_id: int

class Tech:
    pre_reqs: Tuple[int, int, int, int, int, int]
    attribute_cost: Tuple[
        ResearchResourceCost, ResearchResourceCost, ResearchResourceCost
    ]
    pre_reqs_required: int
    pre_req_civ: int
    pre_req_civ_ignore_full_tech_flag: int
    string_id: int
    string_id2: int
    effect: int
    track: int
    icon: int
    help_string_id: int
    help_page_id: int
    name: str
    repeatable: int
    research_locations: List[ResearchLocation]

class Common:
    number_preregs: int
    id: Tuple[int, int, int, int, int, int, int, int, int, int]
    prereg_type: Tuple[int, int, int, int, int, int, int, int, int, int]

class TechTreeAge:
    age_id: int
    age_status: int
    dependent_building_ids: List[int]
    dependent_unit_ids: List[int]
    dependent_tech_ids: List[int]
    age_preregs: Common
    num_building_levels: int
    bld_per_zone: Tuple[int, int, int, int, int, int, int, int, int, int]
    grp_len_per_zone: Tuple[int, int, int, int, int, int, int, int, int, int]
    max_age_len: int
    node_type: int

class BuildingConnection:
    building_id: int
    building_status: int
    dependent_building_ids: List[int]
    dependent_unit_ids: List[int]
    dependent_tech_ids: List[int]
    building_preregs: Common
    level_no: int
    dep_units_tech_per_ages: Tuple[int, int, int, int, int]
    num_unit_tech_zones_per_ages: Tuple[int, int, int, int, int]
    node_type: int
    inabling_tech_id: int

class UnitConnection:
    unit_id: int
    unit_status: int
    build_from: int
    unit_preregs: Common
    grp_id: int
    dependent_unit_ids: List[int]
    level_no: int
    trigger_tech_id: int
    node_type: int
    inabling_tech_id: int

class ResearchConnection:
    tech_id: int
    tech_status: int
    research_from: int
    dependent_building_ids: List[int]
    dependent_units_ids: List[int]
    dependent_tech_ids: List[int]
    tech_preregs: Common
    grp_id: int
    level_no: int
    node_type: int

class TechTree:
    number_grps: int
    tech_tree_ages: List[TechTreeAge]
    tech_tree_buildings: List[BuildingConnection]
    tech_tree_units: List[UnitConnection]
    tech_tree_techs: List[ResearchConnection]

class DatFile:
    version: Version
    float_ptr_terrain_tables: List[int]
    extra_terrain_info_pointers: List[int]
    terrains: List[TerrainRestriction]
    color_tables: List[PlayerColour]
    sounds: List[Sound]
    sprite_pointers: List[int]
    sprites: List[Optional[Graphic]]
    map: TerrainBlock
    random_map: RandomMaps
    effects: List[Effect]
    tasks: List[UnitHeaders]
    master_players: List[Civ]
    tech_tree: List[Tech]
    time_slice: int
    unit_kill_rate: int
    unit_kill_total: int
    unit_hit_point_rate: int
    unit_hit_point_total: int
    razing_kill_rate: int
    razing_kill_total: int
    tech_tree_help: TechTree

    @staticmethod
    def parse_compressed(data: bytes) -> DatFile: ...
    @staticmethod
    def parse(data: bytes) -> DatFile: ...
    @staticmethod
    def decompress(data: bytes) -> bytes: ...
    def serialize() -> bytes: ...
    def pack() -> bytes: ...
