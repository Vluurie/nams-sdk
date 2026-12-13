//! Plain-English aliases and entry points for live NieR:Automata objects.
//!
//! Each `pub type` below is a zero-cost alias to the underlying `nierbindings` class, so every
//! `nierbindings::gameext` method works directly on it without conversion.
//!
//! Inheritance overview (use `downcast::<T>()` or `handle.with_behavior_mut::<T, _>(scene, ..)`):
//!
//! ```text
//! cModel (Model) -> cObj (SceneObject) -> Behavior (Actor)
//!   |- BehaviorAppBase (Character)
//!   |    |- Pl0000 (Player: 2B, 9S, A2, AI buddy)
//!   |    |- BehaviorFunnel (Pod: Pod 042, Pod 153, Pod C)
//!   |    |- BehaviorPodLaser (PodLaser)
//!   |    |- EmBase (Enemy -> Stubby, MediumBiped, Marx, Engels, Beauvoir, Grun, Eve, ...)
//!   |    |- NPC (Npc: Pascal, Devola, Popola, Anemone, Commander, Operators, Jackass)
//!   |    |- Pl1010 (EmilShop: Emil's shop vehicle)
//!   |    |- BaAnimal (Animal -> Boar, Moose, Bird)
//!   |    |- BehaviorWeapon (Weapon)
//!   |    |- BehaviorFlightUnit (FlightUnit)
//!   |    |- BehaviorBullet (Bullet)
//!   |    |- HackingEnemy (HackingEnemy)
//!   |    '- EndRollEnemy (CreditsEnemy)
//!   |- PlFaceMask (FaceAccessory)
//!   |- BehaviorHacking (HackableTarget -> SubTowerShield, HackableAnimTarget)
//!   |- BehaviorItem (ItemActor)
//!   |    |- BehaviorSetItem (WorldItem -> AnimalBait)
//!   |    '- BehaviorDrop (DropPickup -> DroppedItem)
//!   |- BehaviorBa (WorldProp)
//!   |    |- BehaviorGuimmick (WorldGimmick -> AccessPoint, Chest, AutoDoor, ElevatorDoor)
//!   |    |- BehaviorDoor (Door)
//!   |    |- BaBreakable (BreakableProp -> Scaffolding)
//!   |    '- BehaviorBeltConveyor (BeltConveyor)
//!   |- BehaviorBg (BackgroundProp -> Gate, Ladder, MovableBlock, Transporter, SkyDome)
//!   '- BehaviorScr (TerrainChunk), BehaviorC4Bomb (C4Bomb), BehaviorFish (Fish), BehaviorFishingArea (FishingArea)
//! ```

use nierbindings::bindings::cModel::Behavior::BAB::BaAnimal::{BaAnimal, Baa000, Baa010, Baa020};
use nierbindings::bindings::cModel::Behavior::BAB::BehaviorBullet::BehaviorBullet;
use nierbindings::bindings::cModel::Behavior::BAB::Hacking::HackingEnemy as NativeHackingEnemy;
use nierbindings::bindings::cModel::Behavior::BAB::Pl0000::Pl0000;
use nierbindings::bindings::cModel::Behavior::BAB::{
    BehaviorAppBase, BehaviorFlightUnit, EndRollEnemy, NPC,
};
use nierbindings::bindings::cModel::Behavior::BehaviorBa::BehaviorGuimmick::{
    Ba2014, BaAccess, BehaviorGuimmick,
};
use nierbindings::bindings::cModel::Behavior::BehaviorBa::BehaviorParentedBa::BehaviorDoor;
use nierbindings::bindings::cModel::Behavior::BehaviorBa::{
    BaBreakable, BehaviorBa, BehaviorBeltConveyor, BehaviorScaffolding,
};
use nierbindings::bindings::cModel::Behavior::BehaviorBg::{
    BehaviorBg, BehaviorGate, BehaviorLadder, BehaviorMovableBlock, BehaviorTransporter,
};
use nierbindings::bindings::cModel::Behavior::BehaviorHacking::BehaviorHackingAnim::BehaviorHackingAnim;
use nierbindings::bindings::cModel::Behavior::BehaviorHacking::{BehaviorHacking, Bg6001};
use nierbindings::bindings::cModel::Behavior::BehaviorItem::{
    BehaviorDrop, BehaviorDropItem, BehaviorItem, BehaviorSetItem, BehaviorSetItemFeed,
};
use nierbindings::bindings::cModel::Behavior::EmBase::{
    Em0000, Em0010, Em0020, Em0030, Em0110, Em0120, Em1000, Em1050, Em1090, Em1100, Em2000,
    Em3000, Em4000, Em4000Core, Em5000, Em7000, Em8000, Em8800, EmBase,
};
use nierbindings::bindings::cModel::Behavior::Funnel::BehaviorPodLaser;
use nierbindings::bindings::cModel::Behavior::{
    Behavior, BehaviorC4Bomb, BehaviorCelestialSphere, BehaviorFish, BehaviorFishingArea,
    BehaviorFunnel, BehaviorHackingGround, BehaviorHackingStage, BehaviorScr, BehaviorWeapon,
    Entity, Pl1010, PlFaceMask, cObj,
};
use nierbindings::bindings::cModel::BehaviorEx::Damage::ExDamage;
use nierbindings::bindings::cModel::BehaviorEx::{
    BehaviorExtension, ExAttack, ExCatch, ExCollision, ExLockOn, ExSendCommand,
};
use nierbindings::bindings::cModel::cModel;
use nierbindings::bindings::cModel::cModelWork::Camera::cCameraGame;
use nierbindings::bindings::hap::{BehaviorAutoDoor, BehaviorElevDoor};

pub use nierbindings::bindings::app::Enums::eObj;
pub use nierbindings::bindings::cModel::Entity::EntityHandle;
pub use nierbindings::gameext::extension::ExtensionClass;
pub use nierbindings::gameext::{
    ControlledBehaviorMut, ControlledBehaviorRef, SpawnBuilder, get_all_behaviors_mut,
    get_all_entities, get_player,
};

/// Base renderable model (`cModel`): transform, skeleton, and mesh visibility.
pub type Model = cModel;

/// Base scene object (`cObj`): carries `objID` (`eObj`) and sound emission.
pub type SceneObject = cObj;

/// Base class of every live world object (`Behavior`): transform, model, animation, extensions, and handle.
pub type Actor = Behavior;

/// Base class of living characters and combat actors (`BehaviorAppBase`): HP, level, and state.
pub type Character = BehaviorAppBase;

/// Scene entity table entry (`Entity`) returned by `get_all_entities()` and `EntityHandle::get_entity()`.
pub type EntityRecord = Entity;

/// Playable androids and AI buddies (`Pl0000`): 2B (`eObj::pl0000`), A2 (`eObj::pl0100`), and 9S (`eObj::pl0200`). Reach the active player with `get_player()` or `ControlledBehaviorRef::get(scene)`, and the buddy with `player.buddy()` / `player.buddy_mut()`.
pub type Player = Pl0000;

/// Player-attached face mask or accessory (`PlFaceMask`).
pub type FaceAccessory = PlFaceMask;

/// Companion Pods (`BehaviorFunnel`): Pod 042 (`eObj::wp3000`), Pod 153 (`eObj::wp3001`), and Pod C (`eObj::wp3002`). Reach the active Pod with `player.get_pod()` or `player.get_pod_mut()`. Override Pod movement in `set_on_after_behavior_post_update` with `pod.move_to(pos)` so follow logic does not overwrite it.
pub type Pod = BehaviorFunnel;

/// Pod laser beam attack entity (`BehaviorPodLaser`).
pub type PodLaser = BehaviorPodLaser;

/// Ho229 Flight Unit (`BehaviorFlightUnit`, `eObj::pl0010`).
pub type FlightUnit = BehaviorFlightUnit;

/// Equipped or spawned weapons (`BehaviorWeapon`, `eObj::wp0000` range).
pub type Weapon = BehaviorWeapon;

/// Projectiles, energy orbs, and beams (`BehaviorBullet`).
pub type Bullet = BehaviorBullet;

/// Non-combat story and camp NPCs (`NPC`): Pascal (`pl1000`/`pl1001`), Commander (`pl1020`), Anemone (`pl1030`), Devola (`pl0500`/`pl1040`), Popola (`pl0600`/`pl1050`), Operators (`pl2020`), and Jackass (`pl2030`).
pub type Npc = NPC;

/// Emil's roaming shop vehicle (`Pl1010`, `eObj::pl1010`); for Emil's boss fights use `Enemy` (`em1010`) or `SphereBoss` (`em8802`).
pub type EmilShop = Pl1010;

/// Base class of enemy machines and bosses (`EmBase`). Sweep all live enemies with `get_all_behaviors_mut::<Enemy>()`, or filter by `enemy.objID` / downcast to a specific subclass below.
pub type Enemy = EmBase;

/// Small Stubby machine (`Em0000`, `eObj::em0000`..`em0007`).
pub type Stubby = Em0000;

/// Medium Biped machine (`Em0010`, `eObj::em0010`..`em0019`).
pub type MediumBiped = Em0010;

/// Multi-Leg Medium Model machine (`Em0020`, `eObj::em0020`/`em0026`).
pub type MultiLegMachine = Em0020;

/// Small Flyer machine (`Em0030`, `eObj::em0030`..`em0036`).
pub type SmallFlyer = Em0030;

/// Armed Small Flyer with attachments (`Em2000`, `eObj::em2000`..`em2008`).
pub type EquippedFlyer = Em2000;

/// Goliath Tank (`Em0110`, `eObj::em0110`/`em0111`/`em0115`).
pub type GoliathTank = Em0110;

/// Goliath Flyer (`Em0120`, `eObj::em0120`).
pub type GoliathFlyer = Em0120;

/// Marx, Factory Goliath arm boss (`Em1000`, `eObj::em1000`).
pub type Marx = Em1000;

/// Hostile YoRHa androids (`Em1050`, `eObj::em1050`..`em1074`).
pub type YorhaEnemy = Em1050;

/// Enemy Flight Unit (`Em1090`, `eObj::em1090`).
pub type EnemyFlightUnit = Em1090;

/// Engels Goliath boss (`Em1100`, `eObj::em1100`/`em1101`).
pub type Engels = Em1100;

/// Beauvoir / Simone opera boss (`Em3000`, `eObj::em3000`/`eme000`).
pub type Beauvoir = Em3000;

/// Grun sea Goliath boss (`Em4000`, `eObj::em4000`/`em4010`); see also `nierbindings::gameext::enemy::em4000::Em4000Ref`.
pub type Grun = Em4000;

/// Destructible core attached to Grun (`Em4000Core`); see `nierbindings::gameext::enemy::em4000::Em4000CoreRef`.
pub type GrunCore = Em4000Core;

/// Eve boss (`Em5000`, `eObj::em5000`/`em5200`/`em5400`).
pub type Eve = Em5000;

/// Red Girl boss (`Em7000`, `eObj::em7000`).
pub type RedGirl = Em7000;

/// So-Shi / Ro-Shi / Ko-Shi linked bosses (`Em8000`, `eObj::em8000`..`em8020`).
pub type KoshiRoshi = Em8000;

/// Linked-sphere bosses including Boku-Shi (`em8801`) and Emil Clones (`em8802`) (`Em8800`).
pub type SphereBoss = Em8800;

/// Non-enemy world targets 9S can hack (`BehaviorHacking`): sub-tower shields (`Bg6000`/`Bg6001`), terminals (`Ba2017`), and hackable doors/chests (`Ba2018`).
pub type HackableTarget = BehaviorHacking;

/// Animated hackable doors and chests (`BehaviorHackingAnim`, `Ba2018`).
pub type HackableAnimTarget = BehaviorHackingAnim;

/// Hackable sub-tower barrier (`Bg6001`), exposing `is_hacking_blocked()` and `has_any_access_key()`.
pub type SubTowerShield = Bg6001;

/// Hostile enemy inside 9S hacking minigames (`HackingEnemy`); see also `nierbindings::gameext::hacking::hacking_enemy`.
pub type HackingEnemy = NativeHackingEnemy;

/// Hacking minigame stage controller (`BehaviorHackingStage`).
pub type HackingStage = BehaviorHackingStage;

/// Hacking minigame floor/arena surface (`BehaviorHackingGround`).
pub type HackingGround = BehaviorHackingGround;

/// Ending E credits shooting target (`EndRollEnemy`).
pub type CreditsEnemy = EndRollEnemy;

/// Wildlife base class (`BaAnimal`): rideable `Boar` (`Baa000`), rideable `Moose` (`Baa010`), and non-rideable `Bird` (`Baa020`).
pub type Animal = BaAnimal;

/// Rideable Boar (`Baa000`, `eObj::ema000`/`ema001`).
pub type Boar = Baa000;

/// Rideable Moose (`Baa010`, `eObj::ema010`/`ema011`).
pub type Moose = Baa010;

/// Non-rideable Bird (`Baa020`, `eObj::ema020`).
pub type Bird = Baa020;

/// Base class of world pickups and dropped items (`BehaviorItem`).
pub type ItemActor = BehaviorItem;

/// Placed world item pickups and corpses (`BehaviorSetItem`).
pub type WorldItem = BehaviorSetItem;

/// Animal bait / feed placed on the ground (`BehaviorSetItemFeed`).
pub type AnimalBait = BehaviorSetItemFeed;

/// Base class of timed world drops (`BehaviorDrop`), exposing `vanish_time_left()`.
pub type DropPickup = BehaviorDrop;

/// Enemy or crate item drop (`BehaviorDropItem`), exposing `drop_item_id()` and `set_drop_item_id()`.
pub type DroppedItem = BehaviorDropItem;

/// Base interactive world prop (`BehaviorBa`).
pub type WorldProp = BehaviorBa;

/// Base scripted world gimmick (`BehaviorGuimmick`).
pub type WorldGimmick = BehaviorGuimmick;

/// Base level background/structural behavior (`BehaviorBg`).
pub type BackgroundProp = BehaviorBg;

/// Loaded map terrain chunk (`BehaviorScr`).
pub type TerrainChunk = BehaviorScr;

/// Access point terminals (`BaAccess`).
pub type AccessPoint = BaAccess;

/// Treasure chests (`Ba2014`: small `eObj::ba2014`, large `eObj::ba2015`, locked 9S `eObj::ba2016`).
pub type Chest = Ba2014;

/// Manual or scripted doors (`BehaviorDoor`), exposing `open()`, `close()`, and `set_locked()`.
pub type Door = BehaviorDoor;

/// Proximity automatic doors (`BehaviorAutoDoor`), exposing `set_locked()` and `set_held_open()`.
pub type AutoDoor = BehaviorAutoDoor;

/// Elevator doors (`BehaviorElevDoor`).
pub type ElevatorDoor = BehaviorElevDoor;

/// Level gates (`BehaviorGate`).
pub type Gate = BehaviorGate;

/// Climbable ladders (`BehaviorLadder`); list live ladders via `nierbindings::gameext::world::ladders::LaddersRef`.
pub type Ladder = BehaviorLadder;

/// Pushable and pullable blocks (`BehaviorMovableBlock`), exposing `is_held_by()` and `move_to()`.
pub type MovableBlock = BehaviorMovableBlock;

/// Moving platforms and transporters (`BehaviorTransporter`).
pub type Transporter = BehaviorTransporter;

/// Destructible props and crates (`BaBreakable`).
pub type BreakableProp = BaBreakable;

/// Breakable scaffolding structures (`BehaviorScaffolding`).
pub type Scaffolding = BehaviorScaffolding;

/// Moving conveyor belts (`BehaviorBeltConveyor`).
pub type BeltConveyor = BehaviorBeltConveyor;

/// Placeable C4 explosives (`BehaviorC4Bomb`).
pub type C4Bomb = BehaviorC4Bomb;

/// Sky dome following the camera (`BehaviorCelestialSphere`).
pub type SkyDome = BehaviorCelestialSphere;

/// Catchable fish actor (`BehaviorFish`).
pub type Fish = BehaviorFish;

/// Fishing spot trigger zone (`BehaviorFishingArea`).
pub type FishingArea = BehaviorFishingArea;

/// Base behavior extension component (`BehaviorExtension`) attached in `behavior.behav_ext_info`.
pub type Extension = BehaviorExtension;

/// Attack/hitbox extension (`ExAttack`), fetched via `behavior.behav_ext_info.get_mut::<AttackExt>()`.
pub type AttackExt = ExAttack;

/// Damage reception extension (`ExDamage`), fetched via `behavior.behav_ext_info.get_mut::<DamageExt>()`.
pub type DamageExt = ExDamage;

/// Collision shape extension (`ExCollision`), fetched via `behavior.behav_ext_info.get_mut::<CollisionExt>()`.
pub type CollisionExt = ExCollision;

/// Lock-on target point extension (`ExLockOn`), fetched via `behavior.behav_ext_info.get_mut::<LockOnExt>()`.
pub type LockOnExt = ExLockOn;

/// Grab/ride/mount attachment extension (`ExCatch`), fetched via `behavior.behav_ext_info.get_mut::<CatchExt>()`.
pub type CatchExt = ExCatch;

/// Script command receiver extension (`ExSendCommand`), fetched via `behavior.behav_ext_info.get_mut::<CommandExt>()`.
pub type CommandExt = ExSendCommand;

/// Active gameplay camera (`cCameraGame`); see `nierbindings::gameext::camera` and `set_on_camera_tick`.
pub type Camera = cCameraGame;
