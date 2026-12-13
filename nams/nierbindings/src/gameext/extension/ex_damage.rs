use crate::bindings::{
    cModel::{BehaviorEx::Damage::ExDamage, cDmgWk},
    funcgen::Funcs::{
        ExDamage_407380_reset_hit_count, ExDamage_DmgWkCount, ExDamage_GetCDmgByIndex,
    },
};

const RECEIVER_DISABLED: u32 = 1;

impl ExDamage {
    /// Drops the hits this extension has gathered, its hit count back to 0, and clears the hit flag of each source attack body still registered.
    #[allow(deprecated)]
    pub fn reset_hits(&mut self) {
        unsafe { ExDamage_407380_reset_hit_count(self) }
    }

    /// Lets every damage receiver of this extension take hits again, or makes the damage check skip all of them.
    #[allow(deprecated)]
    pub fn set_receives_hits(&mut self, enabled: bool) {
        let count = unsafe { ExDamage_DmgWkCount(self) };
        let mut index: u32 = 0;
        while u64::from(index) < count {
            if let Some(receiver) = unsafe { ExDamage_GetCDmgByIndex(self, index).as_mut() } {
                receiver.set_receives_hits(enabled);
            }
            index += 1;
        }
    }
}

impl cDmgWk {
    /// Lets this damage receiver take hits again, or makes the damage check skip it.
    pub fn set_receives_hits(&mut self, enabled: bool) {
        if enabled {
            self.flag_0x2c0 &= !RECEIVER_DISABLED;
        } else {
            self.flag_0x2c0 |= RECEIVER_DISABLED;
        }
    }
}
