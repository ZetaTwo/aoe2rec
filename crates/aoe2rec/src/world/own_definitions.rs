//! A player's own copies of the unit definitions, as changed by techs and effects.

use super::definitions::{OverrideDescription, TaskList};
use super::shapes::SigString;
use super::{SAVE_64, SAVE_66};
use binrw::binrw;
use serde::Serialize;

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct OwnRgeMasterStaticObjectEntry1 {
    /// game: `attribute_type_held[index]`
    /// read at 0x14113088a
    pub attribute_kind_held: i16,
    /// game: `attribute_amount_held[index]`
    /// read at 0x1411308e5
    pub attribute_amount_held: f32,
    /// game: `attribute_flag[index]`
    /// read at 0x14113093f
    pub attribute_flag: u8,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct OwnRgeMasterStaticObjectEntry2 {
    /// game: `temp_damage_sprite`
    /// read at 0x141130a71
    pub temp_damage_sprite: i16,
    /// game: `damage_sprites[index].damage_percent`
    /// read at 0x141130adb
    pub damage_sprites_damage_percent: u8,
    /// game: `dummy`
    /// read at 0x141130b2f
    pub dummy: u8,
    /// game: `damage_sprites[index].flag`
    /// read at 0x141130b91
    pub damage_sprites_flag: u8,
}

/// Read by `FUN_14112c560` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct OwnRgeMasterStaticObject {
    /// game: `readTemp`
    /// read at 0x14112c7b0
    pub read_temp: i16,
    /// game: `string_id`
    /// read at 0x14112c9ae
    pub string_id: u32,
    /// game: `string_id2`
    /// read at 0x14112cb52
    pub string_id2: u32,
    /// game: `readTemp`
    /// read at 0x14112d091
    pub read_temp_2: i16,
    /// game: `sprite_num`
    /// read at 0x14112d273
    pub sprite_num: i16,
    /// game: `sprite_num2`
    /// read at 0x14112d42c
    pub sprite_num2: i16,
    /// game: `death_sprite_num`
    /// read at 0x14112d5ee
    pub death_sprite_num: i16,
    /// game: `undead_sprite_num`
    /// read at 0x14112d736
    pub undead_sprite_num: i16,
    /// game: `undead_flag`
    /// read at 0x14112d7d4
    pub undead_flag: u8,
    /// game: `readTemp`
    /// read at 0x14112d8e3
    pub read_temp_3: i16,
    /// game: `los`
    /// read at 0x14112da4d
    pub los: f32,
    /// game: `obj_max`
    /// read at 0x14112db98
    pub obj_max: u8,
    /// game: `radius_x`
    /// read at 0x14112dce8
    pub radius_x: f32,
    /// game: `radius_y`
    /// read at 0x14112de36
    pub radius_y: f32,
    /// game: `radius_z`
    /// read at 0x14112df46
    pub radius_z: f32,
    /// game: `created_sound_num`
    /// read at 0x14112e093
    pub created_sound_num: i16,
    /// game: `damage_sound_num`
    /// read at 0x14112e1d5
    pub damage_sound_num: i16,
    /// game: `death_spawn_obj_id`
    /// read at 0x14112e316
    pub death_spawn_obj_id: i16,
    /// game: `mDeathSpawnObjId2`
    /// read at 0x14112e436
    pub death_spawn_obj_id2: i16,
    /// game: `sort_number`
    /// read at 0x14112e590
    pub sort_number: u8,
    /// game: `can_be_built_on`
    /// read at 0x14112e6d6
    pub can_be_built_on: u8,
    /// game: `button_pict`
    /// read at 0x14112e7e6
    pub button_pict: i16,
    /// game: `hide_in_scenario_editor`
    /// read at 0x14112e936
    pub hide_in_scenario_editor: u8,
    /// game: `portrait_pict`
    /// read at 0x14112ea86
    pub portrait_pict: i16,
    /// game: `available`
    /// read at 0x14112eb96
    pub available: u8,
    /// game: `disabled`
    /// read at 0x14112ecf6
    pub disabled: u8,
    /// game: `tile_req1`
    /// read at 0x14112ee50
    pub tile_req1: i16,
    /// game: `tile_req2`
    /// read at 0x14112ef98
    pub tile_req2: i16,
    /// game: `center_tile_req1`
    /// read at 0x14112f036
    pub center_tile_req1: i16,
    /// game: `center_tile_req2`
    /// read at 0x14112f0e4
    pub center_tile_req2: i16,
    /// game: `construction_radius_x`
    /// read at 0x14112f192
    pub construction_radius_x: f32,
    /// game: `construction_radius_y`
    /// read at 0x14112f240
    pub construction_radius_y: f32,
    /// game: `elevation_flag`
    /// read at 0x14112f2ee
    pub elevation_flag: u8,
    /// game: `fog_flag`
    /// read at 0x14112f39c
    pub fog_flag: u8,
    /// game: `mTerrainRestrictionMaskId`
    /// read at 0x14112f44a
    pub terrain_restriction_mask_id: i16,
    /// game: `movement_type`
    /// read at 0x14112f4f8
    pub movement_kind: u8,
    /// game: `attribute_max_amount`
    /// read at 0x14112f5a6
    pub attribute_max_amount: i16,
    /// game: `attribute_rot`
    /// read at 0x14112f654
    pub attribute_rot: f32,
    /// game: `area_effect_object_level`
    /// read at 0x14112f702
    pub area_effect_object_level: u8,
    /// game: `combat_level`
    /// read at 0x14112f7b0
    pub combat_level: u8,
    /// game: `select_level`
    /// read at 0x14112f85e
    pub select_level: u8,
    /// game: `map_draw_level`
    /// read at 0x14112f90c
    pub map_draw_level: u8,
    /// game: `unit_level`
    /// read at 0x14112f9ba
    pub unit_level: u8,
    /// game: `multiple_attribute_mod`
    /// read at 0x14112fa68
    pub multiple_attribute_mod: f32,
    /// game: `map_color`
    /// read at 0x14112fb16
    pub map_color: u8,
    /// game: `stringId`
    /// read at 0x14112fbc1
    pub string_id_2: i32,
    /// game: `help_page_id`
    /// read at 0x14112fc8f
    pub help_page_id: i32,
    /// Before 66, an i32 after help_page_id; a string id in the corpus (string_id + 11000, maybe a hotkey).
    #[br(if(ver < SAVE_66))]
    #[serde(skip_serializing)]
    pub unknown_before_66: Option<i32>,
    /// game: `recyclable`
    /// read at 0x14112fdfb
    pub recyclable: u8,
    /// game: `track_as_resource`
    /// read at 0x14112fea9
    pub track_as_resource: u8,
    /// game: `create_doppleganger_on_death`
    /// read at 0x14112ff57
    pub create_doppleganger_on_death: u8,
    /// game: `resource_group`
    /// read at 0x141130005
    pub resource_group: u8,
    /// game: `occlusion_flag`
    /// read at 0x1411300c3
    pub occlusion_flag: u8,
    /// game: `obstruction_type`
    /// read at 0x14113018b
    pub obstruction_kind: u8,
    /// game: `obstruction_class`
    /// read at 0x14113029d
    pub obstruction_class: u8,
    /// game: `object_flags`
    /// read at 0x141130365
    pub object_flags: u32,
    /// game: `draw_flag`
    /// read at 0x14113042c
    pub draw_flag: u8,
    /// game: `draw_color`
    /// read at 0x1411304da
    pub draw_color: u8,
    /// game: `outline_radius_x`
    /// read at 0x141130588
    pub outline_radius_x: f32,
    /// game: `outline_radius_y`
    /// read at 0x141130636
    pub outline_radius_y: f32,
    /// game: `outline_radius_z`
    /// read at 0x1411306e4
    pub outline_radius_z: f32,
    /// unnamed in the binary
    /// read by 0x141120780
    #[br(args(ver))]
    pub override_description: OverrideDescription,
    /// a loop of 3 reads; named by the words its entries' members share (`attribute_type_held`, `attribute_amount_held`, `attribute_flag`)
    #[br(count = 3)]
    pub attribute: Vec<OwnRgeMasterStaticObjectEntry1>,
    /// game: `damageSpriteNum`
    /// read at 0x1411309a3
    pub damage_sprite_num: u8,
    /// a loop of 4 reads; named after its count `damage_sprite_num`
    #[br(count = damage_sprite_num as usize)]
    pub damage_sprite: Vec<OwnRgeMasterStaticObjectEntry2>,
    /// game: `selected_sound_num`
    /// read at 0x141130c2b
    pub selected_sound_num: i16,
    /// game: `death_sound_num`
    /// read at 0x141130e46
    pub death_sound_num: i16,
    /// game: `created_sound_event.mEventId`
    /// read at 0x141130f04
    pub created_sound_event_event_id: u32,
    /// game: `damage_sound_event.mEventId`
    /// read at 0x141130fb2
    pub damage_sound_event_event_id: u32,
    /// game: `selected_sound_event.mEventId`
    /// read at 0x141131060
    pub selected_sound_event_event_id: u32,
    /// game: `death_sound_event.mEventId`
    /// read at 0x14113110e
    pub death_sound_event_event_id: u32,
    /// game: `attack_reaction`
    /// read at 0x1411311bc
    pub attack_reaction: u8,
    /// game: `convert_terrain_flag`
    /// read at 0x14113126a
    pub convert_terrain_flag: u8,
    /// game: `mName`
    /// helper 0x140932010
    pub name: SigString,
    /// game: `readTemp`
    /// read at 0x141131499
    pub read_temp_4: i16,
    /// game: `readTemp`
    /// read at 0x1411315fd
    pub read_temp_5: i16,
}

impl Default for OwnRgeMasterStaticObject {
    fn default() -> Self {
        Self {
            read_temp: Default::default(),
            string_id: Default::default(),
            string_id2: Default::default(),
            read_temp_2: Default::default(),
            sprite_num: Default::default(),
            sprite_num2: Default::default(),
            death_sprite_num: Default::default(),
            undead_sprite_num: Default::default(),
            undead_flag: Default::default(),
            read_temp_3: Default::default(),
            los: Default::default(),
            obj_max: Default::default(),
            radius_x: Default::default(),
            radius_y: Default::default(),
            radius_z: Default::default(),
            created_sound_num: Default::default(),
            damage_sound_num: Default::default(),
            death_spawn_obj_id: Default::default(),
            death_spawn_obj_id2: Default::default(),
            sort_number: Default::default(),
            can_be_built_on: Default::default(),
            button_pict: Default::default(),
            hide_in_scenario_editor: Default::default(),
            portrait_pict: Default::default(),
            available: Default::default(),
            disabled: Default::default(),
            tile_req1: Default::default(),
            tile_req2: Default::default(),
            center_tile_req1: Default::default(),
            center_tile_req2: Default::default(),
            construction_radius_x: Default::default(),
            construction_radius_y: Default::default(),
            elevation_flag: Default::default(),
            fog_flag: Default::default(),
            terrain_restriction_mask_id: Default::default(),
            movement_kind: Default::default(),
            attribute_max_amount: Default::default(),
            attribute_rot: Default::default(),
            area_effect_object_level: Default::default(),
            combat_level: Default::default(),
            select_level: Default::default(),
            map_draw_level: Default::default(),
            unit_level: Default::default(),
            multiple_attribute_mod: Default::default(),
            map_color: Default::default(),
            string_id_2: Default::default(),
            help_page_id: Default::default(),
            unknown_before_66: Default::default(),
            recyclable: Default::default(),
            track_as_resource: Default::default(),
            create_doppleganger_on_death: Default::default(),
            resource_group: Default::default(),
            occlusion_flag: Default::default(),
            obstruction_kind: Default::default(),
            obstruction_class: Default::default(),
            object_flags: Default::default(),
            draw_flag: Default::default(),
            draw_color: Default::default(),
            outline_radius_x: Default::default(),
            outline_radius_y: Default::default(),
            outline_radius_z: Default::default(),
            override_description: Default::default(),
            attribute: vec![Default::default(); 3],
            damage_sprite_num: Default::default(),
            damage_sprite: Default::default(),
            selected_sound_num: Default::default(),
            death_sound_num: Default::default(),
            created_sound_event_event_id: Default::default(),
            damage_sound_event_event_id: Default::default(),
            selected_sound_event_event_id: Default::default(),
            death_sound_event_event_id: Default::default(),
            attack_reaction: Default::default(),
            convert_terrain_flag: Default::default(),
            name: Default::default(),
            read_temp_4: Default::default(),
            read_temp_5: Default::default(),
        }
    }
}

/// Read by `FUN_1410a9070` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct OwnRgeMasterAnimatedObject {
    /// read by 0x14112c560
    #[br(args(ver))]
    pub own_rge_master_static_object: OwnRgeMasterStaticObject,
    /// game: `mMaxSpeed`
    /// read at 0x1410a9261
    pub max_speed: f32,
}

/// Read by `FUN_1410e3b00` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct OwnRgeMasterMovingObject {
    /// read by 0x1410a9070
    #[br(args(ver))]
    pub own_rge_master_animated_object: OwnRgeMasterAnimatedObject,
    /// game: `temp_move_sprite`
    /// read at 0x1410e3d03
    pub temp_move_sprite: i16,
    /// game: `temp_run_sprite`
    /// read at 0x1410e3e90
    pub temp_run_sprite: i16,
    /// game: `turn_speed`
    /// read at 0x1410e4012
    pub turn_speed: f32,
    /// game: `size_class`
    /// read at 0x1410e4163
    pub size_class: u8,
    /// game: `obj_trail_id`
    /// read at 0x1410e42f2
    pub obj_trail_id: i16,
    /// game: `obj_trail_options`
    /// read at 0x1410e448e
    pub obj_trail_options: u8,
    /// game: `obj_trail_spacing`
    /// read at 0x1410e4643
    pub obj_trail_spacing: f32,
    /// game: `move_algorithem`
    /// read at 0x1410e4803
    pub move_algorithem: u8,
    /// game: `mTurnRadius`
    /// read at 0x1410e4a19
    pub turn_radius: f32,
    /// game: `mTurnRadiusSpeed`
    /// read at 0x1410e4bdb
    pub turn_radius_speed: f32,
    /// game: `mMaximumYawPerSecondMoving`
    /// read at 0x1410e4d9b
    pub maximum_yaw_per_second_moving: f32,
    /// game: `mStationaryYawRevolutionTime`
    /// read at 0x1410e4f59
    pub stationary_yaw_revolution_time: u32,
    /// game: `mMaximumYawPerSecondStationary`
    /// read at 0x1410e506e
    pub maximum_yaw_per_second_stationary: f32,
    /// game: `mFriendlyCollisionCircleScale`
    /// read at 0x1410e5271
    pub friendly_collision_circle_scale: f32,
}

/// Read by `FUN_1410a14e0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct OwnRgeMasterActionObject {
    /// read by 0x1410e3b00
    #[br(args(ver))]
    pub own_rge_master_moving_object: OwnRgeMasterMovingObject,
    /// game: `default_task`
    /// read at 0x1410a16e2
    pub default_task: i16,
    /// game: `search_radius`
    /// read at 0x1410a1873
    pub search_radius: f32,
    /// game: `work_rate`
    /// read at 0x1410a1a03
    pub work_rate: f32,
    /// game: `num_dropsites`
    /// read at 0x1410a1ba4
    pub num_dropsites: i16,
    /// game: `drop_site`
    /// read at 0x1410a1d56
    #[br(count = num_dropsites.max(0) as usize)]
    pub drop_site: Vec<i16>,
    /// game: `task_by_group`
    /// read at 0x1410a257e
    pub task_by_group: u8,
    /// game: `command_sound_num`
    /// read at 0x1410a2731
    pub command_sound_num: i16,
    /// game: `move_sound_num`
    /// read at 0x1410a28f2
    pub move_sound_num: i16,
    /// game: `command_sound_event.mEventId`
    /// read at 0x1410a2abf
    pub command_sound_event_event_id: u32,
    /// game: `move_sound_event.mEventId`
    /// read at 0x1410a2c87
    pub move_sound_event_event_id: u32,
    /// game: `run_pattern`
    /// read at 0x1410a2e46
    pub run_pattern: u8,
    /// read by 0x1411a8f80; named by the save's write in the same place (0x14109ff30)
    #[br(args(ver))]
    pub tasks: TaskList,
}

/// Read by `FUN_1410c50b0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct OwnRgeMasterCombatObject {
    /// read by 0x1410a14e0
    #[br(args(ver))]
    pub own_rge_master_action_object: OwnRgeMasterActionObject,
    /// game: `base_armor`
    /// read at 0x1410c52c5
    pub base_armor: i16,
    /// game: `weapon_num`
    /// read at 0x1410c55ef
    pub weapon_num: i16,
    /// game: `weapon`
    /// read at 0x1410c57ae; named by the save's write in the same place (0x1410c2190, write at 0x1410c2633)
    #[br(count = weapon_num.max(0) as usize)]
    pub weapon: Vec<u32>,
    /// game: `armor_num`
    /// read at 0x1410c5974
    pub armor_num: i16,
    /// game: `armor`
    /// read at 0x1410c5b49; named by the save's write in the same place (0x1410c2190, write at 0x1410c2993)
    #[br(count = armor_num.max(0) as usize)]
    pub armor: Vec<u32>,
    /// game: `defense_terrain_bonus`
    /// read at 0x1410c5d14
    pub defense_terrain_bonus: i16,
    /// game: `mBonusDamageResistance`
    /// read at 0x1410c5ed9
    pub bonus_damage_resistance: f32,
    /// game: `weapon_range`
    /// read at 0x1410c60a4
    pub weapon_range: f32,
    /// game: `area_effect_range`
    /// read at 0x1410c625c
    pub area_effect_range: f32,
    /// game: `speed_of_attack`
    /// read at 0x1410c63e9
    pub speed_of_attack: f32,
    /// game: `missile_id`
    /// read at 0x1410c6599
    pub missile_id: i16,
    /// game: `base_hit_chance`
    /// read at 0x1410c6759
    pub base_hit_chance: i16,
    /// game: `mCombatAbility`
    /// read at 0x1410c68f9
    pub combat_ability: u8,
    /// game: `fire_missile_at_frame`
    /// read at 0x1410c6ab9
    pub fire_missile_at_frame: i16,
    /// game: `weapon_offset_x`
    /// read at 0x1410c6c79
    pub weapon_offset_x: f32,
    /// game: `weapon_offset_y`
    /// read at 0x1410c6e29
    pub weapon_offset_y: f32,
    /// game: `weapon_offset_z`
    /// read at 0x1410c6fdc
    pub weapon_offset_z: f32,
    /// game: `area_effect_level`
    /// read at 0x1410c7189
    pub area_effect_level: u8,
    /// game: `minimum_weapon_range`
    /// read at 0x1410c7310
    pub minimum_weapon_range: f32,
    /// game: `missed_missile_spread`
    /// read at 0x1410c746d
    pub missed_missile_spread: f32,
    /// game: `temp_fight_sprite`
    /// read at 0x1410c7530
    pub temp_fight_sprite: i16,
    /// game: `orig_armor`
    /// read at 0x1410c7682
    pub orig_armor: i16,
    /// game: `orig_weapon`
    /// read at 0x1410c77cd
    pub orig_weapon: i16,
    /// game: `orig_weapon_range`
    /// read at 0x1410c791b
    pub orig_weapon_range: f32,
    /// game: `orig_speed_of_attack`
    /// read at 0x1410c7a6b
    pub orig_speed_of_attack: f32,
    /// game: `area_damage`
    /// read at 0x1410c7d2c
    pub area_damage: f32,
    /// game: `mDamageReflection`
    /// read at 0x1410c7e8c
    pub damage_reflection: f32,
    /// game: `mFriendlyFireDamage`
    /// read at 0x1410c7fdb
    /// Not in 63 (as in RgeMasterCombatObject; placement assumed).
    #[br(if(ver >= SAVE_64))]
    pub friendly_fire_damage: Option<f32>,
    /// game: `mInterruptFrame`
    /// read at 0x1410c814f
    #[br(if(ver >= SAVE_64))]
    pub interrupt_frame: Option<i16>,
    /// game: `mGarrisonFirepower`
    /// read at 0x1410c828b
    pub garrison_firepower: f32,
    /// game: `temp_fight_sprite`
    /// read at 0x1410c83d9
    #[br(if(ver >= SAVE_64))]
    pub temp_fight_sprite_2: Option<i16>,
}

/// Read by `FUN_1410d6760` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct OwnRgeMasterMissileObject {
    /// read by 0x1410c50b0
    #[br(args(ver))]
    pub own_rge_master_combat_object: OwnRgeMasterCombatObject,
    /// game: `missile_type`
    /// read at 0x1410d696c
    pub missile_kind: u8,
    /// game: `targetting_type`
    /// read at 0x1410d6b08
    pub targetting_kind: u8,
    /// game: `missile_hit_info`
    /// read at 0x1410d6ca4
    pub missile_hit_info: u8,
    /// game: `missile_die_info`
    /// read at 0x1410d6e37
    pub missile_die_info: u8,
    /// game: `area_effect_specials`
    /// read at 0x1410d6fc7
    pub area_effect_specials: u8,
    /// game: `ballistics_ratio`
    /// read at 0x1410d7167
    pub ballistics_ratio: f32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct OwnTribeMasterCombatObjectEntry1 {
    /// game: `trainTime`
    /// read at 0x14126b4e6
    pub train_time: i16,
    /// game: `trainLocationID`
    /// read at 0x14126b567
    pub train_location_id: i16,
    /// game: `buttonLocationID`
    /// read at 0x14126b5df
    pub button_location_id: u8,
    /// game: `hotkeyId`
    /// read at 0x14126b662
    pub hotkey_id: i32,
}

/// Read by `FUN_14126ae20` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct OwnTribeMasterCombatObject {
    /// read by 0x1410c50b0
    #[br(args(ver))]
    pub own_rge_master_combat_object: OwnRgeMasterCombatObject,
    /// game: `(build_inventory[index])`
    /// read at 0x14126b051
    #[br(count = 3)]
    pub build_inventory: Vec<[u8; 6]>,
    /// game: `num_train_locations`
    /// read at 0x14126b345
    /// Before 66 there is no train location list (see unknown_before_66).
    #[br(if(ver >= SAVE_66))]
    pub num_train_locations: Option<i16>,
    /// game: `trainLocation`
    /// a loop of 4 reads; named by the save's write in the same place (0x141267460)
    #[br(count = num_train_locations.unwrap_or(0).max(0) as usize)]
    pub train_location: Vec<OwnTribeMasterCombatObjectEntry1>,
    /// Before 66, 5 bytes in place of the train location list (00 00 ff ff 00 in the corpus: like one entry without a hotkey).
    #[br(if(ver < SAVE_66))]
    #[serde(skip_serializing)]
    pub unknown_before_66: Option<[u8; 5]>,
    /// game: `regeneration_rate`
    /// read at 0x14126c3ac
    pub regeneration_rate: f32,
    /// game: `mSpacingModifier`
    /// read at 0x14126c564
    pub spacing_modifier: f32,
    /// game: `mFormationCategory`
    /// read at 0x14126c714
    pub formation_category: u8,
    /// game: `hero_flag`
    /// read at 0x14126c8d4
    pub hero_flag: u8,
    /// game: `tempSpriteId`
    /// read at 0x14126ca6c
    pub temp_sprite_id: i32,
    /// game: `tempSpriteId`
    /// read at 0x14126cc08
    pub temp_sprite_id_2: u16,
    /// game: `tempSpriteId`
    /// read at 0x14126ccc8
    pub temp_sprite_id_3: i16,
    /// game: `tempSpriteId`
    /// read at 0x14126ce54
    pub temp_sprite_id_4: i16,
    /// game: `tempSpriteId`
    /// read at 0x14126cfd0
    /// Not in 63 (one of the -1 sprite ids is missing; this one assumed).
    #[br(if(ver >= SAVE_64))]
    pub temp_sprite_id_5: Option<i16>,
    /// game: `mMaxCharge`
    /// read at 0x14126d14f
    pub max_charge: f32,
    /// game: `mRechargeRate`
    /// read at 0x14126d29d
    pub recharge_rate: f32,
    /// game: `mChargeEvent`
    /// read at 0x14126d3e8
    pub charge_event: i16,
    /// game: `mChargeType`
    /// read at 0x14126d53a
    pub charge_kind: i16,
    /// game: `mChargeTarget`
    /// read at 0x14126d6a9
    pub charge_target: i16,
    /// game: `mChargeProjectileUnit`
    /// read at 0x14126d804
    pub charge_projectile_unit: i32,
    /// game: `mAttackPriority`
    /// read at 0x14126d94b
    pub attack_priority: u8,
    /// game: `mInvulnerabilityLevel`
    /// read at 0x14126da9b
    pub invulnerability_level: f32,
    /// game: `mButtonIconID`
    /// read at 0x14126dc0f
    pub button_icon_id: i16,
    /// game: `mButtonShortTooltipID`
    /// read at 0x14126dd4b
    pub button_short_tooltip_id: i32,
    /// game: `mButtonExtendedTooltipID`
    /// read at 0x14126de9b
    pub button_extended_tooltip_id: i32,
    /// game: `mButtonHotkeyAction`
    /// read at 0x14126dfe8
    pub button_hotkey_action: i16,
    /// game: `mMinConversionTimeAdj`
    /// read at 0x14126e168
    pub min_conversion_time_adj: f32,
    /// game: `mMaxConversionTimeAdj`
    /// read at 0x14126e2bb
    pub max_conversion_time_adj: f32,
    /// game: `mConversionChanceAdj`
    /// read at 0x14126e40b
    pub conversion_chance_adj: f32,
    /// game: `volley_fire_amount`
    /// read at 0x14126e57a
    pub volley_fire_amount: f32,
    /// game: `max_attacks_in_volley`
    /// read at 0x14126e61d
    pub max_attacks_in_volley: u8,
    /// game: `volley_x_spread`
    /// read at 0x14126e76d
    pub volley_xspread: f32,
    /// game: `volley_y_spread`
    /// read at 0x14126e8ac
    pub volley_yspread: f32,
    /// game: `volley_start_spread_adjustment`
    /// read at 0x14126e9eb
    pub volley_start_spread_adjustment: f32,
    /// game: `volley_missile_id`
    /// read at 0x14126eb7e
    pub volley_missile_id: i32,
    /// game: `tempSpriteId`
    /// read at 0x14126ecb1
    pub temp_sprite_id_6: i32,
    /// game: `special_attack_flag`
    /// read at 0x14126edfb
    pub special_attack_flag: u8,
    /// game: `orig_pierce_armor`
    /// read at 0x14126ef81
    pub orig_pierce_armor: i16,
}

impl Default for OwnTribeMasterCombatObject {
    fn default() -> Self {
        Self {
            own_rge_master_combat_object: Default::default(),
            build_inventory: vec![Default::default(); 3],
            num_train_locations: Default::default(),
            train_location: Default::default(),
            unknown_before_66: Default::default(),
            regeneration_rate: Default::default(),
            spacing_modifier: Default::default(),
            formation_category: Default::default(),
            hero_flag: Default::default(),
            temp_sprite_id: Default::default(),
            temp_sprite_id_2: Default::default(),
            temp_sprite_id_3: Default::default(),
            temp_sprite_id_4: Default::default(),
            temp_sprite_id_5: Default::default(),
            max_charge: Default::default(),
            recharge_rate: Default::default(),
            charge_event: Default::default(),
            charge_kind: Default::default(),
            charge_target: Default::default(),
            charge_projectile_unit: Default::default(),
            attack_priority: Default::default(),
            invulnerability_level: Default::default(),
            button_icon_id: Default::default(),
            button_short_tooltip_id: Default::default(),
            button_extended_tooltip_id: Default::default(),
            button_hotkey_action: Default::default(),
            min_conversion_time_adj: Default::default(),
            max_conversion_time_adj: Default::default(),
            conversion_chance_adj: Default::default(),
            volley_fire_amount: Default::default(),
            max_attacks_in_volley: Default::default(),
            volley_xspread: Default::default(),
            volley_yspread: Default::default(),
            volley_start_spread_adjustment: Default::default(),
            volley_missile_id: Default::default(),
            temp_sprite_id_6: Default::default(),
            special_attack_flag: Default::default(),
            orig_pierce_armor: Default::default(),
        }
    }
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct OwnTribeMasterBuildingObjectEntry1 {
    /// game: `linked_id[i]`
    /// read at 0x14124201c
    pub linked_id: i16,
    /// game: `linked_x[i]`
    /// read at 0x1412420b1
    pub linked_x: f32,
    /// game: `linked_y[i]`
    /// read at 0x141242146
    pub linked_y: f32,
}

/// Read by `FUN_141240660` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct OwnTribeMasterBuildingObject {
    /// read by 0x14126ae20
    #[br(args(ver))]
    pub own_tribe_master_combat_object: OwnTribeMasterCombatObject,
    /// game: `sprite_num`
    /// read at 0x141240930
    pub sprite_num: i16,
    /// game: `snow_sprite_num`
    /// read at 0x141240ae3
    pub snow_sprite_num: i16,
    /// game: `destructionSpriteNum`
    /// read at 0x141240c85
    pub destruction_sprite_num: i16,
    /// game: `destructionRubbleSpriteNum`
    /// read at 0x141240d7f
    pub destruction_rubble_sprite_num: i16,
    /// game: `researchingSpriteNum`
    /// read at 0x141240f33
    pub researching_sprite_num: i16,
    /// game: `researchCompletedSpriteNum`
    /// read at 0x1412410e0
    pub research_completed_sprite_num: i16,
    /// game: `building_connect_flag`
    /// read at 0x14124129e
    pub building_connect_flag: u8,
    /// game: `building_facet`
    /// read at 0x141241452
    pub building_facet: i16,
    /// game: `build_and_go_away`
    /// read at 0x141241600
    pub build_and_go_away: u8,
    /// game: `on_build_make_obj`
    /// read at 0x1412417b0
    pub on_build_make_obj: i16,
    /// game: `on_build_make_tile`
    /// read at 0x141241960
    pub on_build_make_tile: i16,
    /// game: `on_build_make_overlay`
    /// read at 0x141241b12
    pub on_build_make_overlay: i16,
    /// game: `on_build_make_tech`
    /// read at 0x141241cc0
    pub on_build_make_tech: i16,
    /// game: `can_burn`
    /// read at 0x141241e5f
    pub can_burn: u8,
    /// a loop of 3 reads; named by the words its entries' members share (`linked_id`, `linked_x`, `linked_y`)
    #[br(count = 4)]
    pub linked: Vec<OwnTribeMasterBuildingObjectEntry1>,
    /// game: `construction_id`
    /// read at 0x1412421f1
    pub construction_id: i16,
    /// game: `open_close_id`
    /// read at 0x1412423ad
    pub open_close_id: i16,
    /// game: `open_close_sound_num`
    /// read at 0x141242528
    pub open_close_sound_num: i16,
    /// game: `sound_num`
    /// read at 0x14124267a
    pub sound_num: i16,
    /// game: `open_close_sound_event.mEventId`
    /// read at 0x1412427db
    pub open_close_sound_event_event_id: u32,
    /// game: `construction_sound_event.mEventId`
    /// read at 0x14124294b
    pub construction_sound_event_event_id: u32,
    /// game: `garrison_units`
    /// read at 0x141242abb
    pub garrison_units: u8,
    /// game: `garrison_heal_rate`
    /// read at 0x141242c0b
    pub garrison_heal_rate: f32,
    /// game: `garrison_repair_rate`
    /// read at 0x141242d5b
    pub garrison_repair_rate: f32,
    /// game: `salvage_id`
    /// read at 0x141242eb0
    pub salvage_id: i16,
    /// game: `pillage_attr[i]`
    /// read at 0x141242ff0
    #[br(count = 6)]
    pub pillage_attr: Vec<u8>,
}

impl Default for OwnTribeMasterBuildingObject {
    fn default() -> Self {
        Self {
            own_tribe_master_combat_object: Default::default(),
            sprite_num: Default::default(),
            snow_sprite_num: Default::default(),
            destruction_sprite_num: Default::default(),
            destruction_rubble_sprite_num: Default::default(),
            researching_sprite_num: Default::default(),
            research_completed_sprite_num: Default::default(),
            building_connect_flag: Default::default(),
            building_facet: Default::default(),
            build_and_go_away: Default::default(),
            on_build_make_obj: Default::default(),
            on_build_make_tile: Default::default(),
            on_build_make_overlay: Default::default(),
            on_build_make_tech: Default::default(),
            can_burn: Default::default(),
            linked: vec![Default::default(); 4],
            construction_id: Default::default(),
            open_close_id: Default::default(),
            open_close_sound_num: Default::default(),
            sound_num: Default::default(),
            open_close_sound_event_event_id: Default::default(),
            construction_sound_event_event_id: Default::default(),
            garrison_units: Default::default(),
            garrison_heal_rate: Default::default(),
            garrison_repair_rate: Default::default(),
            salvage_id: Default::default(),
            pillage_attr: vec![Default::default(); 6],
        }
    }
}
