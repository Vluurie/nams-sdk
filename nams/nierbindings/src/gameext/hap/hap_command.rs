//! Declare a receiver method with [`hap_command!`](crate::hap_command) and register it from your plugin with `host_services().hap_commands.register(...)`.

use crate::bindings::UI::cPF::cPf30;
use crate::bindings::app::EntityLayout;
use crate::bindings::cModel::Behavior::{
    Ba0410, Behavior, BehaviorC4Bomb, BehaviorHackingStage, BehaviorLibraryAccessPoint,
    BehaviorTowerControl, Et002c, Et002e, Pl1010,
};
use crate::bindings::cModel::Behavior::BAB::{BehaviorAppBase, BehaviorFlightUnit, NPC};
use crate::bindings::cModel::Behavior::BAB::BaAnimal::{BaAnimal, Baa000, Baa010};
use crate::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy;
use crate::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use crate::bindings::cModel::Behavior::BehaviorBa::{
    Ba0011, Ba0014, Ba0202, Ba0435, Ba0630, Ba2000, Ba3100, Ba4220, Bab000,
};
use crate::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::{
    BehaviorDoor, BehaviorTransporterBa,
};
use crate::bindings::cModel::Behavior::BehaviorBg::{
    BehaviorSwitchEffect, BehaviorTransporter, Bg0130, Bg4021, Bg5032, Bg503a, Bg6004,
    BgAccess, Bga010, Bga201, Bunker,
};
use crate::bindings::cModel::Behavior::BehaviorHacking::{Ba2017, BehaviorHacking, Bg6000, Bg6001};
use crate::bindings::cModel::Behavior::BehaviorItem::{BehaviorDrop, BehaviorSetItem};
use crate::bindings::cModel::Behavior::EmBase::{
    Em0110, Em1000, Em1050, Em1090, Em1100, Em3000, Em4000, Em5000, Em7000, Em8000, Em8800,
    EmBase,
};
use crate::bindings::hap::{
    Action, ColosseumAction, EnemyGenerator, EnemySetState, EntityCollectionArea, FadeAction,
    GAControllAction, GroupImpl, LoopElevatorAction, MiscState, NoiseAction,
    PlayerTurnOffAction, QuestBindArea, RouteMove, ScrollMap, SoundNovelAction,
    TimeCountAction, UITimerAction,
};
use crate::bindings::hap::Actions::AutoRun;
use crate::bindings::hap::scene_state::SceneStateSystem;
use crate::bindings::lib::StaticArrays::{Pl0013, PlParts};

mod sealed {
    pub trait Sealed {}
}

/// A receiver with a native adapter for a command without arguments or a return value.
pub trait HapCommandTarget: sealed::Sealed + 'static {
    /// The class name that qualifies this receiver's command labels.
    const CLASS: &'static str;
}

macro_rules! receivers {
    ($($receiver:ident),+ $(,)?) => {
        $(
            impl sealed::Sealed for $receiver {}

            impl HapCommandTarget for $receiver {
                const CLASS: &'static str = stringify!($receiver);
            }
        )+
    };
}

receivers! {
    Action, AutoRun, Ba0011, Ba0014, Ba0202, Ba0410, Ba0435, Ba0630, Ba2000, Ba2017, Ba3100,
    Ba4220, BaAnimal, Baa000, Baa010, Bab000, Behavior, BehaviorAppBase, BehaviorC4Bomb,
    BehaviorDoor, BehaviorDrop, BehaviorFlightUnit, BehaviorHacking, BehaviorHackingStage,
    BehaviorLibraryAccessPoint, BehaviorSetItem, BehaviorSwitchEffect, BehaviorTowerControl,
    BehaviorTransporter, BehaviorTransporterBa, Bg0130, Bg4021, Bg5032, Bg503a, Bg6000, Bg6001,
    Bg6004, BgAccess, Bga010, Bga201, Bunker, ColosseumAction, Em0110, Em1000, Em1050, Em1090,
    Em1100, Em3000, Em4000, Em5000, Em7000, Em8000, Em8800, EmBase, EnemyGenerator,
    EnemySetState, EntityCollectionArea, EntityLayout, Et002c, Et002e, FadeAction,
    GAControllAction, GroupImpl, HackingEnemy, LoopElevatorAction, MiscState, NPC, NoiseAction,
    Pl0000, Pl0013, Pl1010, PlParts, PlayerTurnOffAction, QuestBindArea, RouteMove,
    SceneStateSystem, ScrollMap, SoundNovelAction, TimeCountAction, UITimerAction, cPf30,
}

/// A named command whose handler takes a mutable receiver and no additional arguments.
pub struct HapCommand<T: HapCommandTarget> {
    method: &'static str,
    handler: extern "C" fn(Option<&mut T>),
}

impl<T: HapCommandTarget> HapCommand<T> {
    /// Declares a method for this receiver type.
    pub const fn new(method: &'static str, handler: extern "C" fn(Option<&mut T>)) -> Self {
        Self { method, handler }
    }

    /// The method name used by HAP scripts.
    pub fn method(&self) -> &'static str {
        self.method
    }

    /// The callback for a resolved receiver.
    pub fn handler(&self) -> extern "C" fn(Option<&mut T>) {
        self.handler
    }
}

/// Declares a typed command under its HAP method name.
#[macro_export]
macro_rules! hap_command {
    ($target:ident, $label:ident, $vis:vis fn $ident:ident ($p:ident: $t:ty) $body:block) => {
        $vis fn $ident($p: $t) $body

        #[allow(non_upper_case_globals)]
        $vis const $label: $crate::gameext::hap_command::HapCommand<$target> = {
            extern "C" fn invoke(target: Option<&mut $target>) {
                if let Some(target) = target {
                    let _ = ::std::panic::catch_unwind(::std::panic::AssertUnwindSafe(|| {
                        $ident(target);
                    }));
                }
            }

            $crate::gameext::hap_command::HapCommand::new(stringify!($label), invoke)
        };
    };
}
