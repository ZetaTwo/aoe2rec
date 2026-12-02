//! Sprites and particles attached to objects, and the world's particle system.

use super::shapes::SigString;
use super::SAVE_68_9;
use binrw::binrw;
use serde::Serialize;

/// Read by `FUN_1413b0c50` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct RgeActiveSprite {
    /// game: `(sprite_id)`
    /// read at 0x1413b0ca7; named by the save's write in the same place (0x1413b4570, write at 0x1413b4789)
    pub sprite_id: u16,
    /// game: `offset_x`
    /// read at 0x1413b0d62; named by the save's write of this member at 0x1413b4925
    pub offset_x: i32,
    /// game: `offset_y`
    /// read at 0x1413b0dfa; named by the save's write of this member at 0x1413b4aaf
    pub offset_y: i32,
    /// game: `frame`
    /// read at 0x1413b0e98; named by the save's write of this member at 0x1413b4c3f
    pub frame: i16,
    /// game: `invis_flag`
    /// read at 0x1413b0f0a; named by the save's write of this member at 0x1413b4dcf
    pub invis_flag: u8,
}

/// Read by `FUN_1413b07d0` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct RgeActiveAnimatedSprite {
    /// read by 0x1413b0c50
    #[br(args(ver))]
    pub rge_active_sprite: RgeActiveSprite,
    /// game: `animate_interval`
    /// read at 0x1413b08b1; named by the save's write of this member at 0x1413b3ae5
    pub animate_interval: f32,
    /// game: `animate_last`
    /// read at 0x1413b0942; named by the save's write of this member at 0x1413b3c75
    pub animate_last: f32,
    /// game: `last_frame`
    /// read at 0x1413b09d2; named by the save's write of this member at 0x1413b3e04
    pub last_frame: u16,
    /// game: `frame_changed`
    /// read at 0x1413b0a3d; named by the save's write of this member at 0x1413b3eea
    pub frame_changed: u8,
    /// game: `frame_looped`
    /// read at 0x1413b0aa8; named by the save's write of this member at 0x1413b4081
    pub frame_looped: u8,
    /// game: `animate_flag`
    /// read at 0x1413b0b13; named by the save's write of this member at 0x1413b4211
    pub animate_flag: u8,
    /// game: `lastSpeedValue`
    /// read at 0x1413b0b7d; named by the save's write of this member at 0x1413b43b2
    pub last_speed_value: f32,
}

/// Read by `FUN_1413b8a90` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32, sprite_kind: u8))]
#[bw(import(sprite_kind: u8))]
pub struct ActiveSprite {
    /// read by 0x1413b0c50
    #[br(if(sprite_kind == 1), args(ver))]
    #[bw(assert(rge_active_sprite.is_some() == (sprite_kind == 1)))]
    pub rge_active_sprite: Option<Box<RgeActiveSprite>>,
    /// game: `node->order`
    /// read at 0x1413b977e
    #[br(if(sprite_kind == 1))]
    #[bw(assert(node_order.is_some() == (sprite_kind == 1)))]
    pub node_order: Option<u8>,
    /// game: `node->flag`
    /// read at 0x1413b9930
    #[br(if(sprite_kind == 1))]
    #[bw(assert(node_flag.is_some() == (sprite_kind == 1)))]
    pub node_flag: Option<u8>,
    /// game: `node->count`
    /// read at 0x1413b9ae0
    #[br(if(sprite_kind == 1))]
    #[bw(assert(node_count.is_some() == (sprite_kind == 1)))]
    pub node_count: Option<u8>,
    /// read by 0x1413b07d0
    #[br(if(!(sprite_kind == 1) && sprite_kind == 2), args(ver))]
    #[bw(assert(rge_active_animated_sprite.is_some() == (!(sprite_kind == 1) && sprite_kind == 2)))]
    pub rge_active_animated_sprite: Option<Box<RgeActiveAnimatedSprite>>,
    /// game: `node->order`
    /// read at 0x1413b8ea4
    #[br(if(!(sprite_kind == 1) && sprite_kind == 2))]
    #[bw(assert(node_order_2.is_some() == (!(sprite_kind == 1) && sprite_kind == 2)))]
    pub node_order_2: Option<u8>,
    /// game: `node->flag`
    /// read at 0x1413b9071
    #[br(if(!(sprite_kind == 1) && sprite_kind == 2))]
    #[bw(assert(node_flag_2.is_some() == (!(sprite_kind == 1) && sprite_kind == 2)))]
    pub node_flag_2: Option<u8>,
    /// game: `node->count`
    /// read at 0x1413b920d
    #[br(if(!(sprite_kind == 1) && sprite_kind == 2))]
    #[bw(assert(node_count_2.is_some() == (!(sprite_kind == 1) && sprite_kind == 2)))]
    pub node_count_2: Option<u8>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct ActiveSpriteListEntry1 {
    /// game: `type`
    /// the type the node factory (param_4) switches on; a type of 0 ends the list (the factory's error result)
    pub sprite_kind: u8,
    /// game: `type`
    /// read by 0x1413b8a90
    #[br(if(sprite_kind != 0), args(ver, sprite_kind))]
    #[bw(assert(kind.is_some() == ((*sprite_kind) != 0)))]
    #[bw(args((*sprite_kind)))]
    pub kind: Option<Box<ActiveSprite>>,
}

/// Read by `FUN_1413b87c0` of the build.
#[binrw]
#[derive(Debug, Clone, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
#[bw(import(ver: u32))]
pub struct ActiveSpriteList {
    /// unnamed in the binary
    /// entries until a sprite_kind of 0, that one included
    #[br(parse_with = binrw::helpers::until(|entry: &ActiveSpriteListEntry1| entry.sprite_kind == 0), args(ver))]
    pub sprite_kind_list: Vec<ActiveSpriteListEntry1>,
    /// From 68.9 a byte follows the sprite list (0 in the corpus).
    #[br(if(ver >= SAVE_68_9))]
    #[bw(assert(unknown_68_9.is_some() == (ver >= SAVE_68_9)))]
    pub unknown_68_9: Option<u8>,
}

impl Default for ActiveSpriteList {
    fn default() -> Self {
        Self {
            sprite_kind_list: vec![Default::default()],
            unknown_68_9: Default::default(),
        }
    }
}

/// Read by `FUN_1408cb520` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct Particle {
    /// game: `effect`
    /// helper 0x140932010
    pub effect: SigString,
    /// game: `position.x`
    /// read at 0x1408cb764
    #[br(if(!effect.bytes.is_empty()))]
    #[bw(assert(position_x.is_some() == (!effect.bytes.is_empty())))]
    pub position_x: Option<f32>,
    /// game: `position.y`
    /// read at 0x1408cb8fe
    #[br(if(!effect.bytes.is_empty()))]
    #[bw(assert(position_y.is_some() == (!effect.bytes.is_empty())))]
    pub position_y: Option<f32>,
    /// game: `position.z`
    /// read at 0x1408cba9e
    #[br(if(!effect.bytes.is_empty()))]
    #[bw(assert(position_z.is_some() == (!effect.bytes.is_empty())))]
    pub position_z: Option<f32>,
    /// game: `offset2D.x`
    /// read at 0x1408cbc3e
    #[br(if(!effect.bytes.is_empty()))]
    #[bw(assert(offset2_dx.is_some() == (!effect.bytes.is_empty())))]
    pub offset2_dx: Option<f32>,
    /// game: `offset2D.y`
    /// read at 0x1408cbde4
    #[br(if(!effect.bytes.is_empty()))]
    #[bw(assert(offset2_dy.is_some() == (!effect.bytes.is_empty())))]
    pub offset2_dy: Option<f32>,
    /// game: `dirAngle`
    /// read at 0x1408cbf93
    #[br(if(!effect.bytes.is_empty()))]
    #[bw(assert(dir_angle.is_some() == (!effect.bytes.is_empty())))]
    pub dir_angle: Option<f32>,
    /// game: `dirIndex`
    /// read at 0x1408cc151
    #[br(if(!effect.bytes.is_empty()))]
    #[bw(assert(dir_index.is_some() == (!effect.bytes.is_empty())))]
    pub dir_index: Option<i32>,
    /// game: `age`
    /// read at 0x1408cc310
    #[br(if(!effect.bytes.is_empty()))]
    #[bw(assert(age.is_some() == (!effect.bytes.is_empty())))]
    pub age: Option<f32>,
    /// game: `spriteNum`
    /// read at 0x1408cc4e6
    #[br(if(!effect.bytes.is_empty()))]
    #[bw(assert(sprite_num.is_some() == (!effect.bytes.is_empty())))]
    pub sprite_num: Option<i16>,
}

#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
pub struct ParticleSystemEntry1 {
    /// game: `start_time`
    /// read at 0x1413bf820
    pub start_time: i32,
    /// game: `facet`
    /// read at 0x1413bf8ab
    pub facet: i32,
    /// game: `update_passes_untill_deletion`
    /// read at 0x1413bf936
    pub update_passes_untill_deletion: i32,
    /// game: `(sprite_id)`
    /// read at 0x1413bf9c2
    pub sprite_id: i16,
    /// game: `x`
    /// read at 0x1413bfa4d
    pub x: f32,
    /// game: `y`
    /// read at 0x1413bfacf
    pub y: f32,
    /// game: `z`
    /// read at 0x1413bfb48
    pub z: f32,
    /// game: `(list->flags)`
    /// read at 0x1413bfbc8 into the temporary `flags`; named by the save's write in the same place (0x1413c07b0, write at 0x1413c0f17)
    pub list_flags: u8,
}

/// Read by `FUN_1413bf460` of the build.
#[binrw]
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[brw(little)]
#[br(import(ver: u32))]
pub struct ParticleSystem {
    /// game: `time`
    /// read at 0x1413bf4ca
    pub time: i32,
    /// game: `count`
    /// read at 0x1413bf66b
    #[br(temp)]
    #[bw(try_calc = i32::try_from(list.len()))]
    count: i32,
    /// game: `list`
    /// a loop of 8 reads; named by the save's write in the same place (0x1413c07b0)
    #[br(count = count.max(0) as usize)]
    pub list: Vec<ParticleSystemEntry1>,
}
