# `nams_sdk::entities`

_Generated from the comments in the source._

## `nams_sdk::entities`

Plain-English aliases and entry points for live NieR:Automata objects.

Source: [mod.rs](../../../nams_sdk/src/entities/mod.rs)

| Item | What it does |
| --- | --- |
| `type Model` | Base renderable model (`cModel`): transform, skeleton, and mesh visibility. |
| `type SceneObject` | Base scene object (`cObj`): carries `objID` (`eObj`) and sound emission. |
| `type Actor` | Base class of every live world object (`Behavior`): transform, model, animation, extensions, and handle. |
| `type Character` | Base class of living characters and combat actors (`BehaviorAppBase`): HP, level, and state. |
| `type EntityRecord` | Scene entity table entry (`Entity`) returned by `get_all_entities()` and `EntityHandle::get_entity()`. |
| `type Player` | Playable androids and AI buddies (`Pl0000`): 2B (`eObj::pl0000`), A2 (`eObj::pl0100`), and 9S (`eObj::pl0200`). Reach the active player with `get_player()` or `ControlledBehaviorRef::get(scene)`, and the buddy with `player.buddy()` / `player.buddy_mut()`. |
| `type FaceAccessory` | Player-attached face mask or accessory (`PlFaceMask`). |
| `type Pod` | Companion Pods (`BehaviorFunnel`): Pod 042 (`eObj::wp3000`), Pod 153 (`eObj::wp3001`), and Pod C (`eObj::wp3002`). Reach the active Pod with `player.get_pod()` or `player.get_pod_mut()`. Override Pod movement in `set_on_after_behavior_post_update` with `pod.move_to(pos)` so follow logic does not overwrite it. |
| `type PodLaser` | Pod laser beam attack entity (`BehaviorPodLaser`). |
| `type FlightUnit` | Ho229 Flight Unit (`BehaviorFlightUnit`, `eObj::pl0010`). |
| `type Weapon` | Equipped or spawned weapons (`BehaviorWeapon`, `eObj::wp0000` range). |
| `type Bullet` | Projectiles, energy orbs, and beams (`BehaviorBullet`). |
| `type Npc` | Non-combat story and camp NPCs (`NPC`): Pascal (`pl1000`/`pl1001`), Commander (`pl1020`), Anemone (`pl1030`), Devola (`pl0500`/`pl1040`), Popola (`pl0600`/`pl1050`), Operators (`pl2020`), and Jackass (`pl2030`). |
| `type EmilShop` | Emil's roaming shop vehicle (`Pl1010`, `eObj::pl1010`); for Emil's boss fights use `Enemy` (`em1010`) or `SphereBoss` (`em8802`). |
| `type Enemy` | Base class of enemy machines and bosses (`EmBase`). Sweep all live enemies with `get_all_behaviors_mut::<Enemy>()`, or filter by `enemy.objID` / downcast to a specific subclass below. |
| `type Stubby` | Small Stubby machine (`Em0000`, `eObj::em0000`..`em0007`). |
| `type MediumBiped` | Medium Biped machine (`Em0010`, `eObj::em0010`..`em0019`). |
| `type MultiLegMachine` | Multi-Leg Medium Model machine (`Em0020`, `eObj::em0020`/`em0026`). |
| `type SmallFlyer` | Small Flyer machine (`Em0030`, `eObj::em0030`..`em0036`). |
| `type EquippedFlyer` | Armed Small Flyer with attachments (`Em2000`, `eObj::em2000`..`em2008`). |
| `type GoliathTank` | Goliath Tank (`Em0110`, `eObj::em0110`/`em0111`/`em0115`). |
| `type GoliathFlyer` | Goliath Flyer (`Em0120`, `eObj::em0120`). |
| `type Marx` | Marx, Factory Goliath arm boss (`Em1000`, `eObj::em1000`). |
| `type YorhaEnemy` | Hostile YoRHa androids (`Em1050`, `eObj::em1050`..`em1074`). |
| `type EnemyFlightUnit` | Enemy Flight Unit (`Em1090`, `eObj::em1090`). |
| `type Engels` | Engels Goliath boss (`Em1100`, `eObj::em1100`/`em1101`). |
| `type Beauvoir` | Beauvoir / Simone opera boss (`Em3000`, `eObj::em3000`/`eme000`). |
| `type Grun` | Grun sea Goliath boss (`Em4000`, `eObj::em4000`/`em4010`); see also `nierbindings::gameext::enemy::em4000::Em4000Ref`. |
| `type GrunCore` | Destructible core attached to Grun (`Em4000Core`); see `nierbindings::gameext::enemy::em4000::Em4000CoreRef`. |
| `type Eve` | Eve boss (`Em5000`, `eObj::em5000`/`em5200`/`em5400`). |
| `type RedGirl` | Red Girl boss (`Em7000`, `eObj::em7000`). |
| `type KoshiRoshi` | So-Shi / Ro-Shi / Ko-Shi linked bosses (`Em8000`, `eObj::em8000`..`em8020`). |
| `type SphereBoss` | Linked-sphere bosses including Boku-Shi (`em8801`) and Emil Clones (`em8802`) (`Em8800`). |
| `type HackableTarget` | Non-enemy world targets 9S can hack (`BehaviorHacking`): sub-tower shields (`Bg6000`/`Bg6001`), terminals (`Ba2017`), and hackable doors/chests (`Ba2018`). |
| `type HackableAnimTarget` | Animated hackable doors and chests (`BehaviorHackingAnim`, `Ba2018`). |
| `type SubTowerShield` | Hackable sub-tower barrier (`Bg6001`), exposing `is_hacking_blocked()` and `has_any_access_key()`. |
| `type HackingEnemy` | Hostile enemy inside 9S hacking minigames (`HackingEnemy`); see also `nierbindings::gameext::hacking::hacking_enemy`. |
| `type HackingStage` | Hacking minigame stage controller (`BehaviorHackingStage`). |
| `type HackingGround` | Hacking minigame floor/arena surface (`BehaviorHackingGround`). |
| `type CreditsEnemy` | Ending E credits shooting target (`EndRollEnemy`). |
| `type Animal` | Wildlife base class (`BaAnimal`): rideable `Boar` (`Baa000`), rideable `Moose` (`Baa010`), and non-rideable `Bird` (`Baa020`). |
| `type Boar` | Rideable Boar (`Baa000`, `eObj::ema000`/`ema001`). |
| `type Moose` | Rideable Moose (`Baa010`, `eObj::ema010`/`ema011`). |
| `type Bird` | Non-rideable Bird (`Baa020`, `eObj::ema020`). |
| `type ItemActor` | Base class of world pickups and dropped items (`BehaviorItem`). |
| `type WorldItem` | Placed world item pickups and corpses (`BehaviorSetItem`). |
| `type AnimalBait` | Animal bait / feed placed on the ground (`BehaviorSetItemFeed`). |
| `type DropPickup` | Base class of timed world drops (`BehaviorDrop`), exposing `vanish_time_left()`. |
| `type DroppedItem` | Enemy or crate item drop (`BehaviorDropItem`), exposing `drop_item_id()` and `set_drop_item_id()`. |
| `type WorldProp` | Base interactive world prop (`BehaviorBa`). |
| `type WorldGimmick` | Base scripted world gimmick (`BehaviorGuimmick`). |
| `type BackgroundProp` | Base level background/structural behavior (`BehaviorBg`). |
| `type TerrainChunk` | Loaded map terrain chunk (`BehaviorScr`). |
| `type AccessPoint` | Access point terminals (`BaAccess`). |
| `type Chest` | Treasure chests (`Ba2014`: small `eObj::ba2014`, large `eObj::ba2015`, locked 9S `eObj::ba2016`). |
| `type Door` | Manual or scripted doors (`BehaviorDoor`), exposing `open()`, `close()`, and `set_locked()`. |
| `type AutoDoor` | Proximity automatic doors (`BehaviorAutoDoor`), exposing `set_locked()` and `set_held_open()`. |
| `type ElevatorDoor` | Elevator doors (`BehaviorElevDoor`). |
| `type Gate` | Level gates (`BehaviorGate`). |
| `type Ladder` | Climbable ladders (`BehaviorLadder`); list live ladders via `nierbindings::gameext::world::ladders::LaddersRef`. |
| `type MovableBlock` | Pushable and pullable blocks (`BehaviorMovableBlock`), exposing `is_held_by()` and `move_to()`. |
| `type Transporter` | Moving platforms and transporters (`BehaviorTransporter`). |
| `type BreakableProp` | Destructible props and crates (`BaBreakable`). |
| `type Scaffolding` | Breakable scaffolding structures (`BehaviorScaffolding`). |
| `type BeltConveyor` | Moving conveyor belts (`BehaviorBeltConveyor`). |
| `type C4Bomb` | Placeable C4 explosives (`BehaviorC4Bomb`). |
| `type SkyDome` | Sky dome following the camera (`BehaviorCelestialSphere`). |
| `type Fish` | Catchable fish actor (`BehaviorFish`). |
| `type FishingArea` | Fishing spot trigger zone (`BehaviorFishingArea`). |
| `type Extension` | Base behavior extension component (`BehaviorExtension`) attached in `behavior.behav_ext_info`. |
| `type AttackExt` | Attack/hitbox extension (`ExAttack`), fetched via `behavior.behav_ext_info.get_mut::<AttackExt>()`. |
| `type DamageExt` | Damage reception extension (`ExDamage`), fetched via `behavior.behav_ext_info.get_mut::<DamageExt>()`. |
| `type CollisionExt` | Collision shape extension (`ExCollision`), fetched via `behavior.behav_ext_info.get_mut::<CollisionExt>()`. |
| `type LockOnExt` | Lock-on target point extension (`ExLockOn`), fetched via `behavior.behav_ext_info.get_mut::<LockOnExt>()`. |
| `type CatchExt` | Grab/ride/mount attachment extension (`ExCatch`), fetched via `behavior.behav_ext_info.get_mut::<CatchExt>()`. |
| `type CommandExt` | Script command receiver extension (`ExSendCommand`), fetched via `behavior.behav_ext_info.get_mut::<CommandExt>()`. |
| `type Camera` | Active gameplay camera (`cCameraGame`); see `nierbindings::gameext::camera` and `set_on_camera_tick`. |
