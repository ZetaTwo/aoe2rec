//! The trigger system: triggers, conditions and effects.

use super::shapes::LenString32;
use super::{SAVE_64, SAVE_66};
use binrw::binrw;
use serde::Serialize;

/// Read by `FUN_141570220` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, trigger_version: f64))]
pub struct TriggerEffect {
    /// the save's `Write(&effect, sizeof(TriggerEffectType))`
    pub effect: i32,
    /// the save's `Write(&temp_num, sizeof(int32_t))`
    #[br(temp)]
    #[bw(try_calc = i32::try_from(values.len()))]
    temp_num: i32,
    /// the save's `Write(values, sizeof(TriggerEffectFieldType) * EffectInfoNum)`
    #[br(count = temp_num.max(0) as usize)]
    pub values: Vec<i32>,
    /// the save's `Write(&len, sizeof(int32_t))`
    #[br(temp)]
    #[bw(try_calc = i32::try_from(chat_text.len()))]
    len: i32,
    /// the save's `Write(chat_text, len)`
    #[br(count = len.max(0) as usize)]
    pub chat_text: Vec<u8>,
    /// the save's `Write(&len, sizeof(int32_t))`
    #[br(temp)]
    #[bw(try_calc = i32::try_from(audio_file.len()))]
    len_2: i32,
    /// the save's `Write(audio_file, len)`
    #[br(count = len_2.max(0) as usize)]
    pub audio_file: Vec<u8>,
    /// the save's `Write(objects, values[FieldSetObjects] * sizeof(int32_t))`
    #[br(if(values.get(4).copied().unwrap_or(-1) > 0), count = values.get(4).map_or(0, |&count| count.max(0) as usize) as usize)]
    #[bw(assert(objects.as_ref().is_none_or(|v| v.len() == (*values).get(4).map_or(0, |&count| count.max(0) as usize) as usize)))]
    #[bw(assert(objects.is_some() == ((*values).get(4).copied().unwrap_or(-1) > 0)))]
    pub objects: Option<Vec<i32>>,
    /// the save's `Write(&option1TextLength, sizeof(int32_t))`
    #[br(temp)]
    #[bw(try_calc = i32::try_from(decision_option1_text.len()))]
    option1_text_length: i32,
    /// the save's `Write(m_decisionOption1Text.c_str(), …)`
    #[br(count = option1_text_length.max(0) as usize)]
    pub decision_option1_text: Vec<u8>,
    /// the save's `Write(&option2TextLength, sizeof(int32_t))`
    #[br(temp)]
    #[bw(try_calc = i32::try_from(decision_option2_text.len()))]
    option2_text_length: i32,
    /// the save's `Write(m_decisionOption2Text.c_str(), …)`
    #[br(count = option2_text_length.max(0) as usize)]
    pub decision_option2_text: Vec<u8>,
}

/// Read by `FUN_14156d0b0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, trigger_version: f64))]
pub struct TribeTriggerCondition {
    /// game: `condition`
    /// read at 0x14156d163; named by the save's write in the same place (0x141586e20, write at 0x141586e85)
    pub condition: u32,
    /// game: `tempNum`
    /// read at 0x14156d87f; named by the save's write in the same place (0x141586e20, write at 0x141587040)
    #[br(temp)]
    #[bw(try_calc = i32::try_from(temp.len()))]
    temp_num: i32,
    /// read at 0x14156d918; named after its count `temp_num`
    #[br(count = temp_num.max(0) as usize)]
    pub temp: Vec<u32>,
    /// game: `len`
    /// read at 0x14156d9f9; named by the save's write in the same place (0x141586e20, write at 0x141587616)
    #[br(temp)]
    #[bw(try_calc = i32::try_from(script_text.len()))]
    len: i32,
    /// game: `mScriptText`
    /// read at 0x14156daba; named by the save's write in the same place (0x141586e20, write at 0x1415877ac)
    #[br(count = len.max(0) as usize)]
    pub script_text: Vec<u8>,
}

/// Read by `FUN_14156bd00` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, trigger_version: f64))]
#[bw(import(ver: u32))]
pub struct TribeTrigger {
    /// game: `state`
    /// read at 0x14156bdff; named by the save's write in the same place (0x141584a50, write at 0x141584ab4)
    pub state: u32,
    /// game: `loopable`
    /// read at 0x14156be96; named by the save's write of this member at 0x141584c4f
    pub loopable: u8,
    /// game: `mExecuteOnLoad`
    /// read at 0x14156bf43; named by the save's write of this member at 0x141584de2
    pub execute_on_load: u8,
    /// game: `description_string_id`
    /// read at 0x14156bfae; named by the save's write of this member at 0x141584f6f
    pub description_string_id: i32,
    /// game: `description_display_during_game`
    /// read at 0x14156c019; named by the save's write of this member at 0x141585053
    pub description_display_during_game: u8,
    /// game: `description_display_order`
    /// read at 0x14156c08a; named by the save's write of this member at 0x1415851ff
    pub description_display_order: i32,
    /// game: `make_header`
    /// read at 0x14156c113; named by the save's write of this member at 0x14158539a
    pub make_header: u8,
    /// game: `short_description_string_id`
    /// read at 0x14156c1a4; named by the save's write of this member at 0x141585549
    pub short_description_string_id: i32,
    /// game: `short_description_display_on_screen`
    /// read at 0x14156c21b; named by the save's write of this member at 0x141585716
    pub short_description_display_on_screen: u8,
    /// game: `short_description_state`
    /// read at 0x14156c292; named by the save's write of this member at 0x1415858f3
    pub short_description_state: u8,
    /// game: `timer`
    /// read at 0x14156c318; named by the save's write of this member at 0x141585ab0
    pub timer: i32,
    /// game: `mute_objectives`
    /// read at 0x14156c3a1; named by the save's write of this member at 0x141585c63
    /// Not in 63 (three 63.0 recs with triggers). 64 is assumed to have it: no 64 rec in
    /// the corpus has triggers.
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(mute_objectives.is_some() == (ver >= SAVE_64)))]
    pub mute_objectives: Option<u8>,
    /// game: `mDescription`
    /// helper 0x140932fa0; named by the save's write in the same place (0x141584a50, write at 0x141585e07)
    pub description: LenString32,
    /// game: `mName`
    /// helper 0x140932fa0; named by the save's write in the same place (0x141584a50, write at 0x141585fb7)
    pub name: LenString32,
    /// game: `mShortDescription`
    /// helper 0x140932fa0; named by the save's write in the same place (0x141584a50, write at 0x14158616c)
    pub short_description: LenString32,
    /// the save's `Write(&effect_num, sizeof(int32_t))`
    pub effect_num: i32,
    /// read by 0x141570220; named by the save's write in the same place (0x141584a50)
    #[br(count = effect_num.max(0) as usize, args { inner: (ver, trigger_version,) })]
    #[bw(assert(effect_list.len() == (*effect_num).max(0) as usize))]
    pub effect_list: Vec<TriggerEffect>,
    /// the save's `Write(&effect_order[i], …)`
    #[br(count = effect_num.max(0) as usize)]
    #[bw(assert(effect_order.len() == (*effect_num).max(0) as usize))]
    pub effect_order: Vec<i32>,
    /// the save's `Write(&condition_num, …)`
    pub condition_num: i32,
    /// read by 0x14156d0b0; named by the save's write in the same place (0x141584a50)
    #[br(if(!(condition_num < 1) && condition_num > 0), count = condition_num.max(0) as usize, args { inner: (ver, trigger_version,) })]
    #[bw(assert(condition_list.as_ref().is_none_or(|v| v.len() == (*condition_num).max(0) as usize)))]
    #[bw(assert(condition_list.is_some() == (!((*condition_num) < 1) && (*condition_num) > 0)))]
    pub condition_list: Option<Vec<TribeTriggerCondition>>,
    /// the save's `Write(&condition_order[i], …)`
    #[br(count = condition_num.max(0) as usize)]
    #[bw(assert(condition_order.len() == (*condition_num).max(0) as usize))]
    pub condition_order: Vec<i32>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TriggerSystemEntry1 {
    /// a variable's index (`i`): its name `mVariableNames[i]` follows
    pub index: u32,
    /// game: `size`
    /// read at 0x14156e763; named by the save's write in the same place (0x141587990, write at 0x1415888cf)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(variable_names.len()))]
    size: u32,
    /// game: `mVariableNames[i]`
    /// read at 0x14156e847; named by the save's write in the same place (0x141587990, write at 0x141588966)
    #[br(count = size as usize)]
    pub variable_names: Vec<u8>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TriggerSystemEntry2 {
    /// game: `goal.m_stringId`
    /// read at 0x14156ef40; named by the save's write in the same place (0x141587990, write at 0x14158949b)
    pub goal_string_id: u32,
    /// game: `goal.m_goalStatus`
    /// read at 0x14156efe3; named by the save's write in the same place (0x141587990, write at 0x141589526)
    pub goal_goal_status: u8,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TriggerSystemEntry3 {
    /// game: `decisionId`
    /// read at 0x14156f1ab; named by the save's write in the same place (0x141587990, write at 0x141589a00)
    pub decision_id: u32,
    /// game: `decisionState`
    /// read at 0x14156f24e; named by the save's write in the same place (0x141587990, write at 0x141589a5f)
    pub decision_state: u8,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TriggerSystemEntry4 {
    /// game: `attackedData.mAttackedObjectID`
    /// read at 0x14156f5fc; named by the save's write in the same place (0x141587990, write at 0x141589fbc)
    pub attacked_data_attacked_object_id: u32,
    /// game: `attackedData.mAttackerObjectGroup`
    /// read at 0x14156f6bb; named by the save's write in the same place (0x141587990, write at 0x14158a019)
    pub attacked_data_attacker_object_group: u32,
    /// game: `attackedData.mAttackerObjectType`
    /// read at 0x14156f77a; named by the save's write in the same place (0x141587990, write at 0x14158a075)
    pub attacked_data_attacker_object_kind: u32,
    /// game: `attackedData.mAttackerUnitLevel`
    /// read at 0x14156f802; named by the save's write in the same place (0x141587990, write at 0x14158a0d2)
    pub attacked_data_attacker_unit_level: u32,
    /// game: `attackedData.mAttackingPlayerID`
    /// read at 0x14156f88a; named by the save's write in the same place (0x141587990, write at 0x14158a12f)
    pub attacked_data_attacking_player_id: u32,
    /// game: `attackedData.mAttackedTime`
    /// read at 0x14156f912; named by the save's write in the same place (0x141587990, write at 0x14158a18c)
    pub attacked_data_attacked_time: u32,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct TriggerSystemEntry5 {
    /// game: `unitID`
    /// read at 0x14156f45e; named by the save's write in the same place (0x141587990, write at 0x141589eec)
    pub unit_id: u32,
    /// game: `numAttackers`
    /// read at 0x14156f51d; named by the save's write in the same place (0x141587990, write at 0x141589f4c)
    #[br(temp)]
    #[bw(try_calc = u64::try_from(attacked_data.len()))]
    num_attackers: u64,
    /// game: `attackedData`
    /// a loop of 6 reads; named by the save's write in the same place (0x141587990)
    #[br(count = num_attackers as usize)]
    pub attacked_data: Vec<TriggerSystemEntry4>,
}

/// Read by `FUN_14156dbc0` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct TriggerSystem {
    /// the trigger system's version, a double the load gates on (1.4 … 4.5), kept in DAT_143cd8990
    pub trigger_version: f64,
    /// HD TRIBE_Trigger_System::objectives_updated, the uchar after the world pointer.
    /// In 63 (three 63.0 recs with triggers: the trigger count follows it) and from 66;
    /// assumed absent in 64 (trigger version 4.1), where no rec in the corpus has triggers
    /// and a missing byte here and a present `is_legacy_execution_order` read the same.
    #[br(if(!(SAVE_64..SAVE_66).contains(&ver)))]
    #[bw(assert(objectives_updated.is_some() == (!(SAVE_64..SAVE_66).contains(&ver))))]
    pub objectives_updated: Option<u8>,
    /// game: `trigger_num`
    /// read at 0x14156dea5; named by the save's write in the same place (0x141587990, write at 0x141587d48)
    pub trigger_num: i32,
    /// read by 0x14156bd00; named by the save's write in the same place (0x141587990)
    #[br(if(!(trigger_num < 1) && trigger_num > 0), count = trigger_num.max(0) as usize, args { inner: (ver, trigger_version,) })]
    #[bw(assert(trigger_list.as_ref().is_none_or(|v| v.len() == (*trigger_num).max(0) as usize)))]
    #[bw(assert(trigger_list.is_some() == (!((*trigger_num) < 1) && (*trigger_num) > 0)))]
    #[bw(args(ver))]
    pub trigger_list: Option<Vec<TribeTrigger>>,
    /// game: `trigger_order[i]`
    /// read at 0x14156e1c6; named by the save's write in the same place (0x141587990, write at 0x141587f83)
    #[br(if(!(trigger_num < 1) && trigger_num > 0), count = trigger_num.max(0) as usize)]
    #[bw(assert(trigger_order.as_ref().is_none_or(|v| v.len() == (*trigger_num).max(0) as usize)))]
    #[bw(assert(trigger_order.is_some() == (!((*trigger_num) < 1) && (*trigger_num) > 0)))]
    pub trigger_order: Option<Vec<u32>>,
    /// game: `variables[i]`
    /// read at 0x14156e2e8; named by the save's write in the same place (0x141587990, write at 0x14158802c)
    #[br(count = 256)]
    #[bw(assert(variables.len() == 256))]
    pub variables: Vec<u32>,
    /// game: `size`
    /// read at 0x14156e3c5; named by the save's write in the same place (0x141587990, write at 0x1415880e3)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(enabled_techs.len()))]
    size: u32,
    /// game: `mEnabledTechs[i]`
    /// read at 0x14156e503; named by the save's write in the same place (0x141587990, write at 0x14158843b)
    #[br(count = size as usize)]
    pub enabled_techs: Vec<u32>,
    /// game: `size`
    /// read at 0x14156e5f8; named by the save's write in the same place (0x141587990, write at 0x141588517)
    #[br(temp)]
    #[bw(try_calc = u32::try_from(variable_names.len()))]
    size_2: u32,
    /// a loop of 3 reads; named after the member its entries index (`mVariableNames`)
    #[br(count = size_2 as usize)]
    pub variable_names: Vec<TriggerSystemEntry1>,
    /// game: `mCurrentTriggerId`
    /// read at 0x14156e945; named by the save's write in the same place (0x141587990, write at 0x141588a0a)
    pub current_trigger_id: u32,
    /// game: `mLastTradeObjectArraySize`
    /// read at 0x14156ed25; named by the save's write in the same place (0x141587990, write at 0x141588f51)
    pub last_trade_object_array_size: u32,
    /// game: `mFoundTradeObject`
    /// read at 0x14156edc7; named by the save's write in the same place (0x141587990, write at 0x141589104)
    pub found_trade_object: u8,
    /// game: `totalGoalCount`
    /// read at 0x14156ee81; named by the save's write in the same place (0x141587990, write at 0x1415892c8)
    #[br(temp)]
    #[bw(try_calc = u64::try_from(goal.len()))]
    total_goal_count: u64,
    /// game: `goal`
    /// a loop of 2 reads; named by the save's write in the same place (0x141587990)
    #[br(count = total_goal_count as usize)]
    pub goal: Vec<TriggerSystemEntry2>,
    /// game: `decisionsCount`
    /// read at 0x14156f0e8; named by the save's write in the same place (0x141587990, write at 0x1415895ce)
    /// Not in 63 (trigger version 3.9).
    #[br(temp, if(ver >= SAVE_64))]
    #[bw(try_calc = decisions.as_ref().map(|v| u64::try_from(v.len())).transpose())]
    decisions_count: Option<u64>,
    /// a loop of 2 reads; named after its count `decisions_count`
    #[br(if(ver >= SAVE_64), count = decisions_count.unwrap_or(0) as usize)]
    #[bw(assert(decisions.is_some() == (ver >= SAVE_64)))]
    pub decisions: Option<Vec<TriggerSystemEntry3>>,
    /// game: `attackedObjectSize`
    /// read at 0x14156f34d; named by the save's write in the same place (0x141587990, write at 0x141589adb)
    /// Not in 63 (trigger version 3.9).
    #[br(temp, if(ver >= SAVE_64))]
    #[bw(try_calc = attacked_object.as_ref().map(|v| u64::try_from(v.len())).transpose())]
    attacked_object_size: Option<u64>,
    /// a loop of 3 reads; named after its count `attacked_object_size`
    #[br(if(ver >= SAVE_64), count = attacked_object_size.unwrap_or(0) as usize)]
    #[bw(assert(attacked_object.is_some() == (ver >= SAVE_64)))]
    pub attacked_object: Option<Vec<TriggerSystemEntry5>>,
    /// game: `m_isLegacyExecutionOrder`
    /// read at 0x14156fa3b; named by the save's write in the same place (0x141587990, write at 0x14158a237)
    /// Not in 63 (it would make up for `objectives_updated` in 63 recs without triggers).
    #[br(if(ver >= SAVE_64))]
    #[bw(assert(is_legacy_execution_order.is_some() == (ver >= SAVE_64)))]
    pub is_legacy_execution_order: Option<u8>,
}

impl Default for TriggerSystem {
    fn default() -> Self {
        Self {
            trigger_version: 4.5,
            objectives_updated: Default::default(),
            trigger_num: Default::default(),
            trigger_list: Default::default(),
            trigger_order: Default::default(),
            variables: vec![Default::default(); 256],
            enabled_techs: Default::default(),
            variable_names: Default::default(),
            current_trigger_id: Default::default(),
            last_trade_object_array_size: Default::default(),
            found_trade_object: Default::default(),
            goal: Default::default(),
            decisions: Default::default(),
            attacked_object: Default::default(),
            is_legacy_execution_order: Default::default(),
        }
    }
}
