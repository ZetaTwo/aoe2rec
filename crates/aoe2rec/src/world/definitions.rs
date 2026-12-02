//! Unit definitions (master objects): static, animated, moving, action, combat, missile
//! and building, as in the data files.

use super::shapes::{LenString32, SigString};
use super::{SAVE_64, SAVE_66, SAVE_67, SAVE_68_9};
use binrw::binrw;
use serde::Serialize;

/// Read by `FUN_141120780` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct OverrideDescription {
    /// game: `stringId`
    /// read at 0x1411207f1
    pub string_id: i32,
    /// game: `string`
    /// helper 0x140932fa0
    pub string: LenString32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct RgeMasterStaticObjectEntry1 {
    /// game: `attribute_type_held[index]`
    /// read at 0x141133867
    pub attribute_kind_held: i16,
    /// game: `attribute_amount_held[index]`
    /// read at 0x1411338d2
    pub attribute_amount_held: f32,
    /// game: `attribute_flag[index]`
    /// read at 0x14113393c
    pub attribute_flag: u8,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct RgeMasterStaticObjectEntry2 {
    /// game: `&tempId`
    /// helper 0x140a90f60
    pub temp_id: i16,
    /// game: `&spriteInfo.damage_percent`
    /// helper 0x140c94e10
    pub sprite_info_damage_percent: u8,
    /// game: `&spriteInfo.flag`
    /// helper 0x140c94e10
    pub sprite_info_flag: u8,
}

/// Read by `FUN_1411319f0` (`MasterStaticObject.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeMasterStaticObject {
    /// game: `readTemp`
    /// read at 0x141131a5f
    pub read_temp: i16,
    /// game: `readTemp`
    /// read at 0x141131c51
    pub read_temp_2: i16,
    /// game: `readTemp`
    /// read at 0x141131e3a
    pub read_temp_3: i16,
    /// game: `readTemp`
    /// read at 0x141131ff9
    pub read_temp_4: i16,
    /// game: `readTemp`
    /// read at 0x14113217a
    pub read_temp_5: i16,
    /// Before 66, 4 bytes after read_temp_5 (80 3e 00 00 in the corpus).
    #[br(if(ver < SAVE_66))]
    #[serde(skip_serializing)]
    #[bw(assert(unknown_before_66.is_some() == (ver < SAVE_66)))]
    pub unknown_before_66: Option<[u8; 4]>,
    /// game: `available`
    /// read at 0x141132afc
    pub available: u8,
    /// game: `hide_in_scenario_editor`
    /// read at 0x141132c7c
    pub hide_in_scenario_editor: u8,
    /// game: `readTemp`
    /// read at 0x141132e36
    pub read_temp_6: i16,
    /// game: `los`
    /// read at 0x141133053
    pub los: f32,
    /// game: `obj_max`
    /// read at 0x14113316b
    pub obj_max: u8,
    /// game: `radius_x`
    /// read at 0x14113332c
    pub radius_x: f32,
    /// game: `radius_y`
    /// read at 0x141133473
    pub radius_y: f32,
    /// game: `attribute_max_amount`
    /// read at 0x1411335b3
    pub attribute_max_amount: i16,
    /// a loop of 3 reads; named by the words its entries' members share (`attribute_type_held`, `attribute_amount_held`, `attribute_flag`)
    pub attribute: [RgeMasterStaticObjectEntry1; 3],
    /// game: `disabled`
    /// read at 0x1411339be
    pub disabled: u8,
    /// game: `string_id`
    /// read at 0x141133af9
    pub string_id: u32,
    /// game: `string_id2`
    /// read at 0x141133c43
    pub string_id2: u32,
    /// game: `mTerrainRestrictionMaskId`
    /// read at 0x141133f84
    pub terrain_restriction_mask_id: i16,
    /// game: `death_spawn_obj_id`
    /// read at 0x1411340c3
    pub death_spawn_obj_id: i16,
    /// game: `button_pict`
    /// read at 0x141134216
    pub button_pict: i16,
    /// game: `area_effect_object_level`
    /// read at 0x141134337
    pub area_effect_object_level: u8,
    /// game: `fog_flag`
    /// read at 0x141134497
    pub fog_flag: u8,
    /// game: `occlusion_flag`
    /// read at 0x1411345b8
    pub occlusion_flag: u8,
    /// game: `object_flags`
    /// read at 0x141134706
    pub object_flags: u32,
    /// game: `mDeathSpawnObjId2`
    /// read at 0x141134833
    pub death_spawn_obj_id2: i16,
    /// game: `radius_z`
    /// read at 0x141134987
    pub radius_z: f32,
    /// game: `obstruction_type`
    /// read at 0x141134ae7
    pub obstruction_kind: u8,
    /// game: `obstruction_class`
    /// read at 0x141134c66
    pub obstruction_class: u8,
    /// game: `can_be_built_on`
    /// read at 0x141134d76
    pub can_be_built_on: u8,
    /// game: `idleSpriteId`
    /// read at 0x141134ec1
    pub idle_sprite_id: i16,
    /// game: `idle2SpriteId`
    /// read at 0x141135001
    pub idle2_sprite_id: i16,
    /// game: `deathSpriteId`
    /// read at 0x141135141
    pub death_sprite_id: i16,
    /// game: `undeadSpriteId`
    /// read at 0x141135281
    pub undead_sprite_id: i16,
    /// unnamed in the binary
    /// read by 0x141120780
    /// Not in 63.
    #[br(if(ver >= SAVE_64), args(ver))]
    #[bw(assert(override_description.is_some() == (ver >= SAVE_64)))]
    pub override_description: Option<OverrideDescription>,
    // Before 66 the name follows the override description: no sounds, levels or damage sprites.
    /// game: `&tempSoundNum`
    /// helper 0x140a90f60
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_sound_num.is_some() == (ver >= SAVE_66)))]
    pub temp_sound_num: Option<i16>,
    /// game: `&tempSoundNum`
    /// helper 0x140a90f60
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_sound_num_2.is_some() == (ver >= SAVE_66)))]
    pub temp_sound_num_2: Option<i16>,
    /// game: `&tempSoundNum`
    /// helper 0x140a90f60
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_sound_num_3.is_some() == (ver >= SAVE_66)))]
    pub temp_sound_num_3: Option<i16>,
    /// game: `&tempSoundNum`
    /// helper 0x140a90f60
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_sound_num_4.is_some() == (ver >= SAVE_66)))]
    pub temp_sound_num_4: Option<i16>,
    /// game: `&selected_sound_event.mEventId`
    /// helper 0x140b4b760
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(selected_sound_event_event_id.is_some() == (ver >= SAVE_66)))]
    pub selected_sound_event_event_id: Option<u32>,
    /// game: `&death_sound_event.mEventId`
    /// helper 0x140b4b760
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(death_sound_event_event_id.is_some() == (ver >= SAVE_66)))]
    pub death_sound_event_event_id: Option<u32>,
    /// game: `&created_sound_event.mEventId`
    /// helper 0x140b4b760
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(created_sound_event_event_id.is_some() == (ver >= SAVE_66)))]
    pub created_sound_event_event_id: Option<u32>,
    /// game: `&damage_sound_event.mEventId`
    /// helper 0x140b4b760
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(damage_sound_event_event_id.is_some() == (ver >= SAVE_66)))]
    pub damage_sound_event_event_id: Option<u32>,
    /// game: `&unit_level`
    /// helper 0x140c94e10
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(unit_level.is_some() == (ver >= SAVE_66)))]
    pub unit_level: Option<u8>,
    /// game: `&combat_level`
    /// helper 0x140c94e10
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(combat_level.is_some() == (ver >= SAVE_66)))]
    pub combat_level: Option<u8>,
    /// game: `&select_level`
    /// helper 0x140c94e10
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(select_level.is_some() == (ver >= SAVE_66)))]
    pub select_level: Option<u8>,
    /// game: `&map_draw_level`
    /// helper 0x140c94e10
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(map_draw_level.is_some() == (ver >= SAVE_66)))]
    pub map_draw_level: Option<u8>,
    /// game: `&mDamageSpriteEntryMod`
    /// helper 0x140c94e10
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(damage_sprite_entry_mod.is_some() == (ver >= SAVE_66)))]
    pub damage_sprite_entry_mod: Option<u8>,
    /// game: `&damageSpriteNum`
    /// helper 0x140c94e10
    #[br(temp, if(ver >= SAVE_66))]
    #[bw(try_calc = damage_sprite.as_ref().map(|v| u8::try_from(v.len())).transpose())]
    damage_sprite_num: Option<u8>,
    /// a loop of 3 reads; named after its count `damage_sprite_num`
    #[br(if(ver >= SAVE_66), count = damage_sprite_num.unwrap_or(0) as usize)]
    #[bw(assert(damage_sprite.is_some() == (ver >= SAVE_66)))]
    pub damage_sprite: Option<Vec<RgeMasterStaticObjectEntry2>>,
    /// game: `mName`
    /// helper 0x140932010
    pub name: SigString,
    /// From 68.9, 44 bytes after the name (16-bit -1s, zeros, f32 0.5s in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    #[serde(serialize_with = "super::shapes::serialize_option_array")]
    #[bw(assert(unknown_68_9.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9: Option<[u8; 44]>,
}

/// Read by `FUN_1410a9400` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeMasterAnimatedObject {
    /// read by 0x1411319f0
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_master_static_object: RgeMasterStaticObject,
    /// game: `mMaxSpeed`
    /// read at 0x1410a95f1
    pub max_speed: f32,
}

/// Read by `FUN_1410e5440` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeMasterMovingObject {
    /// read by 0x1410a9400
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_master_animated_object: RgeMasterAnimatedObject,
    /// game: `turn_speed`
    /// read at 0x1410e5741
    pub turn_speed: f32,
    /// game: `moveSpriteId`
    /// read at 0x1410e58f2
    pub move_sprite_id: i16,
    /// game: `runSpriteId`
    /// read at 0x1410e5a8b
    pub run_sprite_id: i16,
    /// game: `&obj_trail_id`
    /// read at 0x1410e5ccd
    /// Before 66 there are no trail fields.
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(obj_trail_id.is_some() == (ver >= SAVE_66)))]
    pub obj_trail_id: Option<u16>,
    /// game: `&obj_trail_options`
    /// read at 0x1410e5f26
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(obj_trail_options.is_some() == (ver >= SAVE_66)))]
    pub obj_trail_options: Option<u8>,
    /// From 67 a byte follows the trail options (zero in the corpus).
    #[br(if(ver >= SAVE_67))]
    #[bw(assert(unknown_67.is_some() == (ver >= SAVE_67)))]
    pub unknown_67: Option<u8>,
    /// game: `&obj_trail_spacing`
    /// read at 0x1410e6190
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(obj_trail_spacing.is_some() == (ver >= SAVE_66)))]
    pub obj_trail_spacing: Option<u32>,
    /// From 68.9, 5 bytes follow the trail spacing (a zero byte and f32 1.0 in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    #[bw(assert(unknown_68_9.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9: Option<[u8; 5]>,
}

/// Read by `FUN_141062470` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct Task {
    /// game: `id`
    /// read at 0x1410624e6
    pub id: i16,
    /// game: `is_default`
    /// read at 0x14106268d
    pub is_default: u8,
    /// game: `action_type`
    /// read at 0x141062821
    pub action_kind: i16,
    /// game: `object_group`
    /// read at 0x14106297f
    pub object_group: i16,
    /// game: `object_id`
    /// read at 0x141062b11
    pub object_id: i16,
    /// game: `terrain_id`
    /// read at 0x141062c9f
    pub terrain_id: i16,
    /// game: `attribute_type`
    /// read at 0x141062e3b
    pub attribute_kind: i16,
    /// game: `attribute_type2`
    /// read at 0x141062fb0
    pub attribute_kind2: i16,
    /// game: `attribute_type3`
    /// read at 0x141063160
    pub attribute_kind3: i16,
    /// game: `attribute_type4`
    /// read at 0x141063310
    pub attribute_kind4: i16,
    /// game: `work_val1`
    /// read at 0x1410634b1
    pub work_val1: f32,
    /// game: `work_val2`
    /// read at 0x141063662
    pub work_val2: f32,
    /// game: `work_range`
    /// read at 0x141063813
    pub work_range: f32,
    /// game: `search_flag`
    /// read at 0x1410639d0
    pub search_flag: u8,
    /// game: `search_wait_time`
    /// read at 0x141063b82
    pub search_wait_time: f32,
    /// game: `combat_level`
    /// read at 0x141063d33
    pub combat_level: u8,
    /// game: `combat_level_flag`
    /// read at 0x141063ecf
    pub combat_level_flag: u8,
    /// game: `work_flag`
    /// read at 0x141064080
    pub work_flag: i16,
    /// game: `work_flag2`
    /// read at 0x141064230
    pub work_flag2: i16,
    /// game: `owner_type`
    /// read at 0x1410643e0
    pub owner_kind: u8,
    /// game: `holding_attr`
    /// read at 0x14106458e
    pub holding_attr: u8,
    /// game: `state_building`
    /// read at 0x1410646d8
    pub state_building: u8,
    /// game: `short_val`
    /// read at 0x141064829
    pub short_val: i16,
    /// game: `short_val`
    /// read at 0x14106499a
    pub short_val_2: i16,
    /// game: `short_val`
    /// read at 0x141064b0b
    pub short_val_3: i16,
    /// game: `short_val`
    /// read at 0x141064c7b
    pub short_val_4: i16,
    /// game: `gather_sound_num`
    /// read at 0x141064de9
    pub gather_sound_num: i16,
    /// game: `desposit_sound_num`
    /// read at 0x141064f3b
    pub desposit_sound_num: i16,
    /// game: `gather_sound_event.mEventId`
    /// read at 0x141064ffb
    pub gather_sound_event_event_id: u32,
    /// game: `deposit_sound_event.mEventId`
    /// read at 0x1410650ab
    pub deposit_sound_event_event_id: u32,
    /// game: `enablementResourceID`
    /// read at 0x1410651d5
    /// Not before 66.
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(enablement_resource_id.is_some() == (ver >= SAVE_66)))]
    pub enablement_resource_id: Option<i16>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TaskListEntry1 {
    /// game: `task_type`
    /// read at 0x1411a9235
    pub task_kind: i16,
    /// unnamed in the binary
    /// read by 0x141062470
    #[br(args(ver))]
    #[bw(args(ver))]
    pub task: Task,
}

/// Read by `FUN_1411a8f80` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TaskList {
    /// game: `list_num`
    /// read at 0x1411a8ff7
    #[br(temp)]
    #[bw(try_calc = i16::try_from(list.len()))]
    list_num: i16,
    /// game: `list`
    /// a loop of 2 reads; named by the save's write in the same place (0x1411a9720)
    #[br(count = list_num.max(0) as usize, args { inner: (ver,) })]
    #[bw(args(ver))]
    pub list: Vec<TaskListEntry1>,
}

/// Read by `FUN_1410a3510` (`MasterActionObject.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeMasterActionObject {
    /// read by 0x1410e5440
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_master_moving_object: RgeMasterMovingObject,
    /// game: `&search_radius`
    /// helper 0x140a91160
    pub search_radius: f32,
    /// game: `&work_rate`
    /// helper 0x140a91160
    pub work_rate: f32,
    /// game: `&mHandicappedWorkRate`
    /// helper 0x140a91160
    pub handicapped_work_rate: f32,
    /// game: `&mObjectTaskFlags`
    /// helper 0x140c94e10
    /// Not in 63 (a byte is missing in the zero run work_rate..object_task_flags; placement assumed).
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(object_task_flags.is_some() == (ver >= SAVE_64)))]
    pub object_task_flags: Option<u8>,
    /// read by 0x1411a8f80; named by the save's write in the same place (0x1410a4e70)
    #[br(if((object_task_flags.unwrap_or(0) & 1) != 0), args(ver))]
    #[bw(assert(tasks.is_some() == (((*object_task_flags).unwrap_or(0) & 1) != 0)))]
    #[bw(args(ver))]
    pub tasks: Option<Box<TaskList>>,
    /// game: `&tempSoundNum`
    /// read at 0x1410a41e3
    /// Before 66 there are no sounds or run pattern.
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_sound_num.is_some() == (ver >= SAVE_66)))]
    pub temp_sound_num: Option<u16>,
    /// game: `&tempSoundNum`
    /// read at 0x1410a4470
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_sound_num_2.is_some() == (ver >= SAVE_66)))]
    pub temp_sound_num_2: Option<u16>,
    /// game: `&soundEvent->mEventId`
    /// read at 0x1410a4721
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(sound_event_event_id.is_some() == (ver >= SAVE_66)))]
    pub sound_event_event_id: Option<[u32; 2]>,
    /// game: `&run_pattern`
    /// helper 0x140c94e10
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(run_pattern.is_some() == (ver >= SAVE_66)))]
    pub run_pattern: Option<u8>,
    /// From 68.9 a byte follows the run pattern (0 in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    #[bw(assert(unknown_68_9.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9: Option<u8>,
}

impl Default for RgeMasterActionObject {
    fn default() -> Self {
        Self {
            rge_master_moving_object: Default::default(),
            search_radius: Default::default(),
            work_rate: Default::default(),
            handicapped_work_rate: Default::default(),
            object_task_flags: Default::default(),
            tasks: Default::default(),
            temp_sound_num: Default::default(),
            temp_sound_num_2: Default::default(),
            sound_event_event_id: Some(Default::default()),
            run_pattern: Default::default(),
            unknown_68_9: Default::default(),
        }
    }
}

/// Read by `FUN_1410c8520` (`MasterCombatObject.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeMasterCombatObject {
    /// read by 0x1410a3510
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_master_action_object: RgeMasterActionObject,
    /// game: `base_armor`
    /// read at 0x1410c88b1
    pub base_armor: i16,
    /// game: `weapon_num`
    /// read at 0x1410c8bdf
    #[br(temp)]
    #[bw(try_calc = i16::try_from(weapon.len()))]
    weapon_num: i16,
    /// game: `weapon`
    /// read at 0x1410c8da0; named by the save's write in the same place (0x1410cc180, write at 0x1410cc6a6)
    #[br(count = weapon_num.max(0) as usize)]
    pub weapon: Vec<u32>,
    /// game: `armor_num`
    /// read at 0x1410c8f74
    #[br(temp)]
    #[bw(try_calc = i16::try_from(armor.len()))]
    armor_num: i16,
    /// game: `armor`
    /// read at 0x1410c914c; named by the save's write in the same place (0x1410cc180, write at 0x1410cc9bc)
    #[br(count = armor_num.max(0) as usize)]
    pub armor: Vec<u32>,
    /// game: `speed_of_attack`
    /// read at 0x1410c9332
    pub speed_of_attack: f32,
    /// game: `weapon_range`
    /// read at 0x1410c94ec
    pub weapon_range: f32,
    /// game: `base_hit_chance`
    /// read at 0x1410c96a9
    pub base_hit_chance: i16,
    /// game: `missile_id`
    /// read at 0x1410c9849
    pub missile_id: i16,
    /// game: `defense_terrain_bonus`
    /// read at 0x1410c9a09
    pub defense_terrain_bonus: i16,
    /// game: `mBonusDamageResistance`
    /// read at 0x1410c9bdb
    pub bonus_damage_resistance: f32,
    /// game: `area_effect_range`
    /// read at 0x1410c9f0c
    pub area_effect_range: f32,
    /// game: `minimum_weapon_range`
    /// read at 0x1410ca0cb
    pub minimum_weapon_range: f32,
    /// game: `fire_missile_at_frame`
    /// read at 0x1410ca29c
    pub fire_missile_at_frame: i16,
    /// game: `area_effect_level`
    /// read at 0x1410ca45b
    pub area_effect_level: u8,
    /// game: `orig_armor`
    /// read at 0x1410ca62c
    pub orig_armor: i16,
    /// game: `orig_weapon`
    /// read at 0x1410ca7eb
    pub orig_weapon: i16,
    /// game: `orig_weapon_range`
    /// read at 0x1410ca93e
    pub orig_weapon_range: f32,
    /// game: `mCombatAbility`
    /// read at 0x1410caa9c
    pub combat_ability: u8,
    /// game: `missed_missile_spread`
    /// read at 0x1410cabeb
    pub missed_missile_spread: f32,
    /// game: `fightSpriteId`
    /// read at 0x1410cad4a
    pub fight_sprite_id: i16,
    /// game: `area_damage`
    /// read at 0x1410caf03
    pub area_damage: f32,
    /// game: `mDamageReflection`
    /// read at 0x1410cb05e
    pub damage_reflection: f32,
    /// game: `mFriendlyFireDamage`
    /// read at 0x1410cb1ab
    /// Not in 63 (8 bytes missing between damage_reflection and build_inventory; placement assumed).
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(friendly_fire_damage.is_some() == (ver >= SAVE_64)))]
    pub friendly_fire_damage: Option<f32>,
    /// game: `mInterruptFrame`
    /// read at 0x1410cb2e0
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(interrupt_frame.is_some() == (ver >= SAVE_64)))]
    pub interrupt_frame: Option<i16>,
    /// game: `mGarrisonFirepower`
    /// read at 0x1410cb41c
    pub garrison_firepower: f32,
    /// game: `temp_fight_sprite`
    /// read at 0x1410cb56e
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(temp_fight_sprite.is_some() == (ver >= SAVE_64)))]
    pub temp_fight_sprite: Option<i16>,
    /// game: `&weapon_offset_x`
    /// helper 0x140a91160
    /// Before 66 there are no weapon offsets.
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(weapon_offset_x.is_some() == (ver >= SAVE_66)))]
    pub weapon_offset_x: Option<f32>,
    /// game: `&weapon_offset_y`
    /// helper 0x140a91160
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(weapon_offset_y.is_some() == (ver >= SAVE_66)))]
    pub weapon_offset_y: Option<f32>,
    /// game: `&weapon_offset_z`
    /// helper 0x140a91160
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(weapon_offset_z.is_some() == (ver >= SAVE_66)))]
    pub weapon_offset_z: Option<f32>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TribeMasterCombatObjectEntry1 {
    /// game: `trainTime`
    /// read at 0x14126f93a
    pub train_time: i16,
    /// game: `trainLocationID`
    /// read at 0x14126f9c1
    pub train_location_id: i16,
    /// game: `buttonLocationID`
    /// read at 0x14126fa42
    pub button_location_id: u8,
    /// game: `hotkeyID`
    /// read at 0x14126fac5
    pub hotkey_id: i32,
}

/// Read by `FUN_14126f2a0` (`TribeMasterCombatObject.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TribeMasterCombatObject {
    /// read by 0x1410c8520
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_master_combat_object: RgeMasterCombatObject,
    /// game: `(build_inventory[index])`
    /// read at 0x14126f6d5
    pub build_inventory: [[u8; 6]; 3],
    /// game: `num_train_locations`
    /// read at 0x14126f78c
    /// Before 66 there is no train location list (see the unknown_before_66 fields).
    #[br(temp, if(ver >= SAVE_66))]
    #[bw(try_calc = train_location.as_ref().map(|v| i16::try_from(v.len())).transpose())]
    num_train_locations: Option<i16>,
    /// game: `trainLocation`
    /// a loop of 4 reads; named by the save's write in the same place (0x141273dc0)
    #[br(if(ver >= SAVE_66), count = num_train_locations.unwrap_or(0).max(0) as usize)]
    #[bw(assert(train_location.is_some() == (ver >= SAVE_66)))]
    pub train_location: Option<Vec<TribeMasterCombatObjectEntry1>>,
    /// Before 66, 2 bytes before volley_fire_amount (zero in the corpus).
    #[br(if(ver < SAVE_66))]
    #[serde(skip_serializing)]
    #[bw(assert(unknown_before_66.is_some() == (ver < SAVE_66)))]
    pub unknown_before_66: Option<[u8; 2]>,
    /// game: `volley_fire_amount`
    /// read at 0x14127003f
    pub volley_fire_amount: f32,
    /// game: `max_attacks_in_volley`
    /// read at 0x14127014b
    pub max_attacks_in_volley: u8,
    /// game: `hero_flag`
    /// read at 0x141270306
    pub hero_flag: u8,
    /// Before 66, 3 bytes after hero_flag (ff ff 00 in the corpus).
    #[br(if(ver < SAVE_66))]
    #[serde(skip_serializing)]
    #[bw(assert(unknown_before_66_2.is_some() == (ver < SAVE_66)))]
    pub unknown_before_66_2: Option<[u8; 3]>,
    /// game: `orig_pierce_armor`
    /// read at 0x141270fa5
    pub orig_pierce_armor: i16,
    /// game: `regeneration_rate`
    /// read at 0x14127110c
    pub regeneration_rate: f32,
    /// game: `mMaxCharge`
    /// read at 0x14127126c
    pub max_charge: f32,
    /// game: `mRechargeRate`
    /// read at 0x1412713bd
    pub recharge_rate: f32,
    /// game: `mChargeEvent`
    /// read at 0x141271508
    pub charge_event: i16,
    /// game: `mChargeType`
    /// read at 0x14127165a
    pub charge_kind: i16,
    /// game: `mChargeTarget`
    /// read at 0x1412717bb
    pub charge_target: i16,
    /// game: `mChargeProjectileUnit`
    /// read at 0x14127190f
    pub charge_projectile_unit: i32,
    /// game: `mAttackPriority`
    /// read at 0x141271a5d
    pub attack_priority: u8,
    /// game: `mInvulnerabilityLevel`
    /// read at 0x141271bad
    pub invulnerability_level: f32,
    /// game: `mButtonIconID`
    /// read at 0x141271d09
    pub button_icon_id: i16,
    /// game: `mButtonShortTooltipID`
    /// read at 0x141271e4e
    pub button_short_tooltip_id: i32,
    /// game: `mButtonExtendedTooltipID`
    /// read at 0x141271f9d
    pub button_extended_tooltip_id: i32,
    /// game: `mButtonHotkeyAction`
    /// read at 0x1412720e8
    pub button_hotkey_action: i16,
    /// game: `mMinConversionTimeAdj`
    /// read at 0x14127224c
    pub min_conversion_time_adj: f32,
    /// game: `mMaxConversionTimeAdj`
    /// read at 0x14127239d
    pub max_conversion_time_adj: f32,
    /// game: `mConversionChanceAdj`
    /// read at 0x1412724eb
    pub conversion_chance_adj: f32,
    /// game: `volley_missile_id`
    /// read at 0x14127264e
    pub volley_missile_id: i32,
    /// game: `tempFormationCategory`
    /// read at 0x1412727b5
    pub temp_formation_category: u8,
    /// game: `specialSpriteId`
    /// read at 0x141272913
    pub special_sprite_id: i16,
    /// game: `&special_attack_flag`
    /// read at 0x141272aaf
    /// Before 66 the definition ends after special_sprite_id.
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(special_attack_flag.is_some() == (ver >= SAVE_66)))]
    pub special_attack_flag: Option<u8>,
    /// game: `&tempId`
    /// helper 0x140a90f60
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id.is_some() == (ver >= SAVE_66)))]
    pub temp_id: Option<i16>,
    /// game: `&tempId`
    /// helper 0x140a90f60
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id_2.is_some() == (ver >= SAVE_66)))]
    pub temp_id_2: Option<i16>,
    /// game: `&tempId`
    /// helper 0x140a90f60
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id_3.is_some() == (ver >= SAVE_66)))]
    pub temp_id_3: Option<i16>,
    /// game: `&volley_x_spread`
    /// helper 0x140a91160
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(volley_xspread.is_some() == (ver >= SAVE_66)))]
    pub volley_xspread: Option<f32>,
    /// game: `&volley_y_spread`
    /// helper 0x140a91160
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(volley_yspread.is_some() == (ver >= SAVE_66)))]
    pub volley_yspread: Option<f32>,
    /// game: `&volley_start_spread_adjustment`
    /// helper 0x140a91160
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(volley_start_spread_adjustment.is_some() == (ver >= SAVE_66)))]
    pub volley_start_spread_adjustment: Option<f32>,
    /// game: `&mTrainLocationEntryMod`
    /// helper 0x140a90f60
    #[br(if(ver >= 0x426666))]
    #[bw(assert(train_location_entry_mod.is_some() == (ver >= 0x426666)))]
    pub train_location_entry_mod: Option<i16>,
    /// From 68.9, 19 bytes at the end (zeros and -1s in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    #[bw(assert(unknown_68_9.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9: Option<[u8; 19]>,
}

impl Default for TribeMasterCombatObject {
    fn default() -> Self {
        Self {
            rge_master_combat_object: Default::default(),
            build_inventory: Default::default(),
            train_location: Default::default(),
            unknown_before_66: Default::default(),
            volley_fire_amount: Default::default(),
            max_attacks_in_volley: Default::default(),
            hero_flag: Default::default(),
            unknown_before_66_2: Default::default(),
            orig_pierce_armor: Default::default(),
            regeneration_rate: Default::default(),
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
            volley_missile_id: Default::default(),
            temp_formation_category: Default::default(),
            special_sprite_id: Default::default(),
            special_attack_flag: Default::default(),
            temp_id: Default::default(),
            temp_id_2: Default::default(),
            temp_id_3: Default::default(),
            volley_xspread: Default::default(),
            volley_yspread: Default::default(),
            volley_start_spread_adjustment: Default::default(),
            train_location_entry_mod: Some(Default::default()),
            unknown_68_9: Default::default(),
        }
    }
}

/// Read by `FUN_1410d7320` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct RgeMasterMissileObject {
    /// read by 0x1410c8520
    #[br(args(ver))]
    #[bw(args(ver))]
    pub rge_master_combat_object: RgeMasterCombatObject,
    /// game: `targetting_type`
    /// read at 0x1410d75d1
    pub targetting_kind: u8,
    /// game: `missile_hit_info`
    /// read at 0x1410d7776
    pub missile_hit_info: u8,
    /// game: `missile_die_info`
    /// read at 0x1410d7905
    pub missile_die_info: u8,
    /// game: `ballistics_ratio`
    /// read at 0x1410d7a95
    pub ballistics_ratio: f32,
}

/// Read by `FUN_141665db0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, master_kind: u8))]
#[bw(import(ver: u32, master_kind: u8))]
pub struct RgeMaster {
    /// read by 0x1410ee760
    #[br(if((10..61).contains(&master_kind) && master_kind == 10), args(ver))]
    #[bw(assert(rge_master_static_object.is_some() == ((10..61).contains(&master_kind) && master_kind == 10)))]
    #[bw(args(ver))]
    pub rge_master_static_object: Option<Box<RgeMasterStaticObject>>,
    /// read by 0x1410a6b70
    #[br(if((10..61).contains(&master_kind) && master_kind == 20), args(ver))]
    #[bw(assert(rge_master_animated_object.is_some() == ((10..61).contains(&master_kind) && master_kind == 20)))]
    #[bw(args(ver))]
    pub rge_master_animated_object: Option<Box<RgeMasterAnimatedObject>>,
    /// read by 0x1410cf320
    #[br(if((10..61).contains(&master_kind) && master_kind == 25), args(ver))]
    #[bw(assert(rge_master_doppleganger_object.is_some() == ((10..61).contains(&master_kind) && master_kind == 25)))]
    #[bw(args(ver))]
    pub rge_master_doppleganger_object: Option<Box<RgeMasterAnimatedObject>>,
    /// read by 0x1410d9790
    #[br(if((10..61).contains(&master_kind) && master_kind == 30), args(ver))]
    #[bw(assert(rge_master_moving_object.is_some() == ((10..61).contains(&master_kind) && master_kind == 30)))]
    #[bw(args(ver))]
    pub rge_master_moving_object: Option<Box<RgeMasterMovingObject>>,
    /// read by 0x141094d30
    #[br(if((10..61).contains(&master_kind) && master_kind == 40), args(ver))]
    #[bw(assert(rge_master_action_object.is_some() == ((10..61).contains(&master_kind) && master_kind == 40)))]
    #[bw(args(ver))]
    pub rge_master_action_object: Option<Box<RgeMasterActionObject>>,
    /// read by 0x1410ab7c0
    #[br(if((10..61).contains(&master_kind) && master_kind == 50), args(ver))]
    #[bw(assert(rge_master_combat_object.is_some() == ((10..61).contains(&master_kind) && master_kind == 50)))]
    #[bw(args(ver))]
    pub rge_master_combat_object: Option<Box<RgeMasterCombatObject>>,
    /// read by 0x1410d11e0
    #[br(if((10..61).contains(&master_kind) && master_kind == 60), args(ver))]
    #[bw(assert(rge_master_missile_object.is_some() == ((10..61).contains(&master_kind) && master_kind == 60)))]
    #[bw(args(ver))]
    pub rge_master_missile_object: Option<Box<RgeMasterMissileObject>>,
}

/// Read by `FUN_1412439d0` (`TribeMasterBuildingObject.cpp`) of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TribeMasterBuildingObject {
    /// read by 0x14126f2a0
    #[br(args(ver))]
    #[bw(args(ver))]
    pub tribe_master_combat_object: TribeMasterCombatObject,
    /// game: `building_facet`
    /// read at 0x141243f5e
    pub building_facet: u16,
    /// game: `garrison_heal_rate`
    /// read at 0x14124412a
    pub garrison_heal_rate: f32,
    /// game: `garrison_repair_rate`
    /// read at 0x1412442e9
    pub garrison_repair_rate: f32,
    /// game: `garrison_units`
    /// read at 0x1412444ba
    pub garrison_units: u8,
    /// game: `on_build_make_tile`
    /// read at 0x14124468a
    pub on_build_make_tile: i16,
    /// game: `&tempId`
    /// read at 0x141244869
    /// Before 66 the definition ends after on_build_make_tile.
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id.is_some() == (ver >= SAVE_66)))]
    pub temp_id: Option<u16>,
    /// game: `&tempId`
    /// read at 0x141244b06
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id_2.is_some() == (ver >= SAVE_66)))]
    pub temp_id_2: Option<u16>,
    /// game: `&tempId`
    /// read at 0x141244d92
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id_3.is_some() == (ver >= SAVE_66)))]
    pub temp_id_3: Option<u16>,
    /// game: `&tempId`
    /// read at 0x141245022
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id_4.is_some() == (ver >= SAVE_66)))]
    pub temp_id_4: Option<u16>,
    /// game: `&tempId`
    /// read at 0x1412452b2
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id_5.is_some() == (ver >= SAVE_66)))]
    pub temp_id_5: Option<u16>,
    /// game: `&tempId`
    /// read at 0x141245542
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id_6.is_some() == (ver >= SAVE_66)))]
    pub temp_id_6: Option<u16>,
    /// game: `&tempId`
    /// read at 0x1412457de
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id_7.is_some() == (ver >= SAVE_66)))]
    pub temp_id_7: Option<u16>,
    /// game: `&tempId`
    /// read at 0x141245a8f
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(temp_id_8.is_some() == (ver >= SAVE_66)))]
    pub temp_id_8: Option<u16>,
    /// game: `&construction_sound_event.mEventId`
    /// helper 0x140b4b760
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(construction_sound_event_event_id.is_some() == (ver >= SAVE_66)))]
    pub construction_sound_event_event_id: Option<u32>,
    /// game: `&open_close_sound_event.mEventId`
    /// helper 0x140b4b760
    #[br(if(ver >= SAVE_66))]
    #[bw(assert(open_close_sound_event_event_id.is_some() == (ver >= SAVE_66)))]
    pub open_close_sound_event_event_id: Option<u32>,
    /// From 68.9, 52 bytes at the end (in the corpus: 00 84 00, sixteen 0xff, zeros, 01).
    #[br(if(ver >= SAVE_68_9))]
    #[serde(serialize_with = "super::shapes::serialize_option_array")]
    #[bw(assert(unknown_68_9.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9: Option<[u8; 52]>,
}

/// Read by `FUN_14162bef0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, master_kind: u8))]
#[bw(import(ver: u32, master_kind: u8))]
pub struct Master {
    /// read by 0x141277b70
    #[br(if(master_kind == 15), args(ver))]
    #[bw(assert(tribe_master_tree_object.is_some() == (master_kind == 15)))]
    #[bw(args(ver))]
    pub tribe_master_tree_object: Option<Box<RgeMasterStaticObject>>,
    /// read by 0x14124b140
    #[br(if(!(master_kind == 15) && master_kind == 70), args(ver))]
    #[bw(assert(tribe_master_combat_object.is_some() == (!(master_kind == 15) && master_kind == 70)))]
    #[bw(args(ver))]
    pub tribe_master_combat_object: Option<Box<TribeMasterCombatObject>>,
    /// unnamed in the binary
    /// read by 0x141665db0
    #[br(if(!(master_kind == 15) && !(master_kind == 70) && master_kind != 80), args(ver, master_kind))]
    #[bw(assert(rge_master.is_some() == (!(master_kind == 15) && !(master_kind == 70) && master_kind != 80)))]
    #[bw(args(ver, master_kind))]
    pub rge_master: Option<Box<RgeMaster>>,
    /// read by 0x141229be0
    #[br(if(!(master_kind == 15) && !(master_kind == 70) && !(master_kind != 80)), args(ver))]
    #[bw(assert(tribe_master_building_object.is_some() == (!(master_kind == 15) && !(master_kind == 70) && !(master_kind != 80))))]
    #[bw(args(ver))]
    pub tribe_master_building_object: Option<Box<TribeMasterBuildingObject>>,
}
