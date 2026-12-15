# `nams_sdk::entities`

_Generated from the comments in the source._

## `nams_sdk::entities::characters`

Core object bases, playable characters, companions, and NPCs.

Source: [characters.rs](../../../nams_sdk/src/entities/characters.rs)

| Item | What it does |
| --- | --- |
| `type Model` | Base renderable model (`cModel`): transform, skeleton, and mesh visibility. |
| `type SceneObject` | Base scene object (`cObj`): carries `objID` (`eObj`) and sound emission. |
| `type Actor` | Base class of every live world object (`Behavior`): transform, model, animation, extensions, and handle. |
| `type Character` | Base class of living characters and combat actors (`BehaviorAppBase`): HP, level, and state. |
| `type EntityRecord` | Scene entity table entry (`Entity`) returned by `get_all_entities()` and `EntityHandle::get_entity()`. |
| `type Player` | Playable androids and AI buddies (`Pl0000`): 2B (`eObj::pl0000`), A2 (`eObj::pl0100`), and 9S (`eObj::pl0200`). |
| `type FaceAccessory` | Player-attached face mask or accessory (`PlFaceMask`). |
| `type PlayerPart` | Player-attached armor or accessory part (`PlParts`). |
| `type Pod` | Companion Pods (`BehaviorFunnel`): Pod 042 (`eObj::wp3000`), Pod 153 (`eObj::wp3001`), and Pod C (`eObj::wp3002`). |
| `type PodLaser` | Pod laser beam attack entity (`BehaviorPodLaser`). |
| `type FlightUnit` | Ho229 Flight Unit (`BehaviorFlightUnit`, `eObj::pl0010`). |
| `type Weapon` | Equipped or spawned weapons (`BehaviorWeapon`, `eObj::wp0000` range). |
| `type Bullet` | Projectiles, energy orbs, and beams (`BehaviorBullet`). |
| `type Npc` | Non-combat story and camp NPCs (`NPC`): Pascal, Commander, Anemone, Devola, Popola, Operators, and Jackass. |
| `type EmilShop` | Emil's roaming shop vehicle (`Pl1010`, `eObj::pl1010`). |

## `nams_sdk::entities::enemies`

Enemy and boss entity type aliases.

Source: [mod.rs](../../../nams_sdk/src/entities/enemies/mod.rs)

| Item | What it does |
| --- | --- |
| `type Enemy` | Base class of enemy machines and bosses (`EmBase`). |
| `type EnemyPart` | Bone-attached enemy part actor (`EmParts`). |

## `nams_sdk::entities::enemies::bosses`

Boss entity type aliases verified against Unit Data (`EmList.bxm` and `ui_pause_us.dat`).

Source: [bosses.rs](../../../nams_sdk/src/entities/enemies/bosses.rs)

| Item | What it does |
| --- | --- |
| `type Marx` | Marx (`Em1000`, `PAUSE_ENEMY_0300`). |
| `type Emil` | Emil (`Em1010`, `PAUSE_ENEMY_0400`). |
| `type Engels` | Engels (`Em1100`, `PAUSE_ENEMY_0310`). |
| `type Auguste` | Auguste (`Em2100`, `PAUSE_ENEMY_0270`). |
| `type Beauvoir` | Beauvoir / Simone (`Em3000`, `PAUSE_ENEMY_0290` / `PAUSE_ENEMY_0290_US`). |
| `type Grun` | Grün (`Em4000`, `PAUSE_ENEMY_0320`). |
| `type GrunCore` | Destructible core attached to Grün (`Em4000Core`). |
| `type Eve` | Eve (`Em5000`, `PAUSE_ENEMY_0330`). |
| `type RedGirl` | Red Girl (`Em7000`, `PAUSE_ENEMY_0350`). |
| `type KoshiRoshi` | So-Shi / Boku-Shi / Ko-Shi / Ro-Shi (`Em8000`, `PAUSE_ENEMY_0210`..`0250`). |
| `type SphereBoss` | Hegel (`PAUSE_ENEMY_0260`) and Emil Clones (`PAUSE_ENEMY_0401`) (`Em8800`). |

## `nams_sdk::entities::enemies::machines`

Machine enemy entity type aliases verified against Unit Data (`EmList.bxm` and `ui_pause_us.dat`).

Source: [machines.rs](../../../nams_sdk/src/entities/enemies/machines.rs)

| Item | What it does |
| --- | --- |
| `type Stubby` | Small Stubby (`Em0000`, `PAUSE_ENEMY_0000`). |
| `type MediumBiped` | Medium Biped (`Em0010`, `PAUSE_ENEMY_0010`). |
| `type MultiLegMediumModel` | Multi-leg Medium Model (`Em0020`, `PAUSE_ENEMY_0030`). |
| `type SmallFlyer` | Small Flyer (`Em0030`, `PAUSE_ENEMY_0040`). |
| `type GoliathBiped` | Goliath Biped (`Em0040`, `PAUSE_ENEMY_0060`). |
| `type SmallBiped` | Small Biped (`Em0050`, `PAUSE_ENEMY_0070`). |
| `type MediumQuadruped` | Medium Quadruped (`Em0060`, `PAUSE_ENEMY_0090`). |
| `type ReverseJointedGoliath` | Reverse-jointed Goliath (`Em0080`, `PAUSE_ENEMY_0100`). |
| `type GoliathTank` | Goliath Tank (`Em0110`, `PAUSE_ENEMY_0190`). |
| `type GoliathFlyer` | Goliath Flyer (`Em0120`, `PAUSE_ENEMY_0200`). |
| `type SmallSphere` | Small Sphere (`Em2001`, `PAUSE_ENEMY_0130`). |

## `nams_sdk::entities::enemies::yorha`

Hostile YoRHa android and enemy flight unit type aliases.

Source: [yorha.rs](../../../nams_sdk/src/entities/enemies/yorha.rs)

| Item | What it does |
| --- | --- |
| `type YorhaEnemy` | Hostile YoRHa androids (`Em1050`, `eObj::em1050`..`em1074`). |
| `type EnemyFlightUnit` | Enemy Flight Unit (`Em1090`, `eObj::em1090`). |

## `nams_sdk::entities::extensions`

Behavior extension components attached to live entities.

Source: [extensions.rs](../../../nams_sdk/src/entities/extensions.rs)

| Item | What it does |
| --- | --- |
| `type Extension` | Base behavior extension component (`BehaviorExtension`) attached in `behavior.behav_ext_info`. |
| `type AttackExt` | Attack/hitbox extension (`ExAttack`). |
| `type AttackComboExt` | Attack combo chain and moveset extension (`ExAtkCombo`). |
| `type WeaponInfoExt` | Weapon projectile and attack metadata extension (`ExWeaponInfo`). |
| `type DamageExt` | Damage reception extension (`ExDamage`). |
| `type CollisionExt` | Collision shape extension (`ExCollision`). |
| `type LockOnExt` | Lock-on target point extension (`ExLockOn`). |
| `type CatchExt` | Grab/ride/mount attachment extension (`ExCatch`). |
| `type CommandExt` | Script command receiver extension (`ExSendCommand`). |

## `nams_sdk::entities::hacking`

Hacking targets, minigame actors, and Ending E credits entity type aliases.

Source: [hacking.rs](../../../nams_sdk/src/entities/hacking.rs)

| Item | What it does |
| --- | --- |
| `type HackableTarget` | Non-enemy world targets 9S can hack (`BehaviorHacking`). |
| `type HackableAnimTarget` | Animated hackable doors and chests (`BehaviorHackingAnim`, `Ba2018`). |
| `type SubTowerShield` | Hackable sub-tower barrier (`Bg6001`). |
| `type HackingEnemy` | Hostile enemy inside 9S hacking minigames (`HackingEnemy`). |
| `type HackingBomb` | Explosive bomb inside 9S hacking minigames (`HackingBomb`). |
| `type HackingStage` | Hacking minigame stage controller (`BehaviorHackingStage`). |
| `type HackingGround` | Hacking minigame floor/arena surface (`BehaviorHackingGround`). |
| `type CreditsEnemy` | Ending E credits shooting target (`EndRollEnemy`). |

## `nams_sdk::entities::items`

Placed world pickups, bait, and dropped item entities.

Source: [items.rs](../../../nams_sdk/src/entities/items.rs)

| Item | What it does |
| --- | --- |
| `type ItemActor` | Base class of world pickups and dropped items (`BehaviorItem`). |
| `type WorldItem` | Placed world item pickups and corpses (`BehaviorSetItem`). |
| `type AnimalBait` | Animal bait / feed placed on the ground (`BehaviorSetItemFeed`). |
| `type DropPickup` | Base class of timed world drops (`BehaviorDrop`). |
| `type DroppedItem` | Enemy or crate item drop (`BehaviorDropItem`). |

## `nams_sdk::entities::wildlife`

Wildlife, fish, and fishing zone entity type aliases.

Source: [wildlife.rs](../../../nams_sdk/src/entities/wildlife.rs)

| Item | What it does |
| --- | --- |
| `type Animal` | Wildlife base class (`BaAnimal`): rideable `Boar`, rideable `Moose`, and non-rideable `Bird`. |
| `type Boar` | Rideable Boar (`Baa000`, `eObj::ema000`/`ema001`). |
| `type Moose` | Rideable Moose (`Baa010`, `eObj::ema010`/`ema011`). |
| `type Bird` | Non-rideable Bird (`Baa020`, `eObj::ema020`). |
| `type Fish` | Catchable fish actor (`BehaviorFish`). |
| `type FishingArea` | Fishing spot trigger zone (`BehaviorFishingArea`). |

## `nams_sdk::entities::world_props`

Interactive world props, doors, lifts, roller coaster, chests, access points, and background props.

Source: [world_props.rs](../../../nams_sdk/src/entities/world_props.rs)

| Item | What it does |
| --- | --- |
| `type WorldProp` | Base interactive world prop (`BehaviorBa`). |
| `type WorldGimmick` | Base scripted world gimmick (`BehaviorGuimmick`). |
| `type BackgroundProp` | Base level background/structural behavior (`BehaviorBg`). |
| `type TerrainChunk` | Loaded map terrain chunk (`BehaviorScr`). |
| `type AccessPoint` | Access point terminals (`BaAccess`). |
| `type LibraryAccessPoint` | Library access point terminals (`BehaviorLibraryAccessPoint`). |
| `type TransporterAccessPoint` | Transporter access points (`BehaviorTransporterBa`). |
| `type Chest` | Treasure chests (`Ba2014`: small `eObj::ba2014`, large `eObj::ba2015`, locked 9S `eObj::ba2016`). |
| `type Door` | Manual or scripted doors (`BehaviorDoor`). |
| `type AutoDoor` | Proximity automatic doors (`BehaviorAutoDoor`). |
| `type ElevatorDoor` | Elevator doors (`BehaviorElevDoor`). |
| `type Gate` | Level gates (`BehaviorGate`). |
| `type Ladder` | Climbable ladders (`BehaviorLadder`). |
| `type MovableBlock` | Pushable and pullable blocks (`BehaviorMovableBlock`). |
| `type Transporter` | Moving platforms and transporters (`BehaviorTransporter`). |
| `type RollerCoaster` | Amusement park roller coaster (`Ba0011`, `eObj::ba0011`). |
| `type Lift` | Two-floor shaft lift (`Ba0210`, `eObj::ba0210`). |
| `type TowerElevator` | Tower ascent elevator (`BehaviorTowerElevator`). |
| `type TowerControl` | Tower entity controller (`BehaviorTowerControl`). |
| `type StageBackground` | Attached stage background prop (`BehaviorStgBg`). |
| `type InstancedProp` | Instanced stage prop group (`BehaviorInstance`). |
| `type BreakableProp` | Destructible props and crates (`BaBreakable`). |
| `type Scaffolding` | Breakable scaffolding structures (`BehaviorScaffolding`). |
| `type BeltConveyor` | Moving conveyor belts (`BehaviorBeltConveyor`). |
| `type C4Bomb` | Placeable C4 explosives (`BehaviorC4Bomb`). |
| `type SkyDome` | Sky dome following the camera (`BehaviorCelestialSphere`). |
