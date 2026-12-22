//! Weapons playing along with their owner.
//!
//! `BehaviorWeapon` is the class of a weapon. It is built on `BehaviorAppBase` and is an actor of
//! its own, spawned next to its owner and holding its owner's handle. A `Pl0000` holds the handles
//! of its weapons in five weapon slots, and next to each weapon a `BehaviorWpParent`, a second
//! object the weapon hangs on while it is drawn; an `EmBase` spawns the weapons its base info
//! equips. Sheathed, a weapon sits on a bone of its owner. Drawn, it follows its
//! parent, and the weapon plays on its own animation manager the clip named like the owner's
//! current clip; except for 9S it follows only while the two names match.

use std::ffi::{CStr, CString};

use super::AnimSlot;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    BehaviorWeapon_AttachToParent, BehaviorWeapon_PlayMotion, BehaviorWeapon_SetOwner,
    BehaviorWeapon_Sheathe, Pl0000_HandleWeaponParentAttachment, Pl0000_StopWeaponParentsFollowing,
};
use crate::{
    CCharArrayExt, CStrPtr,
    bindings::{
        Animation::Motion::MotionNodeFlags,
        BOOL,
        cModel::Behavior::{
            BAB::{BehaviorAppBase, Pl0000::Pl0000},
            BehaviorWeapon, Entity,
        },
    },
};

const FOLLOW_TOLERANCE_SECS: f32 = 0.5 / 60.0;

impl BehaviorWeapon {
    /// Whether the weapon is drawn: following its parent instead of sitting on its owner's mount
    /// bone.
    pub fn is_drawn(&self) -> bool {
        self.drawn.get() || self.stay_drawn.get()
    }

    /// Whether the weapon stays drawn when it is sheathed.
    pub fn stays_drawn(&self) -> bool {
        self.stay_drawn.get()
    }

    /// The clip the weapon played last. While drawn, it follows its parent only as long as its
    /// owner's slot 0 plays a clip of this name.
    pub fn motion_name(&self) -> &str {
        self.motion_name.to_str().unwrap_or_default()
    }

    /// Hangs the weapon on `parent` and draws it. With `stay_drawn` it stays drawn when it is
    /// sheathed.
    #[allow(deprecated)]
    pub fn attach_to_parent(&mut self, parent: &mut Entity, stay_drawn: bool) {
        unsafe { BehaviorWeapon_AttachToParent(self, parent, BOOL::from(stay_drawn)) }
    }

    /// Puts the weapon back on its owner's mount bone and ends its clip.
    #[allow(deprecated)]
    pub fn sheathe(&mut self) {
        unsafe { BehaviorWeapon_Sheathe(self) }
    }

    /// Plays clip `name` on slot 0, faded in over `fade_secs` and starting `start_secs` into it,
    /// and attaches seq file `seq_name` to it. Without [`MotionNodeFlags::NoSeqFile`] the clip's
    /// default seq file is attached as well. A clip played with [`MotionNodeFlags::Once`]
    /// sheathes the weapon when it ends.
    #[allow(deprecated)]
    pub fn play_motion(
        &mut self,
        name: &CStr,
        seq_name: &CStr,
        flags: MotionNodeFlags,
        fade_secs: f32,
        start_secs: f32,
    ) {
        unsafe {
            BehaviorWeapon_PlayMotion(
                self,
                name.as_cptr(),
                seq_name.as_cptr(),
                flags,
                fade_secs,
                start_secs,
            )
        }
    }

    /// Gives the weapon to `owner`. Sheathed, it sits on the owner's bone with part number
    /// `mount_bone`, or on the owner's root with `None`.
    #[allow(deprecated)]
    pub fn set_owner(&mut self, owner: &mut Entity, mount_bone: Option<i16>) {
        unsafe { BehaviorWeapon_SetOwner(self, owner, mount_bone.map_or(-1, i32::from)) }
    }

    /// Plays clip `name` on slot 0 to go with the owner's clip of the same name, faded in over
    /// `fade_secs`, with seq file `<name>_0`. Returns false when the weapon's motion packs hold
    /// no clip `name`.
    pub fn play_owner_clip(&mut self, name: &CStr, flags: MotionNodeFlags, fade_secs: f32) -> bool {
        let has_clip = self
            .try_get_anim_manager_mut()
            .is_some_and(|am| am.find_mot(name).is_some());
        let Ok(seq_name) = CString::new([name.to_bytes(), b"_0"].concat()) else {
            return false;
        };
        if has_clip {
            self.play_motion(
                name,
                &seq_name,
                flags | MotionNodeFlags::NoSeqFile,
                fade_secs,
                0.0,
            );
        }
        has_clip
    }

    /// Keeps slot 0 of a drawn weapon on its owner's slot 0: the same time, the same speed, and
    /// speed 0 while the owner's clock stands. Sheathes the weapon once the owner's slot 0 plays
    /// a clip other than [`Self::motion_name`]. Does nothing while the weapon is sheathed or
    /// stays drawn. Call it once per frame, after the owner's clips advanced.
    pub fn follow_owner_clip(&mut self) {
        if !self.is_drawn() || self.stays_drawn() {
            return;
        }
        let Some(owner) = self
            .owning_player_handle
            .get_behavior_mut::<BehaviorAppBase>()
        else {
            return;
        };
        let running = owner
            .try_get_anim_manager()
            .is_some_and(|am| am.is_time_running());
        let owner_slot = owner.anim_slot_state(AnimSlot::PRIMARY);
        let Some(owner_slot) = owner_slot.filter(|slot| slot.name == self.motion_name()) else {
            self.sheathe();
            return;
        };
        let Some(slot) = self.anim_slot_state(AnimSlot::PRIMARY) else {
            return;
        };
        let speed = if running { owner_slot.speed } else { 0.0 };
        if slot.speed != speed {
            self.set_slot_speed(AnimSlot::PRIMARY, speed);
        }
        if let (Some(owner_time), Some(time)) = (owner_slot.time, slot.time)
            && (owner_time - time).abs() > FOLLOW_TOLERANCE_SECS
        {
            self.jump_slot_to(AnimSlot::PRIMARY, owner_time);
        }
    }
}

impl Pl0000 {
    /// With `current`, hangs the current weapon on its parent and lets that parent follow this
    /// player. With `paired`, does the same for the weapon of the paired slot, but only in the
    /// light attack state and when the current combo uses two weapons. Nothing happens while
    /// weapon slot 4 is current.
    #[allow(deprecated)]
    pub fn attach_weapons_to_parents(&mut self, current: bool, paired: bool) {
        unsafe { Pl0000_HandleWeaponParentAttachment(self, i32::from(current), i32::from(paired)) }
    }

    /// Stops the parent of the current weapon from following this player, and in the light attack
    /// state with a two-weapon combo the parent of the paired weapon too. Nothing happens while
    /// weapon slot 4 is current.
    #[allow(deprecated)]
    pub fn stop_weapon_parents_following(&mut self) {
        unsafe { Pl0000_StopWeaponParentsFollowing(self) }
    }
}
