pub mod Funcs {
    use crate::bindings::*;
    use crate::hooks::ProxyT;
    use std::sync::atomic::AtomicUsize;
    #[doc = r" Emit one binding from its Ghidra signature, e.g."]
    #[doc = r" `ghidra_func!(fn _minus_1sub(param_1: i32) -> i32 = 0x9a3f…);`. The arg/return types"]
    #[doc = r#" — otherwise repeated across the tuple, the `extern "C" fn` and the `Ret` generic —"#]
    #[doc = r" are written once here and re-expanded into the three positions `ProxyT` needs, with"]
    #[doc = r" the Ghidra parameter names threaded through for readable, hint-friendly signatures."]
    #[doc = r" The number is the binding ID. The static starts at 0; the ID sits next to it in"]
    #[doc = r" `BINDING_SLOTS`, and the host writes the address when it enters the image"]
    #[doc = r" (`nierbindings::hooks::resolve_bindings`)."]
    macro_rules ! ghidra_func { (fn $ name : ident ($ ($ pname : ident : $ pty : ty) , * $ (,) ?) -> $ ret : ty = $ id : expr) => { # [doc = concat ! ("Binding id `" , stringify ! ($ id) , "`")] pub static $ name : ProxyT < ($ ($ pty ,) *) , unsafe extern "C" fn ($ ($ pname : $ pty) , *) -> $ ret , $ ret > = ProxyT :: new () ; } ; (# [deprecated = $ note : expr] fn $ name : ident ($ ($ pname : ident : $ pty : ty) , * $ (,) ?) -> $ ret : ty = $ id : expr) => { # [doc = concat ! ("Binding id `" , stringify ! ($ id) , "`")] # [deprecated (note = $ note)] pub static $ name : ProxyT < ($ ($ pty ,) *) , unsafe extern "C" fn ($ ($ pname : $ pty) , *) -> $ ret , $ ret > = ProxyT :: new () ; } ; }
    ghidra_func ! (# [deprecated = "Achievement_IsSecretTrophy(id).get() -> is_secret_achievement(achievement); // (gameext/progress/achievements.rs)"] fn Achievement_IsSecretTrophy (achievement_id : u32) -> BOOL = 0x9c2408370cd51064);
    ghidra_func ! (# [deprecated = "Achievement_has(achievement) != 0 -> has_achievement(scene, achievement); // (gameext/progress/achievements.rs)"] fn Achievement_has (archievement : UI :: Achievement_ALL) -> i32 = 0x7e85f60fcd322d3f);
    ghidra_func ! (# [deprecated = "Achievement_increment(achievement) -> increment_achievement_progress(scene, achievement); // (gameext/progress/achievements.rs)"] fn Achievement_increment (achievement : UI :: Achievement_ALL) -> () = 0x6da9908fd3de585f);
    ghidra_func ! (# [deprecated = "Achievement_set(achievement).get() -> unlock_achievement(scene, achievement); // (gameext/progress/achievements.rs)"] fn Achievement_set (achievement : UI :: Achievement_ALL) -> BOOL = 0x73599a211d3841df);
    ghidra_func ! (# [deprecated = "ActEventManager_PushEvent(&mut game_globals().ACT_EVENT_MANAGER, event_type, source, null_mut()) -> game_globals().ACT_EVENT_MANAGER.push_event(event_type, source);"] fn ActEventManager_PushEvent (mgr : * mut Hw :: ActEventManager , event__type : Hw :: ActEventType , source : * mut cModel :: Behavior :: Entity , second_entity : * mut cModel :: Behavior :: Entity) -> () = 0xcabd8f330e952979);
    ghidra_func ! (# [deprecated = "renamed to ParticleTargetInfo_EmitToTargets"] fn AllocParticleEmitterMaybe (container : * mut Effect :: EffectContainerId , effect_no : i32 , emit_matrix : * mut Math :: Matrix4x4f , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> i32 = 0xf91291c81a485adc);
    ghidra_func ! (# [deprecated = "Allocate(8, &mut g_GraphicWorkHeap) + vt = EnlightenGpuTextureAllocator_vt -> EnlightenGpuTextureAllocator::create(&mut heap);"] fn Allocate (size : u64 , param_2 : * mut Hw :: cHeapInfo) -> * mut () = 0x7d3532ce4ad38703);
    ghidra_func ! (# [deprecated = "AnimalRespawnManager_ClearLists(&mut g_AnimalRespawn) -> AnimalRespawnMut::of(scene).forget_all(); // (gameext/world/animals.rs)"] fn AnimalRespawnManager_ClearLists (this : * mut Hw :: Graphics :: AnimalRespawnManager) -> () = 0xcf9f820e4a41b1f9);
    ghidra_func ! (# [deprecated = "AnimalRespawnManager_CountBySource(&mut g_AnimalRespawn, &mut source) -> AnimalRespawnRef::of(scene).count_from(&source); // u32, a negative count reads 0 (gameext/world/animals.rs)"] fn AnimalRespawnManager_CountBySource (this : * mut Hw :: Graphics :: AnimalRespawnManager , source : * mut hap :: Puid) -> i32 = 0x76b8129370b65983);
    ghidra_func ! (fn AnimationManagerNodes_GetSlotDuration (nodes : * mut Animation :: AnimationManagerNodes , slot : u32) -> f32 = 0x582c07458672c895);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_GetSlotSequenceNode(&mut am.nodes, slot) -> am.seq_node(slot); // or am.seq_node_mut(slot); slot: AnimSlot (gameext/animations/seqs.rs)"] fn AnimationManagerNodes_GetSlotSequenceNode (nodes : * mut Animation :: AnimationManagerNodes , slot : u32) -> * mut Animation :: Motion :: NodeSequence = 0x7fa3029cfd341aef);
    ghidra_func ! (fn AnimationManagerNodes_GetSlotTime (nodes : * mut Animation :: AnimationManagerNodes , slot : u32) -> f32 = 0xa4ad66c79acde175);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_ReleaseSlotSeqs(&mut am.nodes, slot) -> am.release_seqs(slot); // slot: AnimSlot (gameext/animations/seqs.rs)"] fn AnimationManagerNodes_ReleaseSlotSeqs (nodes : * mut Animation :: AnimationManagerNodes , slot : u32) -> () = 0x293b40aee0ad6680);
    ghidra_func ! (fn AnimationManagerNodes_SetSpeed (nodes : * mut Animation :: AnimationManagerNodes , slot : u32 , speed : f32) -> BOOL = 0x546676813717eef3);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_StopSlot(&mut am.nodes, &mut am.motion_info, slot, fade_secs) -> am.stop_slot(slot, fade_secs); // slot: AnimSlot (gameext/animations/actors.rs)"] fn AnimationManagerNodes_StopSlot (nodes : * mut Animation :: AnimationManagerNodes , motion_info : * mut Animation :: MotionInfo , slot : u32 , fade_secs : f32) -> () = 0x4f90a96408e617e5);
    ghidra_func ! (# [deprecated = "AnimationManager_AttachSeqToSlot(am, bxm, name, slot) -> am.attach_seq(bxm, name, slot); // bxm: &[u8]; -1 = None; also rejects names over 31 bytes and incomplete bxm files (gameext/animations/seqs.rs)"] fn AnimationManager_AttachSeqToSlot (am : * mut Animation :: AnimationManager , bxm : * mut crate :: c_str , seq_name : * mut crate :: c_str , slot : u32) -> i32 = 0xe3250103a4011974);
    ghidra_func ! (# [deprecated = "AnimationManager_FindMotForAnimationMaybe(am, name) -> am.find_mot(name); // lookup only; am.play_mot(name, slot, fade_secs) additionally plays it (gameext/animations/clips.rs)"] fn AnimationManager_FindMotForAnimationMaybe (am : * mut Animation :: AnimationManager , name : * mut crate :: c_str) -> * mut Animation :: Motion :: MotHeader = 0xe57dc9b5c2084665);
    ghidra_func ! (# [deprecated = "AnimationManager_FindSeqFile(am, name) -> am.seq_file(name); // Option<(pack, file name, bytes)>; SeqFile::from_bxm(bytes) reads it, NodeSequenceData::to_seq_file() reads a loaded seq, SeqFile::to_bxm() writes one (gameext/animations/seqs.rs, seq_file.rs)"] fn AnimationManager_FindSeqFile (am : * mut Animation :: AnimationManager , seq_name : * mut crate :: c_str) -> * mut crate :: c_str = 0x538f699050e1c0f0);
    ghidra_func ! (fn AnimationManager_IsSourceBound (this : * mut Animation :: AnimationManager) -> BOOL = 0xa21595d203f3b84c);
    ghidra_func ! (# [deprecated = "AnimationManager_JumpSlotTo(am, slot, secs) -> am.jump_slot_to(slot, secs); // slot: AnimSlot; bab.jump_slot_to(slot, secs) on a bab (gameext/animations/actors.rs)"] fn AnimationManager_JumpSlotTo (am : * mut Animation :: AnimationManager , slot : u32 , time : f32) -> () = 0xf7582f824896fbd3);
    ghidra_func ! (# [deprecated = "AnimationManager_LoadSeqFile(am, name, slot) -> am.load_seq(name, slot); // slot: AnimSlot; -1 = None; also rejects names that overrun the game's file name buffers (gameext/animations/seqs.rs)"] fn AnimationManager_LoadSeqFile (am : * mut Animation :: AnimationManager , seq_name : * mut crate :: c_str , slot : u32) -> i32 = 0x8b749e9758871f64);
    ghidra_func ! (# [deprecated = "AnimationManager_PlayAnimation(am, name, slot, fade_secs, weight, flags, start_secs, speed) -> am.play_animation(name, slot, fade_secs, flags, weight, start_secs, speed); // slot: Option<AnimSlot>, -1 = None; bab.play_animation(..) goes through the class's vtable (gameext/animations/actors.rs)"] fn AnimationManager_PlayAnimation (am : * mut Animation :: AnimationManager , name : * mut crate :: c_str , slot : u32 , fade_secs : f32 , weight : f32 , flags : Animation :: Motion :: MotionNodeFlags , start_secs : f32 , speed : f32) -> i32 = 0xf71d7bd13d85a52b);
    ghidra_func ! (# [deprecated = "AnimationManager_PlayMot(am, mot, name, slot, fade_secs, 1.0, MotionNodeFlags::None, -1.0, 1.0) -> am.play_mot(name, slot, fade_secs); // mot = am.find_mot(name); slot: Option<AnimSlot>; also returns the clip length (gameext/animations/clips.rs)"] fn AnimationManager_PlayMot (am : * mut Animation :: AnimationManager , mot : * mut Animation :: Motion :: MotHeader , name : * mut crate :: c_str , slot : u32 , fade_secs : f32 , weight : f32 , flags : Animation :: Motion :: MotionNodeFlags , start_secs : f32 , speed : f32) -> i32 = 0xd7fa08044d2277b);
    ghidra_func ! (# [deprecated = "AnimationManager_SweepSlotTo(am, slot, secs) -> am.sweep_slot_to(slot, secs); // slot: AnimSlot; bab.sweep_slot_to(slot, secs) on a bab (gameext/animations/actors.rs)"] fn AnimationManager_SweepSlotTo (am : * mut Animation :: AnimationManager , slot : u32 , time : f32) -> () = 0x34103036234b85fe);
    ghidra_func ! (fn Animation_Motion_Node_Destroy (unused : * mut Animation :: Motion :: Node , node : * mut Animation :: Motion :: Node) -> * mut Animation :: Motion :: Node = 0xbf97babfe88ec32);
    ghidra_func ! (# [deprecated = "ApplyNodeShootingParamsToGun(&mut em, node, gun) -> em.apply_node_shooting_params_to_gun(node, gun);"] fn ApplyNodeShootingParamsToGun (em : * mut cModel :: Behavior :: EmBase :: EmBase , nodeIndex : i32 , gunIndex : i32) -> () = 0x60b77f01b6fb46df);
    ghidra_func ! (# [deprecated = "ApplyRequestedDisplayMode(&mut req) -> req.apply(); (or request_display_mode(|req| ..) / reapply_display_mode() to rebuild the request from the device)"] fn ApplyRequestedDisplayMode (gds : * mut Hw :: GraphicsDeviceStruct) -> BOOL = 0x8b8551217f1ee0cf);
    ghidra_func ! (# [deprecated = "AssignMetaParamHandle(&mut destination, &mut source) -> edit.commit();"] fn AssignMetaParamHandle (destination : * mut hap :: MetaParamHandle , source : * mut hap :: MetaParamHandle) -> * mut hap :: MetaParamHandle = 0x10f37e82862ee516);
    ghidra_func ! (# [deprecated = "AutoLockonList_ResetBonusTimer(&mut game_globals().g_AUTOLOCKON_LIST) -> auto_lockon_list().reset_bonus_timer();"] fn AutoLockonList_ResetBonusTimer (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct) -> () = 0x3bd6ba7d7b64e52);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_FindNearestEntityInLocalSpace(&mut list, entity) -> list.find_nearest_entity_in_local_space(entity); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_FindNearestEntityInLocalSpace (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , ref_entity : * mut cModel :: Behavior :: Entity) -> * mut cModel :: Behavior :: Entity = 0x25f448f930c573ed);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_FindNearestEntityWithinRange(&mut list, entity, max_dist) -> list.find_nearest_entity_within_range(entity, max_dist); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_FindNearestEntityWithinRange (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , ref_entity : * mut cModel :: Behavior :: Entity , max_dist : f32) -> * mut cModel :: Behavior :: Entity = 0x3fcb8b5efe319953);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_IsLockonDisableExpired(&mut list) -> list.is_lockon_disable_expired(); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_IsLockonDisableExpired (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct) -> BOOL = 0xc4790eeae64f3199);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_NoticeEnemiesInRadius(&mut g_AUTOLOCKON_LIST, &mut pos, radius) -> notice_enemies_in_radius(scene, pos, radius); (negative radius clamps to 0)"] fn AutoLockonStruct_NoticeEnemiesInRadius (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , pos : * mut Hw :: cVec3 , radius : f32) -> () = 0xd8610ce62deee185);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_RequestDisableInputPopup(&mut list, kind) -> list.request_disable_input_popup(kind);"] fn AutoLockonStruct_RequestDisableInputPopup (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , inputKind : i32) -> () = 0xcafd3b918175887e);
    ghidra_func ! (# [deprecated = "BaBreakable_vGetHealth(&mut b) -> b.health(); // (gameext/world/breakables.rs)"] fn BaBreakable_vGetHealth (this : * mut cModel :: Behavior :: BehaviorBa :: BaBreakable) -> i32 = 0x1b06765ace03f852);
    ghidra_func ! (# [deprecated = "BaBreakable_vGetHpRatio(&mut b) -> b.hp_ratio(); // (gameext/world/breakables.rs)"] fn BaBreakable_vGetHpRatio (this : * mut cModel :: Behavior :: BehaviorBa :: BaBreakable) -> f32 = 0xd7cccf56faab8d62);
    ghidra_func ! (# [deprecated = "BaBreakable_vGetMaxHealth(&mut b) -> b.max_health(); // (gameext/world/breakables.rs)"] fn BaBreakable_vGetMaxHealth (this : * mut cModel :: Behavior :: BehaviorBa :: BaBreakable) -> i32 = 0xbc4930ccd898842);
    ghidra_func ! (# [deprecated = "BaBreakable_vIsAlive(&mut b).get() -> b.is_alive(); // (gameext/world/breakables.rs)"] fn BaBreakable_vIsAlive (this : * mut cModel :: Behavior :: BehaviorBa :: BaBreakable) -> BOOL = 0x8b7ef6754bb62215);
    ghidra_func ! (# [deprecated = "Baa000_FindSafeFleeDirectionRaycast(&mut boar, &mut out_pos, &mut start_pos, &mut dir).get() -> boar.find_safe_flee_position(scene, start_pos, dir); // (gameext/world/animals.rs)"] fn Baa000_FindSafeFleeDirectionRaycast (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa000 , out_pos : * mut Math :: cVec4 , start_pos : * mut Math :: cVec4 , dir : * mut Math :: cVec4) -> BOOL = 0xca8b48472df26161);
    ghidra_func ! (# [deprecated = "Baa000_InitCorpseState(&mut animal) -> animal.init_corpse_state(); // (gameext/world/animals.rs)"] fn Baa000_InitCorpseState (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa000) -> () = 0xf5efec1671fbffab);
    ghidra_func ! (# [deprecated = "Baa000_IsThreatInViewRange(&mut animal).get() -> animal.is_threat_in_view_range(scene); // (gameext/world/animals.rs)"] fn Baa000_IsThreatInViewRange (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa000) -> BOOL = 0xd3f3a6e2d7bdbc8a);
    ghidra_func ! (# [deprecated = "Baa000_StartFleeFromPosition(&mut animal, &mut pos) -> animal.start_flee_from(pos); // (gameext/world/animals.rs)"] fn Baa000_StartFleeFromPosition (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa000 , threat_pos : * mut Math :: cVec4) -> () = 0x23767e8490aa16d0);
    ghidra_func ! (# [deprecated = "Baa000_TurnTowardPoint(&mut boar, &mut pos, rate, max_step) -> boar.turn_toward_point(pos, rate, max_step); // (gameext/world/animals.rs)"] fn Baa000_TurnTowardPoint (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa000 , targetPos : * mut Math :: cVec4 , rate : f32 , maxStep : f32) -> () = 0xada85ee50a33257a);
    ghidra_func ! (# [deprecated = "Baa000_setEscapePos(&mut boar, &mut pos) -> boar.set_escape_pos(pos); // (gameext/world/animals.rs)"] fn Baa000_setEscapePos (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa000 , pos : * mut Math :: cVec4) -> () = 0x30450473e6d5c49d);
    ghidra_func ! (# [deprecated = "Baa000_setProwl(&mut boar) -> boar.set_prowl(); // (gameext/world/animals.rs)"] fn Baa000_setProwl (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa000) -> () = 0x1323a6f9787bb11a);
    ghidra_func ! (# [deprecated = "Baa010_ClearRideInteractionTarget(&mut animal) -> animal.clear_ride_interaction_target(scene); // (gameext/world/animals.rs)"] fn Baa010_ClearRideInteractionTarget (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: BaAnimal) -> () = 0xcee3c97836a0f043);
    ghidra_func ! (# [deprecated = "Baa010_SetMoveTargetAndIdleTimer(&mut moose, &mut target) -> moose.set_move_target(target); // (gameext/world/animals.rs)"] fn Baa010_SetMoveTargetAndIdleTimer (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa010 , target_pos : * mut Math :: cVec4) -> () = 0x2e9116fed0ff95c0);
    ghidra_func ! (fn BehaviorAnim_ctor (this : * mut hap :: BehaviorAnim) -> * mut hap :: BehaviorAnim = 0x2b6449ded36ec386);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_ClearPathRequest(&mut bab) -> bab.clear_path_request(); // (gameext/object/babext.rs)"] fn BehaviorAppBase_ClearPathRequest (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> () = 0x1df8c74c09f7dcef);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_ClearRouteRequest(&mut bab) -> bab.clear_route_request(); // (gameext/object/babext.rs)"] fn BehaviorAppBase_ClearRouteRequest (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> () = 0xb068f260139e8072);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_InitHealth(&mut actor, health) -> actor.init_health(health);"] fn BehaviorAppBase_InitHealth (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , health : i32) -> () = 0xc5a05f3119bd0bde);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_SetHealth(&mut actor, health) -> actor.set_health(health);"] fn BehaviorAppBase_SetHealth (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , health : i32) -> () = 0xfeaf866843932ee5);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_SetMaxHealth(&mut actor, max_health) -> actor.set_max_health(max_health);"] fn BehaviorAppBase_SetMaxHealth (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , max_health : i32) -> () = 0xddd0788d8f858a75);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_TickAnimWithRootMotion(&mut bab, anim_speed, xz, y) -> bab.tick_anim_with_root_motion(anim_speed, xz, y);"] fn BehaviorAppBase_TickAnimWithRootMotion (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , animSpeed : f32 , xzMoveScale : f32 , yMoveScale : f32) -> () = 0x1c38b3bd35b37bf1);
    ghidra_func ! (fn BehaviorAppBase_ctor (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> * mut cModel :: Behavior :: BAB :: BehaviorAppBase = 0xb3a62007b4ecb8eb);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_setLevel(&mut actor, level) -> actor.set_level(level);"] fn BehaviorAppBase_setLevel (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , level : i32) -> bool = 0x37526398dbbddb03);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_vHeal(&mut actor, amount) -> actor.heal(amount);"] fn BehaviorAppBase_vHeal (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , amount : i32) -> () = 0x1929b3e0b80dd2bc);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_vHurt(&mut actor, damage, BOOL::from(keep_alive)) -> actor.hurt(damage, keep_alive);"] fn BehaviorAppBase_vHurt (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , damage : i32 , keep_alive : BOOL) -> () = 0xf2570cad5f7e9293);
    ghidra_func ! (# [deprecated = "renamed to BehaviorAppBase_vSetAnimationSpeed"] fn BehaviorAppBase_vSetSpeed (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , slot : u32 , speed : f32) -> () = 0xb14b672b35c30c57);
    ghidra_func ! (# [deprecated = "BehaviorAutoDoor_SetHeldOpen(&mut door, held_open) -> door.set_held_open(held_open); // (gameext/world/doors.rs)"] fn BehaviorAutoDoor_SetHeldOpen (door : * mut hap :: BehaviorAutoDoor , held_open : bool) -> () = 0x9d00cccc3f411c61);
    ghidra_func ! (# [deprecated = "BehaviorAutoDoor_SetLocked(&mut door, locked, silent) -> door.set_locked(locked, silent); // (gameext/world/doors.rs)"] fn BehaviorAutoDoor_SetLocked (door : * mut hap :: BehaviorAutoDoor , locked : bool , silent : bool) -> () = 0x82c961a3398019b1);
    ghidra_func ! (# [deprecated = "BehaviorAutoDoor_vSetKeylockMeshVisible(&mut door, visible) -> door.set_keylock_mesh_visible(visible != 0); // (gameext/world/doors.rs)"] fn BehaviorAutoDoor_vSetKeylockMeshVisible (this : * mut hap :: BehaviorAutoDoor , visible : i32) -> () = 0xb2cf27976f6d21b3);
    ghidra_func ! (# [deprecated = "BehaviorBh_CountBreakableMeshStages(&mut bh) -> bh.breakable_stage_count(); // (gameext/world/breakables.rs)"] fn BehaviorBh_CountBreakableMeshStages (this : * mut cModel :: Behavior :: BehaviorBh) -> i32 = 0xaf88ef3454df856c);
    ghidra_func ! (# [deprecated = "BehaviorBh_EmitBreakParticleAtOffset(&mut bh, &mut offset) -> bh.emit_break_particle(offset); // (gameext/world/breakables.rs)"] fn BehaviorBh_EmitBreakParticleAtOffset (this : * mut cModel :: Behavior :: BehaviorBh , offset : * mut Math :: cVec4) -> () = 0xeacbeac90fd55ea0);
    ghidra_func ! (# [deprecated = "BehaviorBh_SetBreakStageMeshAndEffects(&mut bh, stage, BOOL::from(emit_fx)) -> bh.set_break_stage(stage, emit_fx); // (gameext/world/breakables.rs)"] fn BehaviorBh_SetBreakStageMeshAndEffects (this : * mut cModel :: Behavior :: BehaviorBh , stage : i32 , emit_fx : BOOL) -> () = 0x12e7250ca22b2b02);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetHomingPosition(&mut bullet, &mut position, homing_time, turn_rate, max_turn_angle, homing_delay) -> bullet.set_homing_position(&position, homing_time, turn_rate, max_turn_angle, homing_delay); (negative times clamp to 0)"] fn BehaviorBullet_SetHomingPosition (bullet : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , position : * mut Hw :: cVec3 , homing_time : f32 , turn_rate : f32 , max_turn_angle : f32 , homing_delay : f32) -> () = 0xe1f9403c059da4c2);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetHomingTarget(&mut bullet, &mut target, homing_time, turn_rate, max_turn_angle, homing_delay) -> bullet.set_homing_target(&mut target, homing_time, turn_rate, max_turn_angle, homing_delay); (negative times clamp to 0)"] fn BehaviorBullet_SetHomingTarget (bullet : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , target : * mut cModel :: Behavior :: Entity , homing_time : f32 , turn_rate : f32 , max_turn_angle : f32 , homing_delay : f32) -> () = 0x1847e2d4df0328f5);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetHomingTargetViaPosition(&mut bullet, &mut target, &mut position, position_time, homing_time, turn_rate, max_turn_angle, homing_delay) -> bullet.set_homing_target_via_position(&mut target, &position, position_time, homing_time, turn_rate, max_turn_angle, homing_delay); (negative times clamp to 0)"] fn BehaviorBullet_SetHomingTargetViaPosition (bullet : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , target : * mut cModel :: Behavior :: Entity , position : * mut Hw :: cVec3 , position_time : f32 , homing_time : f32 , turn_rate : f32 , max_turn_angle : f32 , homing_delay : f32) -> () = 0xc536c5d0b2262db8);
    ghidra_func ! (# [deprecated = "BehaviorDoor_Close(&mut door) -> door.close(false); // (gameext/world/doors.rs)"] fn BehaviorDoor_Close (door : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> () = 0x4e92ccb270d43b3);
    ghidra_func ! (# [deprecated = "BehaviorDoor_IsPlayedCharOutsideArea(&mut door).get() -> door.is_played_character_outside_area(); // (gameext/world/doors.rs)"] fn BehaviorDoor_IsPlayedCharOutsideArea (this : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> BOOL = 0xd3b923fd1b8a7239);
    ghidra_func ! (# [deprecated = "BehaviorDoor_Open(&mut door) -> door.open(false); // (gameext/world/doors.rs)"] fn BehaviorDoor_Open (door : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> () = 0xdffa240e0792c6dd);
    ghidra_func ! (# [deprecated = "BehaviorDoor_SetClosed(&mut door) -> door.close(true); // (gameext/world/doors.rs)"] fn BehaviorDoor_SetClosed (door : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> () = 0x68464bb9929ce2ee);
    ghidra_func ! (# [deprecated = "BehaviorDoor_SetOpened(&mut door) -> door.open(true); // (gameext/world/doors.rs)"] fn BehaviorDoor_SetOpened (door : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> () = 0xd86b498c85d0f0b7);
    ghidra_func ! (# [deprecated = "BehaviorDoor_isOpen(&mut door) -> door.is_open(); // (gameext/world/doors.rs)"] fn BehaviorDoor_isOpen (this : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> bool = 0x15c7026f430e89b6);
    ghidra_func ! (# [deprecated = "BehaviorDrop_vActivateDrop(&mut drop) -> drop.activate(); // (gameext/world/world_items.rs)"] fn BehaviorDrop_vActivateDrop (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorDrop) -> () = 0x7ea083e2e0e805e);
    ghidra_func ! (fn BehaviorExtensionInfo_GetByTypeId (info : * mut cModel :: Behavior :: BehaviorExtensionInfo , _type_id : lib :: TypeId) -> * mut cModel :: BehaviorEx :: BehaviorExtension = 0x5c1b80587049d9f);
    ghidra_func ! (# [deprecated = "BehaviorExtension_Attach(&mut ext.base, owner) -> ext.attach(owner); // ExAttack::attach, CommandReceiver::attach"] fn BehaviorExtension_Attach (this : * mut cModel :: BehaviorEx :: BehaviorExtension , behav : * mut cModel :: Behavior :: Behavior) -> bool = 0x729ac688755c3285);
    ghidra_func ! (# [deprecated = "BehaviorFishingArea_GetCastDirection(&mut area, &mut out) -> area.cast_direction(); // (gameext/player/player_combat.rs)"] fn BehaviorFishingArea_GetCastDirection (this : * mut cModel :: Behavior :: BehaviorFishingArea , outDir : * mut Math :: cVec4) -> * mut Math :: cVec4 = 0x3e9c93a5ce5ee220);
    ghidra_func ! (# [deprecated = "BehaviorFlightUnit_ResetPitchBank(&mut fu) -> fu.reset_pitch_bank();"] fn BehaviorFlightUnit_ResetPitchBank (fu : * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit) -> () = 0xe4b0d6698af65554);
    ghidra_func ! (# [deprecated = "BehaviorFlightUnit_ResetRollBank(&mut fu) -> fu.reset_roll_bank();"] fn BehaviorFlightUnit_ResetRollBank (fu : * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit) -> () = 0x9cc1df64b0c792f9);
    ghidra_func ! (# [deprecated = "BehaviorFlightUnit_SetPodShow(&mut fu, BOOL::from(show)) -> fu.set_pod_shown(show);"] fn BehaviorFlightUnit_SetPodShow (fu : * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit , show : BOOL) -> () = 0xf7d610acaf2ceaa8);
    ghidra_func ! (# [deprecated = "BehaviorFlightUnit_SetRider(&mut fu, rider.entity_info, -1) -> fu.set_rider(&rider, None); (bone_id -1 is None, any other id is Some(id as u16))"] fn BehaviorFlightUnit_SetRider (fu : * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit , rider : * mut cModel :: Behavior :: Entity , bone_id : i32) -> () = 0xbc8ac32eb421f5b4);
    ghidra_func ! (# [deprecated = "BehaviorFlightUnit_changeBodyColorBlackToWhite(&mut fu) -> fu.change_body_color_black_to_white();"] fn BehaviorFlightUnit_changeBodyColorBlackToWhite (fu : * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit) -> () = 0x306f7f45c0218c55);
    ghidra_func ! (# [deprecated = "BehaviorFlightUnit_offMissilePod(&mut fu) -> fu.off_missile_pod();"] fn BehaviorFlightUnit_offMissilePod (fu : * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit) -> () = 0x88147433e7f14ddc);
    ghidra_func ! (# [deprecated = "BehaviorFlightUnit_setBodyColorBlack(&mut fu) -> fu.set_body_color(BodyColor::Black);"] fn BehaviorFlightUnit_setBodyColorBlack (fu : * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit) -> () = 0xb56fccd948ecc7ac);
    ghidra_func ! (# [deprecated = "BehaviorFlightUnit_setBodyColorWhite(&mut fu) -> fu.set_body_color(BodyColor::White);"] fn BehaviorFlightUnit_setBodyColorWhite (fu : * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit) -> () = 0x47c2bed500e066c6);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_CanFire(&mut pod).get() -> pod.can_fire();"] fn BehaviorFunnel_CanFire (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> BOOL = 0xbfc614d0e410c4a6);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ClearStopAtPos(&mut pod) -> pod.clear_stop();"] fn BehaviorFunnel_ClearStopAtPos (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x9b4f74e635dba077);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ConsumeShot(&mut pod, BOOL::FALSE, BOOL::FALSE) -> pod.consume_shot();"] fn BehaviorFunnel_ConsumeShot (pod : * mut cModel :: Behavior :: BehaviorFunnel , skip_ammo : BOOL , skip_countdown : BOOL) -> () = 0xa4e5720e5aec3f91);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_GetBulletLaunchPosition(&mut pod, &mut position) -> pod.bullet_launch_position();"] fn BehaviorFunnel_GetBulletLaunchPosition (pod : * mut cModel :: Behavior :: BehaviorFunnel , out_pos : * mut Hw :: cVec3) -> * mut Hw :: cVec3 = 0xfe6ebc68f4606cd1);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_GetProgramChargeStepProgress(&mut pod) -> pod.program_charge_progress();"] fn BehaviorFunnel_GetProgramChargeStepProgress (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> f32 = 0x4e149e9022b49a3d);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_GetShotBulletCount(&mut pod) -> pod.shot_bullet_count();"] fn BehaviorFunnel_GetShotBulletCount (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> i32 = 0x67f0741d52e0aba1);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetChargeLv1(&mut pod) -> pod.clear_charge();"] fn BehaviorFunnel_ResetChargeLv1 (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0xd4f56df1ee24fa11);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetChargeLv2(&mut pod) -> pod.clear_charge();"] fn BehaviorFunnel_ResetChargeLv2 (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x6175c5262b358e51);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetFishingState(&mut pod) -> pod.reset_fishing();"] fn BehaviorFunnel_ResetFishingState (funnel : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x9fd0953f576a0e39);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetProgram(&mut pod) -> pod.reset_program();"] fn BehaviorFunnel_ResetProgram (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x34d1ae95da35e074);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetProgramCharge(&mut pod) -> pod.reset_program_charge();"] fn BehaviorFunnel_ResetProgramCharge (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x4082377e6b33bd3f);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ScheduleProgramEnd(&mut pod) -> pod.schedule_program_end();"] fn BehaviorFunnel_ScheduleProgramEnd (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0xb19b22b03714cb58);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_SetLookAtPoint(&mut pod, &mut point) -> pod.set_look_at_point(point);"] fn BehaviorFunnel_SetLookAtPoint (pod : * mut cModel :: Behavior :: BehaviorFunnel , point : * mut Hw :: cVec3) -> () = 0xd59711e1b3f334f5);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_StartProgram(&mut pod, program, slot) -> pod.start_program(program, slot); (slot clamps to 0..=2)"] fn BehaviorFunnel_StartProgram (pod : * mut cModel :: Behavior :: BehaviorFunnel , program : Hw :: SaveData :: EPodProgram , slot : i32) -> () = 0x4a2adf80d662fcd7);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_StopAtPos(&mut pod, &mut pos) -> pod.stop_at(pos);"] fn BehaviorFunnel_StopAtPos (pod : * mut cModel :: Behavior :: BehaviorFunnel , pos : * mut Hw :: cVec3) -> () = 0xac5aefcdc7b8871f);
    ghidra_func ! (# [deprecated = "BehaviorHacking_endLock(&mut hacking) -> hacking.end_lock();"] fn BehaviorHacking_endLock (this : * mut cModel :: Behavior :: BehaviorHacking :: BehaviorHacking) -> () = 0x5a78b74bdb387ccd);
    ghidra_func ! (# [deprecated = "BehaviorHacking_startLock(&mut hacking) -> hacking.start_lock();"] fn BehaviorHacking_startLock (this : * mut cModel :: Behavior :: BehaviorHacking :: BehaviorHacking) -> () = 0xcbfbd0093ce88da8);
    ghidra_func ! (# [deprecated = "BehaviorInstance_SetupInstance(&mut inst, index, &mut pos, &mut rot, &mut scale) -> inst.setup_instance(index, &mut pos, &mut rot, &mut scale);"] fn BehaviorInstance_SetupInstance (this : * mut cModel :: Behavior :: BehaviorInstance , index : u32 , pos : * mut Math :: cVec4 , rot : * mut Math :: cVec4 , scale : * mut Math :: cVec4) -> () = 0x575d2a85e8d4b495);
    ghidra_func ! (fn BehaviorItem_Ctor (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorItem) -> * mut cModel :: Behavior :: BehaviorItem :: BehaviorItem = 0x94b97f0230c7d042);
    ghidra_func ! (# [deprecated = "BehaviorLibraryAccessPoint_vCanInteract(&mut ap) -> ap.can_interact(); // (gameext/world/access_points.rs)"] fn BehaviorLibraryAccessPoint_vCanInteract (this : * mut cModel :: Behavior :: BehaviorLibraryAccessPoint) -> bool = 0x7fda77b77bf2828e);
    ghidra_func ! (# [deprecated = "BehaviorPodLaser_SetDamageParam(&mut laser, damage_param) -> laser.set_damage_param(damage_param); // (gameext/player/pod.rs)"] fn BehaviorPodLaser_SetDamageParam (this : * mut cModel :: Behavior :: Funnel :: BehaviorPodLaser , damage_param : u32) -> () = 0x4f3feafc001f98e);
    ghidra_func ! (# [deprecated = "BehaviorPodLaser_SetOriginEntityBone(&mut laser, entity, bone_id, &mut offset) -> laser.set_origin_entity_bone(entity, bone_id, offset); // (gameext/player/pod.rs)"] fn BehaviorPodLaser_SetOriginEntityBone (this : * mut cModel :: Behavior :: Funnel :: BehaviorPodLaser , entity : * mut cModel :: Behavior :: Entity , bone_id : i32 , offset : * mut Hw :: cVec3) -> () = 0x9c1c3e79c9996294);
    ghidra_func ! (# [deprecated = "BehaviorPodLaser_SetTargetEntityBone(&mut laser, entity, bone_id, &mut offset) -> laser.set_target_entity_bone(entity, bone_id, offset); // (gameext/player/pod.rs)"] fn BehaviorPodLaser_SetTargetEntityBone (this : * mut cModel :: Behavior :: Funnel :: BehaviorPodLaser , entity : * mut cModel :: Behavior :: Entity , bone_id : i32 , offset : * mut Hw :: cVec3) -> () = 0xd94d44acb3234a21);
    ghidra_func ! (# [deprecated = "BehaviorPodLaser_SetTargetWorldPos(&mut laser, &mut world_pos) -> laser.set_target_world_pos(world_pos); // (gameext/player/pod.rs)"] fn BehaviorPodLaser_SetTargetWorldPos (this : * mut cModel :: Behavior :: Funnel :: BehaviorPodLaser , world_pos : * mut Hw :: cVec3) -> () = 0x65cd9be0f033de61);
    ghidra_func ! (# [deprecated = "BehaviorSetItem_EnterPickedUpState(&mut item) -> item.enter_picked_up_state();"] fn BehaviorSetItem_EnterPickedUpState (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorSetItem) -> () = 0xb628686bb52a69dd);
    ghidra_func ! (# [deprecated = "BehaviorSetItem_OnPickup(&mut item) -> item.on_pickup();"] fn BehaviorSetItem_OnPickup (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorSetItem) -> () = 0x848a1e398da6b6c5);
    ghidra_func ! (fn BehaviorSetItem_ctor (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorSetItem) -> * mut cModel :: Behavior :: BehaviorItem :: BehaviorSetItem = 0xfefb3d4d28a14bdd);
    ghidra_func ! (# [deprecated = "BehaviorSetItem_pick(&mut item) -> item.pick();"] fn BehaviorSetItem_pick (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorSetItem) -> () = 0x46fa5f678e756311);
    ghidra_func ! (# [deprecated = "BehaviorTransporterBa_vClearActivateRequest(&mut ap) -> ap.clear_activate_request(); // (gameext/world/access_points.rs)"] fn BehaviorTransporterBa_vClearActivateRequest (this : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorTransporterBa) -> () = 0x783409426724c10f);
    ghidra_func ! (# [deprecated = "BehaviorTransporterBa_vRequestActivate(&mut ap) -> ap.request_activate(); // (gameext/world/access_points.rs)"] fn BehaviorTransporterBa_vRequestActivate (this : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorTransporterBa) -> () = 0xc55404e89c888d77);
    ghidra_func ! (fn BehaviorWeapoin_FromHandle (handle : * mut cModel :: Entity :: EntityHandle) -> * mut cModel :: Behavior :: BehaviorWeapon = 0x3eca91c7d4386cde);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_AttachToParent(weapon, parent, stay_drawn) -> weapon.attach_to_parent(parent, stay_drawn != 0); // weapon.is_drawn() reads it back (gameext/animations/weapons.rs)"] fn BehaviorWeapon_AttachToParent (weapon : * mut cModel :: Behavior :: BehaviorWeapon , parent : * mut cModel :: Behavior :: Entity , stay_drawn : i32) -> () = 0x69f66446c832fa0c);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_EmitDisappearEffect(weapon) -> weapon.emit_disappear_effect(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_EmitDisappearEffect (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x14e32c010643c823);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_EndFlyToPoint(weapon) -> weapon.end_fly_to_point(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_EndFlyToPoint (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x3103ece8e05beb71);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_EndLaunch(weapon) -> weapon.end_launch(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_EndLaunch (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x570d7d263e96b05a);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_EndThrow(weapon) -> weapon.end_throw(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_EndThrow (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x73abcf462dc6bef6);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_PlayMotion(weapon, name, seq_name, flags, fade_secs, start_secs) -> weapon.play_motion(name, seq_name, flags, fade_secs, start_secs); // weapon.motion_name() reads the name back (gameext/animations/weapons.rs)"] fn BehaviorWeapon_PlayMotion (weapon : * mut cModel :: Behavior :: BehaviorWeapon , name : * mut crate :: c_str , seq_name : * mut crate :: c_str , flags : Animation :: Motion :: MotionNodeFlags , fade_secs : f32 , start_secs : f32) -> () = 0xa6e7370254dd96b1);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_ReleaseThrow(weapon, target, variant) -> weapon.release_throw(target.as_mut(), variant); // target: Option<&mut Entity>, null = None; weapon.throw_target() reads it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_ReleaseThrow (this : * mut cModel :: Behavior :: BehaviorWeapon , target : * mut cModel :: Behavior :: Entity , variant : u32) -> () = 0x71ddb5737e0c2fc);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_SetOwner(weapon, owner, mount_bone) -> weapon.set_owner(owner, Some(mount_bone as i16)); // None = -1, the owner's root; weapon.play_owner_clip(name, flags, fade) + weapon.follow_owner_clip() each frame keep a drawn weapon on the owner's clip (gameext/animations/weapons.rs)"] fn BehaviorWeapon_SetOwner (this : * mut cModel :: Behavior :: BehaviorWeapon , owner : * mut cModel :: Behavior :: Entity , mount_bone : i32) -> () = 0x9531074ad8b683c8);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_SetRootMotionXzScale(weapon, scale, hold_secs) -> weapon.set_root_motion_xz_scale(scale, hold_secs); // hold_secs clamped at 0; weapon.root_motion_xz_scale() and weapon.root_motion_xz_scale_secs() read it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_SetRootMotionXzScale (this : * mut cModel :: Behavior :: BehaviorWeapon , scale : f32 , hold_secs : f32) -> () = 0xbbd17d26043414b1);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_Sheathe(weapon) -> weapon.sheathe(); // (gameext/animations/weapons.rs)"] fn BehaviorWeapon_Sheathe (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0xca7b70473801e9c1);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_StartFlyToPoint(weapon, &mut target) -> weapon.start_fly_to_point(target); // target: cVec3 by value; weapon.is_flying_to_point() and weapon.flight_anchor_pos() read it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_StartFlyToPoint (this : * mut cModel :: Behavior :: BehaviorWeapon , target : * mut Hw :: cVec3) -> () = 0xfb8fa50fe36dc11d);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_StartLaunch(weapon, &mut dir) -> weapon.launch(dir); // dir: cVec3 by value; weapon.is_launched() and weapon.launch_dir() read it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_StartLaunch (this : * mut cModel :: Behavior :: BehaviorWeapon , dir : * mut Hw :: cVec3) -> () = 0x5faea6d0f81c5520);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_StartThrow(weapon) -> weapon.start_throw(); // weapon.is_thrown() reads it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_StartThrow (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x8fc628cb41306b80);
    ghidra_func ! (# [deprecated = "Behavior_InitModelWork(&mut behav, &mut model_data, has_no_meshes, &mut behav.cObj, instance_count, unique_model_data) -> behav.init_model_work(&mut model_data, instance_count, unique_model_data);"] fn Behavior_InitModelWork (behav : * mut cModel :: Behavior :: Behavior , model_data : * mut cModel :: cModelWork :: cModelData , has_no_meshes : u32 , owner : * mut cModel :: Behavior :: cObj , instance_count : i32 , unique_model_data : u32) -> BOOL = 0x27df9d07bd52cef4);
    ghidra_func ! (# [deprecated = "Behavior_LoadCollision(&mut behav, register) -> behav.load_collision(bool); // the map instance's own collision, from the `col` of its archive"] fn Behavior_LoadCollision (behav : * mut cModel :: Behavior :: Behavior , register_immediately : BOOL) -> BOOL = 0x3b32b4c802c06f56);
    ghidra_func ! (# [deprecated = "Behavior_RegisterAliasByCRC(&mut behav, crc32_ci(name)) -> behav.register_alias(name);"] fn Behavior_RegisterAliasByCRC (this : * mut cModel :: Behavior :: Behavior , crc : u32) -> () = 0xc9e3494f83c7e714);
    ghidra_func ! (# [deprecated = "Behavior_SetLayoutUserSlotBit(&mut behav, slot, set) -> behav.set_layout_user_slot_bit(slot, set);"] fn Behavior_SetLayoutUserSlotBit (this : * mut cModel :: Behavior :: Behavior , slot : i16 , on : bool) -> () = 0xdefa33f2ca28e75b);
    ghidra_func ! (# [deprecated = "Behavior_StateEquals(&mut behav, state) -> behav.state_equals(state); // (gameext/object/behaviorext.rs)"] fn Behavior_StateEquals (behav : * mut cModel :: Behavior :: Behavior , compare_state : app :: Enums :: AnimationState) -> BOOL = 0xc516e5bcd94e337f);
    ghidra_func ! (fn Behavior_ctor (this : * mut cModel :: Behavior :: Behavior) -> * mut cModel :: Behavior :: Behavior = 0x5b2ecce355e7298d);
    ghidra_func ! (# [deprecated = "Behavior_isSuspend(&mut object) -> object.is_suspended();"] fn Behavior_isSuspend (behav : * mut cModel :: Behavior :: Behavior) -> BOOL = 0xc40d76df158e985b);
    ghidra_func ! (# [deprecated = "Behavior_offCollision(&mut object) -> object.set_collision_enabled(false);"] fn Behavior_offCollision (this : * mut cModel :: Behavior :: Behavior) -> () = 0xc584f5f9f57d8817);
    ghidra_func ! (# [deprecated = "Behavior_onCollision(&mut object) -> object.set_collision_enabled(true);"] fn Behavior_onCollision (this : * mut cModel :: Behavior :: Behavior) -> () = 0x60234a2f265a45db);
    ghidra_func ! (# [deprecated = "Behavior_signal(&mut behavior, &mut state) -> behavior.signal(\"EVENT_NAME\");"] fn Behavior_signal (behav : * mut cModel :: Behavior :: Behavior , state : * mut hap :: State) -> bool = 0xed4cec8af2537eed);
    ghidra_func ! (fn BlitTextureToRenderTarget (blit : * mut Hw :: cGfxBlitResources , ctx : * mut Hw :: cGraphicContextDx11 , texture : * mut Hw :: RenderTarget :: cRenderTargetImpl , rt_index : i32 , rect : * mut Hw :: Graphics :: cResolveRect , use_alt_ps : u8) -> i32 = 0x4488c21f58521578);
    ghidra_func ! (# [deprecated = "BodyManager_CanRecordOwnBody(&mut g_BodyManager) -> BodyManagerMut::of(scene).can_record_own_body(); // (gameext/player/corpse.rs)"] fn BodyManager_CanRecordOwnBody (mgr : * mut cModel :: Behavior :: BAB :: Player :: BodyManager) -> BOOL = 0x5db15234cedace6);
    ghidra_func ! (# [deprecated = "BodyManager_ClearActiveBody(&mut g_BodyManager) -> BodyManagerMut::of(scene).clear_active_body(); // (gameext/player/corpse.rs)"] fn BodyManager_ClearActiveBody (mgr : * mut cModel :: Behavior :: BAB :: Player :: BodyManager) -> () = 0x8e8a7acbaa3ee705);
    ghidra_func ! (# [deprecated = "BodyManager_ClearSavedOwnBody(&mut g_BodyManager) -> BodyManagerMut::of(scene).clear_saved_own_body(); // (gameext/player/corpse.rs)"] fn BodyManager_ClearSavedOwnBody (mgr : * mut cModel :: Behavior :: BAB :: Player :: BodyManager) -> () = 0xfd25a1e41fa77406);
    ghidra_func ! (# [deprecated = "BodyManager_GetOwnBodyPosition(&mut g_BodyManager, &mut out) -> BodyManagerRef::of(scene).own_body_position(); // (gameext/player/corpse.rs)"] fn BodyManager_GetOwnBodyPosition (mgr : * mut cModel :: Behavior :: BAB :: Player :: BodyManager , out : * mut Math :: cVec4) -> BOOL = 0xd3cece7d480a3aa3);
    ghidra_func ! (# [deprecated = "BodyManager_IsBodyRecordingBlocked(&mut g_BodyManager) -> BodyManagerMut::of(scene).is_recording_blocked(); // (gameext/player/corpse.rs)"] fn BodyManager_IsBodyRecordingBlocked (mgr : * mut cModel :: Behavior :: BAB :: Player :: BodyManager) -> BOOL = 0xb9bd7b12a5cc1ea6);
    ghidra_func ! (# [deprecated = "BodyManager_SetActiveBody(&mut g_BodyManager, &mut handle) -> BodyManagerMut::of(scene).set_active_body(handle); // (gameext/player/corpse.rs)"] fn BodyManager_SetActiveBody (mgr : * mut cModel :: Behavior :: BAB :: Player :: BodyManager , body : * mut cModel :: Entity :: EntityHandle) -> () = 0xdaae911b69b90383);
    ghidra_func ! (# [deprecated = "BoneLookAtController_ClearLookAt(&mut ctrl) -> ctrl.clear_look_at(); // (gameext/entity/entityhandleext.rs)"] fn BoneLookAtController_ClearLookAt (this : * mut cModel :: Entity :: BoneLookAtController) -> () = 0xd5737fe7a398f53d);
    ghidra_func ! (# [deprecated = "BoneLookAtController_SetLookLimits(&mut ctrl, &mut offset, max_yaw, max_pitch, reset) -> ctrl.set_look_limits(offset, max_yaw, max_pitch, reset); // (gameext/entity/entityhandleext.rs)"] fn BoneLookAtController_SetLookLimits (this : * mut cModel :: Entity :: BoneLookAtController , base_euler_offset : * mut Math :: cVec4 , max_yaw_rad : f32 , max_pitch_rad : f32 , reset_vel : BOOL) -> () = 0x5cb25dcdf1f40315);
    ghidra_func ! (# [deprecated = "BoneLookAtController_SetLookLimitsAsymmetric(&mut ctrl, &mut offset, max_yaw, max_pitch, min_yaw, min_pitch, reset) -> ctrl.set_look_limits_asymmetric(offset, max_yaw, max_pitch, min_yaw, min_pitch, reset); // (gameext/entity/entityhandleext.rs)"] fn BoneLookAtController_SetLookLimitsAsymmetric (this : * mut cModel :: Entity :: BoneLookAtController , base_euler_offset : * mut Math :: cVec4 , max_yaw_rad : f32 , max_pitch_rad : f32 , min_yaw_rad : f32 , min_pitch_rad : f32 , reset_offset : BOOL) -> () = 0x9b68b670af843b90);
    ghidra_func ! (# [deprecated = "BuildSaveStateSnapshot(buf, 0, 0) -> capture_hap_state(hap);"] fn BuildSaveStateSnapshot (outStateText : * mut crate :: c_str , mode : i32 , chapterSelectId : i32) -> bool = 0x5bdf037aa5271bef);
    ghidra_func ! (# [deprecated = "BuildTutorialTextAt(index) -> game_globals().tutorial_text_at(index);"] fn BuildTutorialTextAt (index : i32) -> * mut crate :: c_wstr = 0x86940d5f3780cc92);
    ghidra_func ! (# [deprecated = "ButtonHelpBar_SetHelpId(&mut game_globals().g_MenuButtonHelpBar, help_id, rebuild_now as u32) -> game_globals().g_MenuButtonHelpBar.set_help_id(help_id, rebuild_now);"] fn ButtonHelpBar_SetHelpId (this : * mut UI :: ButtonHelpBar , help_id : i32 , rebuild_now : u32) -> () = 0x2c7cf2fcdcb44f82);
    ghidra_func ! (# [deprecated = "CCameraGame_SetTargetHandle(&mut cache, entity) -> camera_game.set_target(entity);"] fn CCameraGame_SetTargetHandle (cache : * mut cModel :: Entity :: CachedEntityHandle , new_target : * mut cModel :: Behavior :: Entity) -> () = 0xb7ce6041901266a6);
    ghidra_func ! (# [deprecated = "CModelDataList_FreeNode(&mut list, node) -> list.free_node(node);"] fn CModelDataList_FreeNode (pList : * mut cModel :: cModelWork :: CModelDataList , pNode : * mut cModel :: cModelWork :: cModelDataNode) -> BOOL = 0xd09c2dca010f9592);
    ghidra_func ! (# [deprecated = "CameraRequest_SetDistance(&mut req, distance) -> req.set_distance(distance); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetDistance (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , distance : f32) -> () = 0x6b12ea16bf297c88);
    ghidra_func ! (# [deprecated = "CameraRequest_SetFovy(&mut req, fovy_rad) -> req.set_fovy_rad(fovy_rad); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetFovy (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , fovy_rad : f32) -> () = 0x4291326359c56f78);
    ghidra_func ! (# [deprecated = "CameraRequest_SetOffset(&mut req, &mut offset) -> req.set_offset(offset); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetOffset (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , offset : * mut Hw :: cVec3) -> () = 0xbf068f539c071868);
    ghidra_func ! (# [deprecated = "CameraRequest_SetPosition(&mut req, &mut pos) -> req.set_position(pos); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetPosition (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , position : * mut Hw :: cVec3) -> () = 0xe2d94367c45c9fc8);
    ghidra_func ! (# [deprecated = "CameraRequest_SetRotationX(&mut req, angle_x) -> req.set_rotation_x(angle_x); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetRotationX (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , angle_x : f32) -> () = 0x722830363aa62aa8);
    ghidra_func ! (# [deprecated = "CameraRequest_SetRotationY(&mut req, angle_y) -> req.set_rotation_y(angle_y); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetRotationY (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , angle_y : f32) -> () = 0x1985875a20ba0918);
    ghidra_func ! (# [deprecated = "CameraRequest_SetRotationZ(&mut req, angle_z) -> req.set_rotation_z(angle_z); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetRotationZ (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , angle_z : f32) -> () = 0x95fae44a62fbb208);
    ghidra_func ! (# [deprecated = "CameraRequest_SetTarget(&mut req, &mut target) -> req.set_target(target); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetTarget (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , target : * mut Hw :: cVec3) -> () = 0x1270413aa53d5af8);
    ghidra_func ! (# [deprecated = "CameraRequest_SetTargetOverwrite(&mut req, &mut target) -> req.set_target_overwrite(target); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetTargetOverwrite (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , target : * mut Hw :: cVec3) -> () = 0x97f9d008c31c0445);
    ghidra_func ! (# [deprecated = "CameraRequest_SetUpVector(&mut req, &mut up) -> req.set_up(up); // (gameext/camera/ccameragameext.rs)"] fn CameraRequest_SetUpVector (this : * mut cModel :: cModelWork :: Camera :: CameraRequest , up : * mut Hw :: cVec3) -> () = 0x90e489e9479f5625);
    ghidra_func ! (# [deprecated = "CanUseRecoveryItem(&mut manager, item) -> manager.can_use_recovery_item(item);"] fn CanUseRecoveryItem (this : * mut Hw :: ItemManager , item_id : cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0x3e11fbd94fb6a554);
    ghidra_func ! (# [deprecated = "CharacterController_GetGamepadCameraBasis(&cc, &mut out) -> cc.gamepad_camera_basis(); (Some(out) while gamepad input is on)"] fn CharacterController_GetGamepadCameraBasis (cc : * mut cModel :: CharaterController :: CharacterController , out_basis : * mut Math :: Matrix4x4f) -> * mut Math :: Matrix4x4f = 0xea97b40e7f039794);
    ghidra_func ! (# [deprecated = "CharacterController_GetSelf_DestructHeldTime(&cc) -> cc.self_destruct_held_seconds();"] fn CharacterController_GetSelf_DestructHeldTime (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0xa16cf31b10af5be1);
    ghidra_func ! (# [deprecated = "CharacterController_GetTurnInput(&cc, &mut delta) -> delta = cc.camera_turn_input();"] fn CharacterController_GetTurnInput (cc : * mut cModel :: CharaterController :: CharacterController , out_turn : * mut cModel :: cModelWork :: Camera :: CamMovementDelta) -> * mut cModel :: cModelWork :: Camera :: CamMovementDelta = 0x8ca7938248201a8e);
    ghidra_func ! (# [deprecated = "CharacterController_IsCameraResetHeld(&mut cc).get() -> cc.camera_reset_held(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsCameraResetHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x8e94a9a85c00bc20);
    ghidra_func ! (# [deprecated = "CharacterController_IsCameraResetPressed(&cc) != 0 -> cc.camera_reset_pressed();"] fn CharacterController_IsCameraResetPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> i32 = 0x8a8c5095053ce601);
    ghidra_func ! (# [deprecated = "CharacterController_IsHeavyAttackBuffered(&mut cc).get() -> cc.heavy_attack_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsHeavyAttackBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x73a8093b0681635b);
    ghidra_func ! (# [deprecated = "CharacterController_IsInteractBuffered(&mut cc).get() -> cc.interact_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsInteractBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x52272d3725d0a22b);
    ghidra_func ! (# [deprecated = "CharacterController_IsInteractHeld(&cc).get() -> cc.interact_held();"] fn CharacterController_IsInteractHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0xc51fe965a703b9ea);
    ghidra_func ! (# [deprecated = "CharacterController_IsJumpBuffered(&mut cc).get() -> cc.jump_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsJumpBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x6fa5446ea2421847);
    ghidra_func ! (# [deprecated = "CharacterController_IsLightAttackBuffered(&mut cc).get() -> cc.light_attack_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLightAttackBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0xfb20c6ff29dcdac4);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnHeld(&mut cc).get() -> cc.lock_on_held(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLockOnHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x282515e6ce13236d);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnSwitchLeftPressed(&mut cc).get() -> cc.lock_on_switch_left_pressed(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLockOnSwitchLeftPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x57f0b79f3fb86e90);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnSwitchPressed(&cc).get() -> cc.lock_on_switch_pressed();"] fn CharacterController_IsLockOnSwitchPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x9a8d3ea246144dc7);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnSwitchRightPressed(&mut cc).get() -> cc.lock_on_switch_right_pressed(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLockOnSwitchRightPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x661b43de36b1cad0);
    ghidra_func ! (# [deprecated = "CharacterController_IsPodProgramBuffered(&mut cc).get() -> cc.pod_program_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsPodProgramBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x82d8b1d2e38aa410);
    ghidra_func ! (# [deprecated = "CharacterController_IsPodProgramHeld(&cc) != 0 -> cc.pod_program_held();"] fn CharacterController_IsPodProgramHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> cModel :: CharaterController :: HeldFlags = 0x500ffab2922977dd);
    ghidra_func ! (# [deprecated = "CharacterController_IsSelf_DestructHeld(&mut cc).get() -> cc.self_destruct_held(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsSelf_DestructHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0xe7e1f2d3bf807326);
    ghidra_func ! (# [deprecated = "CharacterController_IsShooting(&cc) -> cc.is_shooting();"] fn CharacterController_IsShooting (cc : * mut cModel :: CharaterController :: CharacterController) -> cModel :: CharaterController :: HeldFlags = 0x6c9e44be9e7203e0);
    ghidra_func ! (# [deprecated = "CharacterController_SetControlledPlayer(&mut cc, pl0000) -> cc.set_controlled_player(pl0000);"] fn CharacterController_SetControlledPlayer (cc : * mut cModel :: CharaterController :: CharacterController , character : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> () = 0xdb71f1dbdba5a385);
    ghidra_func ! (# [deprecated = "CharacterController_SetPressBufferFrames(&mut cc, frames) -> cc.set_press_buffer_frames(frames);"] fn CharacterController_SetPressBufferFrames (cc : * mut cModel :: CharaterController :: CharacterController , frames : i32) -> () = 0x3ec4ccb592d5d57c);
    ghidra_func ! (# [deprecated = "CharacterController_ctor(&mut cc) -> CharacterController::new();"] fn CharacterController_ctor (cc : * mut cModel :: CharaterController :: CharacterController) -> * mut cModel :: CharaterController :: CharacterController = 0xdc644bb937f3dfc3);
    ghidra_func ! (# [deprecated = "ClusterAlbedoData_InitialiseAlbedoBufferFromTexture(entry.p_mwm, entry.p_caw_cluster_albedo, &mut desc) -> entry.initialise_albedo_buffer(&mut desc);"] fn ClusterAlbedoData_InitialiseAlbedoBufferFromTexture (material_workspace : * mut () , cluster_albedo_workspace : * mut () , texture_params : * mut Effect :: Enlighten :: EnlightenAlbedoBufferDesc , flag : i32 , albedo_buffer : * mut ()) -> u32 = 0x16624cc5e84e87ed);
    ghidra_func ! (# [deprecated = "CoCreateGuidWrapper(&mut guid) -> Geo_GeoGuid::create();"] fn CoCreateGuidWrapper (out : * mut Effect :: Enlighten :: Geo_GeoGuid) -> * mut Effect :: Enlighten :: Geo_GeoGuid = 0x371bdd8dc3417884);
    ghidra_func ! (fn ComputeGridXZ (out_vec : * mut Hw :: cVec3 , q : * mut i32 , r : * mut i32 , in_pos_xz : * mut Math :: cVec4) -> () = 0xea042e63849d3bab);
    ghidra_func ! (# [deprecated = "ConvertLocalizationToWchar(&mut game_globals().g_TextLoadManager, hash, bank) -> game_globals().g_TextLoadManager.localize(hash, bank);"] fn ConvertLocalizationToWchar (this : * mut Hw :: TextLoadManager , hash : u32 , index : u32) -> * mut crate :: c_wstr = 0x1aaf51406364a173);
    ghidra_func ! (# [deprecated = "CreateComputeShaderFromBlob(&mut mgr.m_ComputeShader, blob, size) + ring Recreate loop -> select_cube_tex_manager.init_buffers(blob, size, slot_count); (cSelectCubeTexManager::Init)"] fn CreateComputeShaderFromBlob (outSlot : * mut Hw :: Graphics :: cOwningResourceSlot , pShaderBytes : * mut () , nShaderSize : u32) -> i32 = 0xd1ba153d12ac4dbc);
    ghidra_func ! (# [deprecated = "CreateConstantBufferWithData(&mut slot, &mut data, size_of(data), &mut heap) -> slot.create_with_data(&mut data, &mut heap);"] fn CreateConstantBufferWithData (slot : * mut Hw :: Graphics :: cConstantBufferSlot , initialData : * mut () , byteSize : u32 , heap : * mut Hw :: cHeapInfo) -> u32 = 0xdd7b3c2f298b5527);
    ghidra_func ! (# [deprecated = "CreateFixedSizeDepthSurface(&mut container, w, h, msaa, stencil_format, stencil_mode, 0) -> container.create_fixed_size(w, h, msaa, stencil_format != 0, stencil_mode);"] fn CreateFixedSizeDepthSurface (container : * mut Hw :: Graphics :: DepthSurfaceContainer , uWidth : u32 , uHeight : u32 , iMsaaLevelIndex : i32 , bUseStencilFormat : u32 , uStencilMode : u32 , uUnknown0x1c : u32) -> BOOL = 0x72b11b233498b912);
    ghidra_func ! (# [deprecated = "CreatePixelShaderFromBytecode(&mut handle, bytes, len) -> handle.create_pixel_shader(bytes);"] fn CreatePixelShaderFromBytecode (outHandle : * mut Hw :: Graphics :: cShaderHandle , pBytecode : * mut () , uByteSize : u64) -> BOOL = 0x4d4d84d6cdbbd759);
    ghidra_func ! (fn CreateSceneStateNameFromString (scene_State : * mut hap :: SceneState , scene_state_name : * mut crate :: c_str) -> * mut hap :: SceneState = 0x53a3ab5ab7317649);
    ghidra_func ! (# [deprecated = "CreateSoundEventAtPosition(name, &mut position, null_mut(), -1, SoundEventFlags::SOUND_EVENT_FLAG_NONE) -> WorldSound::play(scene, name, position); // position: cVec3 with w 1; None where the raw call returns 0 (gameext/audio/world_sound.rs)"] fn CreateSoundEventAtPosition (soundName : * mut crate :: c_str , position : * mut Math :: cVec4 , source : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , boneIdx : i32 , flags : cModel :: Behavior :: SoundEventFlags) -> u32 = 0x7e3854121f639c26);
    ghidra_func ! (# [deprecated = "CreateTextureResourceFromDesc(&mut texture, &mut desc) -> texture.create_from_desc(&mut desc);"] fn CreateTextureResourceFromDesc (texture : * mut Hw :: Graphics :: cTexture , desc : * mut Hw :: Texture :: Request :: TextureDesc) -> i32 = 0xe37e2c6e72add7f3);
    ghidra_func ! (fn CreateUILayerByID (cup : * mut UI :: cUIParts , param_2 : * mut UI :: cUICtrlImpl , entry_1_index : u32 , uid_header : * mut UI :: UIDHeader , heap : * mut Hw :: cHeapInfo , param_6 : u8) -> BOOL = 0xcce2bcc42680120c);
    ghidra_func ! (# [deprecated = "CurveMixin_IsCurveClosed(&mut curve) -> curve.is_closed();"] fn CurveMixin_IsCurveClosed (this : * mut hap :: BezierCurveMixin) -> bool = 0x9cef7ea88df3d848);
    ghidra_func ! (# [deprecated = "CurveMixin_IsCurveRoundTrip(&mut curve) -> curve.is_round_trip();"] fn CurveMixin_IsCurveRoundTrip (this : * mut hap :: BezierCurveMixin) -> bool = 0x70e57e82f069ab5d);
    ghidra_func ! (# [deprecated = "DeathManager_Start() -> PlayerDeathMut::of(scene).start(); // the wrapper does nothing and returns false while a death sequence runs (gameext/player/player_death.rs)"] fn DeathManager_Start () -> () = 0x88bc6c7497856b75);
    ghidra_func ! (fn DestroyRenderTargetContainer (container : * mut Hw :: Graphics :: RenderTargetImplContainer) -> * mut Hw :: Graphics :: RenderTargetImplContainer = 0x75a7a5caf3f4d06f);
    ghidra_func ! (# [deprecated = "DeteleLayouts(&mut ld, incremental) -> ld.delete_layouts(bool);"] fn DeteleLayouts (ld : * mut hap :: LayoutData , incremental : u32) -> () = 0xb5b9127a7b88d474);
    ghidra_func ! (fn DialogUI_GetDialogResult (dialogId : i32) -> UI :: DialogResult = 0xd281c3d8f7c4369a);
    ghidra_func ! (fn DialogUI_WorkWhite_Hide (dialog_handle : i32) -> () = 0x18e7a9d13324aa7e);
    ghidra_func ! (# [deprecated = "DidMouseMoveWithoutClick().get() -> game_globals().did_mouse_move_without_click();"] fn DidMouseMoveWithoutClick () -> BOOL = 0x514ce0f8516083c1);
    ghidra_func ! (# [deprecated = "DisableMapGrid(slot) -> release_grid(scene, slot);"] fn DisableMapGrid (slot_index : i32) -> BOOL = 0x200a2e63129993d6);
    ghidra_func ! (fn DrawTexturedQuadWithViewport (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , source : * mut Hw :: Graphics :: cTargetTexture , constantBuffer : * mut Hw :: Graphics :: cConstantBufferSlot , viewportX : f32 , viewportY : f32 , viewportWidth : f32 , viewportHeight : f32 , blendMode : i32 , useDirectBlendIndex : i32 , useClampSampler : i32 , shaderVariant : u32 , applyDepthState : i32 , useFlippedQuad : i32 , useAlternateRasterState : i32) -> () = 0x238b9ad927a115f4);
    ghidra_func ! (# [deprecated = "DropDataManager_GetActiveDropCount() -> active_drop_count(scene); // (gameext/world/world_items.rs)"] fn DropDataManager_GetActiveDropCount () -> u64 = 0xd3162a696c74b853);
    ghidra_func ! (# [deprecated = "DropDataManager_HasActiveDropWithinRadius(&mut pos, radius).get() -> has_active_drop_within_radius(scene, pos, radius); // (gameext/world/world_items.rs)"] fn DropDataManager_HasActiveDropWithinRadius (pos : * mut Math :: cVec4 , radius : f32) -> BOOL = 0xc9b8ac3363a54e7a);
    ghidra_func ! (# [deprecated = "DropDataManager_ResetPickupCount() -> reset_drop_pickup_count(scene); // (gameext/world/world_items.rs)"] fn DropDataManager_ResetPickupCount () -> () = 0xc779e34b41c690e1);
    ghidra_func ! (# [deprecated = "DxgiFormatBytesPerPixel(format) -> dxgi_format_bytes_per_pixel(format); (gameext/hw/graphics/texture.rs)"] fn DxgiFormatBytesPerPixel (format : crate :: DXGI_FORMAT) -> i32 = 0x6228a370638177e1);
    ghidra_func ! (# [deprecated = "DynamicVec3Array_Parse(&mut arc, &mut values) -> arc.read_vec3_array(&mut values);"] fn DynamicVec3Array_Parse (archive : * mut lib :: Archive , pValues : * mut crate :: generics :: DynamicArray < Hw :: cVec3 >) -> bool = 0x752126d79a60ab7);
    ghidra_func ! (# [deprecated = "EffectArea_ClearAreaFlags(room, area_no) -> effect_area::clear_effect_area_request(room, area_no);"] fn EffectArea_ClearAreaFlags (filter_phase_group : i32 , area_index : u16) -> () = 0x39833ee70369b849);
    ghidra_func ! (# [deprecated = "EffectArea_SetAreaActive(room, area_no, active, instant) -> effect_area::set_effect_area_active(room, area_no, active, instant);"] fn EffectArea_SetAreaActive (filter_phase_group : i32 , area_index : u16 , active : i32 , instant : i32) -> () = 0x9d740626612a04fe);
    ghidra_func ! (fn EffectContainerId_GetObjIdAsString (buffer : * mut crate :: c_str , buffer_len : u64 , container : * mut Effect :: EffectContainerId) -> i32 = 0x80cb04106ee890ba);
    ghidra_func ! (# [deprecated = "renamed to ParticleSocket_CreateController"] fn EffectHandle_SetParticleSocket (this : * mut Effect :: ParticleSocket) -> BOOL = 0x18731cf94da946f9);
    ghidra_func ! (fn EffectResourceEntry_Allocate () -> * mut Hw :: EffectResourceEntry = 0x8ff22841dde03b26);
    ghidra_func ! (fn EffectResourceEntry_InsertIntoBTree (unused : * mut Hw :: EffectResourceEntry , entry : * mut Hw :: EffectResourceEntry) -> i32 = 0xc1da5466249c7f12);
    ghidra_func ! (# [deprecated = "EffectResourceId_EffFileExists(&mut id) -> id.file_exists(); // EffectResourceId::grid_effect(grid_nr) builds the kind-6 id"] fn EffectResourceId_EffFileExists (param_1 : * mut Effect :: EffectContainerId) -> BOOL = 0x343fb5a8d097a99);
    ghidra_func ! (# [deprecated = "renamed to EffectContainerId_FindInEntryTree"] fn EffectResourceId_Find (container : * mut Effect :: EffectContainerId) -> * mut Hw :: EffectResourceEntry = 0x6a5a76ce3272068f);
    ghidra_func ! (# [deprecated = "EffectResourceId_RegisterSimple(&mut id) -> id.register_simple();"] fn EffectResourceId_RegisterSimple (id : * mut Effect :: EffectContainerId) -> () = 0x3364ec8341918f19);
    ghidra_func ! (# [deprecated = "renamed to Effect_ControllerBase_DestroyAllEffects"] fn Effect_ControllerBase_Destroy (this : * mut Effect :: ControllerBase) -> () = 0x3292424a2030c16c);
    ghidra_func ! (# [deprecated = "renamed to Effect_ControllerBase_AddEffect"] fn Effect_ControllerBase_add_to_effect_chain (this : * mut Effect :: ControllerBase , esp : * mut Effect :: cEspBase) -> () = 0xa5b4eb7a961a584c);
    ghidra_func ! (# [deprecated = "renamed to ParticleSocket_FadeOutAreaEffects"] fn Effect_ControllerNormalImpl_disable (this : * mut Effect :: ParticleSocket , area_data : * mut Effect :: EffectAreaScrPlayerData , fade_length : f32) -> () = 0x94a8c6787180b381);
    ghidra_func ! (fn Effect_NodeFree (unused : u64 , node : * mut Hw :: EffectNode) -> i32 = 0x288c286fcfa6d88b);
    ghidra_func ! (fn Effect_NodeTreeInsert (tree_root : * mut * mut Hw :: EffectNode , node : * mut Hw :: EffectNode) -> i32 = 0xf0b0f8e88762a0ed);
    ghidra_func ! (# [deprecated = "EmBaseManagerImplement_vHasControlledEnemy(&mut mgr, null_mut()) -> mgr.has_tracked_enemy();"] fn EmBaseManagerImplement_vHasControlledEnemy (this : * mut cModel :: Behavior :: EmBase :: EmBaseManagerImplement , unused : * mut cModel :: Behavior :: EmBase :: EmBase) -> i32 = 0x37f3aa88a0b8fe31);
    ghidra_func ! (# [deprecated = "EmBaseManagerImplement_vIsHijacked(&mut mgr, &mut em) -> mgr.is_hijacked(em);"] fn EmBaseManagerImplement_vIsHijacked (this : * mut cModel :: Behavior :: EmBase :: EmBaseManagerImplement , em : * mut cModel :: Behavior :: EmBase :: EmBase) -> i32 = 0xb42396082eb7b0ba);
    ghidra_func ! (# [deprecated = "EmBase_ApplyCombustEffect(&mut em, seconds) -> em.apply_combust_effect(seconds);"] fn EmBase_ApplyCombustEffect (this : * mut cModel :: Behavior :: EmBase :: EmBase , seconds : f32) -> () = 0x2b153e73fd891dfe);
    ghidra_func ! (# [deprecated = "EmBase_ApplyStunEffect(&mut em, seconds) -> em.apply_stun_effect(seconds);"] fn EmBase_ApplyStunEffect (this : * mut cModel :: Behavior :: EmBase :: EmBase , seconds : f32) -> () = 0x637f1030db024151);
    ghidra_func ! (# [deprecated = "EmBase_CalculateDamage(&mut enemy, base_damage, level_difference) -> enemy.calculate_damage(base_damage, level_difference);"] fn EmBase_CalculateDamage (this : * mut cModel :: Behavior :: EmBase :: EmBase , base_dmg : i32 , level_diff : i32) -> i32 = 0x85c6f76d08a489f0);
    ghidra_func ! (# [deprecated = "EmBase_CanBeStunned(&em).get() -> em.can_be_stunned();"] fn EmBase_CanBeStunned (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> BOOL = 0x6fc495fb349dc88b);
    ghidra_func ! (# [deprecated = "EmBase_CanBeTaunted(&mut em) -> em.can_be_taunted();"] fn EmBase_CanBeTaunted (enemy : * mut cModel :: Behavior :: EmBase :: EmBase) -> BOOL = 0x5b36458c1695cc05);
    ghidra_func ! (# [deprecated = "EmBase_ClearHateTarget(&mut enemy) -> enemy.clear_hate_target();"] fn EmBase_ClearHateTarget (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xa9d19b34a4d7fb3e);
    ghidra_func ! (# [deprecated = "EmBase_EndVoltEffect(&mut em) -> em.end_volt_shock();"] fn EmBase_EndVoltEffect (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xda90048554738432);
    ghidra_func ! (# [deprecated = "EmBase_GetCharacterController(&em) -> em.character_controller(); (em.character_controller_mut() for a mutable one)"] fn EmBase_GetCharacterController (emb : * mut cModel :: Behavior :: EmBase :: EmBase) -> * mut cModel :: CharaterController :: CharacterController = 0xafd2c35ccdf7dc29);
    ghidra_func ! (# [deprecated = "EmBase_IsVoltEffectActive(&em).get() -> em.is_volt_shocked();"] fn EmBase_IsVoltEffectActive (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> BOOL = 0xae4c9e8887aea0e0);
    ghidra_func ! (# [deprecated = "EmBase_KillAfterHackOver(&mut em) -> em.kill_after_hack_over();"] fn EmBase_KillAfterHackOver (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x4e89c814a5c0027d);
    ghidra_func ! (# [deprecated = "EmBase_OnAccBoostHijacked(&mut enemy, &mut player) -> enemy.on_accessory_hijacked(&mut player);"] fn EmBase_OnAccBoostHijacked (this : * mut cModel :: Behavior :: EmBase :: EmBase , player_entity : * mut cModel :: Behavior :: Entity) -> () = 0x24b74e32d0d7d13e);
    ghidra_func ! (# [deprecated = "EmBase_OnHijacked(&mut em, &mut player_handle, hack_type) -> em.on_hijacked(&mut player_handle, hack_type);"] fn EmBase_OnHijacked (this : * mut cModel :: Behavior :: EmBase :: EmBase , player_handle : * mut cModel :: Entity :: EntityHandle , hack__type : i32) -> () = 0xe0eb45a53b9b7bb2);
    ghidra_func ! (# [deprecated = "EmBase_ResetRecoveryCollisionPositions(&mut em, &mut pos) -> em.reset_recovery_collision_positions(pos); // (gameext/enemy/em_base.rs)"] fn EmBase_ResetRecoveryCollisionPositions (this : * mut cModel :: Behavior :: EmBase :: EmBase , pos : * mut Math :: cVec4) -> () = 0xb414eee0048f6271);
    ghidra_func ! (# [deprecated = "EmBase_SetHateTarget(&mut em, &mut source) -> em.set_hate_target(&mut source);"] fn EmBase_SetHateTarget (this : * mut cModel :: Behavior :: EmBase :: EmBase , source : * mut cModel :: Behavior :: cObj) -> () = 0x39c94c4cf355b20d);
    ghidra_func ! (# [deprecated = "EmBase_SetMoveLockTimer(&mut enemy, duration) -> enemy.lock_movement_for(duration);"] fn EmBase_SetMoveLockTimer (this : * mut cModel :: Behavior :: EmBase :: EmBase , seconds : f32) -> () = 0xb0a7e6da4da1e73d);
    ghidra_func ! (# [deprecated = "EmBase_SetTargetHandle(&mut enemy, &mut target) -> enemy.set_target(target);"] fn EmBase_SetTargetHandle (this : * mut cModel :: Behavior :: EmBase :: EmBase , target : * mut cModel :: Entity :: EntityHandle) -> () = 0x86d800e222f617bf);
    ghidra_func ! (# [deprecated = "EmBase_SetupViewerPlacement(&mut em) -> em.setup_viewer_placement();"] fn EmBase_SetupViewerPlacement (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xf16995325587447c);
    ghidra_func ! (# [deprecated = "EmBase_TickAnimWithRootMotion(em, anim_speed, xz, y, turn) -> em.tick_anim_with_root_motion(anim_speed, xz, y, turn);"] fn EmBase_TickAnimWithRootMotion (this : * mut cModel :: Behavior :: EmBase :: EmBase , anim_speed : f32 , xz_move_scale : f32 , y_move_scale : f32 , turn_scale : f32) -> () = 0x965915d08ea4324c);
    ghidra_func ! (# [deprecated = "EmBase_TryEnterStunState(&mut em).get() -> em.try_enter_stun();"] fn EmBase_TryEnterStunState (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> BOOL = 0xa9056df1fdb6bd2d);
    ghidra_func ! (# [deprecated = "EmBase_TryNotice(&mut em) -> em.try_notice();"] fn EmBase_TryNotice (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x104149f72fac38fa);
    ghidra_func ! (# [deprecated = "EmBase_activate_taunt(&mut em, mult) -> em.activate_taunt(mult);"] fn EmBase_activate_taunt (this : * mut cModel :: Behavior :: EmBase :: EmBase , taunt_multiplier : f32) -> () = 0x8611914360ba12fe);
    ghidra_func ! (# [deprecated = "EmBase_changeEnemy(&mut enemy) -> enemy.set_hostile(true);"] fn EmBase_changeEnemy (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xb57e6bdbb4b0b685);
    ghidra_func ! (# [deprecated = "EmBase_changeNPC(&mut enemy) -> enemy.set_hostile(false);"] fn EmBase_changeNPC (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x667086f397425cd2);
    ghidra_func ! (# [deprecated = "EmBase_clearDispHpBar(&mut enemy) -> enemy.hide_health_bar();"] fn EmBase_clearDispHpBar (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x49b79eb857fcb628);
    ghidra_func ! (fn EmBase_ctor (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> * mut cModel :: Behavior :: EmBase :: EmBase = 0x9da4542fd2ec1ede);
    ghidra_func ! (# [deprecated = "EmBase_endCoverBoar(&mut em) -> em.end_cover_boar(); // (gameext/enemy/em_base.rs)"] fn EmBase_endCoverBoar (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x3364df154c64d5b1);
    ghidra_func ! (# [deprecated = "EmBase_endSleep(&mut enemy) -> enemy.wake();"] fn EmBase_endSleep (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x35f99ad1494cbe16);
    ghidra_func ! (# [deprecated = "EmBase_goRomeoJuliet(&mut em) -> em.goRomeoJuliet();"] fn EmBase_goRomeoJuliet (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xd068a8985f77eabb);
    ghidra_func ! (# [deprecated = "EmBase_offAlwaysSuperArmor(&mut enemy) -> enemy.set_super_armor(false);"] fn EmBase_offAlwaysSuperArmor (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x71e9df7b49bca5fb);
    ghidra_func ! (# [deprecated = "EmBase_offHackingEnable(&mut enemy) -> enemy.set_hacking_enabled(false);"] fn EmBase_offHackingEnable (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x35f023d8d067e135);
    ghidra_func ! (# [deprecated = "EmBase_onAlwaysSuperArmor(&mut enemy) -> enemy.set_super_armor(true);"] fn EmBase_onAlwaysSuperArmor (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xc13c53db8e494e38);
    ghidra_func ! (# [deprecated = "EmBase_onHackingEnable(&mut enemy) -> enemy.set_hacking_enabled(true);"] fn EmBase_onHackingEnable (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x1721cad4d3dad619);
    ghidra_func ! (# [deprecated = "EmBase_setDieRtn(&mut enemy) -> enemy.set_die_rtn();"] fn EmBase_setDieRtn (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x17e755de7ca848e3);
    ghidra_func ! (# [deprecated = "EmBase_setSandAppearWaitClear(&mut em) -> em.clear_sand_appear_wait(); // (gameext/enemy/em_base.rs)"] fn EmBase_setSandAppearWaitClear (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xfc2b6e828e8ad41);
    ghidra_func ! (# [deprecated = "EmBase_startSlide(&mut em) -> em.start_slide(); // (gameext/enemy/em_base.rs)"] fn EmBase_startSlide (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x96142c3026472926);
    ghidra_func ! (# [deprecated = "EmBase_stopRomeoJuliet(&mut em) -> em.stopRomeoJuliet();"] fn EmBase_stopRomeoJuliet (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x720d86ad5cb47ddc);
    ghidra_func ! (# [deprecated = "EmBase_update_bounds(em) -> em.update_bounds(); // (gameext/enemy/em_base.rs)"] fn EmBase_update_bounds (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xba84a295a0e51ba1);
    ghidra_func ! (# [deprecated = "EmBase_vSearchOn(&mut em, true) -> em.search_on(); // (gameext/enemy/enemy_ai.rs)"] fn EmBase_vSearchOn (this : * mut cModel :: Behavior :: EmBase :: EmBase , enable : bool) -> bool = 0xdd8f77429544adcc);
    ghidra_func ! (# [deprecated = "EmBase_vUpdateCameraAlpha(&mut em) -> em.update_camera_alpha();"] fn EmBase_vUpdateCameraAlpha (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x1ff526336b65aace);
    ghidra_func ! (# [deprecated = "EnableMapSystem(enabled) -> set_map_system_enabled(bool); // BOOL param, full 4 bytes"] fn EnableMapSystem (enabled : u32) -> BOOL = 0x86972298d1730d56);
    ghidra_func ! (# [deprecated = "EnlightenCommandRing_Alloc(&mut handle, &mut worker.m_CommandRing, size, align) + EnlightenCommandRing_Commit(&mut handle) + GeoEvent_Signal(&mut worker.m_WakeEvent, true) -> worker.push(cmd); (EnlCmd_*::new/set_* constructors, gameext/enlighten/commands.rs)"] fn EnlightenCommandRing_Alloc (handle : * mut Effect :: Enlighten :: EnlightenCommandRingHandle , ring : * mut Effect :: Enlighten :: EnlightenCommandRing , size : i32 , align : u32) -> * mut Effect :: Enlighten :: EnlightenCommandRingHandle = 0xd61d44f55a9e3f8a);
    ghidra_func ! (# [deprecated = "EnlightenCommandRing_Alloc(&mut handle, &mut worker.m_CommandRing, size, align) + EnlightenCommandRing_Commit(&mut handle) + GeoEvent_Signal(&mut worker.m_WakeEvent, true) -> worker.push(cmd); (EnlCmd_*::new/set_* constructors, gameext/enlighten/commands.rs)"] fn EnlightenCommandRing_Commit (handle : * mut Effect :: Enlighten :: EnlightenCommandRingHandle) -> () = 0xacfbefc7a606916f);
    ghidra_func ! (# [deprecated = "EnlightenDynamicObjectInput_ctor(&mut input) -> EnlightenDynamicObjectInput::new(guid, bounds_min, bounds_max);"] fn EnlightenDynamicObjectInput_ctor (this : * mut Effect :: Enlighten :: EnlightenDynamicObjectInput) -> * mut Effect :: Enlighten :: EnlightenDynamicObjectInput = 0x64e752e54fb63c1b);
    ghidra_func ! (# [deprecated = "EnlightenManagerInner_UnloadGridScene(&mut mgr, obj_id, grid_nr) -> mgr.unload_grid_scene(obj_id, grid_nr);"] fn EnlightenManagerInner_UnloadGridScene (this : * mut Hw :: GameBoot :: EnlightenManagerInner , obj_id : app :: Enums :: eObj , grid_nr : i32) -> () = 0x31e0aa6b673e1a0b);
    ghidra_func ! (# [deprecated = "EnlightenManager_ParseEnlMeta(path, ext_info, grid_nr) -> EnlightenGridScene::parse(&path, ext_info, grid_nr);"] fn EnlightenManager_ParseEnlMeta (path : * mut crate :: c_str , grid_ext_info : * mut Hw :: cFmerge , grid_nr : i32) -> * mut Effect :: Enlighten :: Manager :: EnlightenGridScene = 0x109061bce7e415dd);
    ghidra_func ! (# [deprecated = "EnlightenManager_ParseRssVolumes(path) -> EnlightenRssVolumes::parse(&path);"] fn EnlightenManager_ParseRssVolumes (path : * mut crate :: c_str) -> * mut Effect :: Enlighten :: Manager :: EnlightenRssVolumes = 0xf9537724175542a8);
    ghidra_func ! (# [deprecated = "EnlightenMeta_Free(scene, 1) -> scene.free();"] fn EnlightenMeta_Free (scene : * mut Effect :: Enlighten :: Manager :: EnlightenGridScene , free_self : i32) -> () = 0xc78ecf8bebc6850c);
    ghidra_func ! (fn Enlighten_CpuDynamicObject_SetTransform (this : * mut () , transform : * mut Math :: Matrix4x4f) -> () = 0xe0e500310ad05521);
    ghidra_func ! (# [deprecated = "Enlighten_CreateMultithreadCpuUpdateManager(&mut props, logger) -> Enlighten_IUpdateManager::create_multithread_cpu(&mut props, logger);"] fn Enlighten_CreateMultithreadCpuUpdateManager (properties : * mut Effect :: Enlighten :: Enlighten_MultithreadCpuUpdateManagerProperties , logger : * mut ()) -> * mut Effect :: Enlighten :: Enlighten_IUpdateManager = 0x90040548869d49e3);
    ghidra_func ! (fn Enlighten_EnlCubeMap_SetInputTextures (cube_map : * mut () , params : * mut ()) -> () = 0x3497ce00a34e7585);
    ghidra_func ! (fn Enlighten_EnlCubeMap_SetLightGuid (cube_map : * mut () , guid : * mut Effect :: Enlighten :: Geo_GeoGuid) -> () = 0x65c748feca3bfe68);
    ghidra_func ! (fn Enlighten_EnlCubeMap_SetUpdatePeriod (cube_map : * mut () , period : i32) -> () = 0x18e8e9e168db10a8);
    ghidra_func ! (fn Enlighten_EnlProbeSet_SetUpdatePeriod (probe_set : * mut () , period : i32) -> u64 = 0xe951ec0e87fa5578);
    ghidra_func ! (fn Enlighten_EnlSystem_CallVSlot8 (system : * mut () , params : * mut ()) -> () = 0x7828f5d09bf459fd);
    ghidra_func ! (fn Enlighten_EnlSystem_SetFloat48 (system : * mut () , value : f32) -> () = 0x8d714893a3d29d45);
    ghidra_func ! (fn Enlighten_EnlSystem_SetLightGuid (system : * mut () , guid : * mut Effect :: Enlighten :: Geo_GeoGuid) -> () = 0xb9baee3ba7199a48);
    ghidra_func ! (fn Enlighten_EnlSystem_SetUpdatePeriod (system : * mut () , period : i32) -> () = 0x49cded537e89e15f);
    ghidra_func ! (# [deprecated = "Enlighten_IUpdateManager_EnqueueRemoveDynamicObjects(mgr, count) -> mgr.enqueue_remove_dynamic_objects(count);"] fn Enlighten_IUpdateManager_EnqueueRemoveDynamicObjects (this : * mut Effect :: Enlighten :: Enlighten_IUpdateManager , count : i32) -> () = 0x243e64470e42e80a);
    ghidra_func ! (# [deprecated = "Enlighten_IUpdateManager_EnqueueSetDynamicObjectTransform(mgr, &mut guid, &mut member, &mut matrix) -> mgr.enqueue_set_dynamic_object_transform(&mut guid, &mut member, &mut matrix);"] fn Enlighten_IUpdateManager_EnqueueSetDynamicObjectTransform (this : * mut Effect :: Enlighten :: Enlighten_IUpdateManager , dynamicObjectGuid : * mut Effect :: Enlighten :: Geo_GeoGuid , cb_functor : * mut () , worldTransform : * mut Math :: Matrix4x4f) -> () = 0x1468cbf188521276);
    ghidra_func ! (# [deprecated = "Enlighten_InputLightFalloffTable_ctor(GeoMemory_Alloc(0x40, 4, ..)) -> Enlighten_InputLightFalloffTable::create();"] fn Enlighten_InputLightFalloffTable_ctor (this : * mut Effect :: Enlighten :: Enlighten_InputLightFalloffTable) -> * mut Effect :: Enlighten :: Enlighten_InputLightFalloffTable = 0x8d2dc8f2b2e677b3);
    ghidra_func ! (# [deprecated = "EntityHandle_Destroy(entity) -> entity.destroy(); — or handle.destroy_entity(); (with EntityHandle_Reset)"] fn EntityHandle_Destroy (entity : * mut cModel :: Behavior :: Entity) -> () = 0x8018dd4ebe861eb5);
    ghidra_func ! (fn EntityHandle_GetBehaviorIfLoaded (ei : * mut cModel :: Behavior :: Entity) -> * mut cModel :: Behavior :: Behavior = 0x3f3d939facacec70);
    ghidra_func ! (# [deprecated = "EntityHandle_GetExLockOn(&mut handle) -> handle.get_ex_lockon();"] fn EntityHandle_GetExLockOn (handle : * mut cModel :: Entity :: EntityHandle) -> * mut cModel :: BehaviorEx :: ExLockOn = 0xc1a411368480c2d7);
    ghidra_func ! (fn EntityHandle_GetExLockon (ei : * mut cModel :: Behavior :: Entity) -> * mut cModel :: BehaviorEx :: ExLockOn = 0x3ffe6e9bcb70e577);
    ghidra_func ! (# [deprecated = "EntityHandle_GetExWeaponInfo(&mut handle) -> handle.get_ex_weapon_info(); // (gameext/entity/entityhandleext.rs)"] fn EntityHandle_GetExWeaponInfo (handle : * mut cModel :: Entity :: EntityHandle) -> * mut cModel :: BehaviorEx :: ExWeaponInfo = 0x8d14d86d9d96622e);
    ghidra_func ! (# [deprecated = "EntityHandle_GetHandlePtr(entity) -> &mut entity.handle; (it returns `&ei->handle`; copying: `dst = entity.handle`)"] fn EntityHandle_GetHandlePtr (ei : * mut cModel :: Behavior :: Entity) -> * mut cModel :: Entity :: EntityHandle = 0x2c6403c178a50a80);
    ghidra_func ! (# [deprecated = "EntityHandle_RequestHpGauge(&mut handle, with_warning) -> handle.request_hp_gauge(with_warning != 0);"] fn EntityHandle_RequestHpGauge (handle : * mut cModel :: Entity :: EntityHandle , with_warning : BOOL) -> () = 0x457dc60c61c79b74);
    ghidra_func ! (# [deprecated = "EntityHandle_Reset(&mut handle) -> handle.reset();"] fn EntityHandle_Reset (handle : * mut cModel :: Entity :: EntityHandle) -> () = 0x6957470955dab5f7);
    ghidra_func ! (# [deprecated = "EntityHandle_ShowDamageNumber(&mut handle, bone_id, &mut lockon_offset, damage, is_critical, style) -> handle.show_damage_number(ui, damage, is_critical.get(), style, bone, lockon_offset); // style: NumberStyle; bone: Option<u16>, None = -1; the wrapper does nothing once the entity is gone (gameext/ui/floating_numbers.rs)"] fn EntityHandle_ShowDamageNumber (handle : * mut cModel :: Entity :: EntityHandle , bone_id : i32 , lockon_offset : * mut Hw :: cVec3 , damage : i32 , is_critical : BOOL , style : u32) -> () = 0xa89e539eeeb2294e);
    ghidra_func ! (# [deprecated = "EntityHandle_ShowDamageNumberAtPosition(&mut handle, &mut pos, damage, is_critical, style) -> handle.show_damage_number_at(ui, pos, damage, is_critical.get(), style); // the wrapper does nothing once the entity is gone (gameext/ui/floating_numbers.rs)"] fn EntityHandle_ShowDamageNumberAtPosition (handle : * mut cModel :: Entity :: EntityHandle , position : * mut Hw :: cVec3 , damage : i32 , is_critical : BOOL , style : u32) -> () = 0x21d513d67fd2aaaf);
    ghidra_func ! (# [deprecated = "EntityHandle_ShowRecoveryNumber(&mut handle, bone_id, &mut lockon_offset, value, style) -> handle.show_recovery_number(ui, value, style, bone, lockon_offset); // the wrapper does nothing once the entity is gone, where the raw call reads a null entity (gameext/ui/floating_numbers.rs)"] fn EntityHandle_ShowRecoveryNumber (handle : * mut cModel :: Entity :: EntityHandle , bone_id : i32 , lockon_offset : * mut Hw :: cVec3 , value : i32 , style : u32) -> () = 0x97bdf8ede16f3dae);
    ghidra_func ! (# [deprecated = "EntityHandle_copy(&mut dst, src) -> dst = src; // EntityHandle is trivially copyable; this is a memcpy."] fn EntityHandle_copy (this : * mut cModel :: Entity :: EntityHandle , src : * mut cModel :: Entity :: EntityHandle) -> * mut cModel :: Entity :: EntityHandle = 0x168e29f23e2786b1);
    ghidra_func ! (fn EntitySpawnParams_ctor (this : * mut cModel :: Entity :: EntitySpawnParams) -> * mut cModel :: Entity :: EntitySpawnParams = 0xf9d0bbfd914ead71);
    ghidra_func ! (# [deprecated = "Entity_GetAnimationManager(behavior.entity_info) -> behavior.get_animation_manager_mut(); // null-safe on entity_info"] fn Entity_GetAnimationManager (entity_info : * mut cModel :: Behavior :: Entity) -> * mut Animation :: AnimationManager = 0xf8fd68058e24a250);
    ghidra_func ! (# [deprecated = "Entity_GetTimeScale(entity_info) -> cobj.get_time_scale(); (with &mut g_SceneTimeScaleInfo: scene_time_scale())"] fn Entity_GetTimeScale (entity : * mut * mut cModel :: Behavior :: EntityInfoExt) -> f32 = 0xf7fa7679f5981777);
    ghidra_func ! (# [deprecated = "Entity_IsNotDestroyed(&mut entity).get() -> entity.is_not_destroyed();"] fn Entity_IsNotDestroyed (entity : * mut cModel :: Behavior :: Entity) -> BOOL = 0x458a6c880f9e5cc4);
    ghidra_func ! (# [deprecated = "Entity_SetPosition(&mut entity, &mut position) -> entity.set_position(position);"] fn Entity_SetPosition (entity : * mut cModel :: Behavior :: Entity , position : * mut Hw :: cVec3) -> () = 0x598f5dbc566ec7f);
    ghidra_func ! (# [deprecated = "Entity_SetRotation(&mut entity, &mut rotation) -> entity.set_rotation(rotation);"] fn Entity_SetRotation (entity : * mut cModel :: Behavior :: Entity , rotation : * mut Hw :: cVec3) -> () = 0xac08256a7617635f);
    ghidra_func ! (# [deprecated = "Entity_SetScale(&mut entity, &mut scale) -> entity.set_scale(scale);"] fn Entity_SetScale (entity : * mut cModel :: Behavior :: Entity , scale : * mut Hw :: cVec3) -> () = 0xcfdad97e9e6ceabf);
    ghidra_func ! (# [deprecated = "Entity_SetTimeScale(&mut (*cobj.entity_info).ei, scale) -> cobj.set_time_scale(scale);"] fn Entity_SetTimeScale (entity : * mut * mut cModel :: Behavior :: EntityInfoExt , scale : f32) -> () = 0xe374a0f559126447);
    ghidra_func ! (# [deprecated = "Entity_StartHacking(target, hacker, not_encounter) -> hacker.start_hacking(target, not_encounter != 0);"] fn Entity_StartHacking (target : * mut cModel :: Behavior :: Entity , hacker : * mut cModel :: Behavior :: Entity , not_encounter : u32) -> BOOL = 0xa9c4e549eeacaea5);
    ghidra_func ! (# [deprecated = "Entity_StartHitStop(&mut entity, scale, frames, delay) -> entity.start_hit_stop(frames, scale, delay); // also runs Entity_UpdateTimeScale(&mut entity) as every caller does; frames, delay and scale clamp to >= 0, false without a time scale record or for a non-finite scale (gameext/entity/hit_stop.rs)"] fn Entity_StartHitStop (entity : * mut cModel :: Behavior :: Entity , scale : f32 , frames : i32 , delay : i32) -> () = 0x1f867915a074467);
    ghidra_func ! (# [deprecated = "Entity_TryGetPosition(&mut entity) -> entity.try_get_location(); // entity.position() gives None where the raw call returns the shared fallback vector (gameext/entity/entityinfoext.rs, scene_entities.rs)"] fn Entity_TryGetPosition (entity : * mut cModel :: Behavior :: Entity) -> * mut Hw :: cVec3 = 0x1be1f4848116c220);
    ghidra_func ! (# [deprecated = "Entity_TryGetRotation(&mut entity) -> entity.rotation(); // None where the raw call returns the shared fallback vector (gameext/entity/scene_entities.rs)"] fn Entity_TryGetRotation (entity : * mut cModel :: Behavior :: Entity) -> * mut Hw :: cVec3 = 0xa9c78846f04a1b00);
    ghidra_func ! (fn Entity_UpdateTimeScale (entity : * mut cModel :: Behavior :: Entity) -> () = 0x42587db968d15497);
    ghidra_func ! (# [deprecated = "EquipAccessory(&mut pl, accessory_id) -> pl.equip_accessory(accessory_id);"] fn EquipAccessory (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , equipped_accessory_id : u32) -> () = 0x7be3d997257b38c0);
    ghidra_func ! (fn EspLight_RegisterType0 (entry : * mut Effect :: EspEntry) -> () = 0x71acac05843203ae);
    ghidra_func ! (# [deprecated = "Event_SetEntitySuspend(&mut entity, suspend.into()) -> entity.set_suspended(suspend);"] fn Event_SetEntitySuspend (entity : * mut cModel :: Behavior :: Entity , suspend : BOOL) -> () = 0xec3fb7fdb84208dd);
    ghidra_func ! (# [deprecated = "Event_SetEntityTransform(&mut entity, &mut position, &mut rotation) -> entity.set_transform(Some(position), Some(rotation));"] fn Event_SetEntityTransform (entity : * mut cModel :: Behavior :: Entity , position : * mut Hw :: cVec3 , rotation : * mut Hw :: cVec3) -> () = 0xa21fe6419aa55ceb);
    ghidra_func ! (# [deprecated = "ExAtkCombo_Advance(&mut combo, input, context_flags).get() -> combo.advance(input, context_flags);"] fn ExAtkCombo_Advance (this : * mut cModel :: BehaviorEx :: ExAtkCombo , attack_input : i32 , context_flags : u32) -> BOOL = 0x3fef32356035f085);
    ghidra_func ! (# [deprecated = "ExAtkCombo_NextPart(&mut combo).get() -> combo.next_part();"] fn ExAtkCombo_NextPart (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xc2f04f1a4a3fb72c);
    ghidra_func ! (# [deprecated = "ExAtkCombo_Reset(&mut combo) -> combo.reset();"] fn ExAtkCombo_Reset (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> () = 0x6babad03af0c8292);
    ghidra_func ! (# [deprecated = "ExAtkCombo_SetComboState(&mut combo, combo_key, combo_length, context_flags) -> combo.set_state(combo_key, combo_length, context_flags);"] fn ExAtkCombo_SetComboState (this : * mut cModel :: BehaviorEx :: ExAtkCombo , combo_key : u32 , combo_length : i32 , context_flags : u32) -> () = 0x2e4a4446b309ea5a);
    ghidra_func ! (# [deprecated = "renamed to ExAttack_ResetHits"] fn ExAttack_3fbe90_reset_hits (ex_attack : * mut cModel :: BehaviorEx :: ExAttack) -> () = 0x7e80d4057302769d);
    ghidra_func ! (fn ExAttack_GetHitByIndex (ex_attack : * mut cModel :: BehaviorEx :: ExAttack , index : u32) -> * mut cModel :: cAtHit = 0x15c6360a697afab1);
    ghidra_func ! (# [deprecated = "ExAttack_Init(&mut ex, hits, &mut g_SceneWorkHeap) -> ex.attach(owner, hits);"] fn ExAttack_Init (ea : * mut cModel :: BehaviorEx :: ExAttack , count : u32 , heap : * mut Hw :: cHeapInfo) -> BOOL = 0xd927babe3435ac05);
    ghidra_func ! (# [deprecated = "ExAttack_ctor(&mut ex) -> let ex = ExAttack::new();"] fn ExAttack_ctor (this : * mut cModel :: BehaviorEx :: ExAttack) -> * mut cModel :: BehaviorEx :: ExAttack = 0x819d925a9315698a);
    ghidra_func ! (# [deprecated = "ExAttack_dtor(&mut ex) -> ex.destroy();"] fn ExAttack_dtor (this : * mut cModel :: BehaviorEx :: ExAttack) -> () = 0x67a73ca17758599f);
    ghidra_func ! (# [deprecated = "ExCatch_Link(&mut ex_catch, entity) -> ex_catch.link(entity);"] fn ExCatch_Link (ec : * mut cModel :: BehaviorEx :: ExCatch , entity : * mut cModel :: Behavior :: Entity) -> () = 0xb5609ef3e5b90e2f);
    ghidra_func ! (# [deprecated = "ExCollision_update_bounds_from_OOB_check(ex_col) -> ex_col.update_bounds(); // (gameext/physics/collision.rs)"] fn ExCollision_update_bounds_from_OOB_check (this : * mut cModel :: BehaviorEx :: ExCollision) -> () = 0xc3ed7e4b02e4a70);
    ghidra_func ! (# [deprecated = "renamed to ExDamage_ResetHitCount"] fn ExDamage_407380_reset_hit_count (ex_damage : * mut cModel :: BehaviorEx :: Damage :: ExDamage) -> () = 0x6c89d9f2f6b520f1);
    ghidra_func ! (# [deprecated = "ExDamage_DmgWkCount(&mut ex_dmg) -> ex_dmg.set_receives_hits(enabled); // count + per-index bit-0 flip in one call"] fn ExDamage_DmgWkCount (ex_dmg : * mut cModel :: BehaviorEx :: Damage :: ExDamage) -> u64 = 0xe4fa078a1cdbcb51);
    ghidra_func ! (# [deprecated = "ExDamage_GetCDmgByIndex(&mut ex_dmg, i) -> ex_dmg.set_receives_hits(enabled); // same wrapper covers the receiver loop"] fn ExDamage_GetCDmgByIndex (ex_dmg : * mut cModel :: BehaviorEx :: Damage :: ExDamage , index : u32) -> * mut cModel :: cDmgWk = 0x16983c8441c1e640);
    ghidra_func ! (fn ExDamage_GetDmgHitWkByIndex (ex_damage : * mut cModel :: BehaviorEx :: Damage :: ExDamage , index : u32) -> * mut cModel :: cDmgHitWk = 0x847ac752e905cfb2);
    ghidra_func ! (# [deprecated = "ExExpInfo_CalculateLevel(&mut exp_info, exp) -> exp_info.row_for_exp(exp);"] fn ExExpInfo_CalculateLevel (this : * mut cModel :: BehaviorEx :: ExExpInfo , exp : i32) -> * mut cModel :: BehaviorEx :: Level_t = 0xccb8dde788dd4db1);
    ghidra_func ! (# [deprecated = "ExLockOn_AddToLockonList(&mut ex_lockon, mode) -> ex_lockon.add_to_lockon_list(mode);"] fn ExLockOn_AddToLockonList (this : * mut cModel :: BehaviorEx :: ExLockOn , mode : cModel :: BehaviorEx :: ExLockOnMode) -> () = 0x69736824b2f731f8);
    ghidra_func ! (# [deprecated = "ExLockOn_GetLockonLocation(&mut ex_lockon, &mut out) -> out = ex_lockon.get_lockon_location();"] fn ExLockOn_GetLockonLocation (lock_on : * mut cModel :: BehaviorEx :: ExLockOn , param_2 : * mut Hw :: cVec3) -> * mut Hw :: cVec3 = 0xafe6687a96b78cc7);
    ghidra_func ! (# [deprecated = "ExLockOn_GetLookAtLocation(&mut ex_lockon, &mut out) -> out = ex_lockon.look_at_location();"] fn ExLockOn_GetLookAtLocation (lock_on : * mut cModel :: BehaviorEx :: ExLockOn , out : * mut Hw :: cVec3) -> * mut Hw :: cVec3 = 0xf7fa701eabf53b72);
    ghidra_func ! (# [deprecated = "ExLockOn_SetLockonPoint(&mut ex_lockon, bone_id, &mut offset, radius, 0.0, max_distance) -> ex_lockon.set_lockon_point(bone_id, offset, radius, max_distance); // bone_id: Option<u16>, -1 = None; max_distance: Option<f32>, 0 = None"] fn ExLockOn_SetLockonPoint (this : * mut cModel :: BehaviorEx :: ExLockOn , bone_id : i32 , offset : * mut Hw :: cVec3 , radius : f32 , value_0x34 : f32 , max_distance : f32) -> () = 0x66fe7f6a4aae0b13);
    ghidra_func ! (# [deprecated = "ExLockOn_SetLookAtPoint(&mut ex_lockon, bone_id, &mut offset) -> ex_lockon.set_look_at_point(bone_id, offset); // bone_id: Option<u16>, -1 = None"] fn ExLockOn_SetLookAtPoint (this : * mut cModel :: BehaviorEx :: ExLockOn , bone_id : i32 , offset : * mut Hw :: cVec3) -> () = 0xde792dfaaebefa40);
    ghidra_func ! (# [deprecated = "ExLockOn_SetMode(&mut ex_lockon, mode) -> ex_lockon.set_mode(mode);"] fn ExLockOn_SetMode (this : * mut cModel :: BehaviorEx :: ExLockOn , mode : cModel :: BehaviorEx :: ExLockOnMode) -> () = 0xc862e9e92fd4c3dc);
    ghidra_func ! (# [deprecated = "ExecCommandEx(key.as_cptr(), msg_table) -> set_menu_title(key, msg_table);"] fn ExecCommandEx (key : * mut crate :: c_str , msg_table : i32) -> () = 0xd45e86aebeaddcdf);
    ghidra_func ! (# [deprecated = "FADE_MANAGER_CheckFadeIDIsActive(fade_id) -> FadeManager::finish(fade_id);"] fn FADE_MANAGER_CheckFadeIDIsActive (fadeID : i32) -> () = 0x40b8fbc75c9f0a07);
    ghidra_func ! (# [deprecated = "FADE_MANAGER_SearchFadeIDExistDoneMaybe(fade_id) != 0 -> FadeManager::is_done(fade_id);"] fn FADE_MANAGER_SearchFadeIDExistDoneMaybe (fadeID : i32) -> u32 = 0x11c83530b6d9a7f2);
    ghidra_func ! (# [deprecated = "FadeManager_GetActiveCount() -> FadeManager::active_count(); // (gameext/hw/graphics/mod.rs)"] fn FadeManager_GetActiveCount () -> i32 = 0xb88beedd7c63368d);
    ghidra_func ! (fn FileRead_Manager_findWork (this : * mut FileRead :: Manager , handle : FileRead :: FileHandle) -> * mut FileRead :: Work = 0xa4432a5f4c04228f);
    ghidra_func ! (fn FileRead_Manager_getData (this : * mut FileRead :: Manager , handle : FileRead :: FileHandle) -> * mut crate :: c_str = 0x69abdfa872bb0927);
    ghidra_func ! (fn FileRead_Manager_isReadEnd (this : * mut FileRead :: Manager , handle : FileRead :: FileHandle) -> BOOL = 0x83480f8e2a9d183a);
    ghidra_func ! (fn FileRead_Manager_requestEnd (this : * mut FileRead :: Manager , handle : FileRead :: FileHandle) -> () = 0xa1cbd62a2b91f85a);
    ghidra_func ! (fn FileRead_Manager_requestStart (this : * mut FileRead :: Manager , _type : FileRead :: FileLoadType , path : * mut crate :: c_str , heap : * mut Hw :: cHeapInfo , heap_flags : u32 , listener : * mut FileRead :: Listener) -> FileRead :: FileHandle = 0xe31a13e76fbf701a);
    ghidra_func ! (fn FileRead_Manager_useCountDown (unused_ecx : i32 , handle : FileRead :: FileHandle) -> () = 0xddff9aabbb545447);
    ghidra_func ! (fn FileRead_Manager_useCountUp (unused_ecx : i32 , handle : FileRead :: FileHandle) -> () = 0xd5e217995abab667);
    ghidra_func ! (# [deprecated = "FileSystem_FileExists(path) -> FileManager::file_exists(\"path\");"] fn FileSystem_FileExists (filePath : * mut crate :: c_str) -> BOOL = 0x61c89cf772036b79);
    ghidra_func ! (fn FileSystem_FindSlotForPath (path : * mut crate :: c_str) -> * mut hap :: CriSlots = 0x548150d563e7a816);
    ghidra_func ! (# [deprecated = "FileSystem_GetSize(path) -> FileManager::file_size(\"path\");"] fn FileSystem_GetSize (filePath : * mut crate :: c_str) -> u64 = 0xfa8452e3645e9099);
    ghidra_func ! (# [deprecated = "FlightStateNPC_RemoveNpcAndFlightUnit(&mut state, &mut context) -> state.remove_npc_and_flight_unit(&mut context);"] fn FlightStateNPC_RemoveNpcAndFlightUnit (this : * mut cModel :: Behavior :: StateMachine :: FlightStateNPC , context : * mut cModel :: Behavior :: StateMachine :: StateMachineContext) -> () = 0x45c022811032733);
    ghidra_func ! (# [deprecated = "FlightUnitManagerImplement_vCountUnitsInRange(mgr, &mut pos, radius) -> FlightUnitManagerRef::of(scene)?.count_in_range(pos, radius); // (gameext/player/flight_unit_manager.rs)"] fn FlightUnitManagerImplement_vCountUnitsInRange (this : * mut cModel :: FlightUnitManagerImplement , pos : * mut Hw :: cVec3 , radius : f32) -> i32 = 0xa8b70d591c74d726);
    ghidra_func ! (# [deprecated = "FlightUnitManagerImplement_vGetNearestFlightUnit(g_FlightUnitManager, &mut origin, exclude) -> FlightUnitManagerRef::of(scene)?.nearest_flight_unit(origin, exclude);"] fn FlightUnitManagerImplement_vGetNearestFlightUnit (this : * mut cModel :: FlightUnitManagerImplement , origin : * mut Hw :: cVec3 , exclude : * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit) -> * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit = 0x69021274fd515f6a);
    ghidra_func ! (# [deprecated = "renamed to Fw_cCameraBase_Project3DToScreen"] fn Fw_cCameraBase_739500_project_3d_space_to_screen (ccb : * mut cModel :: cModelWork :: Camera :: cCameraBase , out_screen_pos : * mut Math :: cVec4 , world_pos : * mut Hw :: cVec3) -> BOOL = 0x947723de29519cac);
    ghidra_func ! (# [deprecated = "Fw_cCameraBase_set_cam_block(&mut base, &mut src, &mut target, &mut up) -> app.commit_cam_block();"] fn Fw_cCameraBase_set_cam_block (this : * mut cModel :: cModelWork :: Camera :: cCameraBase , src : * mut Hw :: cVec3 , target : * mut Hw :: cVec3 , up : * mut Hw :: cVec3) -> () = 0xb36baa343cf2a753);
    ghidra_func ! (# [deprecated = "Fw_cCameraTransform_GetAspectRatio(&mut camera.cam_instance) -> camera.aspect_ratio();"] fn Fw_cCameraTransform_GetAspectRatio (this : * mut * mut cModel :: cModelWork :: Camera :: cCameraInstance) -> f32 = 0x6ef12d26dfc9a5f0);
    ghidra_func ! (# [deprecated = "Fw_cCameraTransform_UpdateSourceFromViewangles(&mut transform) -> app.update_source_from_viewangles();"] fn Fw_cCameraTransform_UpdateSourceFromViewangles (this : * mut cModel :: cModelWork :: Camera :: cCameraTransform) -> () = 0x19d8c4b16c97029f);
    ghidra_func ! (# [deprecated = "Fw_cCameraTransform_UpdateTargetFromViewangles(&mut transform) -> app.update_target_from_viewangles();"] fn Fw_cCameraTransform_UpdateTargetFromViewangles (this : * mut cModel :: cModelWork :: Camera :: cCameraTransform) -> () = 0x14c35248770ea9ef);
    ghidra_func ! (# [deprecated = "Fw_cCameraTransform_UpdateUpFromViewangles(&mut transform) -> app.update_up_from_viewangles();"] fn Fw_cCameraTransform_UpdateUpFromViewangles (this : * mut cModel :: cModelWork :: Camera :: cCameraTransform) -> () = 0xefd9ebf7a12c72ea);
    ghidra_func ! (# [deprecated = "EnlightenCommandRing_Alloc(&mut handle, &mut worker.m_CommandRing, size, align) + EnlightenCommandRing_Commit(&mut handle) + GeoEvent_Signal(&mut worker.m_WakeEvent, true) -> worker.push(cmd); (EnlCmd_*::new/set_* constructors, gameext/enlighten/commands.rs)"] fn GeoEvent_Signal (event : * mut Effect :: Enlighten :: GeoEvent , signaled : bool) -> () = 0x485a2e9fde247297);
    ghidra_func ! (# [deprecated = "GeoMap_Clear(&mut map) -> map.clear();"] fn GeoMap_Clear (map : * mut Effect :: Enlighten :: Manager :: GeoMap) -> () = 0xb11115efd173d43);
    ghidra_func ! (# [deprecated = "GeoMemory_Alloc(size, align, file, line, expr) -> GeoMemory::alloc(size, align, file, line, expr);"] fn GeoMemory_Alloc (size : u64 , align : u64 , file : * mut crate :: c_str , line : i32 , expr : * mut crate :: c_str) -> * mut () = 0xa345ea1cb60a99ab);
    ghidra_func ! (# [deprecated = "GeoMemory_Free(ptr, file, line, expr) -> GeoMemory::free(ptr, file, line, expr);"] fn GeoMemory_Free (ptr : * mut () , file : * mut crate :: c_str , line : u32 , expr : * mut crate :: c_str) -> () = 0x3b5662b1104ea3eb);
    ghidra_func ! (# [deprecated = "GeoMemory_SetHooks(hooks) -> GeoMemory::set_hooks(hooks);"] fn GeoMemory_SetHooks (hooks : * mut ()) -> () = 0xebbce2a694539c7);
    ghidra_func ! (# [deprecated = "GeoSphericalHarmonics_Clear(&mut sh) -> let sh = GeoSphericalHarmonics::cleared();"] fn GeoSphericalHarmonics_Clear (sh : * mut Effect :: Enlighten :: GeoSphericalHarmonics) -> * mut Effect :: Enlighten :: GeoSphericalHarmonics = 0xe662fb6bcfd661a1);
    ghidra_func ! (# [deprecated = "GeoSphericalHarmonics_Get(&mut sh, index) -> sh.get(index);"] fn GeoSphericalHarmonics_Get (sh : * mut Effect :: Enlighten :: GeoSphericalHarmonics , index : u32) -> f32 = 0xdbf30b4184eba55e);
    ghidra_func ! (# [deprecated = "GeoString_Format(&mut out, text) -> GeoString::from_text(text);"] fn GeoString_Format (out : * mut Effect :: Enlighten :: Manager :: GeoString , format : * mut crate :: c_str) -> * mut Effect :: Enlighten :: Manager :: GeoString = 0x363f9a6d93187dc3);
    ghidra_func ! (# [deprecated = "GeoString_Free(&mut text) -> text.free();"] fn GeoString_Free (str : * mut Effect :: Enlighten :: Manager :: GeoString) -> () = 0x12c811b953da407d);
    ghidra_func ! (# [deprecated = "Geo_GeoGuid_FromString(&mut guid, &mut text) -> Geo_GeoGuid::from_name(text);"] fn Geo_GeoGuid_FromString (out : * mut Effect :: Enlighten :: Geo_GeoGuid , name : * mut Effect :: Enlighten :: Manager :: GeoString) -> bool = 0xf0b39a9bd7bf3cc5);
    ghidra_func ! (fn GetActionNodeByCRC32 (name_crc32 : hap :: crc) -> * mut hap :: hapArea :: HapActionNode = 0xd58e3795d89e5ccf);
    ghidra_func ! (fn GetActionNodeByTypeId (_type_id : lib :: TypeId) -> * mut hap :: hapArea :: HapActionNode = 0xb1bb8381b048d56f);
    ghidra_func ! (# [deprecated = "GetActiveFollowNpcBehavior() -> active_follow_npc(scene); // (gameext/object/NPC.rs)"] fn GetActiveFollowNpcBehavior () -> * mut cModel :: Behavior :: Behavior = 0xb4dd7f18c5d8727d);
    ghidra_func ! (# [deprecated = "GetAttackManager() -> AttackManagerRef::get(scene);"] fn GetAttackManager () -> * mut sys :: AttackManagerImplement = 0xb80708909eb44a2c);
    ghidra_func ! (# [deprecated = "GetCMsgCtrByIndex(index).as_mut() -> message_table(index);"] fn GetCMsgCtrByIndex (index : i32) -> * mut UI :: cMsgCtrl = 0x395437491100e098);
    ghidra_func ! (fn GetChipDefaultCapacity (skill_table : * mut cModel :: Behavior :: BAB :: Player :: SkillTable , chip_id : i32) -> i32 = 0xc3756c8dc06f8be9);
    ghidra_func ! (fn GetConstructionInfoFromObjId (obj_id : app :: Enums :: eObj) -> * mut cModel :: CConstructionInfo = 0x5c0f5ddef93b6d2a);
    ghidra_func ! (fn GetControlledCharacterType () -> Hw :: SaveData :: PlayerCharacterType = 0xc97ebd78d5aa28c5);
    ghidra_func ! (# [deprecated = "GetCurSlotId() -> current_slot(); (negative is None)"] fn GetCurSlotId () -> Hw :: SaveData :: SaveSlot = 0xeddac85b46a436f3);
    ghidra_func ! (fn GetCurrentPhase () -> i32 = 0x83147bdb80fe31ee);
    ghidra_func ! (fn GetCurrentSubPhase () -> u32 = 0x9da25c3b6458c07a);
    ghidra_func ! (# [deprecated = "GetCurvePositionInCreationSpace(&mut action, &mut out, distance, progress) -> out = action.curve_position(distance, progress);"] fn GetCurvePositionInCreationSpace (this : * mut hap :: ShootingEnemyCurveAction , out : * mut Math :: cVec4 , distance : f32 , progress : f32) -> f32 = 0xfa3a7803f0afdd28);
    ghidra_func ! (# [deprecated = "GetDirTypeForNode(&mut action, node) -> action.shooting_params_for_node(node).dir_type; (one call reads all 14 node values)"] fn GetDirTypeForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> i32 = 0xd267a87baf5b5314);
    ghidra_func ! (# [deprecated = "GetEmBaseManager() -> em_base_manager();"] fn GetEmBaseManager () -> * mut cModel :: Behavior :: EmBase :: EmBaseManagerImplement = 0x34ec7469664f02cc);
    ghidra_func ! (# [deprecated = "GetEndAttackForNode(&mut action, node) -> action.end_attack_for_node(node);"] fn GetEndAttackForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> bool = 0x8823b699ebdb9e24);
    ghidra_func ! (fn GetEntityGetMixinByNode (param_1 : * mut hap :: hapArea :: HapActionNode) -> * mut app :: EntityGet = 0x29a898ac130c422f);
    ghidra_func ! (# [deprecated = "GetFilterMode() -> GadManager::filter_mode();"] fn GetFilterMode () -> Hw :: FILTER_MODE = 0x32891c7b7d67623);
    ghidra_func ! (fn GetGameDirIfTrue (param_1 : BOOL) -> * mut crate :: c_str = 0x5db9db6e41b69c89);
    ghidra_func ! (# [deprecated = "GetGameFileParts(&mut archive, name) -> unsafe { archive.get_game_file_parts::<T>(\"name\") };"] fn GetGameFileParts (gameFileArr : * mut Hw :: cFmerge , fileName : * mut crate :: c_str) -> * mut () = 0xbc8f565616e1e1b2);
    ghidra_func ! (# [deprecated = "GetGameFileSize(&mut archive, name) -> unsafe { archive.game_file_size(\"name\") };"] fn GetGameFileSize (gameFileArr : * mut Hw :: cFmerge , fileName : * mut crate :: c_str) -> u32 = 0x8ba46be329ed2966);
    ghidra_func ! (# [deprecated = "GetGridNr(x, z, MapResolutionType) -> get_grid_nr(x, z, bool); // free fn"] fn GetGridNr (q : i32 , r : i32 , mrt : hap :: MapResolutionType) -> u32 = 0x26681ea43f4ae096);
    ghidra_func ! (# [deprecated = "GetHackingEnemyManager() -> HackingEnemyManagerRef::get(scene);"] fn GetHackingEnemyManager () -> * mut EnemyHacking :: HackingEnemyManagerImplement = 0x138bf936fed24bb3);
    ghidra_func ! (fn GetHapCommandSend (node : * mut hap :: hapArea :: HapActionNode) -> * mut hap :: CommandSend = 0x758e4251e468e523);
    ghidra_func ! (# [deprecated = "GetHighresGridNrForLocation(position) -> position.get_grid_nr();"] fn GetHighresGridNrForLocation (location : * mut Hw :: cVec3) -> u32 = 0x1c8442ea8a953bd6);
    ghidra_func ! (# [deprecated = "GetHorizontalCamRotationSpeed() -> camera_horizontal_turn_speed();"] fn GetHorizontalCamRotationSpeed () -> f32 = 0x8bb312afa321f700);
    ghidra_func ! (fn GetItemHelpHash (item_id : cModel :: Behavior :: BAB :: EItemId) -> u32 = 0x22afecf7388ac1dc);
    ghidra_func ! (fn GetItemNameById (this : * mut Hw :: ItemManager , item_id : cModel :: Behavior :: BAB :: EItemId) -> * mut crate :: c_str = 0x1a6e791bbd1e2499);
    ghidra_func ! (fn GetItemNameHash (item_id : cModel :: Behavior :: BAB :: EItemId) -> u32 = 0xd5b3182126b63e26);
    ghidra_func ! (# [deprecated = "GetItemPrice(&mut item_mgr, item, -1) -> item_mgr.buy_price(item); // (gameext/inventory/items.rs)"] fn GetItemPrice (this : * mut Hw :: ItemManager , item_id : cModel :: Behavior :: BAB :: EItemId , state_idx : i32) -> i32 = 0xc8680ae07729f871);
    ghidra_func ! (# [deprecated = "GetItemSlot(slot) -> player_item_manager().item_slot(slot); (null is None)"] fn GetItemSlot (slot_index : i32) -> * mut cModel :: Behavior :: BAB :: Player :: InventoryItem = 0xa8241c90b22da137);
    ghidra_func ! (# [deprecated = "GetLanguage() -> script_language();"] fn GetLanguage () -> i32 = 0x4568a95c19dd1ba1);
    ghidra_func ! (fn GetMicrosoftUnixRand () -> u32 = 0x922e40ba7410ae72);
    ghidra_func ! (# [deprecated = "GetMinimapZoomScale() -> MinimapRef::of(scene).zoom_scale();"] fn GetMinimapZoomScale () -> f32 = 0xd131d3b3498f7c17);
    ghidra_func ! (# [deprecated = "GetMoveRadiusForNode(&mut action, node) -> action.shooting_params_for_node(node).move_radius; (one call reads all 14 node values)"] fn GetMoveRadiusForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0x25c52cda9da60571);
    ghidra_func ! (# [deprecated = "GetMoveSpeedForNode(&mut action, node) -> action.shooting_params_for_node(node).move_speed; (one call reads all 14 node values)"] fn GetMoveSpeedForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0xa328b160154b15f1);
    ghidra_func ! (# [deprecated = "GetMoveTypeForNode(&mut action, node) -> action.shooting_params_for_node(node).move_type; (one call reads all 14 node values)"] fn GetMoveTypeForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> i32 = 0x32b2154bb4cf82ec);
    ghidra_func ! (# [deprecated = "GetNPCManager() -> NpcManagerRef::of(scene); // (gameext/object/NPC.rs)"] fn GetNPCManager () -> * mut cModel :: NPC :: NPCManagerImplement = 0x6ec210ac9bb6b6c5);
    ghidra_func ! (fn GetNieRSavePath (dest : * mut crate :: c_str , maxLength : u64) -> BOOL = 0xdf64995c5a5fd3d7);
    ghidra_func ! (# [deprecated = "GetNodePositionInCreationSpace(&mut action, &mut out, index) -> out = action.node_position(index);"] fn GetNodePositionInCreationSpace (this : * mut hap :: ShootingEnemyCurveAction , out : * mut Math :: cVec4 , nodeIndex : u64) -> () = 0x48b01abcbe9740af);
    ghidra_func ! (# [deprecated = "GetNoticeAreaManager() -> NoticeAreaManagerRef::get(scene);"] fn GetNoticeAreaManager () -> * mut cModel :: Behavior :: EmBase :: NoticeAreaManagerImplement = 0x9e1830362b14678c);
    ghidra_func ! (# [deprecated = "GetObjId(prefix, suffix) -> prefix.obj_id(); // LayoutPrefixEntry from layout_file.prefix_entries()"] fn GetObjId (prefix : * mut hap :: LayoutPrefixEntry , objid_suffix : u16) -> app :: Enums :: eObj = 0x5eb1816a4c7c3f0c);
    ghidra_func ! (# [deprecated = "GetPerformanceCounter() -> PerformanceCounter::now();"] fn GetPerformanceCounter () -> i64 = 0x69014d7e803b2e77);
    ghidra_func ! (# [deprecated = "GetPerformanceFrequency() -> PerformanceCounter::frequency();"] fn GetPerformanceFrequency () -> i64 = 0x9d7023d08bbd33d7);
    ghidra_func ! (fn GetPhaseIDByCameraVPosition () -> i32 = 0xd0f7edd5dbdfb730);
    ghidra_func ! (fn GetPhaseIndex (group : i32 , sub_phase : * mut crate :: c_str) -> u32 = 0x8914ed0d718e6a73);
    ghidra_func ! (# [deprecated = "GetPictureBookCollectionRate(&mut game_globals().g_PictureBookManager) -> game_globals().picture_book_collection_rate();"] fn GetPictureBookCollectionRate (player_data : * mut * mut Hw :: SaveData :: PlayerData) -> f32 = 0xb8082cb1d736bb79);
    ghidra_func ! (# [deprecated = "GetPlayedCharacter() -> played_character(); // (gameext/player/playerext.rs)"] fn GetPlayedCharacter () -> * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 = 0x68d8a6e80addf185);
    ghidra_func ! (fn GetPlayerLocation () -> * mut Hw :: cVec3 = 0x573e9ea7357636a2);
    ghidra_func ! (# [deprecated = "GetQuestStatistics(&mut stats) -> game_globals().quest_statistics();"] fn GetQuestStatistics (stats : * mut app :: QuestManager :: QuestStats) -> () = 0x929a7c095f4e9b70);
    ghidra_func ! (fn GetRoomIdFromGrid (grid_nr : i32 , phaseGroup : i32) -> i32 = 0xdf227a14d2d91370);
    ghidra_func ! (# [deprecated = "GetRotRateForNode(&mut action, node) -> action.shooting_params_for_node(node).rot_rate; (one call reads all 14 node values)"] fn GetRotRateForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0xb1ac482e57e8628a);
    ghidra_func ! (# [deprecated = "GetScaledFrametime() -> scaled_frametime();"] fn GetScaledFrametime () -> f32 = 0x51a40813cf27ac81);
    ghidra_func ! (# [deprecated = "GetScreenBrightnessFromSave() -> screen_brightness_from_save(); (gameext/hw/graphics/display.rs)"] fn GetScreenBrightnessFromSave () -> f32 = 0x79987e7d5816022c);
    ghidra_func ! (# [deprecated = "GetScreenHeight() -> game_globals().screen_height();"] fn GetScreenHeight () -> i32 = 0xd5be8d0da6ddd4c1);
    ghidra_func ! (fn GetShopInfoXml (item_manager : * mut Hw :: ItemManager , shop_name : * mut crate :: c_str , state_name : * mut crate :: c_str) -> BOOL = 0x898dbb0a36ef5eca);
    ghidra_func ! (# [deprecated = "GetShotIntervalForNode(&mut action, node) -> action.shooting_params_for_node(node).shot_interval; (one call reads all 14 node values)"] fn GetShotIntervalForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0xb94eac3a56297520);
    ghidra_func ! (# [deprecated = "GetShotReloadForNode(&mut action, node) -> action.shooting_params_for_node(node).shot_reload; (one call reads all 14 node values)"] fn GetShotReloadForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0xe436a66df9fbaaa0);
    ghidra_func ! (# [deprecated = "GetShotShakeAngleForNode(&mut action, node) -> action.shooting_params_for_node(node).shot_shake_angle; (one call reads all 14 node values)"] fn GetShotShakeAngleForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0x116dae2266360f1b);
    ghidra_func ! (# [deprecated = "GetShotShakeRadiusForNode(&mut action, node) -> action.shooting_params_for_node(node).shot_shake_radius; (one call reads all 14 node values)"] fn GetShotShakeRadiusForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0x3c55a8560a08449b);
    ghidra_func ! (# [deprecated = "GetShotSpeedScaleForNode(&mut action, node) -> action.shooting_params_for_node(node).shot_speed_scale; (one call reads all 14 node values)"] fn GetShotSpeedScaleForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0x1e5a96937d5f8c96);
    ghidra_func ! (# [deprecated = "GetShotStrongRateForNode(&mut action, node) -> action.shooting_params_for_node(node).shot_strong_rate; (one call reads all 14 node values)"] fn GetShotStrongRateForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0x494290c72131c216);
    ghidra_func ! (# [deprecated = "GetShotTimeForNode(&mut action, node) -> action.shooting_params_for_node(node).shot_time; (one call reads all 14 node values)"] fn GetShotTimeForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0xad13554cae4fc301);
    ghidra_func ! (# [deprecated = "GetShotTypeForNode(&mut action, node) -> action.shooting_params_for_node(node).shot_type; (one call reads all 14 node values)"] fn GetShotTypeForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> hap :: ShootingType = 0xd7fb4f805221f881);
    ghidra_func ! (# [deprecated = "GetShotWaitForNode(&mut action, node) -> action.shooting_params_for_node(node).shot_wait; (one call reads all 14 node values)"] fn GetShotWaitForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0x62124167af1837ec);
    ghidra_func ! (# [deprecated = "GetSpeedForNode(&mut action, node) -> action.speed_for_node(node);"] fn GetSpeedForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0x301a5168622e927c);
    ghidra_func ! (# [deprecated = "GetStartAttackForNode(&mut action, node) -> action.start_attack_for_node(node);"] fn GetStartAttackForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> bool = 0x5d51591cce68f6f7);
    ghidra_func ! (# [deprecated = "GetStayTimeForNode(&mut action, node) -> action.stay_time_for_node(node);"] fn GetStayTimeForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0x41f927b653b2e257);
    ghidra_func ! (# [deprecated = "GetSteamAchievementApiName(index) -> steam_achievement_api_name(achievement); // (gameext/progress/achievements.rs)"] fn GetSteamAchievementApiName (index : u32) -> * mut crate :: c_str = 0x2b69ddca14ffcde2);
    ghidra_func ! (# [deprecated = "GetTextureIconScales(texture_hash, sprite_id, offset, size, scale) -> find_sprite(scene, texture_hash, sprite_id); (false is None, the three out-pairs are the SpriteRect)"] fn GetTextureIconScales (hash : u32 , iconID : u32 , uOffset : * mut f32 , size_ : * mut f32 , scale_ : * mut f32) -> BOOL = 0x16ad44b3e8f5cf48);
    ghidra_func ! (# [deprecated = "GetTutorialCollectionRate() -> game_globals().tutorial_collection_rate();"] fn GetTutorialCollectionRate () -> f32 = 0x7babdcd16d641619);
    ghidra_func ! (# [deprecated = "GetTutorialTitleCRC(tutorial_id) -> game_globals().tutorial_title_crc(tutorial_id);"] fn GetTutorialTitleCRC (tutorial_id : i32) -> hap :: crc = 0x9d0af49645791419);
    ghidra_func ! (fn GetTypeID_LocationMixin () -> lib :: TypeId = 0x3b685b4b054c26d6);
    ghidra_func ! (fn GetTypeID_MultiConditionMixin () -> lib :: TypeId = 0xd8cad711e463cc02);
    ghidra_func ! (fn GetTypeID_app_Puid () -> lib :: TypeId = 0x43c561033571f4c7);
    ghidra_func ! (fn GetTypeID_hapState () -> lib :: TypeId = 0xf8fe346a67b83155);
    ghidra_func ! (# [deprecated = "GetTypeId_ExActionState() -> behav.behav_ext_info.get_ex_action_state_mut(); (with BehaviorExtensionInfo_GetByTypeId)"] fn GetTypeId_ExActionState () -> lib :: TypeId = 0xc85b1f748ab214ae);
    ghidra_func ! (fn GetTypeId_ExAnimationTable () -> lib :: TypeId = 0x3959d2fe6002c9b5);
    ghidra_func ! (fn GetTypeId_ExAtkCombo () -> lib :: TypeId = 0x6441cd3203d4ff35);
    ghidra_func ! (fn GetTypeId_ExAttack () -> lib :: TypeId = 0xfa4d6cabdd0ff39e);
    ghidra_func ! (fn GetTypeId_ExBaseInfo () -> lib :: TypeId = 0x253566df80e2291e);
    ghidra_func ! (fn GetTypeId_ExBezierPath () -> lib :: TypeId = 0x94198f049b392123);
    ghidra_func ! (fn GetTypeId_ExCatch () -> lib :: TypeId = 0x200cd01662f62fae);
    ghidra_func ! (fn GetTypeId_ExCollision () -> lib :: TypeId = 0xbf0189383f0b56a3);
    ghidra_func ! (fn GetTypeId_ExDamage () -> lib :: TypeId = 0x7cc669f593e038d3);
    ghidra_func ! (fn GetTypeId_ExEmInfo () -> lib :: TypeId = 0xd0247d37799ab5d4);
    ghidra_func ! (fn GetTypeId_ExEnemyAreas () -> lib :: TypeId = 0x94c94bd1a5a9fea);
    ghidra_func ! (fn GetTypeId_ExExpInfo () -> lib :: TypeId = 0x4ca578ccdf582453);
    ghidra_func ! (fn GetTypeId_ExHackingEnemyInfo () -> lib :: TypeId = 0xfb0c776b1d6ceb54);
    ghidra_func ! (fn GetTypeId_ExHackingEt0022Info () -> lib :: TypeId = 0x1ebe86193ee0c6d9);
    ghidra_func ! (fn GetTypeId_ExHackingEt0023Info () -> lib :: TypeId = 0x49a6804ce2b2fc59);
    ghidra_func ! (fn GetTypeId_ExHackingEt0024Info () -> lib :: TypeId = 0x761652b4adb429c2);
    ghidra_func ! (fn GetTypeId_ExHackingInfo () -> lib :: TypeId = 0xa0fe4ce851865f42);
    ghidra_func ! (fn GetTypeId_ExIK () -> lib :: TypeId = 0x8e169ec552169e57);
    ghidra_func ! (fn GetTypeId_ExLayoutParent () -> lib :: TypeId = 0x1852a6efd1d7a4b9);
    ghidra_func ! (# [deprecated = "GetTypeId_ExLockOn() -> behav.behav_ext_info.get_ex_lockon_mut(); (with BehaviorExtensionInfo_GetByTypeId)"] fn GetTypeId_ExLockOn () -> lib :: TypeId = 0xa95f12ac10422d78);
    ghidra_func ! (fn GetTypeId_ExNpc () -> lib :: TypeId = 0xb8fe98f8f5e8d3d7);
    ghidra_func ! (fn GetTypeId_ExPartsRegionTable () -> lib :: TypeId = 0xb58930525878b2f8);
    ghidra_func ! (# [deprecated = "GetTypeId_ExSendCommand() -> behav.behav_ext_info.get_ex_send_command_mut(); (with BehaviorExtensionInfo_GetByTypeId)"] fn GetTypeId_ExSendCommand () -> lib :: TypeId = 0x95b62b75497cb539);
    ghidra_func ! (fn GetTypeId_ExUVAnim () -> lib :: TypeId = 0xe0712a85fc4ae878);
    ghidra_func ! (fn GetTypeId_ExWaypoint () -> lib :: TypeId = 0x17a9e9b8a52d562d);
    ghidra_func ! (fn GetTypeId_ExWeaponInfo () -> lib :: TypeId = 0x4291e3ec48ff8bad);
    ghidra_func ! (fn GetTypeId_sys_String () -> lib :: TypeId = 0xd3d82986c3bb22a7);
    ghidra_func ! (fn GetUIHeap () -> * mut Hw :: cHeapInfo = 0x52f4a19cae3223c9);
    ghidra_func ! (# [deprecated = "GetVerticalCamRotationSpeed() -> camera_vertical_turn_speed();"] fn GetVerticalCamRotationSpeed () -> f32 = 0x10e9f9090542ccc0);
    ghidra_func ! (# [deprecated = "GetWeaponStoryCollectionRate(&mut game_globals().P_PLAYER_INVENTORY) -> game_globals().weapon_story_collection_rate();"] fn GetWeaponStoryCollectionRate (player_data : * mut * mut Hw :: SaveData :: PlayerData) -> f32 = 0x43f25d3f2b6b5956);
    ghidra_func ! (# [deprecated = "GiveQuestReward(&mut reward, reward_id) -> GrantedReward::grant(scene, reward_id);"] fn GiveQuestReward (reward_buffer : * mut UI :: RewardData , rewardID : u32) -> BOOL = 0xd631295f7a4337f4);
    ghidra_func ! (# [deprecated = "GlobalPhase_Copy(&mut dst, &mut game_globals().currentGlobalePhase) -> GlobalPhase::current();"] fn GlobalPhase_Copy (a : * mut sys :: GlobalPhase , b : * mut sys :: GlobalPhase) -> * mut sys :: GlobalPhase = 0xfdd2186fe0516623);
    ghidra_func ! (# [deprecated = "GlobalPhase_Group(&mut phase) -> phase.group();"] fn GlobalPhase_Group (this : * mut sys :: GlobalPhase) -> i32 = 0x66906707701a570b);
    ghidra_func ! (# [deprecated = "GlobalPhase_IsInPhaseGroup(&mut phase, phase_group) != 0 -> phase.is_in_phase_group(phase_group);"] fn GlobalPhase_IsInPhaseGroup (globalPhase : * mut sys :: GlobalPhase , phase_group : i32) -> u32 = 0x5d962616d7ab09e2);
    ghidra_func ! (fn Group_getGroupByID (group : * mut u32) -> * mut hap :: GroupImpl = 0xadfb2235b04a6bd7);
    ghidra_func ! (# [deprecated = "HackingEnemy_disableDamage(enemy) -> HackingEnemyMut::from_handle(scene, handle)?.disable_damage();"] fn HackingEnemy_disableDamage (this : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy) -> () = 0xd0b6f39d8d28b7ea);
    ghidra_func ! (# [deprecated = "HackingEnemy_enableDamage(enemy) -> HackingEnemyMut::from_handle(scene, handle)?.enable_damage();"] fn HackingEnemy_enableDamage (this : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy) -> () = 0x901282b80d716938);
    ghidra_func ! (# [deprecated = "HackingEnemy_setDieRtn(enemy) -> HackingEnemyMut::from_handle(scene, handle)?.set_die_rtn();"] fn HackingEnemy_setDieRtn (this : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy) -> () = 0xdad9d19b2201fd8c);
    ghidra_func ! (# [deprecated = "HackingManager_GetExitActiveFlag().get() -> is_hacking_exit_active(scene); // (gameext/hacking/mod.rs)"] fn HackingManager_GetExitActiveFlag () -> BOOL = 0xfba8f4085243159e);
    ghidra_func ! (# [deprecated = "HapAction_ReadAreaProperty(&mut arc, name, &mut area) -> arc.read_area_property(c\"name\", &mut area);"] fn HapAction_ReadAreaProperty (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pArea : * mut hap :: Actions :: Mixins :: ActionAreaMixin) -> bool = 0xcee7b28506a41e1e);
    ghidra_func ! (# [deprecated = "HapAction_ReadBoolProperty(&mut arc, name, &mut v) -> arc.read_bool_property(c\"name\", &mut v);"] fn HapAction_ReadBoolProperty (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut bool) -> bool = 0x68ce8ce7aac633e4);
    ghidra_func ! (# [deprecated = "HapAction_ReadBoolPropertyOrDefault(&mut arc, name, &mut v, &mut default) -> arc.read_bool_property_or(c\"name\", &mut v, default);"] fn HapAction_ReadBoolPropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut bool , pDefault : * mut bool) -> bool = 0x93335376efe83845);
    ghidra_func ! (# [deprecated = "HapAction_ReadConditionProperty(&mut arc, name, &mut cond) -> arc.read_condition_property(c\"name\", &mut cond);"] fn HapAction_ReadConditionProperty (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pCondition : * mut hap :: ConditionMixin) -> bool = 0xb890667192e2ae5d);
    ghidra_func ! (# [deprecated = "HapAction_ReadEntityLayoutsProperty(&mut arc, name, &mut layouts) -> arc.read_entity_layouts_property(c\"name\", &mut layouts);"] fn HapAction_ReadEntityLayoutsProperty (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pLayouts : * mut hap :: Actions :: Mixins :: EntityLayout :: EntityLayoutsMixins) -> bool = 0xcef321163d28d8b4);
    ghidra_func ! (# [deprecated = "HapAction_ReadEntityLayoutsValues(&mut arc, name, &mut layouts) -> arc.read_entity_layouts_values(c\"name\", &mut layouts);"] fn HapAction_ReadEntityLayoutsValues (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pLayouts : * mut hap :: Actions :: Mixins :: EntityLayout :: EntityLayoutsMixin) -> bool = 0xae2178ab0ce9fa9);
    ghidra_func ! (# [deprecated = "HapAction_ReadFloatProperty(&mut arc, name, &mut v) -> arc.read_float_property(c\"name\", &mut v);"] fn HapAction_ReadFloatProperty (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut f32) -> bool = 0xcad4873165f81175);
    ghidra_func ! (# [deprecated = "HapAction_ReadFloatPropertyOrDefault(&mut arc, name, &mut v, &mut default) -> arc.read_float_property_or(c\"name\", &mut v, default);"] fn HapAction_ReadFloatPropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut f32 , pDefault : * mut f32) -> bool = 0xacf4d6803f2a7dc7);
    ghidra_func ! (# [deprecated = "HapAction_ReadFloatRangePropertyOrDefault(&mut arc, name, &mut r, &mut default) -> arc.read_float_range_property_or(c\"name\", &mut r, &mut default);"] fn HapAction_ReadFloatRangePropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pRange : * mut hap :: FloatRange , pDefault : * mut hap :: FloatRange) -> bool = 0x2f8745c40d8de9bd);
    ghidra_func ! (# [deprecated = "HapAction_ReadIdPropertyOrDefault(&mut arc, name, &mut v, &mut default) -> arc.read_id_property_or(c\"name\", &mut v, default);"] fn HapAction_ReadIdPropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut i32 , pDefault : * mut i32) -> bool = 0xec44287f2337a34a);
    ghidra_func ! (# [deprecated = "HapAction_ReadIntProperty(&mut arc, name, &mut v) -> arc.read_int_property(c\"name\", &mut v);"] fn HapAction_ReadIntProperty (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut i32) -> bool = 0xfad6faa0be3562c8);
    ghidra_func ! (# [deprecated = "HapAction_ReadIntPropertyOrDefault(&mut arc, name, &mut v, &mut default) -> arc.read_int_property_or(c\"name\", &mut v, default);"] fn HapAction_ReadIntPropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut i32 , pDefault : * mut i32) -> bool = 0x6bbba03b4049edb1);
    ghidra_func ! (# [deprecated = "HapAction_ReadIntRangePropertyOrDefault(&mut arc, name, &mut r, &mut default) -> arc.read_int_range_property_or(c\"name\", &mut r, &mut default);"] fn HapAction_ReadIntRangePropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pRange : * mut hap :: IntRange , pDefault : * mut hap :: IntRange) -> bool = 0xf173133d79f5fec0);
    ghidra_func ! (# [deprecated = "HapAction_ReadParamPropertyOrDefault(&mut arc, name, &mut v, &mut default) -> arc.read_param_property_or(c\"name\", &mut v, &mut default);"] fn HapAction_ReadParamPropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut hap :: MetaParamHandle , pDefault : * mut hap :: MetaParamHandle) -> bool = 0xfb2b58b4097875c);
    ghidra_func ! (# [deprecated = "HapAction_ReadParentPropertyOrDefault(&mut arc, name, &mut v, &mut default) -> arc.read_parent_property_or(c\"name\", &mut v, &mut default);"] fn HapAction_ReadParentPropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut app :: MatrixPuid , pDefault : * mut app :: MatrixPuid) -> bool = 0xd5e16dda78f178f3);
    ghidra_func ! (# [deprecated = "HapAction_ReadStateLabelPropertyOrDefault(&mut arc, name, &mut v, &mut default) -> arc.read_state_label_property_or(c\"name\", &mut v, &mut default);"] fn HapAction_ReadStateLabelPropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut hap :: State , pDefault : * mut hap :: State) -> bool = 0xd2734069d840bbef);
    ghidra_func ! (# [deprecated = "HapAction_ReadVectorPropertyOrDefault(&mut arc, name, &mut v, &mut default) -> arc.read_vector_property_or(c\"name\", &mut v, default);"] fn HapAction_ReadVectorPropertyOrDefault (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut Math :: cVec4 , pDefault : * mut Math :: cVec4) -> bool = 0x25079ef6133c36e8);
    ghidra_func ! (# [deprecated = "HapGridGroup_LoadHapGrids(&mut game_globals().HapGroupGrid, rri) -> game_globals().HapGroupGrid.load_grid(rri);"] fn HapGridGroup_LoadHapGrids (this : * mut hap :: GridCategories :: GridCategory , rri : * mut hap :: cRoomReadInfo) -> () = 0x329e6f768a28d0f0);
    ghidra_func ! (# [deprecated = "HapGridGroup_updateLoadByID(&mut game_globals().HapGroupGrid, rri) -> game_globals().HapGroupGrid.apply_grid_loaded(rri);"] fn HapGridGroup_updateLoadByID (this : * mut hap :: GridCategories :: GridCategory , rri : * mut hap :: cRoomReadInfo) -> () = 0xce698bb2ff860b78);
    ghidra_func ! (fn HapHeap_Allocate (size : u64) -> * mut () = 0xf6fd1aa4135e1a65);
    ghidra_func ! (fn HapSystem_GenerateUniqueActionID (hap : * mut hap :: Hap , action : * mut hap :: Action) -> () = 0x7c825b96be117ad6);
    ghidra_func ! (fn HapSystem_LoadActionIntoSystem (action : * mut hap :: Action) -> bool = 0x7324d596a7d1323c);
    ghidra_func ! (fn Hap_Init (hap : * mut hap :: Hap , name_ : * mut hap :: HashedString , id : u32) -> * mut hap :: Hap = 0x7b75182ccb0548a2);
    ghidra_func ! (# [deprecated = "Hap_reset(&mut hap) -> list.reset(); // list: ListMut"] fn Hap_reset (hap : * mut hap :: Hap) -> () = 0x765ee071a7733e50);
    ghidra_func ! (# [deprecated = "HasActiveVolumetricLight() -> cLightManager::volumetric_light_active(); // (gameext/light_manager/light_manager.rs)"] fn HasActiveVolumetricLight () -> BOOL = 0x8736e2827a0ab17c);
    ghidra_func ! (# [deprecated = "HasAnyPictureBook(&mut game_globals().g_PictureBookManager) -> game_globals().has_any_picture_book();"] fn HasAnyPictureBook (player_data : * mut * mut Hw :: SaveData :: PlayerData) -> BOOL = 0x671da6e288c20bb4);
    ghidra_func ! (# [deprecated = "HashedString_insert(m_map, hash, text_ptr, text.len()) -> HashedStr::new(text); // hash is the text's CRC32; None for a text with a NUL byte or while the pool hands out no string; .into_handle() gives the HashedString a struct field holds (gameext/runtime/hashed_str.rs)"] fn HashedString_insert (sceneEntitySystem : * mut cModel :: Entity :: cSceneEntitySystem , crc : u32 , state_name : * mut crate :: c_str , string_length : u64) -> * mut hap :: HashedStringInner = 0xccd9539553bb6f42);
    ghidra_func ! (# [deprecated = "Hw_cConstantBufferImpl_BeginWrite(&mut slot, &mut ptr, capacity) + row writes + Hw_cConstantBufferImpl_CommitWrite(&mut slot, 0) -> slot.write_rows(|rows| ..); (gameext/hw/graphics/constant_buffer.rs; slot.can_write() / write_slice() / committed_slice() for inspection)"] fn Hw_cConstantBufferImpl_BeginWrite (handle : * mut * mut cModel :: cModelWork :: cConstantBufferImpl , out_write_ptr : * mut * mut () , size : u64) -> i32 = 0xf64175d73e8cee1c);
    ghidra_func ! (# [deprecated = "Hw_cConstantBufferImpl_BeginWrite(&mut slot, &mut ptr, capacity) + row writes + Hw_cConstantBufferImpl_CommitWrite(&mut slot, 0) -> slot.write_rows(|rows| ..); (gameext/hw/graphics/constant_buffer.rs; slot.can_write() / write_slice() / committed_slice() for inspection)"] fn Hw_cConstantBufferImpl_CommitWrite (handle : * mut * mut cModel :: cModelWork :: cConstantBufferImpl , force : i32) -> () = 0x6a392d4d3182f7e7);
    ghidra_func ! (fn Hw_cConstantBufferImpl_GetCapacity (handle : * mut * mut cModel :: cModelWork :: cConstantBufferImpl) -> i64 = 0x6bb5f717fc1b4b2c);
    ghidra_func ! (# [deprecated = "Hw_cCriticalSection_Init(&mut mutex) -> mutex.init(); (ResourceMutex)"] fn Hw_cCriticalSection_Init (section : * mut sys :: ResourceMutex) -> i32 = 0x5442eb99d2478c9e);
    ghidra_func ! (fn Hw_cDisplayImpl_dtor (param_1 : * mut cModel :: cModelWork :: cDisplayImpl) -> () = 0xc5014f619c918131);
    ghidra_func ! (# [deprecated = "Hw_cFmerge_Set(&mut archive, dat, dtt) -> unsafe { archive.set(dat, dtt) };"] fn Hw_cFmerge_Set (this : * mut Hw :: cFmerge , dat : * mut cModel :: Behavior :: DATHeader , dtt : * mut cModel :: Behavior :: DATHeader) -> () = 0xdbeffc63349c409f);
    ghidra_func ! (fn Hw_cGraphicDeviceDx11_CreateTextureResources (this : * mut Hw :: Graphics :: cGraphicDeviceResources , txt : * mut Hw :: Texture :: cTextureViews , ppSrvOut : * mut crate :: ID3D11ShaderResourceView , rq : * mut Hw :: Texture :: Request :: CreateTextureRequest) -> i32 = 0x9c07f54106cc4f29);
    ghidra_func ! (fn Hw_cGraphicDeviceDx11_dtor (hcgdd : * mut Hw :: cGraphicDeviceDx11) -> () = 0xd3992bea3f2ad08);
    ghidra_func ! (# [deprecated = "Hw_cGraphicDeviceResources_BuildContentTextureFromDds(resources, tex, request) -> unsafe { cTextureImpl::build_from_dds(tex, resources, &DdsImage::parse(dds, external)?, srgb, format_class) }; (gameext/hw/graphics/texture_impl.rs, image checked by gameext/binary_files/dds.rs)"] fn Hw_cGraphicDeviceResources_BuildContentTextureFromDds (this : * mut Hw :: Graphics :: cGraphicDeviceResources , texture : * mut Hw :: Graphics :: cTextureImpl , request : * mut Hw :: Texture :: Request :: TextureLoadRequest) -> i32 = 0xd43668d69583dd02);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateBlendState (resources : * mut Hw :: Graphics :: cGraphicDeviceResources , state : * mut Hw :: BlendState :: cBlendStateImpl , desc : * mut Hw :: Graphics :: cBlendStateDesc) -> BOOL = 0x5612330da26f026f);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateConstantBufferStorage (resources : * mut Hw :: Graphics :: cGraphicDeviceResources , buffer : * mut cModel :: cModelWork :: cConstantBufferImpl , byteSize : u32 , sliceCount : i32) -> BOOL = 0xa492b574af6b55e8);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateIndirectArgsBuffer (resources : * mut Hw :: Graphics :: cGraphicDeviceResources , out_buffer : * mut Effect :: cIndirectArgsBuffer , heap : * mut Hw :: cHeapInfo , desc : * mut Effect :: cIndirectArgsDesc) -> BOOL = 0x2754eb4d549e6f2c);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateInputLayout (this : * mut Hw :: Graphics :: cGraphicDeviceResources , layout : * mut Hw :: cVertexLayoutImpl , elements : * mut Hw :: Graphics :: cVertexElementDesc , elementCount : u32 , vertexShader : * mut Hw :: Graphics :: cShaderObject) -> BOOL = 0x8349647ab1fd95de);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateOffscreenRenderTarget (resources : * mut Hw :: Graphics :: cGraphicDeviceResources , pTarget : * mut Hw :: Graphics :: cSecondaryDisplayTarget , hwnd : crate :: HWND , size : * mut Hw :: Graphics :: cOffscreenTargetSize) -> BOOL = 0xb22a29b46f71d20e);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreatePixelShader (this : * mut Hw :: Graphics :: cGraphicDeviceResources , shader : * mut Hw :: Graphics :: cShaderObject , bytecode : * mut () , byteSize : u64) -> BOOL = 0xe6cfb7cf777fbaa2);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateRwBuffer (this : * mut Hw :: Graphics :: cGraphicDeviceResources , buffer : * mut Hw :: Graphics :: cIndexBufferImpl , desc : * mut Hw :: Graphics :: cRwBufferDesc) -> BOOL = 0x8d7dfdc6f816e880);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateSamplerState (resources : * mut Hw :: Graphics :: cGraphicDeviceResources , state : * mut Hw :: Graphics :: cSamplerStateImpl , desc : * mut Hw :: Graphics :: cSamplerStateDesc) -> BOOL = 0x3f28a8166493f9a3);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateTextureResource (this : * mut Hw :: Graphics :: cGraphicDeviceResources , texture : * mut Hw :: Graphics :: cTextureImpl , desc : * mut Hw :: Texture :: Request :: TextureDesc) -> BOOL = 0x25f50ea70fc2a63e);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateTextureWithSrv (param_1 : * mut Hw :: Graphics :: cGraphicDeviceResources , texture : * mut Hw :: Graphics :: cTextureImpl , conf : * mut Hw :: Graphics :: GraphicsVBConfig) -> BOOL = 0x5d568ef067684306);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateVertexBufferResource (param_1 : * mut Hw :: Graphics :: cGraphicDeviceResources , vert_buf : * mut Hw :: cVertexBufferImpl , desc : * mut Hw :: Graphics :: cVertexBufferResourceDesc) -> BOOL = 0xd7f10c7eb09d0d4a);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateVertexBufferWithData (this : * mut Hw :: Graphics :: cGraphicDeviceResources , buffer : * mut Hw :: cVertexBufferImpl , vertexData : * mut () , layout : * mut Hw :: cVertexLayoutImpl , stream : u32 , vertexCount : u32) -> BOOL = 0xf1646615b71e5521);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_CreateVertexShader (this : * mut Hw :: Graphics :: cGraphicDeviceResources , shader : * mut Hw :: Graphics :: cShaderObject , desc : * mut Hw :: Graphics :: cShaderBytecodeDesc) -> BOOL = 0x5733cc0b3a9a7f69);
    ghidra_func ! (fn Hw_cGraphicDeviceResources_InitBlitResources (this : * mut Hw :: Graphics :: cGraphicDeviceResources , blit : * mut Hw :: cGfxBlitResources , blobs : * mut Hw :: Graphics :: cBlitShaderBlobs) -> BOOL = 0x9f8de0b98ed0a729);
    ghidra_func ! (# [deprecated = "Hw_cHeapInstance_largest_free_block(chi.m_pHeap) -> chi.largest_free_block();"] fn Hw_cHeapInstance_largest_free_block (this : * mut Hw :: cHeapInstance) -> u64 = 0x57d19c81e3f6a54a);
    ghidra_func ! (# [deprecated = "Hw_cTargetTexture_GetHeight(&mut tex) -> tex.height();"] fn Hw_cTargetTexture_GetHeight (param_1 : * mut Hw :: Graphics :: cTargetTexture) -> u32 = 0x7bfffb0e338b3570);
    ghidra_func ! (# [deprecated = "Hw_cTargetTexture_GetMipCount(&mut tex) -> tex.mip_count();"] fn Hw_cTargetTexture_GetMipCount (param_1 : * mut Hw :: Graphics :: cTargetTexture) -> u32 = 0x132d474ee3c13c40);
    ghidra_func ! (# [deprecated = "Hw_cTargetTexture_GetWidth(&mut tex) -> tex.width();"] fn Hw_cTargetTexture_GetWidth (param_1 : * mut Hw :: Graphics :: cTargetTexture) -> u32 = 0x6cbe17c03310c560);
    ghidra_func ! (# [deprecated = "Hw_cTextureImpl_ReleaseResources(tex) -> unsafe { cTextureImpl::release_resources(tex) };"] fn Hw_cTextureImpl_ReleaseResources (this : * mut Hw :: Graphics :: cTextureImpl) -> () = 0x825a9fdd2e16a8e4);
    ghidra_func ! (# [deprecated = "Hw_cTextureImpl_ctor(tex) -> unsafe { cTextureImpl::construct(tex) };"] fn Hw_cTextureImpl_ctor (texture : * mut Hw :: Graphics :: cTextureImpl) -> * mut Hw :: Graphics :: cTextureImpl = 0x4e4963d1fa02ab3e);
    ghidra_func ! (# [deprecated = "Hw_cTextureResource_Destroy(&mut bank) -> bank.destroy(); (caller holds m_Lock; manager.discard(bank) also frees the bank)"] fn Hw_cTextureResource_Destroy (this : * mut Hw :: Texture :: cTextureResource) -> () = 0x8b8ec7be47103d01);
    ghidra_func ! (fn Hw_cTextureResource_GetTextureByKey (ppResource : * mut * mut Hw :: Texture :: cTextureResource , indexOrTextureId : u32) -> * mut Hw :: Graphics :: cTexture = 0x113d6018f473f53b);
    ghidra_func ! (# [deprecated = "Hw_cTexture_GetD3DResource(&mut texture) -> texture.d3d_resource();"] fn Hw_cTexture_GetD3DResource (this : * mut Hw :: Graphics :: cTexture) -> crate :: ID3D11Resource = 0x226f2a9ce43bac50);
    ghidra_func ! (# [deprecated = "Hw_cTexture_ctor(&mut texture) -> texture.init();"] fn Hw_cTexture_ctor (param_1 : * mut Hw :: Graphics :: cTexture) -> * mut Hw :: Graphics :: cTexture = 0xb52a68d689d68aad);
    ghidra_func ! (# [deprecated = "Hw_cVec3_CalculateNormalizedVectorAngleRadians(&mut a, &mut b) -> a.angle_between(&mut b);"] fn Hw_cVec3_CalculateNormalizedVectorAngleRadians (a : * mut Hw :: cVec3 , b : * mut Hw :: cVec3) -> f32 = 0xeba07107a29595d4);
    ghidra_func ! (fn Hw_cVec3_CrossProduct (out : * mut Hw :: cVec3 , a : * mut Hw :: cVec3 , b : * mut Hw :: cVec3) -> () = 0x5be05e0b1443743a);
    ghidra_func ! (# [deprecated = "Hw_cVec4_Copy(&mut local_1, &mut local_2) -> local_1 = local_2;"] fn Hw_cVec4_Copy (dst : * mut Math :: cVec4 , src : * mut Math :: cVec4) -> * mut Math :: cVec4 = 0x933d7b9ca713b0ac);
    ghidra_func ! (# [deprecated = "Hw_cVec4_RotateByViewangles(&mut out, &mut vec, &mut viewangles) -> out = vec.rotated_by_viewangles(&mut viewangles);"] fn Hw_cVec4_RotateByViewangles (out : * mut Math :: cVec4 , vec : * mut Math :: cVec4 , viewangles : * mut Math :: cVec4) -> () = 0x6f06e5cc635d2920);
    ghidra_func ! (# [deprecated = "Hw_cVec4_TransformCoord(&mut out, &mut point, &mut matrix) -> out = point.transform_coord(&matrix);"] fn Hw_cVec4_TransformCoord (out : * mut Math :: cVec4 , point : * mut Math :: cVec4 , matrix : * mut Math :: Matrix4x4f) -> () = 0x1ceada7ee615edf6);
    ghidra_func ! (fn Hw_cVertexLayoutImpl_CacheStridesAndElements (this : * mut Hw :: cVertexLayoutImpl , pElementDescs : * mut u16 , uElementCount : u32) -> BOOL = 0xaaff53394fe7ccf6);
    ghidra_func ! (fn InsertSceneState (this : * mut crate :: generics :: DynamicArray < hap :: SceneState >, new : * mut hap :: SceneState) -> bool = 0xabfd5af439a00b96);
    ghidra_func ! (# [deprecated = "IsAspectNarrowerThan5To4() -> is_aspect_narrower_than_5_to_4(); (gameext/hw/graphics/display.rs)"] fn IsAspectNarrowerThan5To4 () -> BOOL = 0x290a2c9bdefa99a0);
    ghidra_func ! (# [deprecated = "IsDlcInstalled() -> is_dlc_installed();"] fn IsDlcInstalled () -> BOOL = 0xdc35edda27544586);
    ghidra_func ! (# [deprecated = "IsFastTravelLocationUnlocked(null_mut(), name).get() -> is_fast_travel_unlocked(codename); // (gameext/hap/fast_travel.rs)"] fn IsFastTravelLocationUnlocked (unused : * mut () , fastTravelString : * mut crate :: c_str) -> BOOL = 0x3cd596ace1cf29fd);
    ghidra_func ! (# [deprecated = "IsMapGridReady(grid_id) -> grid_is_ready(scene, grid_id);"] fn IsMapGridReady (grid_nr : i32) -> BOOL = 0x7fd1607c0dd3b52c);
    ghidra_func ! (# [deprecated = "IsPlayerOriginAttack(&mut enemy, &mut hit) -> enemy.is_player_origin_attack(&hit);"] fn IsPlayerOriginAttack (this : * mut cModel :: Behavior :: EmBase :: EmBase , hit_info : * mut cModel :: cDmgHitWk) -> BOOL = 0x81b1fe394dacce86);
    ghidra_func ! (fn IsPodProgramObtained (savedata : * mut * mut Hw :: SaveData :: PlayerData , item_id : i32) -> BOOL = 0x37ce99e965aa11e1);
    ghidra_func ! (fn IsQuestComplete (quest_id : u32 , check_state_with_savedata : BOOL) -> BOOL = 0x202a95eb8663faa1);
    ghidra_func ! (fn IsQuestCompletedByString (quest_id_suffix : * mut crate :: c_str) -> bool = 0xa9689825912e45ce);
    ghidra_func ! (# [deprecated = "IsSaveLoadBusy() -> is_save_load_busy(); // (gameext/progress/save.rs)"] fn IsSaveLoadBusy () -> bool = 0x28f8ebe622da0eef);
    ghidra_func ! (# [deprecated = "IsTrialVersion() != 0 -> game_globals().is_trial_version();"] fn IsTrialVersion () -> u32 = 0x5ad0a21424d505fd);
    ghidra_func ! (# [deprecated = "ItemCompositionTable_GetUpgradePrice(&mut table, item, level) -> upgrade_price(item, level); // (gameext/inventory/items.rs)"] fn ItemCompositionTable_GetUpgradePrice (this : * mut cModel :: Behavior :: BAB :: ItemCompositionTable , item_id : cModel :: Behavior :: BAB :: EItemId , target_level : i32) -> i32 = 0x2439730802f13dbf);
    ghidra_func ! (fn ItemIconCache_GetStoryTextureID (this : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12] , item_id : i32) -> i32 = 0xae64bbf1c8d4caac);
    ghidra_func ! (# [deprecated = "ItemIconCache_IsTextureReady(&mut game_globals().g_ItemInfoCache, item_id) -> game_globals().is_thumbnail_ready(item_id);"] fn ItemIconCache_IsTextureReady (cache : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12] , texture_idx : u32) -> BOOL = 0x9da799d90ac8eb4a);
    ghidra_func ! (# [deprecated = "ItemIconCache_ReleaseAllThumbnails(&mut game_globals().g_ItemInfoCache) -> game_globals().release_all_thumbnails();"] fn ItemIconCache_ReleaseAllThumbnails (cache : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12]) -> () = 0x74d26803d94b21b0);
    ghidra_func ! (# [deprecated = "ItemIconCache_ReleaseUnpinnedThumbnails(&mut game_globals().g_ItemInfoCache) -> game_globals().release_unpinned_thumbnails();"] fn ItemIconCache_ReleaseUnpinnedThumbnails (cache : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12]) -> () = 0xa166b5153c619362);
    ghidra_func ! (# [deprecated = "ItemManager_GetIdByName(&mut manager, name) -> manager.item_id(name); (invalid is None)"] fn ItemManager_GetIdByName (im : * mut Hw :: ItemManager , name : * mut crate :: c_str) -> cModel :: Behavior :: BAB :: EItemId = 0x6ef1f2d4bec6d841);
    ghidra_func ! (# [deprecated = "ItemManager_GetItemIdType(&mut item_mgr, item) -> item_mgr.item_id_type(item); // (gameext/inventory/items.rs)"] fn ItemManager_GetItemIdType (item_manager : * mut Hw :: ItemManager , item_id : cModel :: Behavior :: BAB :: EItemId) -> cModel :: Behavior :: EItemIdType = 0x946e3b6cf6e909c0);
    ghidra_func ! (# [deprecated = "ItemManager_GetItemSellPrice(&mut item_mgr, item, -1) -> item_mgr.sell_price(item); // (gameext/inventory/items.rs)"] fn ItemManager_GetItemSellPrice (this : * mut Hw :: ItemManager , item_id : cModel :: Behavior :: BAB :: EItemId , state_index : i32) -> i32 = 0x1d7d4a2dff0d9358);
    ghidra_func ! (# [deprecated = "ItemManager_IsItemUsable(&mut manager, item, &mut info) -> manager.usable_item_info(item); (false is None)"] fn ItemManager_IsItemUsable (this : * mut Hw :: ItemManager , item_id : i32 , info : * mut cModel :: Behavior :: BAB :: Player :: ItemUseInfo) -> BOOL = 0xcd6a5a32f58f80e4);
    ghidra_func ! (# [deprecated = "ItemManager_UseItem(&mut manager, item, healing_multiplier) -> manager.use_item_with_healing_multiplier(item, healing_multiplier);"] fn ItemManager_UseItem (this : * mut Hw :: ItemManager , item_id : cModel :: Behavior :: BAB :: EItemId , healing_multiplier : f32) -> BOOL = 0x1ebeaf763141751e);
    ghidra_func ! (# [deprecated = "JobManager_Run(&mut jm, thread_count) -> jm.run_job(thread_count);"] fn JobManager_Run (jm : * mut Hw :: JobManager , worker_count : u32) -> () = 0x83e17cf15e305d16);
    ghidra_func ! (# [deprecated = "JobManager_SetJob(&mut jm, func, context, worker) -> jm.schedule_job(func, context, worker);"] fn JobManager_SetJob (jm : * mut Hw :: JobManager , fn_ : func_ptr :: JobFn , context : * mut () , worker : i32) -> () = 0x3c6a9496b40838c6);
    ghidra_func ! (# [deprecated = "KeyboardBindings_GetKeyCodeForAction(null_mut(), action) -> bound_key(action);"] fn KeyboardBindings_GetKeyCodeForAction (unused : * mut () , action : Hw :: SaveData :: EKeyboardAction) -> Hw :: KeyCode = 0x132f377944e3bbe3);
    ghidra_func ! (# [deprecated = "LadderManagerImplement_vHasNearbyLadder(mgr, &mut pos).get() -> LaddersRef::of(scene)?.has_nearby_ladder(pos); // (gameext/world/ladders.rs)"] fn LadderManagerImplement_vHasNearbyLadder (this : * mut cModel :: LadderManagerImplement , pos : * mut Hw :: cVec3) -> BOOL = 0xe9f11e284bfcb107);
    ghidra_func ! (# [deprecated = "LayoutData_BindSceneState(&mut ld, &mut handle, &mut scene_state) -> ld.bind_scene_state(handle, &mut scene_state);"] fn LayoutData_BindSceneState (this : * mut hap :: LayoutData , handle : * mut cModel :: Entity :: EntityHandle , state : * mut hap :: SceneState) -> () = 0x88a8ee8c87dd8e2);
    ghidra_func ! (# [deprecated = "LayoutData_GetByGridNr(grid_nr) -> LayoutSlotRef::by_grid(scene, grid_nr);"] fn LayoutData_GetByGridNr (grid_nr : i32) -> * mut hap :: LayoutData = 0xd9688ae22ea4fba8);
    ghidra_func ! (# [deprecated = "LayoutData_SpawnLayouts(&mut ld) -> ld.spawn_layouts();"] fn LayoutData_SpawnLayouts (ld : * mut hap :: LayoutData) -> () = 0x9fafb178b3390fb);
    ghidra_func ! (fn LayoutData_ctor (this : * mut hap :: LayoutData) -> * mut hap :: LayoutData = 0xcc8c5556ef06c047);
    ghidra_func ! (# [deprecated = "LerpAngle(from, to, rate, max_step) -> from.lerp_angle(to, rate, max_step);"] fn LerpAngle (rad_1 : f32 , rad_2 : f32 , scale_3 : f32 , mindiff : f32) -> f32 = 0x1eba14e072042b0e);
    ghidra_func ! (# [deprecated = "LinkMixinToAction_lt_TE_gt_(&mut mixin, &mut action) -> mixin.link_to(&mut action);"] fn LinkMixinToAction_lt_TE_gt_ (mixin : * mut hap :: Mixin_Action , action : * mut hap :: Action) -> bool = 0x5447ff23247007cb);
    ghidra_func ! (fn LoadFileToMemory () -> () = 0xba201dd19e513ab5);
    ghidra_func ! (fn LoadItemThumbnail (this : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12] , item_id : u32) -> BOOL = 0x61a9e7046a5d3de3);
    ghidra_func ! (# [deprecated = "LoopElevatorManager_Lock(&mut g_LoopElevatorManager, &mut door0, &mut door1) -> LoopElevatorMut::get(scene)?.lock();"] fn LoopElevatorManager_Lock (this : * mut Hw :: LoopElevatorManager , door0 : * mut cModel :: Entity :: EntityHandle , door1 : * mut cModel :: Entity :: EntityHandle) -> () = 0x4f4806cabd7cebdd);
    ghidra_func ! (# [deprecated = "LoopElevatorManager_PressInsideSwitchFloor0(&mut g_LoopElevatorManager, anim) -> LoopElevatorMut::get(scene)?.press_inside_switch(LoopElevatorFloor::Floor0);"] fn LoopElevatorManager_PressInsideSwitchFloor0 (this : * mut Hw :: LoopElevatorManager , playInteractAnim : BOOL) -> () = 0x7c8bf4d97dcd2899);
    ghidra_func ! (# [deprecated = "LoopElevatorManager_PressInsideSwitchFloor1(&mut g_LoopElevatorManager, anim) -> LoopElevatorMut::get(scene)?.press_inside_switch(LoopElevatorFloor::Floor1);"] fn LoopElevatorManager_PressInsideSwitchFloor1 (this : * mut Hw :: LoopElevatorManager , playInteractAnim : BOOL) -> () = 0x29c98581e8803a9);
    ghidra_func ! (# [deprecated = "LoopElevatorManager_PressOutsideSwitchFloor0(&mut g_LoopElevatorManager, anim) -> LoopElevatorMut::get(scene)?.press_outside_switch(LoopElevatorFloor::Floor0);"] fn LoopElevatorManager_PressOutsideSwitchFloor0 (this : * mut Hw :: LoopElevatorManager , playInteractAnim : BOOL) -> () = 0x9d3313b81fe3e479);
    ghidra_func ! (# [deprecated = "LoopElevatorManager_PressOutsideSwitchFloor1(&mut g_LoopElevatorManager, anim) -> LoopElevatorMut::get(scene)?.press_outside_switch(LoopElevatorFloor::Floor1);"] fn LoopElevatorManager_PressOutsideSwitchFloor1 (this : * mut Hw :: LoopElevatorManager , playInteractAnim : BOOL) -> () = 0xd4ce7b4da90748e4);
    ghidra_func ! (# [deprecated = "LoopElevatorManager_StartTowerAscent(&mut g_LoopElevatorManager) -> LoopElevatorMut::get(scene)?.start_tower_ascent();"] fn LoopElevatorManager_StartTowerAscent (this : * mut Hw :: LoopElevatorManager) -> () = 0xbf848d2461b7fd78);
    ghidra_func ! (# [deprecated = "LoopElevatorManager_Unlock(&mut g_LoopElevatorManager, &mut door0, &mut door1) -> LoopElevatorMut::get(scene)?.unlock();"] fn LoopElevatorManager_Unlock (this : * mut Hw :: LoopElevatorManager , door0 : * mut cModel :: Entity :: EntityHandle , door1 : * mut cModel :: Entity :: EntityHandle) -> () = 0x3a37ffeda7ab6814);
    ghidra_func ! (fn LoopElevatorManager_WarpBuddy (this : * mut Hw :: LoopElevatorManager , mode : i32) -> () = 0x75c5878f1496903f);
    ghidra_func ! (fn MailManager_GetMailSlotEntry (this : * mut app :: QuestManager :: MailManager , slot_index : u32 , character_index : u32) -> * mut app :: QuestManager :: MailSlotEntry = 0xc28dc137a364b297);
    ghidra_func ! (# [deprecated = "MailManager_GetVisibleMailCount(&mut g_MailManager, bank) -> MailSystemRef::get(scene)?.visible_count(bank);"] fn MailManager_GetVisibleMailCount (this : * mut app :: QuestManager :: MailManager , character_index : u32) -> i32 = 0x48e6f9e19a5c0047);
    ghidra_func ! (# [deprecated = "MailManager_IsReadMail(&mut g_MailManager, mail_no) -> MailSystemRef::get(scene)?.is_read(mail_no);"] fn MailManager_IsReadMail (this : * mut app :: QuestManager :: MailManager , mailNo : i32) -> BOOL = 0x3ffc03211347e227);
    ghidra_func ! (# [deprecated = "MailManager_OnMailRead(&mut g_MailManager, mail_no) -> MailSystemMut::get(scene)?.read(mail_no);"] fn MailManager_OnMailRead (this : * mut app :: QuestManager :: MailManager , mail_no : i32) -> () = 0x26c9a2af48a31789);
    ghidra_func ! (# [deprecated = "MailManager_SendMail(&mut g_MailManager, mail_no) -> MailSystemMut::get(scene)?.send(mail_no);"] fn MailManager_SendMail (this : * mut app :: QuestManager :: MailManager , mailNo : i32) -> () = 0xa486b200e8c77558);
    ghidra_func ! (# [deprecated = "MapChunkLoaderIsInactive() -> map_loader_idle(scene);"] fn MapChunkLoaderIsInactive () -> BOOL = 0xaf9787db77009840);
    ghidra_func ! (# [deprecated = "MapGridInfoWrapper_GridIsReady(&mut game_globals().HIGHMAP_CONTROLLER.base.map_grid_info_wrapper, grid_id) -> game_globals().HIGHMAP_CONTROLLER.grid_ready(grid_id);"] fn MapGridInfoWrapper_GridIsReady (mgiw : * mut hap :: MapGridInfoWrapper , grid_id : i32) -> BOOL = 0xdbff2aa448c37acb);
    ghidra_func ! (# [deprecated = "MappedControllerInputs_GetBoundButton(inputs, index) -> input.bound_button(index);"] fn MappedControllerInputs_GetBoundButton (inputs : * mut cModel :: CharaterController :: MappedControllerInputs , index : cModel :: CharaterController :: InputIndex) -> cModel :: CharaterController :: GamePadButton = 0x903c03d8b375eff5);
    ghidra_func ! (# [deprecated = "MappedControllerInputs_GetBoundButtons(inputs, index) -> input.bound_buttons(index);"] fn MappedControllerInputs_GetBoundButtons (inputs : * mut cModel :: CharaterController :: MappedControllerInputs , index : cModel :: CharaterController :: InputIndex) -> cModel :: CharaterController :: GamePadButton = 0x47a455409458b9b5);
    ghidra_func ! (# [deprecated = "Matrix4x4f_BuildPerspectiveProjection(&mut out, fov_y, aspect, near_z, far_z) -> out = Matrix4x4f::perspective_projection(fov_y, aspect, near_z, far_z);"] fn Matrix4x4f_BuildPerspectiveProjection (out : * mut Math :: Matrix4x4f , fovY : f32 , aspect : f32 , nearZ : f32 , farZ : f32) -> () = 0xfad2907a9ce2a460);
    ghidra_func ! (fn Matrix4x4f_BuildRotationX (this : * mut Math :: Matrix4x4f , rad : f32) -> () = 0xe4e3ab810121e6b2);
    ghidra_func ! (# [deprecated = "Matrix4x4f_BuildRotationY(&mut mat, angle) -> Matrix4x4f::from_angle(angle);"] fn Matrix4x4f_BuildRotationY (out : * mut Math :: Matrix4x4f , angle : f32) -> () = 0xbbd80077c8168052);
    ghidra_func ! (fn Matrix4x4f_FromCameraPTU (out_mat : * mut Math :: Matrix4x4f , vPos : * mut Hw :: cVec3 , vTarget : * mut Hw :: cVec3 , vUp : * mut Hw :: cVec3) -> () = 0x8e7771a31d2839c4);
    ghidra_func ! (fn Matrix4x4f_Identity (mat : * mut Math :: Matrix4x4f) -> () = 0x7836007f73d11e15);
    ghidra_func ! (# [deprecated = "Matrix4x4f_Inverse(&mut out, &mut src) -> out = Matrix4x4f::inverse_projection(&mut src);"] fn Matrix4x4f_Inverse (out : * mut Math :: Matrix4x4f , src : * mut Math :: Matrix4x4f) -> () = 0x990c67949dab0d6);
    ghidra_func ! (# [deprecated = "Matrix4x4f_LookAtRH(&mut out, &mut eye, &mut target, &mut up) -> out = Matrix4x4f::look_at_rh(&mut eye, &mut target, &mut up);"] fn Matrix4x4f_LookAtRH (out_matrix : * mut Math :: Matrix4x4f , eye : * mut Math :: cVec4 , target : * mut Math :: cVec4 , up : * mut Hw :: cVec3) -> () = 0x568f8668246fa8ad);
    ghidra_func ! (# [deprecated = "Matrix4x4f_RotationTowards(&mut out, &mut from, &mut to, &mut fallback_from, rate, max_angle) -> out = Matrix4x4f::rotation_towards(&from, &to, &fallback_from, rate, max_angle);"] fn Matrix4x4f_RotationTowards (out : * mut Math :: Matrix4x4f , from : * mut Math :: cVec4 , to : * mut Math :: cVec4 , fallbackAxis : * mut Math :: cVec4 , rate : f32 , maxAngle : f32) -> () = 0x5cbf27a6f97c1754);
    ghidra_func ! (# [deprecated = "Matrix4x4f_TransformFirstRowByMatrix(&mut out, &mut src, &mut rot) -> out = src.with_first_row_transformed(&rot); (in-place: mat.rotate_inplace(&rot))"] fn Matrix4x4f_TransformFirstRowByMatrix (out : * mut Math :: Matrix4x4f , src : * mut Math :: Matrix4x4f , rot : * mut Math :: Matrix4x4f) -> () = 0x3a8b74c73cfccaa6);
    ghidra_func ! (# [deprecated = "Matrix4x4f_Transpose(&mut out, &mut src) -> out = src.transposed(); (in place: mat.transpose_inplace())"] fn Matrix4x4f_Transpose (param_1 : * mut Math :: Matrix4x4f , param_2 : * mut Math :: Matrix4x4f) -> () = 0x5c63fd90c1a59dbd);
    ghidra_func ! (fn MatrixGet_GetByNode (node : * mut hap :: hapArea :: HapActionNode) -> * mut app :: MatrixGet = 0x81c79a942318dc2a);
    ghidra_func ! (# [deprecated = "MemorySystem_CreateChildHeap(&mut chi, size, &mut parent, name_cstr) -> chi.init_child_heap(size, parent, \"NAME\");"] fn MemorySystem_CreateChildHeap (heap_info : * mut Hw :: cHeapInfo , HEAP_SIZE : u64 , parent_heap_info : * mut Hw :: cHeapInfo , heap_name : * mut crate :: c_str) -> BOOL = 0x69085844df1006aa);
    ghidra_func ! (# [deprecated = "MemorySystem_CreateChildHeapEx(null_mut(), &mut chi, regions, size, no_coalesce, &mut parent) -> chi.init_child_heap_ex(parent, regions, size, no_coalesce);"] fn MemorySystem_CreateChildHeapEx (unused_rcx : * mut () , heap_info : * mut Hw :: cHeapInfo , regionCount : i32 , size : u64 , disableCoalesce : u32 , parent_heap : * mut Hw :: cHeapInfo) -> BOOL = 0xf0e1704eeb856912);
    ghidra_func ! (# [deprecated = "MemorySystem_CreateFixedPoolChildHeap(&mut chi, slots, slot_size, slot_align, &mut parent, null_mut()) -> chi.init_fixed_pool(parent, slots, slot_size, slot_align);"] fn MemorySystem_CreateFixedPoolChildHeap (heap_info : * mut Hw :: cHeapInfo , slotCount : u32 , slotSize : i64 , slotAlign : i64 , parent_heap_info : * mut Hw :: cHeapInfo , heap_name_unused : * mut crate :: c_str) -> BOOL = 0x7469f9d755c0923a);
    ghidra_func ! (# [deprecated = "MemorySystem_CreateHeap(&mut chi, size, dev_type) -> chi.init(size, dev_type);"] fn MemorySystem_CreateHeap (heap_info : * mut Hw :: cHeapInfo , heap_size : u64 , memDeviceType : Hw :: EMemDeviceType) -> BOOL = 0x1a680337ee687260);
    ghidra_func ! (# [deprecated = "MenuInputState_GetMouseMoveXNormalized(&mut game_globals().g_MenuInputState) -> game_globals().g_MenuInputState.mouse_move_x_normalized();"] fn MenuInputState_GetMouseMoveXNormalized (this : * mut cModel :: CharaterController :: MenuInputState) -> f32 = 0x34019ea1acb4508d);
    ghidra_func ! (# [deprecated = "MenuInputState_GetMouseMoveYNormalized(&mut game_globals().g_MenuInputState) -> game_globals().g_MenuInputState.mouse_move_y_normalized();"] fn MenuInputState_GetMouseMoveYNormalized (this : * mut cModel :: CharaterController :: MenuInputState) -> f32 = 0x214e185c851b9a8a);
    ghidra_func ! (# [deprecated = "MenuInputState_GetMousePosXNormalized(&mut game_globals().g_MenuInputState) -> game_globals().g_MenuInputState.mouse_pos_x_normalized();"] fn MenuInputState_GetMousePosXNormalized (this : * mut cModel :: CharaterController :: MenuInputState) -> f32 = 0x3fd1def886107aaa);
    ghidra_func ! (# [deprecated = "MenuInputState_GetMousePosYNormalized(&mut game_globals().g_MenuInputState) -> game_globals().g_MenuInputState.mouse_pos_y_normalized();"] fn MenuInputState_GetMousePosYNormalized (this : * mut cModel :: CharaterController :: MenuInputState) -> f32 = 0x9c17320322fac4ca);
    ghidra_func ! (# [deprecated = "MenuInputState_PlayEraseSound(&mut game_globals().g_MenuInputState) -> game_globals().g_MenuInputState.play_erase_sound();"] fn MenuInputState_PlayEraseSound (param_1 : * mut cModel :: CharaterController :: MenuInputState) -> () = 0x7937a3d57f9387fe);
    ghidra_func ! (fn MenuInputState_ReleaseHorizontalLatch (this : * mut cModel :: CharaterController :: MenuInputState) -> () = 0xa92ebea305d0b842);
    ghidra_func ! (fn MenuInputState_ReleasePageLatch (this : * mut cModel :: CharaterController :: MenuInputState) -> () = 0x111e460eab8cae02);
    ghidra_func ! (fn MenuInputState_ReleaseVerticalLatch (this : * mut cModel :: CharaterController :: MenuInputState) -> () = 0x6a7aebc49b6926c2);
    ghidra_func ! (# [deprecated = "MenuInputState_WasButtonPressed(&mut input, buttons, pad_index) -> input.was_button_pressed(buttons, pad_index);"] fn MenuInputState_WasButtonPressed (this : * mut cModel :: CharaterController :: MenuInputState , buttons : cModel :: CharaterController :: GamePadButton , pad_index : i32) -> BOOL = 0xf5b7ede1f616da48);
    ghidra_func ! (# [deprecated = "MenuInputState_WasCancelPressed(&mut game_globals().g_MenuInputState, pad_index, play_sound as u32, accept_right_click as u32) -> game_globals().g_MenuInputState.was_cancel_pressed(pad_index, play_sound, accept_right_click);"] fn MenuInputState_WasCancelPressed (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , play_sound : u32 , accept_right_click : u32) -> BOOL = 0xb1c6dd369523788b);
    ghidra_func ! (# [deprecated = "MenuInputState_WasCancelPressedOrRightClicked(&mut game_globals().g_MenuInputState, pad_index, play_sound as u32) -> game_globals().g_MenuInputState.was_cancel_pressed_or_right_clicked(pad_index, play_sound);"] fn MenuInputState_WasCancelPressedOrRightClicked (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , play_sound : u32) -> BOOL = 0x6d8d6f7476c1dc5e);
    ghidra_func ! (# [deprecated = "MenuInputState_WasCancelPressedOrRightClickedSilent(&mut game_globals().g_MenuInputState, pad_index) -> game_globals().g_MenuInputState.was_cancel_pressed_or_right_clicked_silent(pad_index);"] fn MenuInputState_WasCancelPressedOrRightClickedSilent (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32) -> BOOL = 0x1a34615fedb5d14e);
    ghidra_func ! (# [deprecated = "MenuInputState_WasConfirmPressed(&mut game_globals().g_MenuInputState, pad_index, play_sound as u32) -> game_globals().g_MenuInputState.was_confirm_pressed(pad_index, play_sound);"] fn MenuInputState_WasConfirmPressed (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , play_sound : u32) -> BOOL = 0xd2b5518c08b3c190);
    ghidra_func ! (# [deprecated = "MenuInputState_WasConfirmPressedOrTargetClicked(&mut game_globals().g_MenuInputState, pad_index, play_sound as u32, pointer_on_target as u32) -> game_globals().g_MenuInputState.was_confirm_pressed_or_target_clicked(pad_index, play_sound, pointer_on_target);"] fn MenuInputState_WasConfirmPressedOrTargetClicked (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , play_sound : u32 , pointer_on_target : u32) -> BOOL = 0x94017ead9e4c3010);
    ghidra_func ! (# [deprecated = "MenuInputState_WasDownInputPressed(&mut game_globals().g_MenuInputState, pad_index, trigger, play_sound as u32) -> game_globals().g_MenuInputState.was_down_input_pressed(pad_index, trigger, play_sound);"] fn MenuInputState_WasDownInputPressed (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , trigger : cModel :: CharaterController :: MenuInputTrigger , play_sound : u32) -> BOOL = 0x817500a06f624412);
    ghidra_func ! (# [deprecated = "MenuInputState_WasDownInputPressedSilent(&mut game_globals().g_MenuInputState, pad_index, trigger) -> game_globals().g_MenuInputState.was_down_input_pressed_silent(pad_index, trigger);"] fn MenuInputState_WasDownInputPressedSilent (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , trigger : cModel :: CharaterController :: MenuInputTrigger) -> BOOL = 0x77823d093861565);
    ghidra_func ! (# [deprecated = "MenuInputState_WasLeftInputPressed(&mut game_globals().g_MenuInputState, pad_index, trigger, play_sound as u32) -> game_globals().g_MenuInputState.was_left_input_pressed(pad_index, trigger, play_sound);"] fn MenuInputState_WasLeftInputPressed (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , trigger : cModel :: CharaterController :: MenuInputTrigger , play_sound : u32) -> BOOL = 0x3bf4dc8aea808691);
    ghidra_func ! (# [deprecated = "MenuInputState_WasNextPagePressed(&mut game_globals().g_MenuInputState, pad_index, trigger, play_sound as u32) -> game_globals().g_MenuInputState.was_next_page_pressed(pad_index, trigger, play_sound);"] fn MenuInputState_WasNextPagePressed (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , trigger : cModel :: CharaterController :: MenuInputTrigger , play_sound : u32) -> BOOL = 0x97fb3fd134d5f4b9);
    ghidra_func ! (# [deprecated = "MenuInputState_WasPrevPagePressed(&mut game_globals().g_MenuInputState, pad_index, trigger, play_sound as u32) -> game_globals().g_MenuInputState.was_prev_page_pressed(pad_index, trigger, play_sound);"] fn MenuInputState_WasPrevPagePressed (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , trigger : cModel :: CharaterController :: MenuInputTrigger , play_sound : u32) -> BOOL = 0x83053f7515c33cfc);
    ghidra_func ! (# [deprecated = "MenuInputState_WasRightInputPressed(&mut game_globals().g_MenuInputState, pad_index, trigger, play_sound as u32) -> game_globals().g_MenuInputState.was_right_input_pressed(pad_index, trigger, play_sound);"] fn MenuInputState_WasRightInputPressed (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , trigger : cModel :: CharaterController :: MenuInputTrigger , play_sound : u32) -> BOOL = 0x9d5dc667f39795eb);
    ghidra_func ! (# [deprecated = "MenuInputState_WasUpInputPressed(&mut game_globals().g_MenuInputState, pad_index, trigger, play_sound as u32) -> game_globals().g_MenuInputState.was_up_input_pressed(pad_index, trigger, play_sound);"] fn MenuInputState_WasUpInputPressed (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , trigger : cModel :: CharaterController :: MenuInputTrigger , play_sound : u32) -> BOOL = 0x72d4b5430357583a);
    ghidra_func ! (# [deprecated = "MenuInputState_WasUpInputPressedSilent(&mut game_globals().g_MenuInputState, pad_index, trigger) -> game_globals().g_MenuInputState.was_up_input_pressed_silent(pad_index, trigger);"] fn MenuInputState_WasUpInputPressedSilent (this : * mut cModel :: CharaterController :: MenuInputState , pad_index : i32 , trigger : cModel :: CharaterController :: MenuInputTrigger) -> BOOL = 0xff818d69dc6c2fd);
    ghidra_func ! (# [deprecated = "MenuNovel_Close() -> UIDataMenuManager::close_novel();"] fn MenuNovel_Close () -> () = 0x2d0b3db140cd736);
    ghidra_func ! (# [deprecated = "Minimap_AddEntityHandle(&mut handle).get() -> MinimapMut::of(scene).add_entity(handle); // (gameext/ui/map.rs)"] fn Minimap_AddEntityHandle (handle : * mut cModel :: Entity :: EntityHandle) -> BOOL = 0xc947f38bfc830156);
    ghidra_func ! (# [deprecated = "renamed to ParticleTargetInfo_EmitForObject"] fn ModelIndex_EmitParticle (obj_id : app :: Enums :: eObj , effect_no : i32 , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> () = 0x68a3361f6a39631);
    ghidra_func ! (# [deprecated = "ModelInfoExt_GetModelInfoFloat0x90(&mut ext, &mut out) -> ext.model_info_float_0x90();"] fn ModelInfoExt_GetModelInfoFloat0x90 (this : * mut cModel :: Behavior :: ModelInfoExt , out : * mut f32) -> BOOL = 0xb0797b3196e212e9);
    ghidra_func ! (# [deprecated = "MovieQueue_GetStatusById(handle_id) -> MovieQueueRef::of(scene).status(handle);"] fn MovieQueue_GetStatusById (handle_id : i32) -> Hw :: MovieStatusState = 0x8d4b06c0ec0806ef);
    ghidra_func ! (# [deprecated = "MovieQueue_HasActiveFrame() -> MovieQueueRef::of(scene).has_active_frame();"] fn MovieQueue_HasActiveFrame () -> BOOL = 0xe43bc165a8a183df);
    ghidra_func ! (# [deprecated = "MovieQueue_IsEmpty() -> MovieQueueRef::of(scene).is_empty();"] fn MovieQueue_IsEmpty () -> bool = 0x4d7579e453def816);
    ghidra_func ! (# [deprecated = "MovieQueue_PlayById(handle_id) -> MovieQueueMut::of(scene).play(handle);"] fn MovieQueue_PlayById (handle_id : i32) -> () = 0x2025ab6375a8ad0a);
    ghidra_func ! (# [deprecated = "MovieQueue_SetVolume(volume) -> MovieQueueMut::of(scene).set_volume(volume);"] fn MovieQueue_SetVolume (volume : f32) -> () = 0x492e33696ea1988f);
    ghidra_func ! (# [deprecated = "MovieQueue_Start(path, params, heap) -> MovieQueueMut::of(scene).start(path, params);"] fn MovieQueue_Start (path : * mut crate :: c_str , params : * mut Hw :: MoviePlayParams , heap : * mut Hw :: cHeapInfo) -> i32 = 0x299d2363e1f12ae5);
    ghidra_func ! (# [deprecated = "MovieQueue_StopById(handle_id) -> MovieQueueMut::of(scene).stop(handle);"] fn MovieQueue_StopById (handle_id : i32) -> () = 0x11936824d21ab830);
    ghidra_func ! (# [deprecated = "NPCManagerImplement_vGetMainNpcState(mgr) -> NpcManagerRef::of(scene)?.main_npc_state(); // (gameext/object/NPC.rs)"] fn NPCManagerImplement_vGetMainNpcState (this : * mut cModel :: NPC :: NPCManagerImplement) -> i32 = 0x41ddaa5a3fb04874);
    ghidra_func ! (# [deprecated = "NPCManagerImplement_vGetPartnerNpcState(mgr) -> NpcManagerRef::of(scene)?.partner_npc_state(); // (gameext/object/NPC.rs)"] fn NPCManagerImplement_vGetPartnerNpcState (this : * mut cModel :: NPC :: NPCManagerImplement) -> i32 = 0xbe53074a81f1f164);
    ghidra_func ! (# [deprecated = "NPC_IsPl1020ActiveFollowable(&mut npc).get() -> npc.is_pl1020_active_followable(); // (gameext/object/NPC.rs)"] fn NPC_IsPl1020ActiveFollowable (this : * mut cModel :: Behavior :: BAB :: NPC) -> BOOL = 0xac0c88223aecc3b5);
    ghidra_func ! (# [deprecated = "NPC_ResetAtPosRot(&mut npc, &mut position, &mut rotation) -> npc.teleport(position, rotation);"] fn NPC_ResetAtPosRot (npc : * mut cModel :: Behavior :: BAB :: NPC , position : * mut Hw :: cVec3 , rotation : * mut Hw :: cVec3) -> () = 0x69b6db45af03edf6);
    ghidra_func ! (# [deprecated = "NPC_SetTarget(&mut npc, &mut target, cooldown_secs) -> npc.set_target(target, cooldown_secs); (a negative cooldown is clamped to zero)"] fn NPC_SetTarget (npc : * mut cModel :: Behavior :: BAB :: NPC , target : * mut cModel :: Entity :: EntityHandle , retarget_cooldown : f32) -> () = 0x9b55c0b5b049a30d);
    ghidra_func ! (# [deprecated = "NPC_TeleportAndResetWaypoint(&mut npc, &mut pos) -> npc.teleport_and_reset_waypoint(pos); // (gameext/object/NPC.rs)"] fn NPC_TeleportAndResetWaypoint (this : * mut cModel :: Behavior :: BAB :: NPC , pos : * mut Math :: cVec4) -> () = 0x16692065aea277c4);
    ghidra_func ! (# [deprecated = "NPC_changeSetTypeFollow(&mut npc) -> npc.follow(scene); // (gameext/object/NPC.rs)"] fn NPC_changeSetTypeFollow (npc : * mut cModel :: Behavior :: BAB :: NPC) -> () = 0xb4042b592d443e8);
    ghidra_func ! (# [deprecated = "NPC_changeSetTypeIdle(&mut npc) -> npc.stay(); // (gameext/object/NPC.rs)"] fn NPC_changeSetTypeIdle (npc : * mut cModel :: Behavior :: BAB :: NPC) -> () = 0xae915e149bc3fa63);
    ghidra_func ! (# [deprecated = "NPC_dieDevola(&mut npc) -> npc.die_devola();"] fn NPC_dieDevola (npc : * mut cModel :: Behavior :: BAB :: NPC) -> () = 0xe18477e378138a8);
    ghidra_func ! (# [deprecated = "NPC_vIsPartnerControlled(&mut npc).get() -> npc.is_partner_controlled(); // (gameext/object/NPC.rs)"] fn NPC_vIsPartnerControlled (this : * mut cModel :: Behavior :: BAB :: NPC) -> BOOL = 0x70274d3acdd97b65);
    ghidra_func ! (# [deprecated = "NPC_vRequestMove(&mut npc, &mut pos, move_param) -> npc.request_move(pos, move_param); // (gameext/object/NPC.rs)"] fn NPC_vRequestMove (this : * mut cModel :: Behavior :: BAB :: NPC , target_pos : * mut Math :: cVec4 , move_param : i32) -> () = 0xf804a556a759ec92);
    ghidra_func ! (# [deprecated = "NPC_vRequestPath(&mut npc, path_param) -> npc.request_path(path_param); // (gameext/object/NPC.rs)"] fn NPC_vRequestPath (this : * mut cModel :: Behavior :: BAB :: NPC , path_param : i32) -> () = 0x1e881105c0f9152);
    ghidra_func ! (# [deprecated = "NPC_vRequestRoute(&mut npc, &mut puid, route_param) -> npc.request_route(scene, puid, route_param); // (gameext/object/NPC.rs)"] fn NPC_vRequestRoute (this : * mut cModel :: Behavior :: BAB :: NPC , puid : * mut hap :: Puid , route_param : i32) -> () = 0x706dc6820c776d8d);
    ghidra_func ! (# [deprecated = "NPC_vRequestTurn(&mut npc, &mut puid) -> npc.request_turn(scene, puid); // (gameext/object/NPC.rs)"] fn NPC_vRequestTurn (this : * mut cModel :: Behavior :: BAB :: NPC , puid : * mut hap :: Puid) -> () = 0xe3ed6f4dcf66d94d);
    ghidra_func ! (# [deprecated = "NPC_vShowModel(&mut npc) -> npc.show_model(); // (gameext/object/NPC.rs)"] fn NPC_vShowModel (this : * mut cModel :: Behavior :: BAB :: NPC) -> () = 0xba901ef07d8a104e);
    ghidra_func ! (# [deprecated = "NormalizeAngle(angle) -> angle.normalize_angle();"] fn NormalizeAngle (param_1 : f32) -> f32 = 0x26b8bb3795294db);
    ghidra_func ! (# [deprecated = "renamed to ParticleSocket_ReleaseController"] fn ParticleSocket_DestroyMaybe (unused : * mut Effect :: ParticleSocket , controller : * mut Effect :: ControllerNormalImpl) -> BOOL = 0xed36b2cc1d706b30);
    ghidra_func ! (fn ParticleSocket_FadeOut (this : * mut Effect :: ParticleSocket , fade_length : f32 , fade_delay : f32 , force_all : i32) -> () = 0x6f0aabd78aa284bb);
    ghidra_func ! (# [deprecated = "ParticleSocket_FadeOutEffects(&mut socket, duration, delay) -> socket.fade_out_effects(duration, delay);"] fn ParticleSocket_FadeOutEffects (this : * mut Effect :: ParticleSocket , fade_length : f32 , fade_delay : f32) -> () = 0x2dec2d9c71badce6);
    ghidra_func ! (# [deprecated = "ParticleSocket_IsActive(&mut socket) -> socket.is_active()"] fn ParticleSocket_IsActive (this : * mut Effect :: ParticleSocket) -> BOOL = 0xb7748460e5060dff);
    ghidra_func ! (# [deprecated = "ParticleSocket_SetColor(&mut socket, r, g, b, a) -> socket.set_color(cVec4::new(r, g, b, a));"] fn ParticleSocket_SetColor (socket : * mut Effect :: ParticleSocket , r : f32 , g : f32 , b : f32 , a : f32) -> () = 0x339afffaa5a9c10a);
    ghidra_func ! (# [deprecated = "renamed to ParticleSocket_FadeOut"] fn ParticleSocket_detach_or_stop_maybe (this : * mut Effect :: ParticleSocket , fade_length : f32 , fade_delay : f32 , force_all : i32) -> () = 0x6f0aabd78aa284bb);
    ghidra_func ! (fn ParticleSocket_dtor (this : * mut Effect :: ParticleSocket) -> () = 0xfce17083a11ae3c9);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_AssignTarget(&mut pti, entity, slot) -> handle.assign_particle_target(&mut pti, slot);"] fn ParticleTargetInfo_AssignTarget (this : * mut cModel :: Behavior :: ParticleTargetInfo , entity : * mut cModel :: Behavior :: Entity , parent_no : u8) -> () = 0xab5f8a7d9043e5b5);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_Emit(&mut target, particle, &mut pti) -> handle.emit_particle_targeted(&mut target, particle); (with ParticleTargetInfo_ctor)"] fn ParticleTargetInfo_Emit (container : * mut Effect :: EffectContainerId , effect_no : i32 , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> () = 0xd538cb7f36a09d37);
    ghidra_func ! (fn ParticleTargetInfo_EmitToTargets (container : * mut Effect :: EffectContainerId , effect_no : i32 , emit_matrix : * mut Math :: Matrix4x4f , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> i32 = 0xf91291c81a485adc);
    ghidra_func ! (# [deprecated = "renamed to ParticleTargetInfo_SetPlayerControlled"] fn ParticleTargetInfo_SetActive (this : * mut cModel :: Behavior :: ParticleTargetInfo , player_controlled : u32) -> () = 0x35e9c9884df2a32a);
    ghidra_func ! (fn ParticleTargetInfo_SetSocket (this : * mut cModel :: Behavior :: ParticleTargetInfo , socket : * mut Effect :: ParticleSocket) -> () = 0xb25f267890344c1a);
    ghidra_func ! (# [deprecated = "renamed to ParticleTargetInfo_SetDisplacement"] fn ParticleTargetInfo_SetTargetPos (this : * mut cModel :: Behavior :: ParticleTargetInfo , displacement : * mut Hw :: cVec3) -> () = 0x546d90244ee7834a);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_ctor(&mut pti) -> ParticleTargetInfo::new();"] fn ParticleTargetInfo_ctor (this : * mut cModel :: Behavior :: ParticleTargetInfo) -> * mut cModel :: Behavior :: ParticleTargetInfo = 0x576f0843f378c4b0);
    ghidra_func ! (# [deprecated = "renamed to EffectContainerId_FindEffectEntry"] fn ParticleTargetType_FindEffectEntry (container : * mut Effect :: EffectContainerId) -> * mut Hw :: EffectResource = 0xf20c64b1b0554ebf);
    ghidra_func ! (# [deprecated = "PauseMapEffectController_SetObjectivesVisible(&mut ctrl, vis) -> PauseMapMut::of(scene).set_3d_objectives_visible(vis);"] fn PauseMapEffectController_SetObjectivesVisible (this : * mut UI :: PauseMapEffectController , visible : BOOL) -> () = 0xad005fed6008ab2d);
    ghidra_func ! (# [deprecated = "PauseMapManager_CanShowPauseMap(&mut mgr) -> PauseMapRef::of(scene).can_show();"] fn PauseMapManager_CanShowPauseMap (this : * mut UI :: PauseMapManager) -> BOOL = 0xd62ca3a60cb0055e);
    ghidra_func ! (# [deprecated = "PauseMapManager_ClearWaypointAndEntity(&mut mgr) -> PauseMapMut::of(scene).clear_waypoint();"] fn PauseMapManager_ClearWaypointAndEntity (this : * mut UI :: PauseMapManager) -> () = 0x358b97a67156a237);
    ghidra_func ! (# [deprecated = "PauseMapManager_IsMapIconCategoryHidden(&mut mgr, cat) -> PauseMapRef::of(scene).is_category_hidden(cat);"] fn PauseMapManager_IsMapIconCategoryHidden (this : * mut UI :: PauseMapManager , category : u32) -> BOOL = 0xa1c6c8fc230c5932);
    ghidra_func ! (# [deprecated = "PauseMapManager_IsMapIconEntryVisible(&mut mgr, cat, id) -> PauseMapRef::of(scene).is_entry_visible(cat, id);"] fn PauseMapManager_IsMapIconEntryVisible (this : * mut UI :: PauseMapManager , category : u32 , entry_id : i32) -> BOOL = 0x420eda008da38982);
    ghidra_func ! (# [deprecated = "PauseMapManager_IsReadyToDrawMap(&mut mgr) -> PauseMapRef::of(scene).is_ready_to_draw();"] fn PauseMapManager_IsReadyToDrawMap (this : * mut UI :: PauseMapManager) -> BOOL = 0x59e79c2d98add460);
    ghidra_func ! (# [deprecated = "PauseMapManager_SetMapIconCategoryHidden(&mut mgr, cat, hidden) -> PauseMapMut::of(scene).set_category_hidden(cat, hidden);"] fn PauseMapManager_SetMapIconCategoryHidden (this : * mut UI :: PauseMapManager , category : u32 , hidden : BOOL) -> () = 0x9443ac1a7ce6ab3d);
    ghidra_func ! (# [deprecated = "PauseMapManager_SetMapIconEntryHidden(&mut mgr, cat, id, hidden) -> PauseMapMut::of(scene).set_entry_hidden(cat, id, hidden);"] fn PauseMapManager_SetMapIconEntryHidden (this : * mut UI :: PauseMapManager , category : u32 , entry_id : i32 , hidden : BOOL) -> () = 0xb8f98c824f4a360d);
    ghidra_func ! (# [deprecated = "PauseMapManager_SetWaypoint(&mut mgr, &mut pos, &mut puid) -> PauseMapMut::of(scene).set_waypoint(pos);"] fn PauseMapManager_SetWaypoint (this : * mut UI :: PauseMapManager , position : * mut Hw :: cVec3 , target_puid : * mut hap :: Puid) -> () = 0x25f6d081761c0cc);
    ghidra_func ! (# [deprecated = "PauseMapManager_SetWaypointAtCameraTarget(&mut mgr) -> PauseMapMut::of(scene).set_waypoint_at_camera_target();"] fn PauseMapManager_SetWaypointAtCameraTarget (this : * mut UI :: PauseMapManager) -> () = 0xc12636c3188130b6);
    ghidra_func ! (# [deprecated = "PauseMenu_IsInOpeningState() -> pause_menu_active(); // (gameext/runtime/game_state.rs)"] fn PauseMenu_IsInOpeningState () -> i32 = 0xceb7de823aa7b768);
    ghidra_func ! (fn PhysicsManager_Update (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager , timescale : f32 , param_3 : u32) -> () = 0xce1088edc152f9e0);
    ghidra_func ! (fn PhysicsManager_apply_clh (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager , clh_file : * mut crate :: c_str , entity : * mut cModel :: Behavior :: Behavior) -> () = 0x1e5442f9f580ab3f);
    ghidra_func ! (fn PhysicsManager_apply_clp (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager , physics_file : * mut crate :: c_str , entity : * mut cModel :: Behavior :: Behavior , entityOther : * mut cModel :: Behavior :: Behavior , blendFactor : f32) -> BOOL = 0x9dabf63585fb6f9b);
    ghidra_func ! (fn PhysicsManager_apply_clw (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager , clw_file : * mut crate :: c_str , entity : * mut cModel :: Behavior :: Behavior) -> () = 0xc98e9578cb9aa065);
    ghidra_func ! (fn PhysicsManager_ctor (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager) -> * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager = 0x8fd453900177b40f);
    ghidra_func ! (fn PhysicsManager_dtor (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager) -> () = 0xce10746d209c6315);
    ghidra_func ! (# [deprecated = "Pl0000_AddRandomDrugSFXDistortion(&mut player) -> player.add_random_drug_sfx_distortion();"] fn Pl0000_AddRandomDrugSFXDistortion (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x150c8a20038a7ca0);
    ghidra_func ! (# [deprecated = "Pl0000_AddStateAbnormality(&mut player, id, duration) -> player.add_state_abnormality(id, duration); (negative duration clamps to 0)"] fn Pl0000_AddStateAbnormality (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , abnormality_id : i32 , duration : f32) -> () = 0xdec1b55c5edb32c9);
    ghidra_func ! (# [deprecated = "Pl0000_AggregatePassiveSkillBonus(&mut player, chip, 0) -> player.chip_bonus(chip);"] fn Pl0000_AggregatePassiveSkillBonus (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , chip_id : Hw :: SaveData :: ChipId , mode : i32) -> f32 = 0x92e258991ac71478);
    ghidra_func ! (# [deprecated = "Pl0000_ApplyKnockbackFromPosition(&mut player, &mut origin, force) -> player.apply_flight_knockback_from(origin, force); // (gameext/player/flight_unit.rs)"] fn Pl0000_ApplyKnockbackFromPosition (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , origin : * mut Math :: cVec4 , force : f32) -> () = 0xfa4e3910b6a382a3);
    ghidra_func ! (fn Pl0000_CanJumpOnAnimal (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , animal : * mut cModel :: Behavior :: Entity) -> BOOL = 0x131e8c5d7ac9588a);
    ghidra_func ! (fn Pl0000_CanStartRiding (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , animal : * mut cModel :: Behavior :: Entity) -> BOOL = 0xd3ceb28e4ad645c6);
    ghidra_func ! (# [deprecated = "Pl0000_CancelPodProgram(&mut player) -> player.cancel_pod_program();"] fn Pl0000_CancelPodProgram (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xf5b03901048543f2);
    ghidra_func ! (# [deprecated = "Pl0000_CancelPodProgramUntilRelease(&mut player) -> player.cancel_pod_program_until_release();"] fn Pl0000_CancelPodProgramUntilRelease (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x1a95d8eb022e9ead);
    ghidra_func ! (# [deprecated = "Pl0000_ClearInputBuffersAndSetInteractionCooldown(&mut pl, duration) -> pl.clear_input_buffers_with_cooldown(duration); // (gameext/player/player_combat.rs)"] fn Pl0000_ClearInputBuffersAndSetInteractionCooldown (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0x23f0de940e9bcc7d);
    ghidra_func ! (# [deprecated = "Pl0000_ClearItemBuffsAndVfx(&mut player) -> player.clear_item_buffs();"] fn Pl0000_ClearItemBuffsAndVfx (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xdb832b7eec3c50d3);
    ghidra_func ! (# [deprecated = "Pl0000_ClearMusicDistortion(pl, BOOL::TRUE) -> pl.clear_music_distortion();"] fn Pl0000_ClearMusicDistortion (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , stop_bgm_effects : BOOL) -> () = 0xa10f8e556f8deb51);
    ghidra_func ! (# [deprecated = "Pl0000_ClearPodStopAtPos(&mut player) -> player.clear_pod_stop();"] fn Pl0000_ClearPodStopAtPos (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xa10866e8b19e1ce3);
    ghidra_func ! (# [deprecated = "Pl0000_ClearSelf_DestructWeakness(&mut player) -> player.clear_self_destruct_weakness();"] fn Pl0000_ClearSelf_DestructWeakness (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x4e23da9adcfc0e80);
    ghidra_func ! (fn Pl0000_ConsumeLiquor (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x1a5d1c7703c9a50b);
    ghidra_func ! (fn Pl0000_CurWeaponType (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> u32 = 0x421d5d6fad27042d);
    ghidra_func ! (# [deprecated = "Pl0000_CureAllStatuses(&mut player) -> player.cure_all_statuses();"] fn Pl0000_CureAllStatuses (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x526c83703ec6a513);
    ghidra_func ! (# [deprecated = "Pl0000_CureAudioAbnormalities(&mut player) -> player.cure_audio_abnormalities();"] fn Pl0000_CureAudioAbnormalities (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xe4449bb183f65c05);
    ghidra_func ! (# [deprecated = "Pl0000_CureControl(&mut player) -> player.cure_control();"] fn Pl0000_CureControl (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x28c73aefe530eede);
    ghidra_func ! (# [deprecated = "Pl0000_CureMosaicBlind(&mut player) -> player.cure_mosaic_blindness();"] fn Pl0000_CureMosaicBlind (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x1d4ae86634115870);
    ghidra_func ! (# [deprecated = "Pl0000_EndOverclockEffect(&mut player) -> player.end_overclock_effect();"] fn Pl0000_EndOverclockEffect (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xcc46555ef4477feb);
    ghidra_func ! (# [deprecated = "Pl0000_GetActiveMeleeAttackMultiplier(&mut player) -> player.melee_attack_buff_multiplier();"] fn Pl0000_GetActiveMeleeAttackMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> f32 = 0x2d671084ac7e88d8);
    ghidra_func ! (# [deprecated = "Pl0000_GetActiveRangedAttackMultiplier(&mut player) -> player.ranged_attack_buff_multiplier();"] fn Pl0000_GetActiveRangedAttackMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> f32 = 0x851a007f589208a4);
    ghidra_func ! (# [deprecated = "Pl0000_GetAttackMultiplier(&mut player) -> player.attack_multiplier();"] fn Pl0000_GetAttackMultiplier (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> f32 = 0x1d874fadbe6eba2e);
    ghidra_func ! (# [deprecated = "Pl0000_GetBaseAttack(&mut player) -> player.base_attack();"] fn Pl0000_GetBaseAttack (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> i32 = 0xf761ad31bc123568);
    ghidra_func ! (# [deprecated = "Pl0000_GetChipLevel(&mut player, chip) -> player.chip_level(chip); (-1 is None)"] fn Pl0000_GetChipLevel (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , chip_id : Hw :: SaveData :: ChipId) -> i32 = 0xaf4e56bae51b2243);
    ghidra_func ! (# [deprecated = "Pl0000_GetExp(&mut player) -> player.exp();"] fn Pl0000_GetExp (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> i32 = 0x3af99329b03fda04);
    ghidra_func ! (# [deprecated = "Pl0000_GetFishingAreaCastDirection(&mut pl, &mut out) -> pl.fishing_area_cast_direction(); // (gameext/player/player_combat.rs)"] fn Pl0000_GetFishingAreaCastDirection (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , outDir : * mut Math :: cVec4) -> * mut Math :: cVec4 = 0x54abe73a8973e3fc);
    ghidra_func ! (# [deprecated = "Pl0000_GetFlightUnit(&mut player) -> player.reset_flight_unit_attachments();"] fn Pl0000_GetFlightUnit (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> * mut cModel :: Behavior :: BAB :: BehaviorFlightUnit = 0x1fc2511bf53a1970);
    ghidra_func ! (# [deprecated = "Pl0000_GetLockonProximityAnimSpeed(&mut player) -> player.lock_on_animation_speed();"] fn Pl0000_GetLockonProximityAnimSpeed (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> f32 = 0xee3ea3bc18625b1a);
    ghidra_func ! (# [deprecated = "Pl0000_GetNextLevelExp(&mut player) -> player.next_level_exp();"] fn Pl0000_GetNextLevelExp (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> i32 = 0xaae18d087b868154);
    ghidra_func ! (# [deprecated = "Pl0000_GetPartnerNavAnchorPos(&mut pl, &mut out).get() -> pl.partner_nav_anchor_pos(); // (gameext/player/player_movement.rs)"] fn Pl0000_GetPartnerNavAnchorPos (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , out_pos : * mut Math :: cVec4) -> BOOL = 0x14c86d4025b4832e);
    ghidra_func ! (# [deprecated = "Pl0000_GetPassiveSkillBonusAtLevel(&mut player, chip, level, i32::from(second_value)) -> player.chip_bonus_at_level(chip, level, second_value); (level clamps to 8)"] fn Pl0000_GetPassiveSkillBonusAtLevel (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , chip_id : Hw :: SaveData :: ChipId , level : i32 , value_column : i32) -> f32 = 0x3f47421a6f06325c);
    ghidra_func ! (# [deprecated = "Pl0000_GetPassiveSkillOrDefault(&mut player, &mut out, index) -> out = player.chip_slot(index);"] fn Pl0000_GetPassiveSkillOrDefault (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , out : * mut lib :: StaticArrays :: PassiveSkill , index : u32) -> * mut lib :: StaticArrays :: PassiveSkill = 0x33218ef5f915ebf3);
    ghidra_func ! (# [deprecated = "Pl0000_GetPodFireRay(&mut pl, &mut pos, &mut dir) -> pl.pod_fire_ray(); // (gameext/player/player_combat.rs)"] fn Pl0000_GetPodFireRay (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , out_pos : * mut Hw :: cVec3 , out_dir : * mut Hw :: cVec3) -> i32 = 0xf8a45ee5064eb4b3);
    ghidra_func ! (# [deprecated = "Pl0000_GetTransform(&mut pl, &mut out).get() -> pl.shooting_anchor_matrix(); (Some(out) for TRUE)"] fn Pl0000_GetTransform (pl : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , out : * mut Math :: Matrix4x4f) -> BOOL = 0x8a0e6eb33cbff5ce);
    ghidra_func ! (# [deprecated = "Pl0000_GetWeaponsExAtkCombo(&mut player, slot) -> player.weapon_attack_combo_mut(slot);"] fn Pl0000_GetWeaponsExAtkCombo (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , weapon_index : i32) -> * mut cModel :: BehaviorEx :: ExAtkCombo = 0x5ac276f3b39a3cbf);
    ghidra_func ! (# [deprecated = "Pl0000_HandlePickupAnimsOnPl(&mut pl, &mut item) -> pl.start_pickup(&mut item); // (gameext/player/player_pickup.rs)"] fn Pl0000_HandlePickupAnimsOnPl (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , item_entity : * mut cModel :: Behavior :: Entity) -> () = 0xc8d9d41676656feb);
    ghidra_func ! (# [deprecated = "Pl0000_HandleWeaponParentAttachment(pl, current, paired) -> pl.attach_weapons_to_parents(current != 0, paired != 0); // (gameext/animations/weapons.rs)"] fn Pl0000_HandleWeaponParentAttachment (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , attach_current : i32 , attach_paired : i32) -> () = 0xc90a298e44a4e7dd);
    ghidra_func ! (# [deprecated = "Pl0000_HasDoneTutorialAction(&mut pl, bits).get() -> pl.has_done_tutorial_action(bits); // (gameext/player/player_combat.rs)"] fn Pl0000_HasDoneTutorialAction (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , actionBits : u32) -> BOOL = 0x87cb43cab7f2d93d);
    ghidra_func ! (# [deprecated = "Pl0000_HasStateAbnormality(&mut player, id) -> player.has_state_abnormality(id);"] fn Pl0000_HasStateAbnormality (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , abnormality_id : i32) -> BOOL = 0x45c2f99f82f34ccb);
    ghidra_func ! (# [deprecated = "Pl0000_InflictRandomStateAbnormality(&mut player) -> player.inflict_random_state_abnormality();"] fn Pl0000_InflictRandomStateAbnormality (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x8c7869f5bfd3f2aa);
    ghidra_func ! (# [deprecated = "Pl0000_IsAutoChipsBuffActive(&mut player) -> player.is_auto_chips_buff_active();"] fn Pl0000_IsAutoChipsBuffActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xca19f2f329400f82);
    ghidra_func ! (# [deprecated = "Pl0000_IsCooldownReductionActive(&mut player) -> player.is_cooldown_reduction_active();"] fn Pl0000_IsCooldownReductionActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x14dbfe94afa49e5f);
    ghidra_func ! (# [deprecated = "Pl0000_IsFlightSuitAnimDone(&mut player).get() -> player.is_flight_suit_anim_done();"] fn Pl0000_IsFlightSuitAnimDone (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x8ee9f9189ee3857d);
    ghidra_func ! (# [deprecated = "Pl0000_IsFootprintSuppressedState(&mut player).get() -> player.is_footprint_suppressed(); // (gameext/player/player_movement.rs)"] fn Pl0000_IsFootprintSuppressedState (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xe8671e10dbd081fa);
    ghidra_func ! (# [deprecated = "Pl0000_IsGoldMultiplierActive(&mut player) -> player.is_gold_buff_active();"] fn Pl0000_IsGoldMultiplierActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xf319204b577b93b2);
    ghidra_func ! (fn Pl0000_IsInDieMoveOrStaggerState (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x9bb3f23bdbf22351);
    ghidra_func ! (# [deprecated = "Pl0000_IsInHitOrKnockdownStateRange(&mut pl).get() -> pl.is_in_hit_or_knockdown_state_range(); // (gameext/player/player_combat.rs)"] fn Pl0000_IsInHitOrKnockdownStateRange (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xc6c66f6717747ff9);
    ghidra_func ! (# [deprecated = "Pl0000_IsMeleeAttackMultiplierActive(&mut player) -> player.is_melee_attack_buff_active();"] fn Pl0000_IsMeleeAttackMultiplierActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xb088be4efcb3648f);
    ghidra_func ! (# [deprecated = "Pl0000_IsMeleeDefenseMultiplierActive(&mut player) -> player.is_melee_defense_buff_active();"] fn Pl0000_IsMeleeDefenseMultiplierActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xb76571576c2bc752);
    ghidra_func ! (# [deprecated = "Pl0000_IsMovementSpeedMultiplierActive(&mut player) -> player.is_movement_speed_buff_active();"] fn Pl0000_IsMovementSpeedMultiplierActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xb24f16f650cf6b6f);
    ghidra_func ! (# [deprecated = "Pl0000_IsPodProgramUnavailable(&mut player).get() -> player.is_pod_program_unavailable();"] fn Pl0000_IsPodProgramUnavailable (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x23817a7d7de67c4e);
    ghidra_func ! (# [deprecated = "Pl0000_IsPodShootLockedUntilRelease(&mut pl).get() -> pl.is_pod_shoot_locked_until_release(); // (gameext/player/player_combat.rs)"] fn Pl0000_IsPodShootLockedUntilRelease (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x372f477776b16d5);
    ghidra_func ! (# [deprecated = "Pl0000_IsRangedAttackMultiplierActive(&mut player) -> player.is_ranged_attack_buff_active();"] fn Pl0000_IsRangedAttackMultiplierActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xde895c5b25ba2d4);
    ghidra_func ! (# [deprecated = "Pl0000_IsRangedDefenseMultiplierActive(&mut player) -> player.is_ranged_defense_buff_active();"] fn Pl0000_IsRangedDefenseMultiplierActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x6071a99824cd7e2);
    ghidra_func ! (# [deprecated = "Pl0000_IsRecoveredChipsActive(&mut player) -> player.is_recovered_chips_active();"] fn Pl0000_IsRecoveredChipsActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xcceee9392e912032);
    ghidra_func ! (# [deprecated = "Pl0000_IsStaggerImmunityActive(&mut player) -> player.is_stagger_immune();"] fn Pl0000_IsStaggerImmunityActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xc442dfe035f68b7a);
    ghidra_func ! (# [deprecated = "Pl0000_IsType40BladeMaxLevel(&mut player) -> player.has_max_level_type40_blade();"] fn Pl0000_IsType40BladeMaxLevel (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xd2ec228b8d64c662);
    ghidra_func ! (# [deprecated = "Pl0000_IsUninteractable(pl) != 0 -> pl.is_uninteractable();"] fn Pl0000_IsUninteractable (pl : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> i32 = 0x7bb42896023ca44a);
    ghidra_func ! (# [deprecated = "Pl0000_IsWeakened(&mut player) -> player.is_weakened();"] fn Pl0000_IsWeakened (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xfe2da6f90a5c7a0c);
    ghidra_func ! (# [deprecated = "Pl0000_Kill(&mut player) -> player.kill(); // player.start_death() is the guarded form (gameext/player/playerext.rs)"] fn Pl0000_Kill (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x31c6badf9684402);
    ghidra_func ! (# [deprecated = "Pl0000_LockOnTo(&mut player, &mut target) -> player.lock_on_to(target); // the wrapper returns false and skips the call for the character itself, a gone, hacked or untargetable target (gameext/player/player_lock_on.rs)"] fn Pl0000_LockOnTo (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , target : * mut cModel :: Entity :: EntityHandle) -> () = 0x8bdee86d9c7d97b2);
    ghidra_func ! (# [deprecated = "Pl0000_ProcessForceBreakFree(&mut pl, BOOL::TRUE) -> pl.dismount(); // returns whether the player was riding; FALSE has no wrapper (gameext/world/animals.rs)"] fn Pl0000_ProcessForceBreakFree (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , applyRootMotion : BOOL) -> () = 0x11e1107dc98c254e);
    ghidra_func ! (# [deprecated = "Pl0000_RecoverAndResetPosition(&mut player, &mut pos) -> player.recover_and_reset_position(pos); // (gameext/player/player_movement.rs)"] fn Pl0000_RecoverAndResetPosition (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , pos : * mut Math :: cVec4) -> () = 0xc0fb6f36f32367ca);
    ghidra_func ! (# [deprecated = "Pl0000_ReleaseLockOn(&mut player) -> player.release_lock_on(); // (gameext/player/player_lock_on.rs)"] fn Pl0000_ReleaseLockOn (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x65f71d019638651e);
    ghidra_func ! (# [deprecated = "Pl0000_ReleasePodProgram(&mut player, pod, release_state) -> player.release_pod_program(pod, Some(release_state)); (None for !AnimationState::Neutral, the -1 no-state-change value)"] fn Pl0000_ReleasePodProgram (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , pod : * mut cModel :: Behavior :: BehaviorFunnel , release_state : app :: Enums :: AnimationState) -> () = 0xcf316a62d194ff4f);
    ghidra_func ! (fn Pl0000_ResetPlayerAtPosRot (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , position : * mut Hw :: cVec3 , rotation : * mut Hw :: cVec3 , reset_camera : u32 , player_freeze_duration : f32) -> () = 0xc3d39e13ec180c2d);
    ghidra_func ! (# [deprecated = "Pl0000_SetArtilleryHandleAndTimer(&mut pl, &mut handle) -> pl.set_artillery_handle(handle); // (gameext/player/player_movement.rs)"] fn Pl0000_SetArtilleryHandleAndTimer (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , handle : * mut cModel :: Entity :: EntityHandle) -> () = 0x65c22e62cc89a5d8);
    ghidra_func ! (# [deprecated = "Pl0000_SetAutoChipsBuff(&mut player, seconds) -> player.set_auto_chips_buff(seconds); (negative seconds clamp to 0)"] fn Pl0000_SetAutoChipsBuff (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0xb89829d38c7b8028);
    ghidra_func ! (# [deprecated = "Pl0000_SetCooldownReduction(&mut player, reduction, duration) -> player.set_cooldown_reduction(reduction, duration);"] fn Pl0000_SetCooldownReduction (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reduction : f32 , duration : f32) -> () = 0x471aac1417e6570c);
    ghidra_func ! (# [deprecated = "Pl0000_SetFlightModeFighter(&mut player, BOOL::from(reset)) -> if reset { player.set_flight_form_now(FlightForm::Fighter) } else { player.request_flight_form(FlightForm::Fighter) }; (does nothing and returns false without a flight unit)"] fn Pl0000_SetFlightModeFighter (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reset : BOOL) -> () = 0xb52c606f47766862);
    ghidra_func ! (# [deprecated = "Pl0000_SetFlightModeRobot(&mut player, BOOL::from(reset)) -> if reset { player.set_flight_form_now(FlightForm::Robot) } else { player.request_flight_form(FlightForm::Robot) }; (does nothing and returns false without a flight unit)"] fn Pl0000_SetFlightModeRobot (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reset : BOOL) -> () = 0xefb438ac2fde2689);
    ghidra_func ! (# [deprecated = "Pl0000_SetGoldMultiplier(&mut player, multiplier, duration) -> player.set_gold_multiplier(multiplier, duration);"] fn Pl0000_SetGoldMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , multiplier : f32 , timer : f32) -> () = 0xc27e8c3f94a71bb7);
    ghidra_func ! (# [deprecated = "Pl0000_SetInteractionTimeout(&mut player, duration) -> player.set_interaction_timeout(duration);"] fn Pl0000_SetInteractionTimeout (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , timeout : f32) -> () = 0x6acf851b1a307b50);
    ghidra_func ! (# [deprecated = "Pl0000_SetLeaderPlayerHandle(&mut pl, &mut handle) -> pl.set_leader_player_handle(handle); // (gameext/player/player_movement.rs)"] fn Pl0000_SetLeaderPlayerHandle (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , handle : * mut cModel :: Entity :: EntityHandle) -> () = 0xc850fe05ce1cf8fb);
    ghidra_func ! (# [deprecated = "Pl0000_SetMeleeAttackMultiplier(&mut player, multiplier, duration) -> player.set_melee_attack_multiplier(multiplier, duration);"] fn Pl0000_SetMeleeAttackMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , atk_mul : f32 , atk_mul_timer : f32) -> () = 0xad8cfd77f3648074);
    ghidra_func ! (# [deprecated = "Pl0000_SetMeleeDefenseMultiplier(&mut player, multiplier, duration) -> player.set_melee_defense_multiplier(multiplier, duration);"] fn Pl0000_SetMeleeDefenseMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reduction : f32 , duration : f32) -> () = 0x5e68ecf65826cdca);
    ghidra_func ! (# [deprecated = "Pl0000_SetMovementSpeedMultiplier(&mut player, multiplier, duration) -> player.set_movement_speed_multiplier(multiplier, duration);"] fn Pl0000_SetMovementSpeedMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , multiplier : f32 , duration : f32) -> () = 0xa0a01506dc3b02f9);
    ghidra_func ! (# [deprecated = "Pl0000_SetPassiveSkill(&mut player, index, chip, level) -> player.set_chip_slot(index, chip, level); (level clamps to 8)"] fn Pl0000_SetPassiveSkill (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , skill_index : u32 , chip_index : Hw :: SaveData :: ChipId , chip_level : i32) -> () = 0xb24cc10796806b9);
    ghidra_func ! (# [deprecated = "Pl0000_SetRangedAttackMultiplier(&mut player, multiplier, duration) -> player.set_ranged_attack_multiplier(multiplier, duration);"] fn Pl0000_SetRangedAttackMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , multiplier : f32 , timer : f32) -> () = 0x910a13d7c68cf441);
    ghidra_func ! (# [deprecated = "Pl0000_SetRangedDefenseMultiplier(&mut player, multiplier, duration) -> player.set_ranged_defense_multiplier(multiplier, duration);"] fn Pl0000_SetRangedDefenseMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reduction : f32 , duration : f32) -> () = 0x85ab95fff1d5e4ea);
    ghidra_func ! (# [deprecated = "Pl0000_SetStaggerImmunity(&mut player, duration) -> player.set_stagger_immunity(duration);"] fn Pl0000_SetStaggerImmunity (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0xb71f4202e65c7d5b);
    ghidra_func ! (# [deprecated = "Pl0000_SetTutorialActionDone(&mut pl, actions) -> pl.set_tutorial_actions_done(actions);"] fn Pl0000_SetTutorialActionDone (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , actionBits : u32) -> () = 0x52c83b565b326741);
    ghidra_func ! (# [deprecated = "Pl0000_ShortenPodCooldowns(&mut player) -> player.shorten_pod_cooldowns();"] fn Pl0000_ShortenPodCooldowns (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x1ac62e62d06e169f);
    ghidra_func ! (# [deprecated = "Pl0000_ShouldShowGunCursor(&mut pl).get() -> pl.should_show_gun_cursor(); // (gameext/player/player_combat.rs)"] fn Pl0000_ShouldShowGunCursor (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x52583a932ced1257);
    ghidra_func ! (# [deprecated = "Pl0000_SpawnFlightUnitBullet(&mut player, &mut aim_dir, &mut spawn_pos, &mut muzzle_dir) -> player.spawn_flight_unit_bullet(aim_dir, spawn_pos, muzzle_dir);"] fn Pl0000_SpawnFlightUnitBullet (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , aim_dir : * mut Hw :: cVec3 , spawn_pos : * mut Hw :: cVec3 , muzzle_dir : * mut Hw :: cVec3) -> () = 0xf55c36578a9e98c9);
    ghidra_func ! (# [deprecated = "Pl0000_SpawnFlightUnitBurstMissile(&mut player, pattern, index) -> player.spawn_flight_unit_burst_missile(pattern, index); (does nothing for a pattern outside 0..=3)"] fn Pl0000_SpawnFlightUnitBurstMissile (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , pattern : i32 , index : i32) -> () = 0x572af8d20acf84a6);
    ghidra_func ! (# [deprecated = "Pl0000_SpawnFlightUnitMissile(&mut player, index) -> player.spawn_flight_unit_missile(index);"] fn Pl0000_SpawnFlightUnitMissile (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , index : i32) -> () = 0xfd60d652cb14da8c);
    ghidra_func ! (# [deprecated = "Pl0000_StartMShield(&mut player, level, seconds) -> player.start_m_shield(level, seconds); (level clamps to 0..=2, seconds to >= 0)"] fn Pl0000_StartMShield (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , level : i32 , seconds : f32) -> () = 0x549fbac58162d5d6);
    ghidra_func ! (# [deprecated = "Pl0000_StartOverclockEffect(&mut player) -> player.start_overclock_effect();"] fn Pl0000_StartOverclockEffect (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x98f0d9b3e14522bc);
    ghidra_func ! (# [deprecated = "Pl0000_StartPShield(&mut player, level, seconds) -> player.start_p_shield(level, seconds); (level clamps to 0..=2, seconds to >= 0)"] fn Pl0000_StartPShield (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , level : i32 , seconds : f32) -> () = 0xc6435e68b08ea06b);
    ghidra_func ! (# [deprecated = "Pl0000_StartPodProgramCooldown(&mut player, program, charge_level) -> player.start_pod_program_cooldown(program, charge_level); (charge_level clamped to 0..=2)"] fn Pl0000_StartPodProgramCooldown (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , program : Hw :: SaveData :: EPodProgram , charge_level : i32) -> () = 0xeb0c55c2b6291293);
    ghidra_func ! (fn Pl0000_StartRiding (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , mount : * mut cModel :: Behavior :: Entity) -> () = 0xf1b4c4a29fa2f4e2);
    ghidra_func ! (# [deprecated = "Pl0000_SteerAirVelocity(&mut player, speed, BOOL::from(along_facing), BOOL::from(fast_blend)) -> player.steer_air_velocity(speed, along_facing, fast_blend);"] fn Pl0000_SteerAirVelocity (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , speed : f32 , along_facing : BOOL , fast_blend : BOOL) -> () = 0xb24a09c84849cc47);
    ghidra_func ! (# [deprecated = "Pl0000_StopPodAtPos(&mut player, &mut pos) -> player.stop_pod_at(pos);"] fn Pl0000_StopPodAtPos (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , pos : * mut Hw :: cVec3) -> () = 0xc32b89e43f4ff9b7);
    ghidra_func ! (# [deprecated = "Pl0000_StopPodProgramChargeEffect(&mut player) -> player.stop_pod_program_charge_effect();"] fn Pl0000_StopPodProgramChargeEffect (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x7c56621fba110686);
    ghidra_func ! (# [deprecated = "Pl0000_StopWeaponParentsFollowing(pl) -> pl.stop_weapon_parents_following(); // (gameext/animations/weapons.rs)"] fn Pl0000_StopWeaponParentsFollowing (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x9828e5705ba5160d);
    ghidra_func ! (# [deprecated = "Pl0000_TickAnimWithRootMotion(pl, anim_speed, xz, y, turn) -> pl.tick_anim_with_root_motion(anim_speed, xz, y, turn);"] fn Pl0000_TickAnimWithRootMotion (pl : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , anim_speed : f32 , xz_move_scale : f32 , y_move_scale : f32 , turn_scale : f32) -> () = 0x4ee476724bf9c43);
    ghidra_func ! (# [deprecated = "Pl0000_TryCastPodProgram(&mut player).get() -> player.try_cast_pod_program();"] fn Pl0000_TryCastPodProgram (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x3d31de63f5f806a3);
    ghidra_func ! (# [deprecated = "Pl0000_TryGetOnFlightUnit(&mut player) -> player.try_get_on_flight_unit();"] fn Pl0000_TryGetOnFlightUnit (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x19a5eff5a75ef1f0);
    ghidra_func ! (# [deprecated = "Pl0000_UpdateChipEffects(&mut player, BOOL::FALSE) -> player.refresh_chip_effects();"] fn Pl0000_UpdateChipEffects (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , tick : BOOL) -> () = 0x6bff1a6ee7e08712);
    ghidra_func ! (fn Pl0000_addRedGirl (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x77375d86b056dd76);
    ghidra_func ! (# [deprecated = "Pl0000_calculatePlayerDamage(&mut pl, damage, damage_scale, is_melee, level_diff) -> pl.damage_taken(scene, damage, damage_scale, is_melee.get()); // level_diff is never read (gameext/player/player_damage.rs)"] fn Pl0000_calculatePlayerDamage (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , damage : i32 , damage_scale : f32 , is_melee : BOOL , level_diff : i32) -> i32 = 0x44d1d03e4179b935);
    ghidra_func ! (fn Pl0000_changePlayer (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xb0e1c05cd8ff74c9);
    ghidra_func ! (fn Pl0000_changePlayerFinal (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xc27258b7e10c302e);
    ghidra_func ! (# [deprecated = "Pl0000_clear2BDieFilter() -> clear_2b_die_filter(scene);"] fn Pl0000_clear2BDieFilter () -> () = 0xc2632ad27dd876b1);
    ghidra_func ! (# [deprecated = "Pl0000_clearControlHacked(&mut pl) -> pl.clear_control_hacked(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_clearControlHacked (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xb01fcf64d8ccc53b);
    ghidra_func ! (fn Pl0000_clearForceEmpNoise (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xb04f257ea32e885);
    ghidra_func ! (# [deprecated = "Pl0000_clearUINoiseFilter() -> clear_ui_noise_filter(scene);"] fn Pl0000_clearUINoiseFilter () -> () = 0xd69529c802bfda2);
    ghidra_func ! (fn Pl0000_clearUIPollutionGauge (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x3e6400ea734e1772);
    ghidra_func ! (fn Pl0000_clearWalkTarget (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xcce2d85772c0863a);
    ghidra_func ! (# [deprecated = "Pl0000_destroy_buddy(&mut pl) -> pl.destroy_buddy(); // (gameext/player/playerext.rs)"] fn Pl0000_destroy_buddy (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xa85706e02af6cabe);
    ghidra_func ! (fn Pl0000_dispWeaponIn (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x9d2adbbcc9daebb5);
    ghidra_func ! (fn Pl0000_dispWeaponInNoEff (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x79f040d6af9f2ceb);
    ghidra_func ! (fn Pl0000_dispWeaponOut (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x79aa33cc70a6b3d6);
    ghidra_func ! (fn Pl0000_dispWeaponOutNoEff (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x733a8016d450faa6);
    ghidra_func ! (# [deprecated = "Pl0000_endA2Break(&mut pl) -> pl.end_a2_berserk(); // (gameext/player/player_combat.rs)"] fn Pl0000_endA2Break (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xedd3dfdf2ea62fa2);
    ghidra_func ! (fn Pl0000_endBehindFreeShooting (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x17b0fb91af8c0bc3);
    ghidra_func ! (fn Pl0000_endControlHack (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , shouldPlayEndEffect : i32) -> () = 0x324566560252e353);
    ghidra_func ! (# [deprecated = "Pl0000_endControlHackNoBomb(&mut pl) -> pl.end_control_hack_no_bomb(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_endControlHackNoBomb (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x19f49f0317abfff);
    ghidra_func ! (fn Pl0000_endPhaseEventFlightUnit (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xd26e32e01ec79c18);
    ghidra_func ! (fn Pl0000_endTraining (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x635fc55b433cedc1);
    ghidra_func ! (fn Pl0000_endVirusMode (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xc963e38059cdf051);
    ghidra_func ! (fn Pl0000_endWeakMode (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x38d4cac2ec708d21);
    ghidra_func ! (# [deprecated = "Pl0000_hasBuddy(&mut pl) -> pl.has_buddy(); // (gameext/player/playerext.rs)"] fn Pl0000_hasBuddy (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xb360c317a160594f);
    ghidra_func ! (fn Pl0000_initBehindFreeShooting (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xdbdc3b566ea89b24);
    ghidra_func ! (# [deprecated = "Pl0000_isRoboOilFull(&mut pl) -> pl.is_robo_oil_full(); // (gameext/player/player_combat.rs)"] fn Pl0000_isRoboOilFull (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> bool = 0x7ce1e1adc026f80f);
    ghidra_func ! (# [deprecated = "Pl0000_is_electricity_immune(&mut player) -> player.is_electricity_immune();"] fn Pl0000_is_electricity_immune (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x39575395567cfebf);
    ghidra_func ! (fn Pl0000_lostRedGirl (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x3be842338095ae26);
    ghidra_func ! (# [deprecated = "Pl0000_offCameraShakeEff(&mut pl) -> pl.stop_camera_shake_effect(); // (gameext/player/player_combat.rs)"] fn Pl0000_offCameraShakeEff (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x2b7dbac5d827683a);
    ghidra_func ! (# [deprecated = "Pl0000_offFlashLight(&mut player) -> player.disable_flashlight();"] fn Pl0000_offFlashLight (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x4f424fddd32e0f41);
    ghidra_func ! (# [deprecated = "Pl0000_offFlightUnitMissilePod(&mut player) -> player.off_flight_unit_missile_pod();"] fn Pl0000_offFlightUnitMissilePod (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x3eeec06e8222b151);
    ghidra_func ! (fn Pl0000_offTowerMode (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x3e8f416a2b97117b);
    ghidra_func ! (# [deprecated = "Pl0000_onFlashLight(&mut player) -> player.enable_flashlight();"] fn Pl0000_onFlashLight (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xda00cd6d2f1f7283);
    ghidra_func ! (fn Pl0000_onTowerMode (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xf8543e9161d4dab1);
    ghidra_func ! (fn Pl0000_set2BBlackOut (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x4e91f18ef3c1bfcc);
    ghidra_func ! (# [deprecated = "Pl0000_set2BDieFilterLv0() -> set_2b_die_filter(scene, DieFilterLevel::L0);"] fn Pl0000_set2BDieFilterLv0 () -> () = 0x8d99fc3c5d6912f0);
    ghidra_func ! (# [deprecated = "Pl0000_set2BDieFilterLv1() -> set_2b_die_filter(scene, DieFilterLevel::L1);"] fn Pl0000_set2BDieFilterLv1 () -> () = 0x9b1586e309c77c20);
    ghidra_func ! (# [deprecated = "Pl0000_set2BDieFilterLv2() -> set_2b_die_filter(scene, DieFilterLevel::L2);"] fn Pl0000_set2BDieFilterLv2 () -> () = 0xdec19312180461e7);
    ghidra_func ! (# [deprecated = "Pl0000_set2BDieFilterLv3() -> set_2b_die_filter(scene, DieFilterLevel::L3);"] fn Pl0000_set2BDieFilterLv3 () -> () = 0x53dcc213e83f397);
    ghidra_func ! (fn Pl0000_setAnimationStateAuto (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x2572e55c6c26b54);
    ghidra_func ! (fn Pl0000_setFlightUnitBlack (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xf26ab88222d49fe5);
    ghidra_func ! (fn Pl0000_setFlightUnitWhite (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x37f23ac02eff0dbd);
    ghidra_func ! (fn Pl0000_setForceEmpNoise (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x7ea2b3fd6cc529e);
    ghidra_func ! (fn Pl0000_setStateMosaic (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xf995a37de3153bc8);
    ghidra_func ! (fn Pl0000_setTurnTarget (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , turn_target : * mut Hw :: cVec3) -> () = 0xdc038d5c0d98db21);
    ghidra_func ! (# [deprecated = "Pl0000_setUINoiseFilterLv0() -> set_ui_noise_filter(scene, NoiseLevel::L0);"] fn Pl0000_setUINoiseFilterLv0 () -> () = 0x8f252e3eac37ed61);
    ghidra_func ! (# [deprecated = "Pl0000_setUINoiseFilterLv1() -> set_ui_noise_filter(scene, NoiseLevel::L1);"] fn Pl0000_setUINoiseFilterLv1 () -> () = 0x922243a68bf3ce71);
    ghidra_func ! (# [deprecated = "Pl0000_setUINoiseFilterLv2() -> set_ui_noise_filter(scene, NoiseLevel::L2);"] fn Pl0000_setUINoiseFilterLv2 () -> () = 0xc31cf1f47f15e841);
    ghidra_func ! (# [deprecated = "Pl0000_setUINoiseFilterLv3() -> set_ui_noise_filter(scene, NoiseLevel::L3);"] fn Pl0000_setUINoiseFilterLv3 () -> () = 0x739e7d0a8afeee51);
    ghidra_func ! (# [deprecated = "Pl0000_setUINoiseFilterMax(pl) -> set_ui_noise_filter(scene, NoiseLevel::Max);"] fn Pl0000_setUINoiseFilterMax () -> () = 0xc101c92bc4a52526);
    ghidra_func ! (fn Pl0000_setUIPollutionGaugeLv1 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0xdf858fc7c59a0546);
    ghidra_func ! (fn Pl0000_setUIPollutionGaugeLv2 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0xa9c7736a9ea00386);
    ghidra_func ! (fn Pl0000_setUIPollutionGaugeLv3 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0x5ce9144d3d3f15c6);
    ghidra_func ! (fn Pl0000_setUIPollutionGaugeLv4 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0x272af7f016451406);
    ghidra_func ! (fn Pl0000_setUIPollutionGaugeLv5 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0x2e1f98a98ae0164b);
    ghidra_func ! (fn Pl0000_setUIPollutionGaugeLv6 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0x8ec5af3a55ac4d8b);
    ghidra_func ! (fn Pl0000_setUIPollutionGaugeLv7 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0xab831d2f028526cb);
    ghidra_func ! (fn Pl0000_setVirusMode (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x5ac33ca192976f10);
    ghidra_func ! (fn Pl0000_setWalkTarget (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , walk_target : * mut Math :: cVec4) -> () = 0x552a7a4990376fb5);
    ghidra_func ! (fn Pl0000_startLaserKill (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xc217f44f8832e8e8);
    ghidra_func ! (fn Pl0000_startPhaseEventFlightUnit (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x16e26af67c71d);
    ghidra_func ! (fn Pl0000_startPhaseEventFlightUnitNoWep (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xd8ea9b9270fb520d);
    ghidra_func ! (fn Pl0000_startTraining (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xa44def31a0bf9fb1);
    ghidra_func ! (fn Pl0000_startVirusLv1 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xd2e7ab5327d8cf41);
    ghidra_func ! (fn Pl0000_startVirusLv2 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x4c745d4b8127f961);
    ghidra_func ! (fn Pl0000_startWeakMode (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x59efe7f22d866291);
    ghidra_func ! (fn Pl0000_sync_to_hack_target (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x518f06f6d37da0dc);
    ghidra_func ! (fn Pl0000_vMakeParticleTargetInfo (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , info : * mut cModel :: Behavior :: ParticleTargetInfo , skip_target_assignment : bool) -> BOOL = 0xac860e03392ab046);
    ghidra_func ! (# [deprecated = "Pl0000_vSetHitStop(&mut player, frames, scale, delay) -> player.start_hit_stop(frames, scale, delay); (frames and delay clamp to >= 0)"] fn Pl0000_vSetHitStop (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , frames : i32 , scale : f32 , delay : i32) -> () = 0x31c9b97fbb650f72);
    ghidra_func ! (# [deprecated = "PlFaceMask_UpdateVisibilityAndEffects(&mut facemask) -> facemask.update_visibility_and_effects();"] fn PlFaceMask_UpdateVisibilityAndEffects (this : * mut cModel :: Behavior :: PlFaceMask) -> () = 0x9eea3054b9b87716);
    ghidra_func ! (# [deprecated = "PlParts_HideArmorHeadAndSyncOwner(&mut parts) -> parts.hide_armor_head(); // (gameext/player/pl_parts.rs)"] fn PlParts_HideArmorHeadAndSyncOwner (this : * mut lib :: StaticArrays :: PlParts) -> () = 0x40062aeb197fd9df);
    ghidra_func ! (# [deprecated = "PlParts_ShowArmorHeadAndSyncOwner(&mut parts) -> parts.show_armor_head(); // (gameext/player/pl_parts.rs)"] fn PlParts_ShowArmorHeadAndSyncOwner (this : * mut lib :: StaticArrays :: PlParts) -> () = 0x16ade0a9249ed2a5);
    ghidra_func ! (# [deprecated = "PlParts_UpdateVisibilityFromOwner(&mut parts) -> parts.hide_and_sync_owner(); // (gameext/player/pl_parts.rs)"] fn PlParts_UpdateVisibilityFromOwner (this : * mut lib :: StaticArrays :: PlParts) -> () = 0xbfeed043ab181912);
    ghidra_func ! (# [deprecated = "PlaySound(name, flags) -> play_sound_event(name, flags);"] fn PlaySound (soundName : * mut crate :: c_str , flags : cModel :: Behavior :: SoundEventFlags) -> i32 = 0x3d0d9ae0f663aab6);
    ghidra_func ! (fn PlaySoundWithCharacterSuffix (soundName : * mut crate :: c_str , soundSource : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , boneIdx : u32 , soundFlags : u32 , soundType : Hw :: SoundSourceType) -> u32 = 0x578907568dba32aa);
    ghidra_func ! (# [deprecated = "PlayerDataManager_BuildEnemyCategoryRows(&mut game_globals().g_PlayerDataManager) -> game_globals().g_PlayerDataManager.build_enemy_category_rows();"] fn PlayerDataManager_BuildEnemyCategoryRows (this : * mut Hw :: SaveData :: PlayerDataManager) -> BOOL = 0xb71336b3ad5bdd9);
    ghidra_func ! (# [deprecated = "PlayerDataManager_BuildEnemyModelList(&mut manager, row) -> manager.build_enemy_model_list(row);"] fn PlayerDataManager_BuildEnemyModelList (this : * mut Hw :: SaveData :: PlayerDataManager , row : i32) -> () = 0xfe66c3f92f43fe8);
    ghidra_func ! (# [deprecated = "PlayerDataManager_BuildEnemyRowDetailText(&mut manager, row) -> manager.enemy_row_detail_text(row);"] fn PlayerDataManager_BuildEnemyRowDetailText (this : * mut Hw :: SaveData :: PlayerDataManager , row : i32) -> * mut crate :: c_wstr = 0xd45076c5e8c00720);
    ghidra_func ! (# [deprecated = "PlayerDataManager_CollapseEnemyCategory(&mut manager, row) -> manager.collapse_enemy_category(row);"] fn PlayerDataManager_CollapseEnemyCategory (this : * mut Hw :: SaveData :: PlayerDataManager , row : i32) -> i32 = 0x8463eb438ed6dc93);
    ghidra_func ! (# [deprecated = "PlayerDataManager_DespawnEnemyViewerSphere(&mut manager) -> manager.despawn_enemy_viewer_sphere();"] fn PlayerDataManager_DespawnEnemyViewerSphere (this : * mut Hw :: SaveData :: PlayerDataManager) -> () = 0xc8d5644c6d56d6dc);
    ghidra_func ! (# [deprecated = "PlayerDataManager_ExpandEnemyCategory(&mut manager, row) -> manager.expand_enemy_category(row);"] fn PlayerDataManager_ExpandEnemyCategory (this : * mut Hw :: SaveData :: PlayerDataManager , row : i32) -> () = 0x6e2f12763c42c76e);
    ghidra_func ! (# [deprecated = "PlayerDataManager_GetCurrentEnemyModelNameCRC(&mut manager) -> manager.current_enemy_model_name_crc();"] fn PlayerDataManager_GetCurrentEnemyModelNameCRC (this : * mut Hw :: SaveData :: PlayerDataManager) -> hap :: crc = 0x606ff61e6ffe463);
    ghidra_func ! (# [deprecated = "PlayerDataManager_GetDisplayedEnemyCounter(&mut manager, &mut current, &mut total) -> let (current, total) = manager.displayed_enemy_counter();"] fn PlayerDataManager_GetDisplayedEnemyCounter (this : * mut Hw :: SaveData :: PlayerDataManager , out_current : * mut i32 , out_total : * mut i32) -> () = 0xaa3dea119b9b0aa9);
    ghidra_func ! (# [deprecated = "PlayerDataManager_GetEnemyCategoryRowText(&mut manager, row) -> manager.enemy_category_row_text(row);"] fn PlayerDataManager_GetEnemyCategoryRowText (this : * mut Hw :: SaveData :: PlayerDataManager , row : i32) -> * mut crate :: c_wstr = 0xe64bfc5acce99c42);
    ghidra_func ! (# [deprecated = "PlayerDataManager_GetEnemyListUnlockRate(&mut game_globals().g_PlayerDataManager) -> game_globals().g_PlayerDataManager.enemy_list_unlock_rate();"] fn PlayerDataManager_GetEnemyListUnlockRate (this : * mut Hw :: SaveData :: PlayerDataManager) -> i32 = 0x9fd328719fbf6e9c);
    ghidra_func ! (# [deprecated = "PlayerDataManager_MarkEnemyRowViewed(&mut manager, row, use_model_list as u32) -> manager.mark_enemy_row_viewed(row, use_model_list);"] fn PlayerDataManager_MarkEnemyRowViewed (this : * mut Hw :: SaveData :: PlayerDataManager , row : i32 , use_model_list : u32) -> BOOL = 0xff7a00146b6861e0);
    ghidra_func ! (# [deprecated = "PlayerDataManager_RequestDisplayedEnemyAction(&mut manager) -> manager.request_displayed_enemy_action();"] fn PlayerDataManager_RequestDisplayedEnemyAction (this : * mut Hw :: SaveData :: PlayerDataManager) -> () = 0x274f34bc1b43133f);
    ghidra_func ! (# [deprecated = "PlayerDataManager_RequestEnemyModelUnload(&mut manager) -> manager.request_enemy_model_unload();"] fn PlayerDataManager_RequestEnemyModelUnload (this : * mut Hw :: SaveData :: PlayerDataManager) -> () = 0x3afabd4a8171a6a7);
    ghidra_func ! (# [deprecated = "PlayerDataManager_RequestEnemyRowModel(&mut manager, row) -> manager.request_enemy_row_model(row);"] fn PlayerDataManager_RequestEnemyRowModel (this : * mut Hw :: SaveData :: PlayerDataManager , row : i32) -> () = 0xfc948d7cd7b3284d);
    ghidra_func ! (# [deprecated = "PlayerDataManager_SelectNextEnemyModel(&mut manager) -> manager.select_next_enemy_model();"] fn PlayerDataManager_SelectNextEnemyModel (this : * mut Hw :: SaveData :: PlayerDataManager) -> () = 0x1fa8c445f34d7fdf);
    ghidra_func ! (# [deprecated = "PlayerDataManager_SpawnEnemyViewerSphere(&mut manager) -> manager.spawn_enemy_viewer_sphere();"] fn PlayerDataManager_SpawnEnemyViewerSphere (this : * mut Hw :: SaveData :: PlayerDataManager) -> () = 0x625a392f05dda473);
    ghidra_func ! (# [deprecated = "PlayerDataManager_UpdateEnemyRowNewFlag(&mut manager, row, use_model_list as u32) -> manager.update_enemy_row_new_flag(row, use_model_list);"] fn PlayerDataManager_UpdateEnemyRowNewFlag (this : * mut Hw :: SaveData :: PlayerDataManager , row : i32 , use_model_list : u32) -> BOOL = 0x30120c5ac7ec60ff);
    ghidra_func ! (# [deprecated = "PlayerFootPrintManagerImplement_vClearFootprints(mgr) -> FootPrintsMut::of(scene)?.clear(); // (gameext/world/footprints.rs)"] fn PlayerFootPrintManagerImplement_vClearFootprints (this : * mut cModel :: PlayerFootPrintManagerImplement) -> () = 0x6e713f2bb8f6413d);
    ghidra_func ! (fn PlayerInventoryWithCounters_AddChip (this : * mut Hw :: SaveData :: PlayerInventoryWithCounters , item_id : cModel :: Behavior :: BAB :: EItemId , count : i32 , chip_weight : i32) -> BOOL = 0x2a5d7c58af18438b);
    ghidra_func ! (# [deprecated = "PlayerInventoryWithCounters_ApplyChipSetToControlledPlayerAndBuddy(&mut game_globals().PLAYER_INVENTORY, set) -> game_globals().PLAYER_INVENTORY.apply_chip_set(set);"] fn PlayerInventoryWithCounters_ApplyChipSetToControlledPlayerAndBuddy (player_inventory : * mut Hw :: SaveData :: PlayerInventoryWithCounters , chip_set : Hw :: SaveData :: ChipSet) -> () = 0x16e36b98daea15f7);
    ghidra_func ! (# [deprecated = "PlayerInventoryWithCounters_ApplyChipSetToPlayer(&mut game_globals().PLAYER_INVENTORY, &mut player, set) -> game_globals().PLAYER_INVENTORY.apply_chip_set_to(&mut player, set);"] fn PlayerInventoryWithCounters_ApplyChipSetToPlayer (inventory : * mut Hw :: SaveData :: PlayerInventoryWithCounters , pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , chip_set : Hw :: SaveData :: ChipSet) -> () = 0xf5b032a5bae267ed);
    ghidra_func ! (# [deprecated = "PlayerInventory_GetUnlockedHackingStageId(&mut inv.player_data_0x0, stage_index) -> inv.unlocked_hacking_stage_id(stage_index); // (gameext/player/player_chips.rs)"] fn PlayerInventory_GetUnlockedHackingStageId (this : * mut * mut Hw :: SaveData :: PlayerData , stageIndex : u32) -> i32 = 0xb8423db6ac08b210);
    ghidra_func ! (# [deprecated = "PlayerInventory_HasMultipleChipsEquippedInSet(&mut inv, chip_id, set_idx).get() -> inv.has_multiple_chips_equipped_in_set(chip, set); // (gameext/player/player_chips.rs)"] fn PlayerInventory_HasMultipleChipsEquippedInSet (this : * mut Hw :: SaveData :: PlayerInventoryWithCounters , chip_id : i32 , set_idx : i32) -> BOOL = 0x6f17831e87575262);
    ghidra_func ! (# [deprecated = "PlayerInventory_HasWeaponAtLevel(&mut inv.player_data_0x0, level).get() -> inv.has_weapon_at_level(level); // (gameext/player/player_chips.rs)"] fn PlayerInventory_HasWeaponAtLevel (this : * mut * mut Hw :: SaveData :: PlayerData , level : u32) -> BOOL = 0xc54b1564be961d28);
    ghidra_func ! (# [deprecated = "PlayerInventory_IsArchiveSlotCategoryHeader(&mut inv.player_data_0x0, slot_index) -> inv.is_archive_slot_category_header(slot_index); // (gameext/player/player_chips.rs)"] fn PlayerInventory_IsArchiveSlotCategoryHeader (this : * mut * mut Hw :: SaveData :: PlayerData , slotIndex : u32) -> bool = 0x55c86d0a806a6678);
    ghidra_func ! (# [deprecated = "PlayerInventory_IsFastTravelAvailable(&mut inv.player_data_0x0).get() -> inv.is_fast_travel_available(); // (gameext/player/player_chips.rs)"] fn PlayerInventory_IsFastTravelAvailable (this : * mut * mut Hw :: SaveData :: PlayerData) -> BOOL = 0x38dbd5894b456554);
    ghidra_func ! (# [deprecated = "PlayerInventory_IsHackingStageStatusOne(&mut inv.player_data_0x0, stage_index).get() -> inv.is_hacking_stage_status_one(stage_index); // (gameext/player/player_chips.rs)"] fn PlayerInventory_IsHackingStageStatusOne (this : * mut * mut Hw :: SaveData :: PlayerData , stageIndex : u32) -> BOOL = 0xb2b96e963ae61dd4);
    ghidra_func ! (# [deprecated = "PlayerInventory_UnlockChipStorageExpansion(&mut holder, item).get() -> unlock_chip_storage_expansion(item); // (gameext/inventory/items.rs)"] fn PlayerInventory_UnlockChipStorageExpansion (player_data_holder : * mut * mut Hw :: SaveData :: PlayerData , item_id : cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0x9dfd77d09427fe9c);
    ghidra_func ! (# [deprecated = "PlayerItemManager_AddItem(&mut manager, item, quantity) -> item_manager().add_item(item, quantity);"] fn PlayerItemManager_AddItem (this : * mut Hw :: PlayerItemManager , item_id : cModel :: Behavior :: BAB :: EItemId , quantity : i32) -> BOOL = 0xcb4e0c5b024efca8);
    ghidra_func ! (# [deprecated = "PlayerItemManager_AddItemByName(&mut manager, name, quantity) -> item_manager().add_item_by_name(name, quantity);"] fn PlayerItemManager_AddItemByName (this : * mut Hw :: PlayerItemManager , name : * mut crate :: c_str , quantity : i32) -> BOOL = 0x1bf2a76a58a2043a);
    ghidra_func ! (# [deprecated = "PlayerItemManager_AddMoney(&mut manager, amount) -> manager.add_money(amount);"] fn PlayerItemManager_AddMoney (this : * mut Hw :: PlayerItemManager , amount : i32) -> () = 0x979b2e7a63754ac);
    ghidra_func ! (# [deprecated = "PlayerItemManager_FindItemSlot(&mut manager, item) -> manager.find_item_slot(item); (-1 is None)"] fn PlayerItemManager_FindItemSlot (this : * mut Hw :: PlayerItemManager , item_id : cModel :: Behavior :: BAB :: EItemId) -> i32 = 0x96cc3aaa0fd6841e);
    ghidra_func ! (# [deprecated = "PlayerItemManager_FindNearestFeedItem(&mut mgr, &mut animal, &mut pos, &mut out_h, &mut out_p, &mut out_d).get() -> mgr.find_nearest_feed_item(scene, animal, pos); // (gameext/inventory/items.rs)"] fn PlayerItemManager_FindNearestFeedItem (mgr : * mut Hw :: PlayerItemManager , animal_handle : * mut cModel :: Entity :: EntityHandle , animal_pos : * mut Hw :: cVec3 , out_item_handle : * mut cModel :: Entity :: EntityHandle , out_item_pos : * mut Math :: cVec4 , out_dist_sq : * mut f32) -> BOOL = 0xbbed5c49997cfa1);
    ghidra_func ! (# [deprecated = "PlayerItemManager_GetItemCount(&mut manager, item) -> item_manager().item_count(item);"] fn PlayerItemManager_GetItemCount (this : * mut Hw :: PlayerItemManager , item_id : cModel :: Behavior :: BAB :: EItemId) -> i32 = 0x1920d282312f1d33);
    ghidra_func ! (# [deprecated = "PlayerItemManager_GetItemCountByName(&mut manager, name) -> manager.item_count_by_name(name);"] fn PlayerItemManager_GetItemCountByName (this : * mut Hw :: PlayerItemManager , name : * mut crate :: c_str) -> i32 = 0x18c1537ddaa37d5d);
    ghidra_func ! (# [deprecated = "PlayerItemManager_HasActiveSetItem(&mut mgr, &mut handle).get() -> mgr.has_active_set_item(handle); // (gameext/inventory/items.rs)"] fn PlayerItemManager_HasActiveSetItem (this : * mut Hw :: PlayerItemManager , item_handle : * mut cModel :: Entity :: EntityHandle) -> BOOL = 0x9133a26661be3466);
    ghidra_func ! (# [deprecated = "PlayerItemManager_IncrementItemGetCount(&mut manager) -> manager.count_item_pickup();"] fn PlayerItemManager_IncrementItemGetCount (this : * mut Hw :: PlayerItemManager) -> () = 0x80b18b5f5cbf0d45);
    ghidra_func ! (# [deprecated = "PreventLastEnemyDeath(&mut game_globals().g_AUTOLOCKON_LIST, &mut enemy, same_enabled_type_only) -> auto_lockon_list().prevent_last_enemy_death(&mut enemy, same_enabled_type_only);"] fn PreventLastEnemyDeath (lockon : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , em : * mut cModel :: Behavior :: EmBase :: EmBase , same_enabled__type_only : BOOL) -> () = 0xdb0328a773bed4a6);
    ghidra_func ! (# [deprecated = "PrimAtData_IsOutside(gai.prim_at_data, &mut point) -> gai.contains_point(&mut point);"] fn PrimAtData_IsOutside (pad : * mut sys :: PrimAtData , pos : * mut Math :: cVec4) -> i32 = 0x8512fc1443600c76);
    ghidra_func ! (fn PrivateVideoCardArray_dtor (this : * mut Hw :: Graphics :: PrivateVideoCardArray) -> () = 0x2c5b36e3927cebc2);
    ghidra_func ! (# [deprecated = "ProjectPointOntoCurve(&mut action, &mut on_curve, &mut point, node_from, node_to) -> action.project_onto_curve(&mut point, node_from, node_to);"] fn ProjectPointOntoCurve (this : * mut hap :: ShootingEnemyCurveAction , outPosition : * mut Math :: cVec4 , point : * mut Math :: cVec4 , nodeFrom : i32 , nodeTo : i32) -> f32 = 0x1ac7894ef07def99);
    ghidra_func ! (# [deprecated = "PuidCall(&mut target, &mut result, crc, &mut args) -> puid.call_command(command, args);"] fn PuidCall (target : * mut hap :: CommandPuid , param_result : * mut i32 , name_crc : hap :: crc , args : * mut hap :: HashedString) -> i32 = 0x544d12ac769882f8);
    ghidra_func ! (# [deprecated = "Puid_create(&mut puid, code, id) -> let puid = Puid::of(code, id);"] fn Puid_create (out : * mut hap :: Puid , crc : u32 , id : u32) -> () = 0xa24e8197fea101c);
    ghidra_func ! (fn QuestManager_clearQuestItem (quest_id : u32 , state_stage : i32) -> u32 = 0x88bdb28465eb2cf5);
    ghidra_func ! (fn QuestManager_getQuestClearRatePrecice (category : app :: QuestManager :: QuestCategory) -> f32 = 0x87768829f254b3cd);
    ghidra_func ! (fn QuestManager_getQuestClearRateRounded (category : app :: QuestManager :: QuestCategory) -> i64 = 0x198fa1b631c54768);
    ghidra_func ! (fn QuestTranslateSaveState (quest_id : app :: QuestManager :: QuestID) -> app :: QuestManager :: QuestStateValue = 0x858e5f336abe608);
    ghidra_func ! (# [deprecated = "RadSystemCore_GetTextureSize(core, mip, &mut w, &mut h) -> entry.read_texture_sizes();"] fn RadSystemCore_GetTextureSize (core : * mut () , mip_shift : u8 , out_width : * mut i32 , out_height : * mut i32) -> u32 = 0xa95257afc1b4d55d);
    ghidra_func ! (# [deprecated = "RandomRange_Init(&mut range, max, min) -> range = RandomRange::rolled(max, min);"] fn RandomRange_Init (range : * mut cModel :: Behavior :: EmBase :: RandomRange , max : f32 , min : f32) -> * mut cModel :: Behavior :: EmBase :: RandomRange = 0x14de91c6f7f9fec2);
    ghidra_func ! (# [deprecated = "RandomRange_Roll(&mut range, seed_offset) -> range.roll(seed_offset);"] fn RandomRange_Roll (range : * mut cModel :: Behavior :: EmBase :: RandomRange , seedOffset : i32) -> () = 0x40ebd7f17e5478c8);
    ghidra_func ! (# [deprecated = "RefreshUnlockedTutorialList() -> game_globals().refresh_unlocked_tutorials();"] fn RefreshUnlockedTutorialList () -> BOOL = 0x75270e10eb582e48);
    ghidra_func ! (fn ReleaseBlitResources (blit : * mut Hw :: cGfxBlitResources) -> () = 0xd286df2c575d9088);
    ghidra_func ! (# [deprecated = "ReleaseMetaParamHandle(&mut handle) -> drop(edit);"] fn ReleaseMetaParamHandle (handle : * mut hap :: MetaParamHandle) -> () = 0x715e67b751179333);
    ghidra_func ! (fn RenderBloomChain (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , bloom_textures : * mut Hw :: Graphics :: cTargetTexture , texture : * mut Hw :: Graphics :: cTargetTexture) -> () = 0x2f03762a7334b541);
    ghidra_func ! (# [deprecated = "RequestCameraShake(&mut g_CameraShakeState, amplitude, period, duration, decay, priority) -> CameraShake { amplitude, period, duration, decay, priority }.request(scene); // returns false where the raw call returns null (gameext/camera/camera_shake.rs)"] fn RequestCameraShake (state : * mut cModel :: cModelWork :: Camera :: CameraShakeGlobalState , amplitude : f32 , period : f32 , duration : f32 , decay : f32 , priority : i8) -> * mut cModel :: cModelWork :: Camera :: cCameraShakeAxis = 0x1eb0ac69012689a2);
    ghidra_func ! (# [deprecated = "RequestCameraShakePulse(&mut g_CameraShakeState, &mut offset, &mut rotation, priority) -> request_camera_shake_pulse(scene, offset, rotation, priority); // returns false where the raw call returns null (gameext/camera/camera_shake.rs)"] fn RequestCameraShakePulse (state : * mut cModel :: cModelWork :: Camera :: CameraShakeGlobalState , position_offset : * mut Hw :: cVec3 , rotation : * mut Hw :: cVec3 , priority : i8) -> * mut cModel :: cModelWork :: Camera :: cCameraShakeAxis = 0xcb46fa81f7f04712);
    ghidra_func ! (# [deprecated = "RequestCursorLock(lock as i32) -> input.request_cursor_lock(lock);"] fn RequestCursorLock (lock : i32) -> () = 0x7587bea46f92f8d3);
    ghidra_func ! (# [deprecated = "RequestMapGridLoad(slot, grid_id, pos) -> request_grid(scene, slot, grid_id, pos);"] fn RequestMapGridLoad (slot_index : i32 , grid_id : i32 , spawn_pos : * mut Math :: cVec4) -> BOOL = 0xb7ee2c3079274ac3);
    ghidra_func ! (# [deprecated = "RequestShowCursor(show as i32) -> input.request_cursor_visible(show);"] fn RequestShowCursor (show : i32) -> () = 0xdda5c5ddbbd1d903);
    ghidra_func ! (# [deprecated = "RequestSlotRewrite() -> request_slot_rewrite();"] fn RequestSlotRewrite () -> () = 0x4a312af49fdd7ebe);
    ghidra_func ! (# [deprecated = "RequestTalkMark(&mut handle, blocked) -> handle.request_talk_mark(scene, blocked.get()); // (gameext/ui/head_icon.rs)"] fn RequestTalkMark (entity : * mut cModel :: Entity :: EntityHandle , blocked : BOOL) -> () = 0xb3c41e1683b5ee47);
    ghidra_func ! (fn ResetCamera (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0xe7dd9677444deed5);
    ghidra_func ! (# [deprecated = "ResetShootingGuns(&mut em) -> em.reset_shooting_guns();"] fn ResetShootingGuns (em : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xb4d871eabd52d355);
    ghidra_func ! (# [deprecated = "ResolveBoxDropReward(&mut reward, box_kind, item_table, &mut pos).get() -> roll_box_drops(scene, box_kind, item_table, pos); // Some(DropRoll { items, gold, exp }) for TRUE; the wrapper prefills the item slots (gameext/inventory/box_rewards.rs)"] fn ResolveBoxDropReward (result : * mut UI :: RewardData , obj_id : app :: Enums :: eObj , item_table : u32 , drop_pos : * mut Hw :: cVec3) -> BOOL = 0x70a20b61f45cef5f);
    ghidra_func ! (# [deprecated = "ResolveEnemyDropReward(&mut reward, &mut enemy).get() -> roll_enemy_drops(scene, &mut enemy); // Some(DropRoll { items, gold, exp }) for TRUE; the wrapper prefills the item slots and returns None while no character is played, where the raw call reads a null player (gameext/world/world_items.rs)"] fn ResolveEnemyDropReward (result : * mut UI :: RewardData , enemy : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> BOOL = 0x73e7ae2b1ce4644e);
    ghidra_func ! (fn RoomLightWork_Init (this : * mut Hw :: Texture :: RoomLightWork) -> () = 0x61d920250d8b2349);
    ghidra_func ! (fn RoomLightWork_ctor (this : * mut Hw :: Texture :: RoomLightWork) -> * mut Hw :: Texture :: RoomLightWork = 0x9a7278ceb9fb2b6f);
    ghidra_func ! (# [deprecated = "RotateVectorAboutAxis(&mut v, &mut v, &mut axis, angle) -> v.rotate_about_axis_inplace(&mut axis, angle);"] fn RotateVectorAboutAxis (out : * mut Math :: cVec4 , vec : * mut Math :: cVec4 , axis : * mut Math :: cVec4 , angle : f32) -> () = 0xb76ed42af54d8e17);
    ghidra_func ! (# [deprecated = "RouteGraph_FindEnabledNodeById(&mut graph, node_id) -> graph.find_enabled_node_by_id(node_id); // (gameext/world/navigation.rs)"] fn RouteGraph_FindEnabledNodeById (this : * mut cModel :: Route :: RouteGraph , node_id : i32) -> * mut cModel :: Route :: RouteNodeGraph = 0x4125c5f4aa689d1f);
    ghidra_func ! (# [deprecated = "RouteGraph_FindNearestNode(&mut graph, &mut pos, tag) -> graph.find_nearest_node(pos, (tag >= 0).then_some(tag)); // (gameext/world/navigation.rs)"] fn RouteGraph_FindNearestNode (this : * mut cModel :: Route :: RouteGraph , pPos : * mut Math :: cVec4 , wTag : i16) -> * mut cModel :: Route :: RouteNodeGraph = 0x2b5f20661cc1aed2);
    ghidra_func ! (fn SAPAxis_InsertEndpoints (unused : * mut Hw :: SAP_CollisionManager , axis : * mut cModel :: SAPAxis , ep_min : * mut cModel :: SAPEndpoint , ep_max : * mut cModel :: SAPEndpoint) -> () = 0x88ae5a8aae6fc3d5);
    ghidra_func ! (fn SaveData_ctor (dest : * mut Hw :: SaveData :: SaveData) -> () = 0xd17737b608a5b916);
    ghidra_func ! (# [deprecated = "ScenarioFlags_set(&mut flags, &mut name, &mut value) -> set_scenario_flag(name, value);"] fn ScenarioFlags_set (this : * mut crate :: generics :: DynamicArray < crate :: generics :: pair < hap :: HashedString , bool > >, name : * mut hap :: HashedString , flag : * mut bool) -> bool = 0xcdaa9aff060b539);
    ghidra_func ! (# [deprecated = "SceneEntityMap_bindEntity(&mut map, &mut name, entity) -> map.bind_entity(&str, entity);"] fn SceneEntityMap_bindEntity (this : * mut crate :: generics :: Array < crate :: generics :: pair < hap :: HashedString , cModel :: Entity :: EntityHandle > >, identifier : * mut hap :: HashedString , handle : * mut cModel :: Behavior :: Entity) -> bool = 0xc95d9db0780f4911);
    ghidra_func ! (# [deprecated = "SceneEntityMap_contains(&mut map, &mut name) -> map.contains_name(&str);"] fn SceneEntityMap_contains (this : * mut crate :: generics :: Array < crate :: generics :: pair < hap :: HashedString , cModel :: Entity :: EntityHandle > >, param_2 : * mut hap :: HashedString) -> bool = 0x227071086394ee7f);
    ghidra_func ! (# [deprecated = "SceneEntityMap_puidFromState(&mut map, &mut puid, &mut state) -> map.puid_from_state(&mut puid, &mut state);"] fn SceneEntityMap_puidFromState (this : * mut crate :: generics :: Array < crate :: generics :: pair < hap :: HashedString , cModel :: Entity :: EntityHandle > >, puid : * mut hap :: Puid , state : * mut hap :: SceneState) -> * mut hap :: Puid = 0xc5244c1d6bd91a40);
    ghidra_func ! (# [deprecated = "SceneEntityMap_signalGlobalStateExcept(entity, &mut state) -> signal_global_state_except(entity, &mut state); // free fn"] fn SceneEntityMap_signalGlobalStateExcept (ei : * mut cModel :: Behavior :: Entity , state : * mut hap :: State) -> bool = 0xc1d3ebf04b138641);
    ghidra_func ! (# [deprecated = "SceneEntityMap_signalStateExcept(&mut map, entity, &mut state) -> map.signal_state_except(entity, &mut state);"] fn SceneEntityMap_signalStateExcept (this : * mut crate :: generics :: Array < crate :: generics :: pair < hap :: HashedString , cModel :: Entity :: EntityHandle > >, ei : * mut cModel :: Behavior :: Entity , state : * mut hap :: State) -> bool = 0x2d389112b6ef1f17);
    ghidra_func ! (# [deprecated = "SceneEntityMap_signalStateForAlias(&mut name, entity, &mut state) -> signal_state_for_alias(&str, entity, &mut state); // free fn"] fn SceneEntityMap_signalStateForAlias (alias : * mut hap :: HashedString , entity : * mut cModel :: Behavior :: Entity , state : * mut hap :: State) -> bool = 0x8669e27fafb30861);
    ghidra_func ! (# [deprecated = "SceneEntityMap_upsert(&mut map, &mut name, &mut handle) -> map.upsert(&str, &mut handle);"] fn SceneEntityMap_upsert (this : * mut crate :: generics :: Array < crate :: generics :: pair < hap :: HashedString , cModel :: Entity :: EntityHandle > >, entity_identity : * mut hap :: HashedString , entity_handle : * mut cModel :: Entity :: EntityHandle) -> * mut hap :: HashedString = 0xf48ad22e37a38c9c);
    ghidra_func ! (# [deprecated = "SceneEntitySystem_IsEmpty(&mut g_SceneEntitySystem).get() -> SceneEntitiesRef::of(scene).is_empty();"] fn SceneEntitySystem_IsEmpty (this : * mut cModel :: Entity :: SceneEntitySystem) -> BOOL = 0xf2174b729af41c14);
    ghidra_func ! (# [deprecated = "SeqDataWrapper_GetAttackSequence(&mut seq, out, 10) -> seq.attack_entries();"] fn SeqDataWrapper_GetAttackSequence (this : * mut Animation :: SeqDataWrapper , out_attack : * mut * mut Animation :: Motion :: AttackSequenceMainData , max_count : i32) -> i32 = 0xfc0ee894c690e6fe);
    ghidra_func ! (# [deprecated = "SetAllUsersVibrationEnabled(enabled as i32) -> input.set_vibration_enabled(enabled);"] fn SetAllUsersVibrationEnabled (enabled : i32) -> i32 = 0xce6984fc04efaec4);
    ghidra_func ! (# [deprecated = "SetCursorClientPos(x, y) -> input.move_cursor_to(x, y);"] fn SetCursorClientPos (x : f32 , y : f32) -> () = 0x17d0e313e4e1640e);
    ghidra_func ! (# [deprecated = "SetGameDifficulity(difficulty) -> set_game_difficulty(scene, difficulty); // (gameext/progress/save.rs)"] fn SetGameDifficulity (difficulty : app :: Enums :: Difficulty) -> () = 0x92420882c97ed52b);
    ghidra_func ! (# [deprecated = "SetHapSaveStatePoint(buf) -> restore_hap_state(scene, text);"] fn SetHapSaveStatePoint (pSaveText : * mut lib :: tr :: DocumentNode :: StreamBuffer) -> () = 0x60e2db706c7835c5);
    ghidra_func ! (fn SetItemIconRefFlag (cache : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12] , item_id : u32 , flag : u32) -> () = 0xf54ecf3f962cb0aa);
    ghidra_func ! (# [deprecated = "SetMapFilter(&mut map_filter, cstr_name, suspend) -> map_filter.set_filter(c\"Name\", suspend);"] fn SetMapFilter (mf : * mut sys :: MapFilter , filterName : * mut crate :: c_str , suspend : BOOL) -> () = 0xb80ea1de44056c54);
    ghidra_func ! (# [deprecated = "SetMinimapZoomScale(scale) -> MinimapMut::of(scene).set_zoom_scale(scale);"] fn SetMinimapZoomScale (scale : f32) -> () = 0x213111a37f8f133);
    ghidra_func ! (# [deprecated = "SetPadVibrationRunning(running as i32) -> input.set_vibration_running(running);"] fn SetPadVibrationRunning (running : i32) -> () = 0xe8fdefc057b68654);
    ghidra_func ! (fn SetPinnedItemThumbnail (cache : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12] , item_id : u32) -> () = 0x89d296854838ad2a);
    ghidra_func ! (# [deprecated = "SetSomeSaveFlagConditionally(null_mut(), name) -> unlock_fast_travel(scene, codename); // (gameext/hap/fast_travel.rs)"] fn SetSomeSaveFlagConditionally (unused : * mut () , flag_name : * mut crate :: c_str) -> () = 0xad445a82f707d3bd);
    ghidra_func ! (# [deprecated = "SetSoundVolume_1(name, value) -> set_game_parameter(name, value); (any Wwise game parameter by name, not only a volume)"] fn SetSoundVolume_1 (name : * mut crate :: c_str , volume : f32) -> () = 0x37c31e45eaec1e92);
    ghidra_func ! (# [deprecated = "SetUserVibration(user, motor, start, end, frames) -> start_vibration(input, user, motor, start, end, frames); // motor: VibrationMotor; needs &mut impl CanWriteInput, lane code keeps the raw call (gameext/input/vibration.rs)"] fn SetUserVibration (user_index : u32 , motor : i32 , start_strength : f32 , end_strength : f32 , frames : i32) -> i32 = 0xf9517f2fa8c1e444);
    ghidra_func ! (# [deprecated = "SetWeaponLevel(&mut game_globals().P_PLAYER_INVENTORY, weapon_id, level) -> set_weapon_level(weapon_id, level);"] fn SetWeaponLevel (player_data_ptr : * mut * mut Hw :: SaveData :: PlayerData , weaponId : i32 , level : i32) -> () = 0x2f272b262c4cc739);
    ghidra_func ! (# [deprecated = "ShaderStruct2_AssignShaderPair(&mut ss2, vs, ps) -> ss2.assign_pair(\"vs_name\", \"ps_name\"); // ss2.assign(\"name\") when both match; ss2.assign_handles(&mut vs, &mut ps) / ss2.assign_vertex_of(&mut other, &mut ps) for built shaders"] fn ShaderStruct2_AssignShaderPair (desc : * mut cModel :: cModelWork :: ShaderStruct2 , vs : * mut * mut () , ps : * mut * mut ()) -> i32 = 0x8623e93eaf8a24b9);
    ghidra_func ! (fn ShortcutPlayableUI_cItemShortcutItem_EndAnim (this : * mut UI :: cItemShortcutItem , param_2 : i32 , param_3 : i32) -> () = 0xef6bcd397cf5e2dd);
    ghidra_func ! (fn ShortcutPlayableUI_cItemShortcut_useSelectedItem (this : * mut UI :: cItemShortcut) -> () = 0x93cfd01424be628f);
    ghidra_func ! (# [deprecated = "ShowMovementTutorialUI(id) -> count_tutorial_frame(id);"] fn ShowMovementTutorialUI (id : i32) -> () = 0x7f3b454206fca650);
    ghidra_func ! (# [deprecated = "SkillTable_ComputeChipSlotCost(&mut gg.g_PSkillInfoTable, item_id, 0, 0) -> chip_weight_range(item_id);"] fn SkillTable_ComputeChipSlotCost (table : * mut cModel :: Behavior :: BAB :: Player :: SkillTable , item_id : i32 , roll_min : i32 , roll_max : i32) -> i32 = 0xc101202444c2e910);
    ghidra_func ! (# [deprecated = "SkillTable_GetChipCategory(&mut gg.g_PSkillInfoTable, chip_index) -> chip_category(chip_index);"] fn SkillTable_GetChipCategory (table : * mut cModel :: Behavior :: BAB :: Player :: SkillTable , chip_index : Hw :: SaveData :: ChipId) -> i32 = 0x6b09731e46449fa7);
    ghidra_func ! (# [deprecated = "SkillTable_GetChipFusionCost(&mut table, item) -> chip_fusion_cost(item); // (gameext/inventory/items.rs)"] fn SkillTable_GetChipFusionCost (this : * mut cModel :: Behavior :: BAB :: Player :: SkillTable , item_id : cModel :: Behavior :: BAB :: EItemId) -> i32 = 0x708d9270f58c51aa);
    ghidra_func ! (# [deprecated = "SloMoManager_SetLowHealthSlow(&mut g_SloMoManager, scale, frames) -> SloMoMut::of(scene).set_low_health_slow(scale, frames);"] fn SloMoManager_SetLowHealthSlow (smm : * mut Managers :: SloMoManager , scale : f32 , frames : i32) -> () = 0x77f7a1437ae05df3);
    ghidra_func ! (# [deprecated = "SloMoManager_SetPlayerHitSlow(&mut g_SloMoManager, scale, frames) -> SloMoMut::of(scene).set_player_hit_slow(scale, frames);"] fn SloMoManager_SetPlayerHitSlow (smm : * mut Managers :: SloMoManager , scale : f32 , frames : i32) -> () = 0xb870054468bb2397);
    ghidra_func ! (# [deprecated = "SloMoManager_Start(&mut g_SloMoManager, speed, duration, delay, exempt_category) -> SloMoMut::of(scene).start(speed, duration, delay, exempt_category);"] fn SloMoManager_Start (smm : * mut Managers :: SloMoManager , speed : f32 , duration : f32 , delay : f32 , exempt_category : Effect :: TimeScaleCategoryId) -> () = 0xa747f503ce451aa4);
    ghidra_func ! (# [deprecated = "SloMoManager_StartBgmSlow(&mut g_SloMoManager, scale, frames) -> SloMoMut::of(scene).start_bgm_slow(scale, frames);"] fn SloMoManager_StartBgmSlow (smm : * mut Managers :: SloMoManager , scale : f32 , frames : i32) -> BOOL = 0xb7208e6dfe651ae0);
    ghidra_func ! (# [deprecated = "SloMoManager_StartFinishSlow(&mut g_SloMoManager, scale, frames) -> SloMoMut::of(scene).start_finish_slow(scale, frames);"] fn SloMoManager_StartFinishSlow (smm : * mut Managers :: SloMoManager , scale : f32 , frames : i32) -> () = 0xa35acf4ab480b073);
    ghidra_func ! (# [deprecated = "SloMoManager_StartNow(&mut g_SloMoManager, speed, duration) -> SloMoMut::of(scene).start_now(speed, duration);"] fn SloMoManager_StartNow (smm : * mut Managers :: SloMoManager , speed : f32 , duration : f32) -> () = 0x7c86148fa11d9db8);
    ghidra_func ! (# [deprecated = "SoundSource_IsAlive(handle).get() -> sound.is_playing(scene); // (gameext/audio/world_sound.rs)"] fn SoundSource_IsAlive (handle : u32) -> BOOL = 0xb346127c17e4cf20);
    ghidra_func ! (# [deprecated = "Sound_GetEffectVolume() -> live_volumes(&scene).sound_effects; // (gameext/audio/volume.rs)"] fn Sound_GetEffectVolume () -> f32 = 0x656abeb5223a19);
    ghidra_func ! (# [deprecated = "Sound_GetIdFromHash(hash) >= 0 -> knows_sound_hash(hash); (from a name: knows_sound_event(name))"] fn Sound_GetIdFromHash (hash : u32) -> i32 = 0xfd59b6b01a95eadf);
    ghidra_func ! (# [deprecated = "Sound_GetMusicVolume() -> live_volumes(&scene).music; // (gameext/audio/volume.rs)"] fn Sound_GetMusicVolume () -> f32 = 0x612596ad2fa7f989);
    ghidra_func ! (# [deprecated = "Sound_GetVoiceVolume() -> live_volumes(&scene).voice; // (gameext/audio/volume.rs)"] fn Sound_GetVoiceVolume () -> f32 = 0xebdf953a189c86e9);
    ghidra_func ! (# [deprecated = "Sound_SetSourceWorldPosition(handle, &mut position) -> sound.set_position(scene, position); // for a sound WorldSound::play started (gameext/audio/world_sound.rs)"] fn Sound_SetSourceWorldPosition (handle : u32 , position : * mut Math :: cVec4) -> () = 0x182a076c0804452a);
    ghidra_func ! (# [deprecated = "Sound_StopEvent(handle, fade_frames) -> sound.stop(scene, fade_frames); // fade clamped to 0..=1_000_000 frames, NaN = 0 (gameext/audio/world_sound.rs)"] fn Sound_StopEvent (handle : u32 , fade_frames : f32) -> () = 0x68855bc718e0bde7);
    ghidra_func ! (# [deprecated = "SpawnDropItem(item, &mut source).get() -> spawn_drop_item(scene, item, &mut source);"] fn SpawnDropItem (item : cModel :: Behavior :: BAB :: EItemId , source : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> BOOL = 0x30c455c270192495);
    ghidra_func ! (fn SpawnManager_CreateEntity (this : * mut cModel :: Entity :: SceneEntitySystem , spawn_params : * mut cModel :: Entity :: EntitySpawnParams) -> * mut cModel :: Behavior :: Entity = 0x564133f49a417d6c);
    ghidra_func ! (fn SpawnManager_FindEntityByObjectIdExcluding (this : * mut cModel :: Entity :: SceneEntitySystem , objID : app :: Enums :: eObj , exclude : * mut cModel :: Behavior :: Entity) -> * mut cModel :: Behavior :: Entity = 0x99457909f8bbd2a0);
    ghidra_func ! (# [deprecated = "SpawnManager_SpawnEntityEx(&mut g_SceneEntitySystem, name, index, data) -> SceneEntitySystem::spawn_entity(c\"Name\", obj_id, &mut spawn_data) for the Entity; spawn_entity_ex(&fallback_pos, name, index, Option<SpawnData>) when you want the cObj placed at a fallback position;"] fn SpawnManager_SpawnEntityEx (this : * mut cModel :: Entity :: SceneEntitySystem , classBehaviorName : * mut crate :: c_str , classBehaviorID : app :: Enums :: eObj , spawnData : * mut cModel :: Entity :: SpawnData) -> * mut cModel :: Behavior :: Entity = 0x539a34bdef401a17);
    ghidra_func ! (# [deprecated = "SpawnShootingBullet(&mut em, &mut dir, &mut offset, speed_scale, shooter, muzzle_parts_no) -> em.spawn_shooting_bullet(&mut dir, &mut offset, speed_scale, shooter, muzzle_parts_no); (shooter: Option<&mut EmBase>)"] fn SpawnShootingBullet (em : * mut cModel :: Behavior :: EmBase :: EmBase , dir : * mut Math :: cVec4 , offset : * mut Math :: cVec4 , speedScale : f32 , shooter : * mut cModel :: Behavior :: EmBase :: EmBase , muzzlePartsNo : i32) -> () = 0x9b14e323c0ad9a02);
    ghidra_func ! (# [deprecated = "SpawnShootingBulletBurst(&mut em, &mut dir, &mut offset, BOOL::from(linked), speed_scale) -> em.spawn_shooting_bullet_burst(&mut dir, &mut offset, linked, speed_scale);"] fn SpawnShootingBulletBurst (em : * mut cModel :: Behavior :: EmBase :: EmBase , dir : * mut Math :: cVec4 , offset : * mut Math :: cVec4 , linked : BOOL , speedScale : f32) -> () = 0xbdd6569c3630ab37);
    ghidra_func ! (fn SpawnSystemDialog (param_1 : i32 , param_2 : u32 , title : * mut crate :: c_wstr , body : * mut crate :: c_wstr , dialog__type : i32) -> i32 = 0x7da9b293ec15b1cf);
    ghidra_func ! (# [deprecated = "SquaredEuclidianDistance(&mut a, &mut b) -> a.squared_distance_to(&b);"] fn SquaredEuclidianDistance (vec1 : * mut Hw :: cVec3 , vec2 : * mut Hw :: cVec3) -> f32 = 0xef1ae6dc488b55db);
    ghidra_func ! (# [deprecated = "StateMachineNodeArray_HasState(npc.state_machine_nodes, i32::from(state)) -> npc.is_in_state(state); // NPC only; false for a null array (gameext/object/NPC.rs)"] fn StateMachineNodeArray_HasState (nodes : * mut cModel :: Behavior :: StateMachine :: StateMachineNodeArray , state_id : i32) -> BOOL = 0xe58a99ea133336a9);
    ghidra_func ! (# [deprecated = "StateMachineNode_PropagateUpdateToChildren(&mut node, &mut context) -> node.propagate_update_to_children(&mut context);"] fn StateMachineNode_PropagateUpdateToChildren (this : * mut cModel :: Behavior :: StateMachine :: StateMachineNode , context : * mut cModel :: Behavior :: StateMachine :: StateMachineContext) -> i32 = 0x80b61118ca523fdb);
    ghidra_func ! (# [deprecated = "StopUserVibration(user) -> stop_vibration(input, user); // needs &mut impl CanWriteInput (gameext/input/vibration.rs)"] fn StopUserVibration (user_index : u32) -> i32 = 0x2998c0ac1d1bca8f);
    ghidra_func ! (fn StoreLayoutStateFloat (model : * mut cModel :: cModel , name : * mut crate :: c_str , value : * mut f32) -> bool = 0x5f874e145e95b86f);
    ghidra_func ! (# [deprecated = "Str_AnsiToUtf8Length(text, 0, 1, null) + Str_AnsiToUtf8(dest, len, text, 0, 1, &mut g_GraphicWorkHeap) -> text.ansi_to_utf8();"] fn Str_AnsiToUtf8 (dest : * mut crate :: c_str , dest_size : u64 , text : * mut crate :: c_str , text_len : u64 , null_terminate : i32 , heap : * mut Hw :: cHeapInfo) -> u64 = 0xa350a6c94c61b75d);
    ghidra_func ! (# [deprecated = "Str_AnsiToUtf8Length(text, 0, 1, null) + Str_AnsiToUtf8(dest, len, text, 0, 1, &mut g_GraphicWorkHeap) -> text.ansi_to_utf8();"] fn Str_AnsiToUtf8Length (text : * mut crate :: c_str , text_len : u64 , null_terminate : i32 , heap : * mut Hw :: cHeapInfo) -> u64 = 0xb4f28035c1827e22);
    ghidra_func ! (# [deprecated = "TestWinFocusFlags(mask) -> test_win_focus_flags(mask); // window_close_requested() for WIN_FOCUS_CLOSE_REQUESTED"] fn TestWinFocusFlags (mask : Hw :: WinFocusFlags) -> Hw :: WinFocusFlags = 0xb785da4ea3c430d9);
    ghidra_func ! (# [deprecated = "TextureResourceTree_Insert(&mut manager.m_pRoot, bank) -> manager.link(bank); (flat list + tree + dirty flag, caller holds m_Lock)"] fn TextureResourceTree_Insert (root : * mut * mut Hw :: Texture :: cTextureResource , node : * mut Hw :: Texture :: cTextureResource) -> BOOL = 0x477eb01a7a1e281a);
    ghidra_func ! (# [deprecated = "UICoreMenuItemBg_SetItemTitleByCrc(&mut bg, text, msg_bank, enable as u32) -> bg.set_item_title(text, msg_bank, enable);"] fn UICoreMenuItemBg_SetItemTitleByCrc (this : * mut UI :: UICoreMenuItemBg , text : hap :: crc , msg_bank : i32 , enable_children_4_5 : u32) -> () = 0x2d0f3faa4cee22a4);
    ghidra_func ! (# [deprecated = "UICoreMenuItemDescription_SetTextByCrc(&mut desc, text, msg_bank, hide as u32, use_part as u32, offset_x) -> desc.set_text_by_crc(text, msg_bank, hide, use_part, offset_x);"] fn UICoreMenuItemDescription_SetTextByCrc (this : * mut UI :: UICoreMenuItemDescription , text : hap :: crc , msg_bank : i32 , hide_child_0x10 : u32 , use_part_0x19 : u32 , part_0x18_offset_x : f32) -> () = 0x3a6033ebd3c04fee);
    ghidra_func ! (# [deprecated = "UICoreMenuItemDescription_SetTextByFormat(format, value, msg_bank, hide as u32, use_part as u32, offset_x) -> UICoreMenuItemDescription::set_text_by_format(c\"format\", value, msg_bank, hide, use_part, offset_x);"] fn UICoreMenuItemDescription_SetTextByFormat (format : * mut crate :: c_str , value : u32 , msg_bank : i32 , hide_child_0x10 : u32 , use_part_0x19 : u32 , part_0x18_offset_x : f32) -> () = 0xeb1f4a6aa2892909);
    ghidra_func ! (# [deprecated = "UICoreMenuItemHead_SetPercentage(&mut head, rate) -> head.set_percentage(rate);"] fn UICoreMenuItemHead_SetPercentage (this : * mut UI :: UICoreMenuItemHead , rate : f32) -> () = 0xac6525617410b8ee);
    ghidra_func ! (# [deprecated = "UICoreMenuItemHead_SetSelectable(&mut head, selectable as u32) -> head.set_selectable(selectable);"] fn UICoreMenuItemHead_SetSelectable (this : * mut UI :: UICoreMenuItemHead , selectable : u32) -> () = 0x75cb61d95896bfca);
    ghidra_func ! (# [deprecated = "UICoreMenuItemLayout_DrawVirtualSelectedAnimation(&mut layout, index) -> layout.draw_virtual_selected_animation(index);"] fn UICoreMenuItemLayout_DrawVirtualSelectedAnimation (layout : * mut UI :: MainMenuTabs :: UICoreMenuItemLayout , param_2 : i32) -> () = 0xd724bbdeafca7c4a);
    ghidra_func ! (# [deprecated = "UICoreMenuItemLayout_GetHeadUnderMouse(&mut layout) -> layout.head_under_mouse(); (-1 is None)"] fn UICoreMenuItemLayout_GetHeadUnderMouse (ucmil : * mut UI :: MainMenuTabs :: UICoreMenuItemLayout) -> i32 = 0xcb706d7d46e11309);
    ghidra_func ! (# [deprecated = "UICoreMenuItemLayout_IsHeadSelectable(index as u32) -> UICoreMenuItemLayout::is_head_selectable(index);"] fn UICoreMenuItemLayout_IsHeadSelectable (head_index : u32) -> u32 = 0x3d852984e7f53a41);
    ghidra_func ! (# [deprecated = "UICoreMenuItemLayout_IsMouseClickOnLayoutElement(&mut layout) -> layout.is_mouse_over_any_head();"] fn UICoreMenuItemLayout_IsMouseClickOnLayoutElement (this : * mut UI :: MainMenuTabs :: UICoreMenuItemLayout) -> BOOL = 0x8968d47f5028221d);
    ghidra_func ! (# [deprecated = "UICoreMenuItemLayout_ResetHeadsAndShow(show as u32) -> UICoreMenuItemLayout::reset_heads_and_show(show);"] fn UICoreMenuItemLayout_ResetHeadsAndShow (show_description : u32) -> () = 0x66ba6cbe15e16e0);
    ghidra_func ! (# [deprecated = "UICoreMenuItemLayout_SetItemCount(&mut layout, count) -> layout.set_item_count(count);"] fn UICoreMenuItemLayout_SetItemCount (cuil : * mut UI :: MainMenuTabs :: UICoreMenuItemLayout , target_item_count : i32) -> () = 0xe46ca4ad5b764468);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollBar_DragThumbBy(&mut bar, delta) -> bar.drag_thumb_by(delta);"] fn UICoreMenuItemScrollBar_DragThumbBy (this : * mut UI :: UICoreMenuItemScrollBar , delta : f32) -> () = 0x3a8fecb7046fc325);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollBar_IsMouseOverDownButton(&mut bar) -> bar.is_mouse_over_down_button();"] fn UICoreMenuItemScrollBar_IsMouseOverDownButton (this : * mut UI :: UICoreMenuItemScrollBar) -> BOOL = 0xae9908f2270c2d0);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollBar_IsMouseOverThumb(&mut bar) -> bar.is_mouse_over_thumb();"] fn UICoreMenuItemScrollBar_IsMouseOverThumb (this : * mut UI :: UICoreMenuItemScrollBar) -> BOOL = 0x2bc126d428aa46d5);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollBar_IsMouseOverUpButton(&mut bar) -> bar.is_mouse_over_up_button();"] fn UICoreMenuItemScrollBar_IsMouseOverUpButton (this : * mut UI :: UICoreMenuItemScrollBar) -> BOOL = 0xa3f1c25676f035db);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollBar_SetDownButtonPressed(&mut bar, pressed as u32) -> bar.set_down_button_pressed(pressed);"] fn UICoreMenuItemScrollBar_SetDownButtonPressed (this : * mut UI :: UICoreMenuItemScrollBar , pressed : u32) -> () = 0x4d390b8a1df7b8f5);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollBar_SetRange(&mut bar, visible_count, total_count) -> bar.set_range(visible_count, total_count);"] fn UICoreMenuItemScrollBar_SetRange (this : * mut UI :: UICoreMenuItemScrollBar , visible_count : i32 , total_count : i32) -> () = 0xb25086631195db34);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollBar_SetThumbDragging(&mut bar, dragging as u32) -> bar.set_thumb_dragging(dragging);"] fn UICoreMenuItemScrollBar_SetThumbDragging (this : * mut UI :: UICoreMenuItemScrollBar , dragging : u32) -> () = 0x327fc0f1df00016c);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollBar_SetUpButtonPressed(&mut bar, pressed as u32) -> bar.set_up_button_pressed(pressed);"] fn UICoreMenuItemScrollBar_SetUpButtonPressed (this : * mut UI :: UICoreMenuItemScrollBar , pressed : u32) -> () = 0x6c7ef9608617593);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollBar_set_scroll_distance(&mut bar, distance) -> bar.set_scroll_distance(distance);"] fn UICoreMenuItemScrollBar_set_scroll_distance (this : * mut UI :: UICoreMenuItemScrollBar , distance : i32) -> () = 0xc7038837910bfdec);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollItem_SetBoxSprite(&mut item, sprite) -> item.set_box_sprite(sprite);"] fn UICoreMenuItemScrollItem_SetBoxSprite (this : * mut UI :: UICoreMenuItemScrollItem , sprite : hap :: crc) -> () = 0x31b9fd1311b50c00);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollItem_SetLabelByCrc(&mut item, label, msg_bank) -> item.set_label(label, msg_bank);"] fn UICoreMenuItemScrollItem_SetLabelByCrc (this : * mut UI :: UICoreMenuItemScrollItem , label : hap :: crc , msg_bank : i32) -> () = 0x65283278527a1707);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollItem_SetNewMark(&mut item, is_new as u32) -> item.set_new_mark(is_new);"] fn UICoreMenuItemScrollItem_SetNewMark (this : * mut UI :: UICoreMenuItemScrollItem , is_new : u32) -> () = 0x851266d6024d65cd);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollItem_SetNewMarkImmediate(&mut item, is_new as u32) -> item.set_new_mark_immediate(is_new);"] fn UICoreMenuItemScrollItem_SetNewMarkImmediate (this : * mut UI :: UICoreMenuItemScrollItem , is_new : u32) -> () = 0x5a97284ea43d87f0);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_GetHoveredItemIndex(&mut menu) -> menu.hovered_item_index();"] fn UICoreMenuItemScrollMenu_GetHoveredItemIndex (this : * mut UI :: UICoreMenuItemScrollMenu) -> i32 = 0x1f605277f6c2602e);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_GetItemHoveredByMouseMove(&mut menu, &mut index) -> menu.item_hovered_by_mouse_move();"] fn UICoreMenuItemScrollMenu_GetItemHoveredByMouseMove (this : * mut UI :: UICoreMenuItemScrollMenu , out_index : * mut i32) -> BOOL = 0x1305cbec52704dfe);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_IsMouseOverAnyItem(&mut menu) -> menu.is_mouse_over_any_item();"] fn UICoreMenuItemScrollMenu_IsMouseOverAnyItem (this : * mut UI :: UICoreMenuItemScrollMenu) -> BOOL = 0x52301b71528241f7);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_PlayScrollAnimFromFraction(&mut menu) -> menu.play_scroll_anim_from_fraction();"] fn UICoreMenuItemScrollMenu_PlayScrollAnimFromFraction (this : * mut UI :: UICoreMenuItemScrollMenu) -> () = 0xa8f6ab9238417b65);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_PoseScrollAnimAtFraction(&mut menu) -> menu.pose_scroll_anim_at_fraction();"] fn UICoreMenuItemScrollMenu_PoseScrollAnimAtFraction (this : * mut UI :: UICoreMenuItemScrollMenu) -> () = 0x452cf2e61cd2d4ba);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_ResetItems(&mut menu) -> menu.reset_items();"] fn UICoreMenuItemScrollMenu_ResetItems (this : * mut UI :: UICoreMenuItemScrollMenu) -> () = 0xecce2255530f0ad8);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_ResetItemsAboveBelow(&mut menu) -> menu.reset_items_above_below();"] fn UICoreMenuItemScrollMenu_ResetItemsAboveBelow (this : * mut UI :: UICoreMenuItemScrollMenu) -> () = 0x588f547ac2a82376);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_SetSelectedItem(&mut menu, visible_index) -> menu.set_selected_item(visible_index);"] fn UICoreMenuItemScrollMenu_SetSelectedItem (this : * mut UI :: UICoreMenuItemScrollMenu , visible_index : i32) -> () = 0xbdf2775be259a689);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_SetVisibleItemCount(&mut menu, count) -> menu.set_visible_item_count(count);"] fn UICoreMenuItemScrollMenu_SetVisibleItemCount (this : * mut UI :: UICoreMenuItemScrollMenu , count : i32) -> () = 0x98fcf14c97ac1968);
    ghidra_func ! (# [deprecated = "UICoreMenuItemScrollMenu_StopScrollAnimation(&mut menu) -> menu.stop_scroll_animation();"] fn UICoreMenuItemScrollMenu_StopScrollAnimation (this : * mut UI :: UICoreMenuItemScrollMenu) -> () = 0x7e8badb419680b39);
    ghidra_func ! (fn UICtrlImplPool_FreeCompleted () -> () = 0x6f548dc9a9db158f);
    ghidra_func ! (fn UICurrentList_DestroyAllWorks () -> () = 0x634478131c315ed7);
    ghidra_func ! (fn UICurrentList_FreeCompleted () -> () = 0x96e2817b28f2d094);
    ghidra_func ! (# [deprecated = "UIDataMenuManager_BuildWeaponStoryRows(&mut menu) -> menu.build_weapon_story_rows();"] fn UIDataMenuManager_BuildWeaponStoryRows (this : * mut UI :: MainMenuTabs :: UIDataMenuManager) -> () = 0x6a1de717b6014660);
    ghidra_func ! (# [deprecated = "UIDataMenuManager_EnterEnemyModelView(&mut menu) -> menu.enter_enemy_model_view();"] fn UIDataMenuManager_EnterEnemyModelView (this : * mut UI :: MainMenuTabs :: UIDataMenuManager) -> () = 0xa3a9e7106cb88d56);
    ghidra_func ! (# [deprecated = "UIDataMenuManager_FillWeaponStoryPanel(&mut menu, weapon_id) -> menu.fill_weapon_story_panel(weapon_id);"] fn UIDataMenuManager_FillWeaponStoryPanel (this : * mut UI :: MainMenuTabs :: UIDataMenuManager , weapon_id : cModel :: Behavior :: BAB :: EItemId) -> () = 0x2e96b2b420017edd);
    ghidra_func ! (# [deprecated = "UIDataMenuManager_IsListDownArrowClicked(&mut menu, pressed_only as u32) -> menu.is_list_down_arrow_clicked(pressed_only);"] fn UIDataMenuManager_IsListDownArrowClicked (this : * mut UI :: MainMenuTabs :: UIDataMenuManager , pressed_only : u32) -> BOOL = 0x1d9ba6b0275c07b0);
    ghidra_func ! (# [deprecated = "UIDataMenuManager_IsListUpArrowClicked(&mut menu, pressed_only as u32) -> menu.is_list_up_arrow_clicked(pressed_only);"] fn UIDataMenuManager_IsListUpArrowClicked (this : * mut UI :: MainMenuTabs :: UIDataMenuManager , pressed_only : u32) -> BOOL = 0x1798b670de3984e4);
    ghidra_func ! (# [deprecated = "UIDataMenuManager_ScrollListDown(&mut menu, scroll_top, selected, anim_variant as u32, tab) -> menu.scroll_list_down(scroll_top, selected, anim_variant, tab);"] fn UIDataMenuManager_ScrollListDown (this : * mut UI :: MainMenuTabs :: UIDataMenuManager , scroll_top : i32 , selected_item : i32 , anim_variant : u32 , tab : UI :: MainMenuTabs :: UIDataMenuTab) -> () = 0x944463feb5c3a377);
    ghidra_func ! (# [deprecated = "UIDataMenuManager_ScrollListUp(&mut menu, scroll_top, selected, anim_variant as u32, tab) -> menu.scroll_list_up(scroll_top, selected, anim_variant, tab);"] fn UIDataMenuManager_ScrollListUp (this : * mut UI :: MainMenuTabs :: UIDataMenuManager , scroll_top : i32 , selected_item : i32 , anim_variant : u32 , tab : UI :: MainMenuTabs :: UIDataMenuTab) -> () = 0xfcf487d185454bd0);
    ghidra_func ! (# [deprecated = "UIDataMenuManager_UpdateDetailTextScroll(&mut menu, tab) -> menu.update_detail_text_scroll(tab);"] fn UIDataMenuManager_UpdateDetailTextScroll (this : * mut UI :: MainMenuTabs :: UIDataMenuManager , tab : UI :: MainMenuTabs :: UIDataMenuTab) -> () = 0x42da5615f67e2c0d);
    ghidra_func ! (# [deprecated = "UIDataMenuManager_WasCancelClicked(&mut menu) -> menu.was_cancel_clicked();"] fn UIDataMenuManager_WasCancelClicked (this : * mut UI :: MainMenuTabs :: UIDataMenuManager) -> BOOL = 0x8e01ce73a54a9f09);
    ghidra_func ! (# [deprecated = "UIDataMenu_ConfirmNovel(&mut menu) -> menu.confirm_novel();"] fn UIDataMenu_ConfirmNovel (menu : * mut UI :: MainMenuTabs :: UIDataMenuManager) -> () = 0x4f6cfb1f4a6462a1);
    ghidra_func ! (# [deprecated = "UIDataMenu_ConfirmPictureBook(&mut menu) -> menu.confirm_picture_book();"] fn UIDataMenu_ConfirmPictureBook (menu : * mut UI :: MainMenuTabs :: UIDataMenuManager) -> () = 0x15531efa8e68e2f6);
    ghidra_func ! (# [deprecated = "UIDataMenu_GetFishCollectionRate() -> game_globals().fish_collection_rate();"] fn UIDataMenu_GetFishCollectionRate () -> f32 = 0xdf23c0dc0325d64e);
    ghidra_func ! (# [deprecated = "UIDrawTextOnButton(index, label, msg_bank, sprite, scale) -> UICoreMenuItemLayout::draw_text_on_button(index, label, msg_bank, sprite, scale);"] fn UIDrawTextOnButton (index : u32 , label : hap :: crc , msg_bank : i32 , sprite : u32 , scale : f32) -> () = 0xe2f5d66408da6f83);
    ghidra_func ! (# [deprecated = "UIEtcHudManager_AddHpGaugeRequest(mgr, &mut handle, boss) -> mgr.add_hp_gauge_request(handle, boss.get()); // under the HUD lock: UIEtcHudManager::with(|mgr| ..) (gameext/ui/etc_hud.rs)"] fn UIEtcHudManager_AddHpGaugeRequest (mgr : * mut UI :: UIEtcHudManager , handle : * mut cModel :: Entity :: EntityHandle , use_boss_gauge : BOOL) -> () = 0xaa847323938108c9);
    ghidra_func ! (# [deprecated = "renamed to UIGlobalFilterData_EnableFilterByFlag"] fn UIGlobalFilterData_EnalbeFilterByFlag (this : * mut UI :: UIGlobalFilterData , flag : i32) -> () = 0xcffdacdd7b53d589);
    ghidra_func ! (# [deprecated = "UIGlobalFilterData_ResetFilter(&mut ugfd, overlay) -> set_ui_overlay(overlay); // 0 to 3 show an overlay, any other value removes it (gameext/ui/global_filter.rs)"] fn UIGlobalFilterData_ResetFilter (ugfd : * mut UI :: UIGlobalFilterData , filter__type : i32) -> () = 0xd218d5a635c498a4);
    ghidra_func ! (fn UIManager_SetGroupEnabled (group : u32 , enabled : i32) -> () = 0x646c86f483128e0a);
    ghidra_func ! (# [deprecated = "UIMapIcon_MarkerManager_ClearWaypoint(&mut mgr) -> MapMarkersMut::of(scene).clear_waypoint();"] fn UIMapIcon_MarkerManager_ClearWaypoint (this : * mut UI :: MarkerManager) -> () = 0x5b4828ee08f5b6c7);
    ghidra_func ! (# [deprecated = "UIMapIcon_MarkerManager_LoadWaypointFromSaveData(&mut mgr) -> MapMarkersMut::of(scene).reload_waypoint_from_save();"] fn UIMapIcon_MarkerManager_LoadWaypointFromSaveData (this : * mut UI :: MarkerManager) -> () = 0x6859f18ebd4394ea);
    ghidra_func ! (# [deprecated = "UIMapIcon_MarkerManager_RefillMinimapBucketsFromProgress(&mut mgr) -> MapMarkersMut::of(scene).refill_from_progress();"] fn UIMapIcon_MarkerManager_RefillMinimapBucketsFromProgress (this : * mut UI :: MarkerManager) -> () = 0x10336feb40fe7b14);
    ghidra_func ! (# [deprecated = "UIMapIcon_MarkerManager_UpdateWorldMapTravelPoints(&mut mgr) -> MapMarkersMut::of(scene).refresh_travel_points();"] fn UIMapIcon_MarkerManager_UpdateWorldMapTravelPoints (this : * mut UI :: MarkerManager) -> () = 0xcd5890078b54b7c0);
    ghidra_func ! (# [deprecated = "UIMiniMapManager_CanShow(&mut mgr) -> MinimapMut::of(scene).can_show();"] fn UIMiniMapManager_CanShow (this : * mut UI :: UIMiniMapManager) -> BOOL = 0x2a9db73e6874ec85);
    ghidra_func ! (# [deprecated = "UIOptionMenuItemCategory_ctor(tile.as_mut_ptr()) -> UIOptionMenuItemCategory::new_boxed();"] fn UIOptionMenuItemCategory_ctor (param_1 : * mut UI :: UIOptionMenuItemCategory) -> * mut UI :: UIOptionMenuItemCategory = 0x8d7d4d511bb74e58);
    ghidra_func ! (# [deprecated = "UIOptionMenuItemCategory_dtor(&mut *tile) -> UIOptionMenuItemCategory::destroy_boxed(tile);"] fn UIOptionMenuItemCategory_dtor (this : * mut UI :: UIOptionMenuItemCategory) -> () = 0x320e9c69292bbbe4);
    ghidra_func ! (# [deprecated = "UIOptionMenuItemHead_SetEnabled(&mut head, BOOL::from(enabled)) -> head.set_enabled(enabled);"] fn UIOptionMenuItemHead_SetEnabled (this : * mut UI :: UIOptionMenuItemHead , enabled : BOOL) -> () = 0xfc1a41edfa78096b);
    ghidra_func ! (# [deprecated = "UIOptionMenuItemHead_SetLabel(&mut head, u32::from(label), msg_table, extra_width) -> head.set_label(label, msg_table, extra_width);"] fn UIOptionMenuItemHead_SetLabel (this : * mut UI :: UIOptionMenuItemHead , crc : u32 , msg_table : i32 , extra_width : f32) -> () = 0xbda61713cc75cccc);
    ghidra_func ! (# [deprecated = "UIOptionMenuItemHead_SetSliderValue(&mut head, value, step_count, default_value) -> head.set_slider_value(value, step_count, default_value);"] fn UIOptionMenuItemHead_SetSliderValue (this : * mut UI :: UIOptionMenuItemHead , value : i32 , step_count : i32 , default_value : i32) -> () = 0x2fa85ed570926cbd);
    ghidra_func ! (# [deprecated = "UIOptionMenuItemHead_SetWidgetType(&mut head, widget_type) -> head.set_widget_type(widget_type);"] fn UIOptionMenuItemHead_SetWidgetType (this : * mut UI :: UIOptionMenuItemHead , _type : UI :: OptionWidgetType) -> () = 0x9f218ac9ec83ba5b);
    ghidra_func ! (# [deprecated = "UIOptionMenuItemHead_ShowSliderBar(&mut head, BOOL::from(show)) -> head.show_slider_bar(show);"] fn UIOptionMenuItemHead_ShowSliderBar (this : * mut UI :: UIOptionMenuItemHead , show : BOOL) -> () = 0x4f2a182af70841ca);
    ghidra_func ! (# [deprecated = "UIOptionMenu_SetRowCount(&mut option_menu, row_count) -> option_menu.set_row_count(row_count);"] fn UIOptionMenu_SetRowCount (this : * mut UI :: UIOptionMenu , row_count : i32) -> () = 0x3c85fd167660bb2f);
    ghidra_func ! (# [deprecated = "UIOptionMenu_SnapCursorToSlot(&mut option_menu, slot) -> option_menu.snap_cursor_to_slot(slot);"] fn UIOptionMenu_SnapCursorToSlot (this : * mut UI :: UIOptionMenu , slot : i32) -> () = 0x7f62c15bfa3495f0);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_HidePicture(&mut window) -> window.hide_picture();"] fn UIPauseMenuItemDataDetailsWindow_HidePicture (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow) -> () = 0x1bf70a221d776490);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_LayoutText(&mut window) -> window.layout_text();"] fn UIPauseMenuItemDataDetailsWindow_LayoutText (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow) -> () = 0xb5d8e5205f341545);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_SetHasPicture(&mut window, has_picture as u32) -> window.set_has_picture(has_picture);"] fn UIPauseMenuItemDataDetailsWindow_SetHasPicture (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow , has_picture : u32) -> () = 0xdd3fd808421a6457);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_SetItemPicture(&mut window, item_id) -> window.set_item_picture(item_id);"] fn UIPauseMenuItemDataDetailsWindow_SetItemPicture (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow , item : cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0x67b91295748b8af9);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_SetPictureModeText(&mut window, text) -> window.set_picture_mode_text(\"text\");"] fn UIPauseMenuItemDataDetailsWindow_SetPictureModeText (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow , text : * mut crate :: c_wstr) -> () = 0x528e45e4d2a0e4d8);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_SetSubtitleByCrc(&mut window, subtitle, msg_bank) -> window.set_subtitle(subtitle, msg_bank);"] fn UIPauseMenuItemDataDetailsWindow_SetSubtitleByCrc (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow , subtitle : hap :: crc , msg_bank : i32) -> () = 0x182f9bb2fa88d035);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_SetText(&mut window, wtext) -> window.set_text(\"text\");"] fn UIPauseMenuItemDataDetailsWindow_SetText (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow , text : * mut crate :: c_wstr) -> () = 0xaacbbf2af55565fb);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_SetTextByCrc(&mut window, text, text_bank) -> window.set_text_by_crc(text, text_bank);"] fn UIPauseMenuItemDataDetailsWindow_SetTextByCrc (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow , text : hap :: crc , text_bank : u32) -> () = 0x1a2666af1a6593b8);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_SetTitleByCrc(&mut window, title, msg_bank) -> window.set_title(title, msg_bank);"] fn UIPauseMenuItemDataDetailsWindow_SetTitleByCrc (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow , title : hap :: crc , msg_bank : i32) -> () = 0x59989f43cacf6a4d);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataDetailsWindow_ShowCapturedPicture(&mut window) -> window.show_captured_picture();"] fn UIPauseMenuItemDataDetailsWindow_ShowCapturedPicture (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataDetailsWindow) -> () = 0x1096a07a1e18dfba);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemDataModelViewTitle_SetTitle(&mut title, name, subtitle) -> title.set_title(name, subtitle);"] fn UIPauseMenuItemDataModelViewTitle_SetTitle (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemDataModelViewTitle , title : hap :: crc , subtitle : hap :: crc) -> () = 0x8d23935f068e45e4);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemWeaponStory_SetDisplayMode(&mut story, mode) -> story.set_display_mode(mode);"] fn UIPauseMenuItemWeaponStory_SetDisplayMode (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemWeaponStory , mode : i32) -> BOOL = 0xb81a254bcc343e64);
    ghidra_func ! (# [deprecated = "UIPauseMenuItemWeaponStory_SetStoryTexture(&mut story, texture_id) -> story.set_story_texture(texture_id);"] fn UIPauseMenuItemWeaponStory_SetStoryTexture (this : * mut UI :: MainMenuTabs :: UIPauseMenuItemWeaponStory , texture_id : u32) -> BOOL = 0x71d18c90d249e505);
    ghidra_func ! (# [deprecated = "UIPauseMenu_ResetItemTitle() -> game_globals().reset_pause_item_title();"] fn UIPauseMenu_ResetItemTitle () -> () = 0xf0540dcddb1362d8);
    ghidra_func ! (fn UIPhaseEventList_SetSubtitleVisible (this : * mut UI :: UIPhaseEventList , visible : BOOL) -> () = 0xf8c38001fabfd94f);
    ghidra_func ! (fn UIPhaseEventList_SetSubtitleVisibleAnimated (this : * mut UI :: UIPhaseEventList , visible : BOOL) -> () = 0x323e5beb54718bcf);
    ghidra_func ! (# [deprecated = "UIPlHudManager_QueueGoldNotice(gold) -> show_gold_notice(ui, gold); // the wrapper does nothing for gold <= 0 (gameext/ui/item_notice.rs)"] fn UIPlHudManager_QueueGoldNotice (gold : i32) -> () = 0x3b81073b8cee9a97);
    ghidra_func ! (fn UIReadRequest_Begin (platform : UI :: UIReadPlatform , locale : i32) -> i32 = 0x34dbc1838ec3c0b2);
    ghidra_func ! (fn UIReadRequest_Commit () -> () = 0xa70c2444363b3012);
    ghidra_func ! (fn UIReadRequest_IsPending () -> bool = 0xc7b34322d851ebf2);
    ghidra_func ! (# [deprecated = "UIReadRequest_RequestLoadByIndex(index, heap, vram) -> request.load(name) into the UI heaps, or request.keep(&archive) with its own heaps; request from UiArchiveReads::of(scene).begin() (commits when dropped) or .building() (the engine's own)"] fn UIReadRequest_RequestLoadByIndex (index : i64 , heap : * mut Hw :: cHeapInfo , vram : * mut Hw :: cHeapInfo) -> () = 0xed6fd46a6ff10082);
    ghidra_func ! (# [deprecated = "UIRenderShopTitelHash(g_UICoreMenuItemBg as *mut UIRootElement, text, msg_bank, enable as u32) -> bg.render_shop_title(text, msg_bank, enable);"] fn UIRenderShopTitelHash (this : * mut UI :: UIRootElement , text : hap :: crc , msg_bank : i32 , enable_children : u32) -> () = 0x16b590787dce5d79);
    ghidra_func ! (# [deprecated = "UISettingsMenuManager_EnterCategory(&mut menu, category) -> menu.enter_category(category);"] fn UISettingsMenuManager_EnterCategory (this : * mut app :: UISettingsMenuManager , category : UI :: OptionCategory) -> () = 0x6dbc9f815b3e1280);
    ghidra_func ! (# [deprecated = "UISettingsMenuManager_RefreshVisibleRows(&mut menu, category, first_row) -> menu.refresh_visible_rows(category, first_row);"] fn UISettingsMenuManager_RefreshVisibleRows (this : * mut app :: UISettingsMenuManager , category : UI :: OptionCategory , first_row : i32) -> () = 0x4e2005574bc87612);
    ghidra_func ! (# [deprecated = "UISettingsMenuManager_UpdateRowHelpText(&mut menu) -> menu.update_row_help_text();"] fn UISettingsMenuManager_UpdateRowHelpText (this : * mut app :: UISettingsMenuManager) -> () = 0x7fd9b1adec01cf8e);
    ghidra_func ! (# [deprecated = "UISettingsMenuManager_WasCancelPressed(&mut menu, BOOL::from(allow)).get() -> menu.was_cancel_pressed(allow);"] fn UISettingsMenuManager_WasCancelPressed (this : * mut app :: UISettingsMenuManager , allow : BOOL) -> BOOL = 0xd83a36e847ec2693);
    ghidra_func ! (# [deprecated = "UISettingsMenuManager_WasDecidePressed(&mut menu, BOOL::from(allow)).get() -> menu.was_decide_pressed(allow);"] fn UISettingsMenuManager_WasDecidePressed (this : * mut app :: UISettingsMenuManager , allow : BOOL) -> BOOL = 0xcb62fef6f5f1ccd8);
    ghidra_func ! (# [deprecated = "UISettingsMenuManager_WasDownPressed(&mut menu, BOOL::from(allow), BOOL::from(use_queued)).get() -> menu.was_down_pressed(allow, use_queued);"] fn UISettingsMenuManager_WasDownPressed (this : * mut app :: UISettingsMenuManager , allow : BOOL , use_queued : BOOL) -> BOOL = 0x856e91b018f4fdc2);
    ghidra_func ! (# [deprecated = "UISettingsMenuManager_WasUpPressed(&mut menu, BOOL::from(allow), BOOL::from(use_queued)).get() -> menu.was_up_pressed(allow, use_queued);"] fn UISettingsMenuManager_WasUpPressed (this : * mut app :: UISettingsMenuManager , allow : BOOL , use_queued : BOOL) -> BOOL = 0xb6f56381f9ad39af);
    ghidra_func ! (# [deprecated = "UIShopMenu_CalcDiscountedItemPrice(&mut shop, item) -> ShopMenuRef::of(ui).discounted_price(item); // (gameext/ui/shop.rs)"] fn UIShopMenu_CalcDiscountedItemPrice (this : * mut UI :: ShopMenu , item_id : cModel :: Behavior :: BAB :: EItemId) -> i32 = 0x15c1e064e8ded314);
    ghidra_func ! (# [deprecated = "UIShopMenu_CanTransactItem(&mut g_ShopMenu, item_id) -> ShopMenuRef::of(ui).can_transact_item(item_id); // (gameext/ui/shop.rs)"] fn UIShopMenu_CanTransactItem (this : * mut UI :: ShopMenu , item_id : cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0x7f94f87d218f5210);
    ghidra_func ! (# [deprecated = "UIShopMenu_CanUpgradePod(&mut g_ShopMenu, pod_idx) -> ShopMenuRef::of(ui).can_upgrade_pod(pod_idx); // (gameext/ui/shop.rs)"] fn UIShopMenu_CanUpgradePod (this : * mut UI :: ShopMenu , pod_idx : u32) -> BOOL = 0xc7fef2f511d62b87);
    ghidra_func ! (# [deprecated = "UIShopMenu_CanUpgradeWeapon(&mut g_ShopMenu, weapon_id) -> ShopMenuRef::of(ui).can_upgrade_weapon(weapon_id); // (gameext/ui/shop.rs)"] fn UIShopMenu_CanUpgradeWeapon (this : * mut UI :: ShopMenu , weapon_id : i32) -> BOOL = 0xe46790c8585a488c);
    ghidra_func ! (# [deprecated = "UIShopMenu_GetMaxAffordableBuyCount(&mut g_ShopMenu, item_id) -> ShopMenuRef::of(ui).max_affordable_buy_count(item_id); // (gameext/ui/shop.rs)"] fn UIShopMenu_GetMaxAffordableBuyCount (this : * mut UI :: ShopMenu , item_id : cModel :: Behavior :: BAB :: EItemId) -> i32 = 0xaab4ea89f7a3d0ee);
    ghidra_func ! (fn UI_File_Reader_Load (this : * mut UI :: Reader) -> BOOL = 0x44a67ae23786a7b2);
    ghidra_func ! (fn UI_File_Reader_LoadMessageData (this : * mut UI :: Reader) -> () = 0x1a5243db703e927c);
    ghidra_func ! (fn UI_File_Reader_LoadTextureAtlas (this : * mut UI :: Reader) -> () = 0x94de5f31cdec30ea);
    ghidra_func ! (fn UI_File_Reader_Sync () -> () = 0xd4ab89875b9c4e9);
    ghidra_func ! (fn UI_Resource_RegisterUIEntry (unused_rcx : * mut () , name : * mut crate :: c_str , info : * mut Hw :: cFmerge) -> hap :: crc = 0x74b98bff64b1a2f6);
    ghidra_func ! (fn UnloadItemThumbnail (cache : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12] , item_id : u32) -> () = 0xeddb803f7f812f2d);
    ghidra_func ! (# [deprecated = "UnloadMapMaybe(&mut ld) -> ld.unload();"] fn UnloadMapMaybe (ld : * mut hap :: LayoutData) -> () = 0xe12c45dd2301d64e);
    ghidra_func ! (# [deprecated = "UpdateHudElementVisibility(hud, hold) -> hud.update(scene, hold); // (gameext/ui/hud_visibility.rs)"] fn UpdateHudElementVisibility (hud : * mut UI :: HudElementVisibility , hold : i32) -> bool = 0xaff8dc64e2bb935f);
    ghidra_func ! (# [deprecated = "UpdateShootingGuns(&mut em) -> em.update_shooting_guns();"] fn UpdateShootingGuns (em : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x94acaf29909060ad);
    ghidra_func ! (# [deprecated = "UpdateShootingLaser(&mut em) -> em.update_shooting_laser();"] fn UpdateShootingLaser (em : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x7f208def82eabf6d);
    ghidra_func ! (# [deprecated = "UpdateShootingLaserWeave(&mut em) -> em.update_shooting_laser_weave();"] fn UpdateShootingLaserWeave (em : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xee448b18a09bc35e);
    ghidra_func ! (# [deprecated = "UpdateShootingWeaveAndFire(&mut em) -> em.update_shooting_weave_and_fire();"] fn UpdateShootingWeaveAndFire (em : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xbd9dd14ed04c99f1);
    ghidra_func ! (# [deprecated = "Vector_Add(&mut out_vec, &mut vec1, &mut vec2) -> out_vec = vec1 + vec2; (also `out_vec += v`, AddAssign)"] fn Vector_Add (dst : * mut Math :: cVec4 , first : * mut Math :: cVec4 , second : * mut Math :: cVec4) -> () = 0x1322532003f5b583);
    ghidra_func ! (# [deprecated = "WasNavigationDownPressed(is_at_last as i32, play_sound as u32) -> game_globals().g_MenuInputState.was_navigation_down_pressed(is_at_last, play_sound);"] fn WasNavigationDownPressed (is_at_last_item : i32 , play_sound : u32) -> BOOL = 0x871b8f3aba4fc73c);
    ghidra_func ! (# [deprecated = "WasNavigationDownPressedNotAtEnd(is_at_last as u32, play_sound as u32) -> game_globals().g_MenuInputState.was_navigation_down_pressed_not_at_end(is_at_last, play_sound);"] fn WasNavigationDownPressedNotAtEnd (is_at_last_item : u32 , play_sound : u32) -> BOOL = 0x44e1aef532008d89);
    ghidra_func ! (# [deprecated = "WasNavigationLeftPressed(is_at_first as i32, play_sound as u32) -> game_globals().g_MenuInputState.was_navigation_left_pressed(is_at_first, play_sound);"] fn WasNavigationLeftPressed (is_at_first_item : i32 , play_sound : u32) -> BOOL = 0x13e700a73ede73b9);
    ghidra_func ! (# [deprecated = "WasNavigationRightPressed(is_at_last as i32, play_sound as u32) -> game_globals().g_MenuInputState.was_navigation_right_pressed(is_at_last, play_sound);"] fn WasNavigationRightPressed (is_at_last_item : i32 , play_sound : u32) -> BOOL = 0x80f6f5bd65782649);
    ghidra_func ! (# [deprecated = "WasNavigationUpPressed(is_at_first as i32, play_sound as u32) -> game_globals().g_MenuInputState.was_navigation_up_pressed(is_at_first, play_sound);"] fn WasNavigationUpPressed (is_at_first_item : i32 , play_sound : u32) -> BOOL = 0xdb5af2cad8b8de26);
    ghidra_func ! (# [deprecated = "WasNavigationUpPressedNotAtStart(is_at_first as u32, play_sound as u32) -> game_globals().g_MenuInputState.was_navigation_up_pressed_not_at_start(is_at_first, play_sound);"] fn WasNavigationUpPressedNotAtStart (is_at_first_item : u32 , play_sound : u32) -> BOOL = 0x486ae7e0ff5290b6);
    ghidra_func ! (# [deprecated = "WeaponInfoTable_GetWeaponCategory(&mut game_globals().WEAPON_INFO_TABLE, weapon_id) -> game_globals().weapon_category(weapon_id);"] fn WeaponInfoTable_GetWeaponCategory (this : * mut cModel :: Behavior :: BAB :: WeaponInfoTable , weapon_id : cModel :: Behavior :: BAB :: EItemId) -> i32 = 0xbca384573e62019e);
    ghidra_func ! (# [deprecated = "YorhaManagerImplement_vAlertYorhaUnitsAtPos(mgr, &mut pos) -> YorhaUnitsMut::of(scene)?.alert_units_at(pos); // (gameext/world/yorha_units.rs)"] fn YorhaManagerImplement_vAlertYorhaUnitsAtPos (this : * mut hap :: YorhaManagerImplement , pos : * mut Hw :: cVec3) -> () = 0xea6801fa48ea8111);
    ghidra_func ! (# [deprecated = "YorhaManagerImplement_vFindNearestUnit(mgr, &mut pos, max_dist, exclude, BOOL::from(include_unavailable)) -> YorhaUnitsRef::of(scene)?.nearest_unit(pos, max_dist, exclude, include_unavailable); // (gameext/world/yorha_units.rs)"] fn YorhaManagerImplement_vFindNearestUnit (this : * mut hap :: YorhaManagerImplement , pos : * mut Hw :: cVec3 , max_dist : f32 , exclude : * mut cModel :: Behavior :: Entity , alive_only : BOOL) -> * mut cModel :: Behavior :: Entity = 0xc51b6b7646e16615);
    ghidra_func ! (# [deprecated = "YorhaManagerImplement_vPruneInvalidEntities(mgr) -> YorhaUnitsMut::of(scene)?.prune_invalid(); // (gameext/world/yorha_units.rs)"] fn YorhaManagerImplement_vPruneInvalidEntities (this : * mut hap :: YorhaManagerImplement) -> () = 0x5e2a8dba5f360da8);
    ghidra_func ! (# [deprecated = "_Matrix4x4f_SetTranslation(&mut out, &mut center) -> out = Matrix4x4f::from_translation(&mut center);"] fn _Matrix4x4f_SetTranslation (world_matrix : * mut Math :: Matrix4x4f , center : * mut Math :: cVec4) -> () = 0xf7d103da579acc2f);
    ghidra_func ! (# [deprecated = "__libm_sse2_sincosf_(angle) -> let (sin, cos) = sincosf(angle); (gameext/math/mathext.rs)"] fn __libm_sse2_sincosf_ (angle : f32) -> f64 = 0xdee34ecfb14844f8);
    ghidra_func ! (fn _cUIParts_dtor (cuip : * mut UI :: cUIParts) -> () = 0x4bb80fd2dd6811b1);
    ghidra_func ! (fn _free_base (block : * mut ()) -> () = 0x1cff9ac6116b49c2);
    ghidra_func ! (fn _purecall () -> () = 0x3fadb051d8263637);
    ghidra_func ! (# [deprecated = "acquireItem(item, BOOL::from(n), BOOL::from(s), BOOL::from(d), u32::from(f)).get() -> acquire_item(item, n, s, d, f); // (gameext/inventory/items.rs)"] fn acquireItem (itemID : cModel :: Behavior :: BAB :: EItemId , showNotification : BOOL , playSound : BOOL , allowGroundDrop : BOOL , forceDropFlag : u32) -> BOOL = 0xf20f219c9bfede16);
    ghidra_func ! (fn addPlayerExp (mutex : * mut sys :: ResourceMutex , exp : i32 , isQuestReward : i32) -> () = 0xaa717ed758147302);
    ghidra_func ! (# [deprecated = "allocate(&mut chi, size, align, 0) -> chi.alloc(size, align);"] fn allocate (heap : * mut Hw :: cHeapInfo , size : u64 , align : i64 , allocMode : i32) -> * mut () = 0xae5072b90607b741);
    ghidra_func ! (# [deprecated = "app_EntityLayout_GetByID(id) -> EntityLayout::from_id(id);"] fn app_EntityLayout_GetByID (ID : u32) -> * mut app :: EntityLayout = 0xdab9f187492a0353);
    ghidra_func ! (# [deprecated = "app_EntityLayout_GetState(&mut layout) -> layout.state();"] fn app_EntityLayout_GetState (this : * mut app :: EntityLayout) -> hap :: LayoutState = 0x4d470784a288c70e);
    ghidra_func ! (fn app_EntityLayout_ctor (this : * mut app :: EntityLayout , owner : * mut hap :: Actions :: Mixins :: EntityLayout :: EntityLayoutsMixin) -> * mut app :: EntityLayout = 0x7985e2db7be59e81);
    ghidra_func ! (# [deprecated = "app_EntityLayout_get_by_scene_id(id) -> EntityLayout::from_scene_id(id);"] fn app_EntityLayout_get_by_scene_id (scene_id : u32) -> * mut app :: EntityLayout = 0xc9b2f546795671de);
    ghidra_func ! (fn app_Puid_Read (this : * mut hap :: Puid , archive : * mut lib :: Archive) -> bool = 0x5cc88fc2b9663811);
    ghidra_func ! (fn app_Puid_Write (this : * mut hap :: Puid , archive : * mut lib :: Archive) -> bool = 0x79b703495feaa2bc);
    ghidra_func ! (# [deprecated = "app_area_BoxArea_ctor(&mut area) -> BoxArea::new();"] fn app_area_BoxArea_ctor (this : * mut app :: area :: BoxArea) -> * mut app :: area :: BoxArea = 0x95dffc8840ff3f7d);
    ghidra_func ! (fn app_quest_Loader_LoadQuests (this : * mut app :: Loader) -> () = 0x744910bea347eed);
    ghidra_func ! (fn app_quest_Loader_request (loader : * mut app :: Loader , questID : i32) -> bool = 0x330e70956961a689);
    ghidra_func ! (fn app_quest_Loader_terminate (quest_loader : * mut app :: Loader , questID : i32) -> bool = 0x2dc5491d83b0e67f);
    ghidra_func ! (fn areQuestStageConditionsMet (quest_id : u32 , index : i32) -> BOOL = 0x64817a47d89c5f98);
    ghidra_func ! (# [deprecated = "cAtHit_InsertInAtHitsInWorldMaybe(&mut hit, types, owner, &mut pos, radius) -> hit.insert_sphere(types, owner, pos, radius);"] fn cAtHit_InsertInAtHitsInWorldMaybe (hit : * mut cModel :: cAtHit , _types_34 : i32 , entity : * mut cModel :: Behavior :: cObj , world_pos : * mut Hw :: cVec3 , radius : f32) -> () = 0x2d457c22f273822b);
    ghidra_func ! (fn cAtHit_setParams (hit : * mut cModel :: cAtHit , flag_mayb_to_dmg_0x3c : u32 , damage__type : cModel :: DmgWkDamageType , damage : i32 , param_5 : f32 , stun_damage : i32 , hitstop_frames : i32) -> () = 0x4879fa8ec73956b4);
    ghidra_func ! (# [deprecated = "cBinaryXml_read(&mut xml, node, &mut output) -> unsafe { xml.read_into(node, NonNull::from(&mut whole_object).cast()) }; (the pointer must cover the whole object, not only its cObject base)"] fn cBinaryXml_read (xml : * mut cModel :: Behavior :: cXmlBinary , node : Managers :: Parsing :: Xml :: cXmlNode , output : * mut Hw :: cObject) -> () = 0xa4b1e512abe3b5f9);
    ghidra_func ! (# [deprecated = "cBoundingBox_overlapsOther(&a, &b) -> a.overlaps(&b);"] fn cBoundingBox_overlapsOther (cbb : * mut Fw :: cBoundingBox , other : * mut Fw :: cBoundingBox) -> BOOL = 0xe16a1691d5764c7b);
    ghidra_func ! (# [deprecated = "cCameraApp_ApplyUpVectorRotations(&mut app) -> app.apply_up_vector_rotations();"] fn cCameraApp_ApplyUpVectorRotations (this : * mut cModel :: cModelWork :: Camera :: cCameraApp) -> () = 0xd412baed87f5a86d);
    ghidra_func ! (# [deprecated = "cCameraApp_SyncViewangles(&mut app) -> app.sync_viewangles();"] fn cCameraApp_SyncViewangles (this : * mut cModel :: cModelWork :: Camera :: cCameraApp) -> () = 0x51764d9856ae73b3);
    ghidra_func ! (# [deprecated = "cCameraApp_SyncViewanglesAndDistance(&mut app) -> app.sync_viewangles_and_distance();"] fn cCameraApp_SyncViewanglesAndDistance (this : * mut cModel :: cModelWork :: Camera :: cCameraApp) -> () = 0x95517cf8a394a559);
    ghidra_func ! (# [deprecated = "cCameraGame_Default(&mut cam) -> cam.reset_to_default();"] fn cCameraGame_Default (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0x9aaeee3b9b6c47f3);
    ghidra_func ! (# [deprecated = "cCameraGame_FreezeCamera(&mut cCameraGame, seconds) -> CameraMut::of(scene).freeze(seconds);"] fn cCameraGame_FreezeCamera (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , time : f32) -> () = 0xa29e9b9ae83fb986);
    ghidra_func ! (fn cCameraGame_GetSpectatedUnit (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> * mut cModel :: Behavior :: Behavior = 0x4f3c040e58c00cab);
    ghidra_func ! (# [deprecated = "cCameraGame_IsBossCameraLimitActive(&cam) != 0 -> cam.boss_camera_limit_active();"] fn cCameraGame_IsBossCameraLimitActive (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> i32 = 0xe29cd50d8e7560a7);
    ghidra_func ! (# [deprecated = "cCameraGame_IsShootingTopFixed(&mut cam).get() -> cam.is_shooting_top_fixed(); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_IsShootingTopFixed (this_ptr : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> BOOL = 0xafafaba001c99e11);
    ghidra_func ! (# [deprecated = "cCameraGame_IsTopDownView(&mut cam).get() -> cam.is_top_down_view(); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_IsTopDownView (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> BOOL = 0xc5cee6116bc9d3b1);
    ghidra_func ! (# [deprecated = "cCameraGame_RequestCameraReset(&mut cCameraGame, frames, yaw_offset, rate, max_pitch_step, max_yaw_step) -> CameraMut::of(scene).turn_behind(frames, yaw_offset, rate, max_pitch_step, max_yaw_step); // ignores the call and returns false for a non-finite value"] fn cCameraGame_RequestCameraReset (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , frame : f32 , offsetAngle : f32 , rate : f32 , maxX : f32 , maxY : f32) -> () = 0x2ba336334f0dcae1);
    ghidra_func ! (# [deprecated = "cCameraGame_RequestLookAt(&mut cCameraGame, &mut position, max_angle, rate, max_step) -> CameraMut::of(scene).look_at(position, max_angle, rate, max_step); // ignores the call and returns false for a non-finite value"] fn cCameraGame_RequestLookAt (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , position : * mut Hw :: cVec3 , maxAngle : f32 , interpRate : f32 , maxStep : f32) -> () = 0xaf3266c687d03348);
    ghidra_func ! (fn cCameraGame_SetAnimCamera (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , eye : * mut Hw :: cVec3 , target : * mut Hw :: cVec3 , up : * mut Hw :: cVec3 , roll : f32 , fov : f32 , owner : * mut cModel :: Behavior :: Behavior , bone : i32) -> () = 0xc84b6307e102113c);
    ghidra_func ! (# [deprecated = "cCameraGame_SetBaseMatrixOverride(&mut cam, &mut matrix, seconds) -> cam.set_base_matrix_override(matrix, seconds);"] fn cCameraGame_SetBaseMatrixOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , matrix : * mut Math :: Matrix4x4f , time : f32) -> () = 0x9f53e4910ba8c80c);
    ghidra_func ! (# [deprecated = "cCameraGame_SetCameraMode(&mut cam, mode) -> cam.set_camera_mode(mode);"] fn cCameraGame_SetCameraMode (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , mode : i32) -> () = 0x5a155d045ac9e933);
    ghidra_func ! (# [deprecated = "cCameraGame_SetCameraParamsForObj(&mut cam, obj) -> cam.set_params_for_obj(obj);"] fn cCameraGame_SetCameraParamsForObj (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , obj_id : app :: Enums :: eObj) -> () = 0x11518f369227015);
    ghidra_func ! (# [deprecated = "cCameraGame_SetDistanceOverride(&mut cam, distance, seconds) -> cam.set_distance_override(distance, seconds);"] fn cCameraGame_SetDistanceOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , distance : f32 , time : f32) -> () = 0x98093627d1ab282b);
    ghidra_func ! (# [deprecated = "cCameraGame_SetFovOverride(&mut cam, fov_rad, seconds) -> cam.set_fov_override(fov_rad, seconds);"] fn cCameraGame_SetFovOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , fov : f32 , time : f32) -> () = 0x436f89b817e1846);
    ghidra_func ! (# [deprecated = "cCameraGame_SetInterpSpeedOverride(&mut cam, speed, seconds, i32::from(apply_to_source)) -> cam.set_interp_speed_override(speed, seconds, apply_to_source);"] fn cCameraGame_SetInterpSpeedOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , interpSpeed : f32 , time : f32 , applyToSource : i32) -> () = 0xb412f147ae402966);
    ghidra_func ! (# [deprecated = "cCameraGame_SetOffset(&mut cam, &mut offset, seconds) -> cam.set_view_offset_add(offset, seconds);"] fn cCameraGame_SetOffset (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , offset : * mut Hw :: cVec3 , time : f32) -> () = 0xfaabab9ffde52d4a);
    ghidra_func ! (# [deprecated = "cCameraGame_SetPathCameraInterpRate(&mut cam, rate, seconds) -> cam.set_path_camera_interp_rate(rate, seconds);"] fn cCameraGame_SetPathCameraInterpRate (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , rate : f32 , time : f32) -> () = 0xdbb03471757b6d6c);
    ghidra_func ! (# [deprecated = "cCameraGame_SetPositionOverride(&mut cam, &mut position, seconds) -> cam.set_position_override(position, seconds);"] fn cCameraGame_SetPositionOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , position : * mut Hw :: cVec3 , time : f32) -> () = 0x6fb3778fbf540ebc);
    ghidra_func ! (# [deprecated = "cCameraGame_SetSpectateTarget(&mut cam, entity, seconds) -> cam.set_spectate_target(entity, seconds);"] fn cCameraGame_SetSpectateTarget (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , entity : * mut cModel :: Behavior :: Entity , time : f32) -> () = 0x2f1ef2cf25504dc6);
    ghidra_func ! (# [deprecated = "cCameraGame_SetTargetOffsetOverride(&mut cam, &mut offset, seconds) -> cam.set_target_offset_override(offset, seconds);"] fn cCameraGame_SetTargetOffsetOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , offset : * mut Hw :: cVec3 , time : f32) -> () = 0xc85b2ce27fdece16);
    ghidra_func ! (# [deprecated = "cCameraGame_SetTargetOverride(&mut cam, &mut target, seconds) -> cam.set_target_override(target, seconds);"] fn cCameraGame_SetTargetOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , target : * mut Hw :: cVec3 , time : f32) -> () = 0xc82a275086333cab);
    ghidra_func ! (# [deprecated = "cCameraGame_SetUpOverride(&mut cam, &mut up, seconds) -> cam.set_up_override(up, seconds);"] fn cCameraGame_SetUpOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , up : * mut Hw :: cVec3 , time : f32) -> () = 0xd20e030a3ae8e16b);
    ghidra_func ! (# [deprecated = "cCameraGame_SetViewAngleXMax(&mut cCameraGame, max_deg, seconds) -> CameraMut::of(scene).set_pitch_max(max_deg, seconds);"] fn cCameraGame_SetViewAngleXMax (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , maxDeg : f32 , time : f32) -> () = 0xa72608d69716abeb);
    ghidra_func ! (# [deprecated = "cCameraGame_SetViewAngleXMin(&mut cam, min_deg, seconds) -> cam.set_pitch_min(min_deg, seconds);"] fn cCameraGame_SetViewAngleXMin (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , minDeg : f32 , time : f32) -> () = 0x6ac9b8f62d44068b);
    ghidra_func ! (# [deprecated = "cCameraGame_SetViewAnglesOverride(&mut cam, pitch_deg, yaw_deg, seconds) -> cam.set_view_angles_override(pitch_deg, yaw_deg, seconds);"] fn cCameraGame_SetViewAnglesOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , angleXDeg : f32 , angleYDeg : f32 , time : f32) -> () = 0x6b4a3d1d957761bb);
    ghidra_func ! (# [deprecated = "cCameraGame_SyncSpectatedUnitYaw(cam) -> CameraMut::of(scene).sync_spectated_unit_yaw(); // (gameext/camera/camera_view.rs)"] fn cCameraGame_SyncSpectatedUnitYaw (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0x616f718ca356acfa);
    ghidra_func ! (# [deprecated = "cCameraGame_TransformCameraByMatrix(&mut cCameraGame, &mut transform) -> CameraMut::of(scene).move_with(transform); // ignores the call and returns false for a non-finite, non-affine or non-invertible matrix"] fn cCameraGame_TransformCameraByMatrix (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , transform : * mut Math :: Matrix4x4f) -> () = 0xedbec32ee6bbafcf);
    ghidra_func ! (# [deprecated = "cCameraGame_UpdateOrbitViewer(&mut cam) -> cam.update_orbit_viewer();"] fn cCameraGame_UpdateOrbitViewer (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0x49f554356f2438d6);
    ghidra_func ! (# [deprecated = "cCameraInstance_GetFOV(&mut camera.cam_instance) -> camera.field_of_view();"] fn cCameraInstance_GetFOV (this : * mut * mut cModel :: cModelWork :: Camera :: cCameraInstance) -> f32 = 0x4c5535d34313f8c0);
    ghidra_func ! (# [deprecated = "cCameraInstance_auto_calc_inverse_view_proj(&mut game_globals().cCameraGame, 1, 1) -> calc_inverse_view_proj(); // only for the global camera; the params are save_previous_matrix and update_sub_camera, not width/height"] fn cCameraInstance_auto_calc_inverse_view_proj (inst : * mut cModel :: cModelWork :: Camera :: cCameraGame , save_previous_matrix : i32 , update_sub_camera : i32) -> () = 0xddc59f3a9a137688);
    ghidra_func ! (fn cCollisionDataObjectImpl_RegisterCollision (pp_cdo : * mut * mut Fw :: cCollisionDataObjectImpl) -> () = 0x9db3abcdd974074f);
    ghidra_func ! (fn cCollisionDataObjectImpl_SetCollisionEnabled (pp_cdo : * mut * mut Fw :: cCollisionDataObjectImpl , on : BOOL) -> BOOL = 0xeb16f7ef131a3e24);
    ghidra_func ! (# [deprecated = "cCollisionDataObjectImpl_SetUnload(&mut behav.collision_data_object) -> behav.release_collision(); // behav.has_collision() reads it back"] fn cCollisionDataObjectImpl_SetUnload (pp_cdo : * mut * mut Fw :: cCollisionDataObjectImpl) -> () = 0xd2cb91a62739b152);
    ghidra_func ! (# [deprecated = "cComputeBufferHandle_Recreate(&mut handle, data, heap, &mut desc) -> handle.recreate(data, heap, &mut desc); (desc: cComputeBufferSetDesc::structured_srv(stride, count))"] fn cComputeBufferHandle_Recreate (handle : * mut Hw :: Graphics :: cComputeBufferHandle , param_2 : * mut () , heap : * mut Hw :: cHeapInfo , desc : * mut Hw :: Graphics :: cComputeBufferSetDesc) -> i32 = 0x30fcda587416347d);
    ghidra_func ! (# [deprecated = "cConstantBufferSlot_FreeOwned(&mut slot) -> slot.free_owned();"] fn cConstantBufferSlot_FreeOwned (slot : * mut Hw :: Graphics :: cConstantBufferSlot) -> () = 0x10ee69e6212be7dc);
    ghidra_func ! (# [deprecated = "cConstantBufferSlot_FreeOwned_1(&mut slot) -> slot.release_handle();"] fn cConstantBufferSlot_FreeOwned_1 (slot : * mut Hw :: Graphics :: cConstantBufferSlot) -> () = 0x78ddf151c6e7dd9c);
    ghidra_func ! (fn cConstantBufferSlot_Init (unusedSlot : * mut () , slot : * mut Hw :: Graphics :: cConstantBufferSlot , byteSize : u32) -> BOOL = 0x8cf0a9c6efac1dbb);
    ghidra_func ! (fn cD3DBufferWrapper_Release (wrapper : * mut Hw :: Graphics :: cD3DBufferWrapper) -> * mut Hw :: Graphics :: cD3DBufferWrapper = 0xcb49069b5646bb92);
    ghidra_func ! (# [deprecated = "cDmgHitWk_ClearAtHitHitFlag(&mut hit) -> HitMut::new(&mut hit).cancel_attack_contact();"] fn cDmgHitWk_ClearAtHitHitFlag (dmg_hit_wk : * mut cModel :: cDmgHitWk) -> () = 0x9d740cdd5bc061b2);
    ghidra_func ! (fn cDmgHitWk_GetAtHitIfActive (dmg_hit_wk : * mut cModel :: cDmgHitWk) -> * mut cModel :: cAtHit = 0x888f4e4a0ba8b6b3);
    ghidra_func ! (# [deprecated = "cEsp_RaycastSegmentPos(&mut hit_pos, &mut start, &mut end).get() -> raycast_effect_segment(start, end); // (gameext/physics/raycast.rs)"] fn cEsp_RaycastSegmentPos (out_pos : * mut Math :: cVec4 , start : * mut Hw :: cVec3 , end : * mut Hw :: cVec3) -> BOOL = 0xd9a6f78c1cc27532);
    ghidra_func ! (# [deprecated = "cEsp_RaycastSegmentPosNormal(&mut hit_pos, &mut hit_normal, &mut start, &mut end).get() -> raycast_effect_segment_with_normal(start, end); // (gameext/physics/raycast.rs)"] fn cEsp_RaycastSegmentPosNormal (out_pos : * mut Math :: cVec4 , out_normal : * mut Math :: cVec4 , start : * mut Hw :: cVec3 , end : * mut Hw :: cVec3) -> BOOL = 0xbd0a306c3a994a89);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_BindCameraConstantBufferToStage(ctx, 1, camera) -> ctx.bind_camera_constant_buffer(ShaderStage::Pixel, camera);"] fn cGraphicsRenderContext_BindCameraConstantBufferToStage (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , stage : u32 , cameraIndex : i32) -> () = 0x206f26ed6081d24);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_BindConstantBuffer(ctx, 1, table, slot, &mut cb.m_pBuffer) -> ctx.bind_constant_buffer(ShaderStage::Pixel, table, slot, &mut cb);"] fn cGraphicsRenderContext_BindConstantBuffer (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , table : u32 , _type_id : u32 , slot : u32 , handle : * mut * mut cModel :: cModelWork :: cConstantBufferImpl) -> i32 = 0x4a753ac2397a3f77);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_BindRenderTarget(ctx, &mut req, 1) -> ctx.bind_render_target(&mut req, true); // ctx.bind_single_target(&mut tex) for one colour target without depth"] fn cGraphicsRenderContext_BindRenderTarget (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , request : * mut Hw :: Graphics :: cRenderTargetRequest , setFullViewport : i32) -> i32 = 0x6276ef88a40cc71d);
    ghidra_func ! (fn cGraphicsRenderContext_BindSingleRenderTargetWithDepth (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , target : * mut Hw :: Graphics :: cTargetTexture , depth : * mut Hw :: Graphics :: DepthSurfaceContainer , depthReadOnly : i32 , setFullViewport : i32 , constantBufferIndex : u32 , mipLevel : u32) -> () = 0xf46a55c9722f0e57);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_CaptureScreenToTexture(ctx, target, keep) -> ctx.capture_screen_to(target, keep != 0); // (gameext/camera/frame_capture.rs; screenshot into g_CapturedTexture_Full: capture_screen_to_full(ctx))"] fn cGraphicsRenderContext_CaptureScreenToTexture (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , target : * mut Hw :: Graphics :: cTargetTexture , keepPrevious : i32) -> () = 0x6e9780fe70c0d793);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_ClearTextureSrv(ctx, 1, slot) -> ctx.clear_texture_srv(ShaderStage::Pixel, slot);"] fn cGraphicsRenderContext_ClearTextureSrv (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , table : u32 , slot : u32) -> () = 0xb354dcf5121bbcd);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_CopyDepthToTexture(ctx, &mut container) -> ctx.copy_depth_to_texture(&mut container);"] fn cGraphicsRenderContext_CopyDepthToTexture (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , depthSurface : * mut Hw :: DepthSurface :: cDepthSurfaceImpl) -> i32 = 0x196f24f5bb5d4874);
    ghidra_func ! (fn cGraphicsRenderContext_DrawPrimitives (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , mode : u32) -> i32 = 0xda9a1a7294bbcb8);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetBlendState(ctx, &mut state) -> ctx.set_blend_state(Some(&mut state)); // None for a null handle"] fn cGraphicsRenderContext_SetBlendState (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , pHandle : * mut Hw :: Graphics :: cBlendStateHandle) -> i32 = 0xd840393ba9b0880);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetDepthStencilState(ctx, &mut state) -> ctx.set_depth_stencil_state(&mut state);"] fn cGraphicsRenderContext_SetDepthStencilState (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , pHandle : * mut Hw :: Graphics :: cDepthStencilStateHandle) -> i32 = 0xf86f8bd988e0699b);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetRasterizerState(ctx, &mut state) -> ctx.set_rasterizer_state(&mut state);"] fn cGraphicsRenderContext_SetRasterizerState (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , pHandle : * mut Hw :: cRasterizerStateHandle) -> i32 = 0x7b0c0754113b591b);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetShaderPair(ctx, &mut pair) -> ctx.set_shader_pair(&mut pair);"] fn cGraphicsRenderContext_SetShaderPair (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , shaders : * mut cModel :: cModelWork :: ShaderStruct2) -> i32 = 0xa05b70b263729cf5);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetTextureSrv(ctx, 1, slot, &mut tex, &mut sampler, -1) -> ctx.set_texture_srv(ShaderStage::Pixel, slot, &mut tex, &mut sampler);"] fn cGraphicsRenderContext_SetTextureSrv (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , table : u32 , slot : u32 , texture : * mut Hw :: Graphics :: cTexture , sampler : * mut Hw :: Graphics :: cSamplerStateHandle , mipLevel : i32) -> BOOL = 0xe9f4d6c57e15533a);
    ghidra_func ! (fn cGraphics_CreateRenderTargetTex (cg : * mut cModel :: cModelWork :: cGraphics , rt : * mut Hw :: RenderTarget :: cRenderTargetImpl , tex : * mut Hw :: Graphics :: cTextureImpl , conf : * mut Hw :: Graphics :: RenderTargetTexConf) -> BOOL = 0x13e84805b95ddfa);
    ghidra_func ! (# [deprecated = "cHeapInfo_destroy(null_mut(), &mut chi) -> chi.destroy();"] fn cHeapInfo_destroy (unused_rcx : * mut () , this_ : * mut Hw :: cHeapInfo) -> () = 0x8c31a4ab970b00ac);
    ghidra_func ! (# [deprecated = "cHeapInfo_free(user_ptr) -> cHeapInfo::free(user_ptr);"] fn cHeapInfo_free (userPtr : * mut ()) -> () = 0xd0e80754dde8041b);
    ghidra_func ! (fn cHitPrim_RecalcWorldPositions (this : * mut cModel :: cHitPrim , behavior : * mut cModel :: Behavior :: Behavior) -> () = 0xa5482ebb3d7d7e9c);
    ghidra_func ! (fn cLightApplyScale_ctor (this : * mut Hw :: Texture :: cLightApplyScale) -> * mut Hw :: Texture :: cLightApplyScale = 0x2520ee4a33050c18);
    ghidra_func ! (fn cLightDataMinimum_ctor (this : * mut Hw :: Texture :: cLightDataMinimum) -> * mut Hw :: Texture :: cLightDataMinimum = 0x618c931a0472cd8);
    ghidra_func ! (fn cLightSaveWork_ctor (this : * mut Hw :: Texture :: cLightSaveWork) -> * mut Hw :: Texture :: cLightSaveWork = 0x54324d349b72e14f);
    ghidra_func ! (# [deprecated = "cMesh2Info_SetAllMeshVisibility(&mut mesh2_info, vis) -> mesh2_info.set_all_visible(bool);"] fn cMesh2Info_SetAllMeshVisibility (this : * mut cModel :: cModelWork :: cMesh2Info , show : i32) -> () = 0xa214ffdc60fa1045);
    ghidra_func ! (# [deprecated = "cModelBoneInfo_GetBone_nParts(&bones, id) -> bones.bone_index(id) / model_info_ext.get_bone(id) / get_bone_mut(id);"] fn cModelBoneInfo_GetBone_nParts (bone_info : * mut cModel :: cModelBoneInfo , bone_id : u16) -> i32 = 0xf9127d477991c411);
    ghidra_func ! (# [deprecated = "cModelDataNode_TreeInsert(&mut list.m_pRoot, node) -> list.link_loaded(node, wmb); (loaded list + tree + loaded callback)"] fn cModelDataNode_TreeInsert (ppRoot : * mut * mut cModel :: cModelWork :: cModelDataNode , pNode : * mut cModel :: cModelWork :: cModelDataNode) -> BOOL = 0x29ce152c9ccd26e3);
    ghidra_func ! (fn cModelData_GetMeshIndexByName (this : * mut cModel :: cModelWork :: cModelData , mesh_name : * mut crate :: c_str) -> i32 = 0xcb3868ed815911a1);
    ghidra_func ! (# [deprecated = "cModelData_ctor(&mut node.m_Data) -> list.acquire_node(); (pops the free stack and constructs the data)"] fn cModelData_ctor (this : * mut cModel :: cModelWork :: cModelData) -> () = 0x58c4bcc481291537);
    ghidra_func ! (# [deprecated = "cModelData_load_from_wmb(&mut data, &mut manager, wmb, model_id) -> data.load_from_wmb(&mut manager, wmb, model_id);"] fn cModelData_load_from_wmb (model_data : * mut cModel :: cModelWork :: cModelData , mm : * mut cModel :: cModelWork :: cModelManager , wmb : * mut crate :: c_str , model_id : i32) -> BOOL = 0xa30df9b1e045ae5f);
    ghidra_func ! (# [deprecated = "cModelExtendedWork_GetOwnerObjId(work) -> work.owner_obj_id();"] fn cModelExtendedWork_GetOwnerObjId (work : * mut cModel :: cModelWork :: cModelExtendedWork) -> app :: Enums :: eObj = 0x32db48973ed2e23);
    ghidra_func ! (# [deprecated = "cModel_GetMainBone(model) -> model.main_bone();"] fn cModel_GetMainBone (cModel : * mut cModel :: cModel) -> * mut cModel :: cModelWork :: cBoneExt = 0x48919c4c00657c24);
    ghidra_func ! (fn cObjHit_DoCollision (self_ : * mut cModel :: cObjHit , other : * mut cModel :: cObjHit) -> BOOL = 0x4e104233a78215ec);
    ghidra_func ! (# [deprecated = "cObjHit_InitCapsule(&mut hit, entity, &mut center, radius, height, -1, hit_group, attack_type, 0) -> hit.init_capsule(entity, center, radius, height, attack_type);"] fn cObjHit_InitCapsule (this : * mut cModel :: cObjHit , entity : * mut cModel :: Behavior :: Entity , center : * mut Math :: cVec4 , radius : f32 , height : f32 , bone_idx : i32 , hit_id : i16 , attack__type : i32 , hit_flags : i32) -> () = 0xecb60691741d323e);
    ghidra_func ! (# [deprecated = "cObjHit_IsCollisionActive(&mut hit).get() -> hit.is_collision_active(); // (gameext/physics/sap.rs)"] fn cObjHit_IsCollisionActive (this : * mut cModel :: cObjHit) -> BOOL = 0x3a8f2d646f156cd9);
    ghidra_func ! (# [deprecated = "cObjHit_ctor(&mut hit) -> let hit = cObjHit::new();"] fn cObjHit_ctor (this : * mut cModel :: cObjHit) -> * mut cModel :: cObjHit = 0xab1fc942cbb96f36);
    ghidra_func ! (# [deprecated = "cObjHit_dtor(&mut hit) -> hit.destroy();"] fn cObjHit_dtor (this : * mut cModel :: cObjHit) -> () = 0xac3a6bfaa5c6aac8);
    ghidra_func ! (fn cObjReadManager_GetReadInfo (this : * mut app :: cObjReadManager , obj_id : app :: Enums :: eObj , set__type : i32) -> * mut cModel :: ObjReadInfo = 0xa8f40151af44330);
    ghidra_func ! (fn cObjReadManager_getData (this : * mut app :: cObjReadManager , out : * mut Hw :: cFmerge , obj_id : app :: Enums :: eObj) -> BOOL = 0x67f23433c70c204b);
    ghidra_func ! (fn cObjReadManager_isReadEnd (this : * mut app :: cObjReadManager , obj_id : app :: Enums :: eObj , set__type : i32) -> BOOL = 0x5c6af48de1aae083);
    ghidra_func ! (fn cObjReadManager_requestEnd (this : * mut app :: cObjReadManager , obj_id : app :: Enums :: eObj , set__type : i32) -> () = 0xb906e3cf8a741234);
    ghidra_func ! (fn cObjReadManager_requestStart (this : * mut app :: cObjReadManager , obj_id : app :: Enums :: eObj , set__type : i32) -> BOOL = 0xc894865eccc74d22);
    ghidra_func ! (# [deprecated = "cObj_ApplyObjectParams(&mut cobj, bxm) -> cobj.apply_object_params(bxm);"] fn cObj_ApplyObjectParams (this : * mut cModel :: Behavior :: cObj , object_params : * mut ()) -> () = 0xe9acde46c568e555);
    ghidra_func ! (# [deprecated = "cObj_ClearLayoutUserSlotBits(&mut cobj) -> cobj.clear_layout_user_slot_bits();"] fn cObj_ClearLayoutUserSlotBits (this : * mut cModel :: Behavior :: cObj) -> () = 0x61a5844ca587dd8d);
    ghidra_func ! (# [deprecated = "cObj_GetScaledFrametime(&mut cobj) -> cobj.get_scaled_frametime();"] fn cObj_GetScaledFrametime (cObj : * mut cModel :: Behavior :: cObj) -> f32 = 0x837740890f669e30);
    ghidra_func ! (# [deprecated = "cObj_SetAnimBlendPoint(&mut obj, slot, x, y, z) -> obj.set_anim_blend_point(slot, x, y, z); // (gameext/object/cobjext.rs)"] fn cObj_SetAnimBlendPoint (this : * mut cModel :: Behavior :: cObj , slot : u32 , blendX : f32 , blendY : f32 , blend_z : f32) -> () = 0xba4d6ac665e429ed);
    ghidra_func ! (fn cObj_lerp_turn_towards (cObj : * mut cModel :: Behavior :: cObj , target_angle : f32 , time_scale_multiplicator : f32 , min_angle : f32) -> () = 0xe72de9b1541bbb95);
    ghidra_func ! (# [deprecated = "cObj_terminate(&mut cobj) -> cobj.terminate();"] fn cObj_terminate (this : * mut cModel :: Behavior :: cObj) -> () = 0xb5c48e79a73a4872);
    ghidra_func ! (# [deprecated = "cRenderTargetRequest_Ctor(&mut req) -> let mut req = cRenderTargetRequest::new();"] fn cRenderTargetRequest_Ctor (this : * mut Hw :: Graphics :: cRenderTargetRequest) -> * mut Hw :: Graphics :: cRenderTargetRequest = 0x2939de5464202f74);
    ghidra_func ! (# [deprecated = "cRenderTargetRequest_SetTarget(&mut req, index, &mut tex, resolve, mip) -> req.set_target(index, &mut tex, resolve != 0, mip);"] fn cRenderTargetRequest_SetTarget (this : * mut Hw :: Graphics :: cRenderTargetRequest , index : i32 , texture : * mut Hw :: Graphics :: cTargetTexture , resolve : i32 , mip_level : i32) -> i32 = 0xe7eba0971ff2b7b4);
    ghidra_func ! (# [deprecated = "cSelectCubeTexManager_UploadCubeMapSlots(&mut manager, slots) -> manager.upload_cube_map_slots(slots);"] fn cSelectCubeTexManager_UploadCubeMapSlots (this : * mut Hw :: Graphics :: cSelectCubeTexManager , slots : * mut Effect :: Enlighten :: Manager :: EnlightenCubeMapSlot) -> () = 0xe824d6b61329e3d1);
    ghidra_func ! (# [deprecated = "cShaderLibrary_FindPixelShader(&mut lib, name) -> lib.find_pixel_shader(\"name\");"] fn cShaderLibrary_FindPixelShader (this : * mut cModel :: cModelWork :: cShaderLibrary , name : * mut crate :: c_str) -> * mut Hw :: Graphics :: cShaderHandle = 0x3df6858fe73de8d4);
    ghidra_func ! (# [deprecated = "cShaderLibrary_FindVertexShader(&mut lib, name) -> lib.find_vertex_shader(\"name\");"] fn cShaderLibrary_FindVertexShader (this : * mut cModel :: cModelWork :: cShaderLibrary , name : * mut crate :: c_str) -> * mut Hw :: Graphics :: cShaderHandle = 0x21a7fc62ee8c52a1);
    ghidra_func ! (# [deprecated = "cShaderLibrary_InitMaps(&mut lib, &mut heap) -> lib.init_maps(&mut heap);"] fn cShaderLibrary_InitMaps (gsss : * mut cModel :: cModelWork :: cShaderLibrary , chi : * mut Hw :: cHeapInfo) -> BOOL = 0x445d578b4bc16bcc);
    ghidra_func ! (# [deprecated = "cShaderLibrary_LoadShader(&mut lib, name, &mut archive, 1, 1) -> lib.load(\"name\", &mut archive, ShaderStages::Both);"] fn cShaderLibrary_LoadShader (this : * mut cModel :: cModelWork :: cShaderLibrary , name : * mut crate :: c_str , file : * mut Hw :: cFmerge , loadVertexShader : i32 , loadPixelShader : i32) -> i32 = 0x1b00072df9e4a2cd);
    ghidra_func ! (fn cTargetSizeConstants_BuildTargetSizeConstants (unused : * mut () , target : * mut Hw :: Graphics :: cTargetSizeConstants , width : u32 , height : u32 , format : u32) -> i32 = 0x2029cc9556bf587);
    ghidra_func ! (fn cTextureLookupNode_Destroy (entry : * mut Hw :: Graphics :: cTextureLookupEntry) -> * mut Hw :: Graphics :: cTextureLookupEntry = 0x896676ce3e1f58e4);
    ghidra_func ! (# [deprecated = "cTextureLookupTable_Insert(&mut table, entry) -> table.create_entry(&mut heap, id); (or table.find_or_create(&mut heap, id); both link the live list)"] fn cTextureLookupTable_Insert (table : * mut Hw :: Graphics :: cTextureLookupTable , entry : * mut Hw :: Graphics :: cTextureLookupEntry) -> BOOL = 0xf0a76dcb1ebaadf0);
    ghidra_func ! (fn cTextureViews_dtor (this : * mut Hw :: Texture :: cTextureViews) -> * mut Hw :: Texture :: cTextureViews = 0x9181cb21489830b3);
    ghidra_func ! (# [deprecated = "cUICtrlImpl_PlayAnimationImpl(&mut ctrl_impl, anim_index, flags, time) -> ctrl_impl.play_animation(anim_index, flags, time);"] fn cUICtrlImpl_PlayAnimationImpl (this : * mut UI :: cUICtrlImpl , animIndex : i32 , flags : UI :: UIAnimTriggerFlags , time : f32) -> () = 0xdc695ff9ec035c4e);
    ghidra_func ! (# [deprecated = "cUICtrl_GetLinkedCtrlImpl(&mut ctrl, layer_id, &mut child) -> ctrl.link_embedded_ctrl(layer_id, &mut child);"] fn cUICtrl_GetLinkedCtrlImpl (this : * mut UI :: cUICtrl , partIndex : i32 , outCtrl : * mut UI :: cUICtrl) -> BOOL = 0x97168f90294aeab9);
    ghidra_func ! (# [deprecated = "cUICtrl_GetPartByIndex(&mut ctrl, index) -> ctrl.part_by_index(index);"] fn cUICtrl_GetPartByIndex (this : * mut UI :: cUICtrl , partIndex : i32) -> * mut UI :: cUIParts = 0x1b407995fcb5b4d2);
    ghidra_func ! (# [deprecated = "cUICtrl_HasAnimation(&mut ctrl, anim_index) != 0 -> ctrl.has_animation(anim_index);"] fn cUICtrl_HasAnimation (this : * mut UI :: cUICtrl , animIndex : i32) -> i32 = 0x586a51497cc5f08e);
    ghidra_func ! (# [deprecated = "cUICtrl_IsAnimationDone(&mut ctrl, anim_index) != 0 -> ctrl.is_animation_done(anim_index);"] fn cUICtrl_IsAnimationDone (this : * mut UI :: cUICtrl , animIndex : i32) -> i32 = 0x734a7405c7756723);
    ghidra_func ! (# [deprecated = "cUICtrl_IsNotReady(&mut ctrl) != 0 -> ctrl.is_not_ready();"] fn cUICtrl_IsNotReady (this : * mut UI :: cUICtrl) -> i32 = 0xfcbcb2f9fbc0d4b2);
    ghidra_func ! (# [deprecated = "cUICtrl_PlayAnimation(&mut ctrl, anim_index, flags, time) -> ctrl.play_animation(anim_index, flags, time);"] fn cUICtrl_PlayAnimation (this : * mut UI :: cUICtrl , animIndex : i32 , flags : UI :: UIAnimTriggerFlags , time : f32) -> () = 0x5b6bc969215731f4);
    ghidra_func ! (# [deprecated = "cUICtrl_SetChildEnabled(&mut ctrl, child_index, i32::from(enabled)) -> ctrl.set_child_enabled(child_index, enabled);"] fn cUICtrl_SetChildEnabled (this : * mut UI :: cUICtrl , childIndex : i32 , enabled : BOOL) -> () = 0x4cb88850b611ad99);
    ghidra_func ! (# [deprecated = "cUICtrl_SetSortLayerRecursive(&mut ctrl, sort_layer) -> ctrl.set_sort_layer_recursive(sort_layer);"] fn cUICtrl_SetSortLayerRecursive (this : * mut UI :: cUICtrl , sortLayer : u8) -> () = 0x38a15247de1e9a54);
    ghidra_func ! (fn cUILayerMessage_LoadStringByHash (this : * mut UI :: Layer :: cUILayerMessage , slotIndex : u32 , eventHash : u32) -> BOOL = 0x8e95f6cad5f05b03);
    ghidra_func ! (fn cUILayerString_SetText (this : * mut UI :: Layer :: cUILayerString , text : * mut crate :: c_str) -> () = 0x35f3e3e45efde17a);
    ghidra_func ! (# [deprecated = "cUIMessageWindow_vIsBlockedByFade(&mut window).get() -> window.is_blocked_by_fade(); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindow_vIsBlockedByFade (this : * mut UI :: cUIMessageWindow) -> BOOL = 0x30a5c219af49c7e1);
    ghidra_func ! (# [deprecated = "cUIMessageWindow_vIsWorkActive(&mut window).get() -> window.is_work_active(); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindow_vIsWorkActive (this : * mut UI :: cUIMessageWindow) -> BOOL = 0xb3bd339958901515);
    ghidra_func ! (# [deprecated = "cUIMessageWindow_vSetWindowAlpha(&mut window, alpha) -> window.set_window_alpha(alpha); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindow_vSetWindowAlpha (this : * mut UI :: cUIMessageWindow , alpha : f32) -> () = 0x544b22ddc6698404);
    ghidra_func ! (fn cUIParts_GetBoundingRect (this : * mut UI :: cUIParts , outRect : * mut UI :: Layer :: cUIRect) -> () = 0x7c7211612580027);
    ghidra_func ! (fn cUIParts_GetExtensionByTypeId (this : * mut UI :: cUIParts , _typeId : i32) -> * mut UI :: Extend :: cUIExtendBase = 0x3d4e8e624a844d48);
    ghidra_func ! (fn cUIParts_GetImageDisplaySize (this : * mut UI :: cUIParts , outSize : * mut Math :: cVec4) -> BOOL = 0xa9658ffe3b753dc3);
    ghidra_func ! (fn cUIParts_LoadStringByHash (cup : * mut UI :: cUIParts , hash : u32 , param_3 : u32) -> () = 0x870371d179299d70);
    ghidra_func ! (# [deprecated = "cUIParts_PropagateSortLayer(&mut part, layer) -> part.set_sort_layer_recursive(layer);"] fn cUIParts_PropagateSortLayer (this : * mut UI :: cUIParts , sortLayer : u8) -> () = 0x7884e8e8a0f8f15d);
    ghidra_func ! (fn cUIParts_RenderSTRMsgDynamic (cuip : * mut UI :: cUIParts , str : * mut crate :: c_str) -> () = 0xeaf217bf75f5dd7c);
    ghidra_func ! (fn cUIParts_RenderTXTMsgDynamic (this : * mut UI :: cUIParts , text : * mut crate :: c_wstr , flags : u32 , scaleParam : * mut UI :: TextScaleParam) -> BOOL = 0x6c09e4e52457dedb);
    ghidra_func ! (# [deprecated = "cUIParts_SetMSGTextByCRC(&mut part, msg_ctrl, text, slot) -> part.set_msg_text_by_crc(msg_ctrl, text, slot);"] fn cUIParts_SetMSGTextByCRC (cuip : * mut UI :: cUIParts , msgCtrl : * mut UI :: cMsgCtrl , eventHash : u32 , slotIndex : u32) -> () = 0x4a66be65c580a22f);
    ghidra_func ! (fn cUIParts_ctor (param_1 : * mut UI :: cUIParts) -> * mut UI :: cUIParts = 0xfe4c39ea6944d562);
    ghidra_func ! (fn cUIParts_dtor (this : * mut UI :: cUIParts) -> () = 0x6535a3cb38e31ef);
    ghidra_func ! (# [deprecated = "cUIRect_IsMouseInside(&mut rect) -> rect.is_mouse_inside();"] fn cUIRect_IsMouseInside (this : * mut UI :: Layer :: cUIRect) -> BOOL = 0xd29b463645f5963);
    ghidra_func ! (# [deprecated = "cUIWork_Destroy(&mut work) -> work.destroy();"] fn cUIWork_Destroy (this : * mut UI :: cUIWork) -> () = 0x82b452bc97b5d3f5);
    ghidra_func ! (# [deprecated = "cVec4_FromXYZW(&mut v, x, y, z, w) -> v = cVec4::new(x, y, z, w);"] fn cVec4_FromXYZW (out_vec4f : * mut Math :: cVec4 , x : f32 , y : f32 , z : f32 , w : f32) -> () = 0xf6448459dde8d22c);
    ghidra_func ! (# [deprecated = "cVec4_Normalize(&mut v, &mut v) -> v.normalize();"] fn cVec4_Normalize (out : * mut Math :: cVec4 , vec : * mut Math :: cVec4) -> () = 0x4a4655ca3edbb957);
    ghidra_func ! (# [deprecated = "cVec4_RotateAboutX(&mut v, &mut v, angle) -> v.rotate_about_x_inplace(angle);"] fn cVec4_RotateAboutX (out : * mut Math :: cVec4 , src : * mut Math :: cVec4 , angle : f32) -> () = 0xe009590616505dbd);
    ghidra_func ! (# [deprecated = "cVec4_RotateByDegrees(&mut v, &src, angle) -> v.rotate_by_degrees_inplace(angle);"] fn cVec4_RotateByDegrees (param_1 : * mut Math :: cVec4 , param_2 : * mut Hw :: cVec3 , param_3 : f32) -> () = 0x2678046ddb5b924d);
    ghidra_func ! (# [deprecated = "cVec4_Scale(&mut out, &v, scalar) -> out = v * scalar; (MulAssign too)"] fn cVec4_Scale (dest_vec4f : * mut Math :: cVec4 , src_vec : * mut Math :: cVec4 , scale : f32) -> f32 = 0x9085d7a57b9ac603);
    ghidra_func ! (# [deprecated = "cVec4_TransformDirection(&mut v, &src, &matrix) -> v.transform_inplace(&matrix);"] fn cVec4_TransformDirection (out : * mut Math :: cVec4 , direction : * mut Hw :: cVec3 , matrix : * mut Math :: Matrix4x4f) -> () = 0x2f73a75d3f6495d3);
    ghidra_func ! (# [deprecated = "cWetObjectManager_SetWetLevel(wom, level, slot) -> WetObjectsMut::of(scene).set_wet_level(slot, level); // returns false without the call for an empty slot or a level above 8 (gameext/object/wetness.rs)"] fn cWetObjectManager_SetWetLevel (wom : * mut cModel :: cWetObjectManager , level : i8 , slot : i32) -> BOOL = 0xd1b11138940346a2);
    ghidra_func ! (# [deprecated = "cWetObjectManager_UnregisterEntity(wom, entity) -> WetObjectsMut::of(scene).unregister(entity); // (gameext/object/wetness.rs)"] fn cWetObjectManager_UnregisterEntity (this : * mut cModel :: cWetObjectManager , entity : * mut cModel :: Behavior :: Entity) -> () = 0x5ee26b0d48f3db9a);
    ghidra_func ! (fn cXmlBinary_Destructor (xml : * mut cModel :: Behavior :: cXmlBinary) -> () = 0x817de911a1cad6fe);
    ghidra_func ! (fn cXmlBinary_GetAttributeValueStringAnsi (xml : * mut cModel :: Behavior :: cXmlBinary , attr : Managers :: Parsing :: Xml :: cXmlAttribute , buffer : * mut crate :: c_str , buffer_size : u64) -> u64 = 0xb1371028ccd5bed5);
    ghidra_func ! (fn cXmlBinary_GetNodeValueStringAnsi (xml : * mut cModel :: Behavior :: cXmlBinary , node : Managers :: Parsing :: Xml :: cXmlNode , buffer : * mut crate :: c_str , buffer_size : u64) -> u64 = 0x2536c1cba0f20218);
    ghidra_func ! (# [deprecated = "cXmlBinary_ctor(&mut xml) + cXmlBinary_Initialize(&mut xml, data, null_mut()) -> let mut xml = BinaryXml::open(bytes)?; (a buffer the game owns: unsafe { BinaryXml::from_raw(ptr, len) }?, or unsafe { BinaryXml::from_header(ptr) }? when only its header gives the length; open also rejects a document whose tables point outside it; dropping it runs cXmlBinary_Destructor). A document its owner already constructed (a sound field's m_Xml): cXmlBinary_Initialize(&mut owner.m_Xml, data, null_mut()) -> owner.m_Xml.initialize(data)"] fn cXmlBinary_Initialize (xml : * mut cModel :: Behavior :: cXmlBinary , bxmData : * mut () , heap : * mut Hw :: cHeapInfo) -> BOOL = 0x7f4e4ec64506d440);
    ghidra_func ! (# [deprecated = "cXmlBinary_ctor(&mut xml) + cXmlBinary_Initialize(&mut xml, data, null_mut()) -> let mut xml = BinaryXml::open(bytes)?; (a buffer the game owns: unsafe { BinaryXml::from_raw(ptr, len) }?, or unsafe { BinaryXml::from_header(ptr) }? when only its header gives the length; open also rejects a document whose tables point outside it; dropping it runs cXmlBinary_Destructor). A document its owner already constructed (a sound field's m_Xml): cXmlBinary_Initialize(&mut owner.m_Xml, data, null_mut()) -> owner.m_Xml.initialize(data)"] fn cXmlBinary_ctor (xml : * mut cModel :: Behavior :: cXmlBinary) -> * mut cModel :: Behavior :: cXmlBinary = 0xeb17cb0ae74429dd);
    ghidra_func ! (# [deprecated = "call_background_music(track, flags) -> play_background_music(track, flags);"] fn call_background_music (track : * mut crate :: c_str , flags : i32) -> i32 = 0x12d55b3ce8e3e28d);
    ghidra_func ! (# [deprecated = "compute_per_slot_budget(&mut chi, num_slots) -> chi.per_slot_budget(num_slots);"] fn compute_per_slot_budget (heap : * mut Hw :: cHeapInfo , num_slots : i32) -> i64 = 0x52a1567bbc34f02b);
    ghidra_func ! (fn control_pl0000_entities_by_handle (new_player : * mut cModel :: Entity :: EntityHandle) -> () = 0xff2bc27d32e44e19);
    ghidra_func ! (# [deprecated = "cosf(x) -> cosf(x); (gameext/math/mathext.rs, the game's CRT cosf)"] fn cosf (_X : f32) -> f32 = 0xa57692f597bff4de);
    ghidra_func ! (fn crc32 (str : * mut crate :: c_str) -> hap :: crc = 0x7c96aacf198de997);
    ghidra_func ! (# [deprecated = "createRotationMatrixFromAxisAngle(&mut mat, &mut euler, order) -> mat = Matrix4x4f::from_euler(&euler, order); // row w = (0, 0, 0, 1) (gameext/math/mathext.rs)"] fn createRotationMatrixFromAxisAngle (mat : * mut Math :: Matrix4x4f , euler_radians : * mut Hw :: cVec3 , order : cModel :: cModelWork :: Camera :: EulerOrder) -> () = 0x200ccfbab202aeff);
    ghidra_func ! (fn criCpkTocInfo_GetNumFiles (tinf : * mut Hw :: CpkTableOfContents) -> i32 = 0xe93c24511821a324);
    ghidra_func ! (fn criFsBinder_Find (handle : * mut criware :: cri_file_system_h :: CriFsBinderHn , path : * mut crate :: c_str , finfo : * mut Hw :: CriFsBinderFileInfo , exist : * mut i32) -> criware :: cri_error_h :: CriError = 0x51a871cad862813);
    ghidra_func ! (fn criFsBinder_GetContentsFileInfoByIndexForInternal (bndrid : u32 , index : i32 , cfinf : * mut Hw :: CpkContentsFile , n : i32) -> criware :: cri_error_h :: CriError = 0x2efc4c2128fafcb9);
    ghidra_func ! (fn crifsbinder_getBinderFromBID (bid : u32) -> * mut Hw :: FsBinder = 0x723a8ca6af22cce);
    ghidra_func ! (fn define_module (mrb : * mut hap :: mruby :: value_h :: mrb_state , name : u32 , outer : * mut mruby :: mruby_h :: object_h :: RClass) -> * mut mruby :: mruby_h :: object_h :: RClass = 0x6c89445904aef999);
    ghidra_func ! (# [deprecated = "eObj_IsBgd(obj_id) -> obj_id.is_bgd();"] fn eObj_IsBgd (obj_id : app :: Enums :: eObj) -> BOOL = 0xe1612dc4f21a38e0);
    ghidra_func ! (fn format_dialog_body (param_1 : * mut crate :: c_wstr , param_2 : i32 , param_3 : * mut crate :: c_wstr) -> BOOL = 0x53e9117bb9a248a);
    ghidra_func ! (fn getQuestIndexFromProgressInfo (quest_id : app :: QuestManager :: QuestID) -> i32 = 0xa308349f9ee316fd);
    ghidra_func ! (fn get_physics_file_from_dat (ext_info : * mut Hw :: cFmerge , dat_index : u32 , file_name : * mut crate :: c_str , search_start : u32) -> * mut crate :: c_str = 0x70221d66cd898aac);
    ghidra_func ! (fn hap_ActionAreaMixin_GetTypeID_ActionAreaMixin () -> lib :: TypeId = 0xfbf4bf6dd807c961);
    ghidra_func ! (# [deprecated = "hap_ActionAreaMixin_ParseArea(&mut arc, name, &mut area, is_default) -> arc.read_area_property_or(c\"name\", &mut area, is_default);"] fn hap_ActionAreaMixin_ParseArea (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pArea : * mut hap :: Actions :: Mixins :: ActionAreaMixin , bIsDefault : u8) -> bool = 0x38433c54feb68e3e);
    ghidra_func ! (fn hap_ActionAreaMixin_vFree (this : * mut hap :: Actions :: Mixins :: ActionAreaMixin , flags : u32) -> * mut hap :: Actions :: Mixins :: ActionAreaMixin = 0xc5b7e64906f60cf4);
    ghidra_func ! (fn hap_ActionAreas_Default (this : * mut hap :: ActionAreas) -> * mut hap :: ActionAreas = 0xba7b1dd381e004a9);
    ghidra_func ! (# [deprecated = "hap_ActionAreas_IsHit(&mut areas, &mut pos) -> areas.is_hit(pos);"] fn hap_ActionAreas_IsHit (this : * mut hap :: ActionAreas , trigger_pos : * mut Math :: cVec4) -> bool = 0x48b60161e4e9a795);
    ghidra_func ! (# [deprecated = "hap_ActionAreas_ParseAreas(&mut areas, &mut arc) -> arc.read_areas(&mut areas);"] fn hap_ActionAreas_ParseAreas (this : * mut hap :: ActionAreas , archive : * mut lib :: Archive) -> bool = 0x3e3fd1e814705250);
    ghidra_func ! (fn hap_ActionCreateMixin_GetTypeID () -> lib :: TypeId = 0x26dcb9a17bd9fee1);
    ghidra_func ! (# [deprecated = "hap_ActionVariablesMixin_Parse(&mut vars, &mut arc) -> arc.read_variables(&mut vars);"] fn hap_ActionVariablesMixin_Parse (this : * mut hap :: ActionVariablesMixin , archive : * mut lib :: Archive) -> bool = 0xda8f458e700cae95);
    ghidra_func ! (# [deprecated = "hap_Action_Reset(&mut action) -> action.reset();"] fn hap_Action_Reset (action : * mut hap :: Action) -> () = 0x3527f255d8075f3);
    ghidra_func ! (fn hap_Action_isEnabled (action : * mut hap :: Action) -> bool = 0xcd6c65f0a2f274b5);
    ghidra_func ! (# [deprecated = "hap_Action_set_state_by_key_value(&mut action, key, value) -> action.set_state(key, value);"] fn hap_Action_set_state_by_key_value (this : * mut hap :: Action , key : hap :: hap_action_state , value : i32) -> bool = 0x64774b6b26da8a7d);
    ghidra_func ! (# [deprecated = "hap_BezierCurveMixinT_lt_hap_BezierCurveAction_MyNode_gt__Parse(&mut curve, &mut arc) -> arc.read_curve(&mut curve);"] fn hap_BezierCurveMixinT_lt_hap_BezierCurveAction_MyNode_gt__Parse (this : * mut hap :: BezierCurveMixinT_BezierCurveAction_MyNode , archive : * mut lib :: Archive) -> bool = 0xb2892e566f443e0b);
    ghidra_func ! (fn hap_BezierCurveMixin_dtor (this : * mut hap :: BezierCurveMixin) -> () = 0xb35bd23447022fb3);
    ghidra_func ! (fn hap_ConditionMixin_dtor (this : * mut hap :: ConditionMixin) -> () = 0x392ae09870378a2d);
    ghidra_func ! (fn hap_DocumentSystem_rebuild_fully (this : * mut hap :: DocumentSystem) -> () = 0x1c7f6e1f07ad8f6);
    ghidra_func ! (# [deprecated = "hap_EntityLayoutAction_Allocate(&mut action) -> action.construct();"] fn hap_EntityLayoutAction_Allocate (this : * mut hap :: EntityLayoutAction) -> * mut hap :: EntityLayoutAction = 0x3f3182068ef5511a);
    ghidra_func ! (fn hap_EntityLayoutsMixin_vGetTypeID () -> lib :: TypeId = 0x694d1f9b00963eee);
    ghidra_func ! (# [deprecated = "hap_FastTravel_ResolveTravelPointTransform(&mut ft, &mut pos, &mut rot, &mut key) -> travel_points(hap) / fast_travel(scene, codename);"] fn hap_FastTravel_ResolveTravelPointTransform (ft : * mut hap :: FastTravel , outPos : * mut Math :: cVec4 , outRot : * mut Math :: cVec4 , codename : * mut hap :: HashedString) -> bool = 0xbf83b9bc8d28608);
    ghidra_func ! (# [deprecated = "hap_FastTravel_transporterIsEnabled(&mut ft, &mut key) -> travel_points(hap);"] fn hap_FastTravel_transporterIsEnabled (this : * mut hap :: FastTravel , codeName : * mut hap :: HashedString) -> bool = 0x78c905c87eceeacf);
    ghidra_func ! (# [deprecated = "hap_FastTravel_travel(&mut ft, &mut key) -> fast_travel(scene, codename);"] fn hap_FastTravel_travel (this : * mut hap :: FastTravel , codeName : * mut hap :: HashedString) -> bool = 0xc008f90ee8adb600);
    ghidra_func ! (fn hap_GroupImpl_applyTokenCategoryConditions (group : * mut hap :: GroupImpl) -> () = 0x6e62114655c287c0);
    ghidra_func ! (fn hap_GroupImpl_isEnabled (hap_group : * mut hap :: GroupImpl) -> bool = 0xd9871dd38d8d56fe);
    ghidra_func ! (fn hap_Hap_CleanupAllActions (hap : * mut hap :: Hap) -> () = 0xa49472fcbbee037);
    ghidra_func ! (# [deprecated = "hap_Hap_CleanupAllGroupContent(&mut hap.root_group) -> Hap::destroy(hap);"] fn hap_Hap_CleanupAllGroupContent (root_group : * mut u32) -> () = 0x56bb78cc7ce63f9a);
    ghidra_func ! (# [deprecated = "hap_Hap_DocumentRecordNode_ParseChildSection(&mut arc, name, &mut node) -> arc.read_child_section(c\"name\", &mut node);"] fn hap_Hap_DocumentRecordNode_ParseChildSection (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pNode : * mut hap :: Actions :: DocumentNode) -> bool = 0xea3e966d5677132c);
    ghidra_func ! (# [deprecated = "hap_Hap_DocumentRecord_ParseDoc(&mut record, archive) -> DetachedRecord::from_yax(scene, yax);"] fn hap_Hap_DocumentRecord_ParseDoc (record : * mut hap :: Actions :: DocumentRecord , archive : * mut lib :: Archive) -> bool = 0x8b35cc67655a897b);
    ghidra_func ! (# [deprecated = "hap_Hap_DocumentRecord_vFree(&mut record, 0) -> drop(record); // DetachedRecord"] fn hap_Hap_DocumentRecord_vFree (this : * mut hap :: Actions :: DocumentRecord , flag : u32) -> * mut hap :: Actions :: DocumentRecord = 0xd642559495ad2bda);
    ghidra_func ! (fn hap_Hap_create_action_on_parse (hap : * mut hap :: Hap , archive : * mut lib :: Archive) -> bool = 0xbacfbd299956b48d);
    ghidra_func ! (# [deprecated = "hap_Hap_is_enabled(&mut hap) -> list.is_on(); // list: ListRef"] fn hap_Hap_is_enabled (this : * mut hap :: Hap) -> bool = 0xd271d7b41210a8de);
    ghidra_func ! (fn hap_Hap_read_hap_doc (hap : * mut hap :: Hap , archive : * mut lib :: Archive) -> bool = 0x78e1b7b89f20b9e6);
    ghidra_func ! (# [deprecated = "hap_Hap_write_hap_doc(list.as_ptr(), archive) -> list.write_document(archive); // list: ListMut"] fn hap_Hap_write_hap_doc (hap : * mut hap :: Hap , archive : * mut lib :: Archive) -> bool = 0xbc05c86135bc7288);
    ghidra_func ! (fn hap_LocationMixin_Default (this : * mut hap :: LocationMixin , name : * mut crate :: c_str) -> * mut hap :: LocationMixin = 0x5b3792ae90856ae8);
    ghidra_func ! (# [deprecated = "hap_LocationMixin_ParsePosRot(&mut loc, &mut arc) -> arc.read_pos_rot(&mut loc);"] fn hap_LocationMixin_ParsePosRot (this : * mut hap :: LocationMixin , archive : * mut lib :: Archive) -> bool = 0x4783132defe7091f);
    ghidra_func ! (fn hap_LocationMixin_vFree (this : * mut hap :: LocationMixin , flags : u32) -> * mut hap :: LocationMixin = 0xbb6cf097f42f5504);
    ghidra_func ! (# [deprecated = "hap_MetaParamMixin_Parse(&mut param, &mut arc) -> arc.read_meta_param(&mut param);"] fn hap_MetaParamMixin_Parse (this : * mut hap :: MetaParamMixin , archive : * mut lib :: Archive) -> bool = 0x5cf7a5e1b3d64b37);
    ghidra_func ! (fn hap_MrbValueToPuid (out : * mut hap :: Mrb_PuidResult , value : * mut hap :: Mrb_ValueRef) -> BOOL = 0x6577a8b1643732e6);
    ghidra_func ! (fn hap_MultiConditionMixin_Parse (this : * mut hap :: ConditionMixins :: MultiConditionMixin , archive : * mut lib :: Archive) -> bool = 0x9542556e8a03c7e1);
    ghidra_func ! (fn hap_MultiConditionMixin_dtor (this : * mut hap :: ConditionMixins :: MultiConditionMixin) -> () = 0x38c117241ba9a10e);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_stop(cutscene) -> action.stop_cutscene();"] fn hap_PhaseEventAction_stop (this : * mut hap :: PhaseEventAction) -> bool = 0x37e3bdac591e6f17);
    ghidra_func ! (# [deprecated = "hap_PuidCondition_check(&mut condition) -> condition.check();"] fn hap_PuidCondition_check (this : * mut hap :: PuidCondition) -> bool = 0x8de32d5cef4e88ed);
    ghidra_func ! (# [deprecated = "hap_SignalManager_has_signal(&mut manager, &mut signal) -> signal.is_pending();"] fn hap_SignalManager_has_signal (this : * mut hap :: SignalManager , signal : * mut hap :: Signal) -> bool = 0x354fc6e6d94cb7a5);
    ghidra_func ! (# [deprecated = "hap_SignalManager_signal(&mut manager, &mut puid, &mut state) -> manager.signal(&mut puid, &mut state);"] fn hap_SignalManager_signal (sm : * mut hap :: SignalManager , puid : * mut hap :: Puid , hap_state : * mut hap :: State) -> bool = 0xe8013d4da6524607);
    ghidra_func ! (# [deprecated = "hap_SignalManager_try_add_signal(&mut manager, &mut signal) -> manager.try_add_signal(&mut signal);"] fn hap_SignalManager_try_add_signal (this : * mut hap :: SignalManager , signal : * mut hap :: Signal) -> bool = 0xd11feff5a63c10a6);
    ghidra_func ! (# [deprecated = "hap_Signal_arr_free(&mut signals.arr) -> signal_manager.flush_pending();"] fn hap_Signal_arr_free (this : * mut crate :: generics :: Array < hap :: Signal >) -> () = 0xcd0868fcec44810a);
    ghidra_func ! (# [deprecated = "hap_State_Copy(&mut dst, &mut src) -> dst.copy_from(&src);"] fn hap_State_Copy (dst : * mut hap :: State , src : * mut hap :: State) -> () = 0x35b96db536104f33);
    ghidra_func ! (fn hap_State_init_state_by_crc (hap_state : * mut hap :: State , hashed_string : hap :: hap_action_state) -> () = 0x4a9528fb6965f476);
    ghidra_func ! (# [deprecated = "hap_System_ClearGameState(&mut g_HAP_SYSTEM) -> reset_hap_state(scene);"] fn hap_System_ClearGameState (system : * mut hap :: System) -> () = 0xc5108b6c56d8f574);
    ghidra_func ! (# [deprecated = "hap_System_IsGroupLoading(&mut game_globals().g_HAP_SYSTEM, group) ->game_globals().g_HAP_SYSTEM.is_group_loading(group); // group from HapGroupGrid.group_of(grid_id)"] fn hap_System_IsGroupLoading (this : * mut hap :: System , group : u32) -> bool = 0xd04273d7ebe68d1e);
    ghidra_func ! (fn hap_System_get_action_by_id (system : * mut hap :: System , scene_id : u32) -> * mut hap :: Action = 0xf39d62d8ec109df5);
    ghidra_func ! (fn hap_System_reset_haps (system : * mut hap :: System) -> () = 0xb5b521ff4f084887);
    ghidra_func ! (fn hap_VariantMap_ctor (this : * mut crate :: generics :: DynamicArray < crate :: generics :: pair < hap :: HashedString , lib :: variants :: Variant > >) -> * mut crate :: generics :: DynamicArray < crate :: generics :: pair < hap :: HashedString , lib :: variants :: Variant > > = 0xb1902712facbe689);
    ghidra_func ! (fn hap_VariantMap_dtor (this : * mut crate :: generics :: DynamicArray < crate :: generics :: pair < hap :: HashedString , lib :: variants :: Variant > >) -> () = 0x65f0924175d89b6b);
    ghidra_func ! (fn hap_VariantMap_put (this : * mut crate :: generics :: DynamicArray < crate :: generics :: pair < hap :: HashedString , lib :: variants :: Variant > >, variable : * mut hap :: HashedString , new : * mut lib :: variants :: Variant) -> () = 0x7a09ab626ab4f59a);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ExtractSerializedString(&mut arc, buffer) -> arc.read_string_here(); (buffer must hold 1000 bytes)"] fn hap_detail_DocumentArchiveZ_ExtractSerializedString (archive : * mut lib :: Archive , pBuffer : * mut crate :: c_str) -> bool = 0x83ecf94c3ad551c3);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_GetActionElementAttribute(&mut arc, &mut attribute) -> arc.read_action_attribute(&mut attribute);"] fn hap_detail_DocumentArchiveZ_GetActionElementAttribute (archive : * mut lib :: Archive , pAttribute : * mut u32) -> bool = 0x2dd01aa66bb21bab);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadAreaElement(&mut arc, name, &mut area) -> arc.read_area_element(c\"name\", &mut area);"] fn hap_detail_DocumentArchiveZ_ReadAreaElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pArea : * mut hap :: Actions :: Mixins :: ActionAreaMixin) -> bool = 0xbc69a36656871600);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadBoolElement(&mut arc, name, &mut v) -> arc.read_bool_element(c\"name\", &mut v);"] fn hap_detail_DocumentArchiveZ_ReadBoolElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut bool) -> bool = 0x4f21d31d5cc6104d);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadConditionElement(&mut arc, name, &mut cond) -> arc.read_condition_element(c\"name\", &mut cond);"] fn hap_detail_DocumentArchiveZ_ReadConditionElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pCondition : * mut hap :: ConditionMixin) -> bool = 0x76946bbd0eb20251);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadFloatElement(&mut arc, name, &mut v) -> arc.read_float_element(c\"name\", &mut v);"] fn hap_detail_DocumentArchiveZ_ReadFloatElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut f32) -> bool = 0xd6b10990faf66290);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadHashedStringElement(&mut arc, name, &mut v) -> arc.read_hashed_string_element(c\"name\", &mut v);"] fn hap_detail_DocumentArchiveZ_ReadHashedStringElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut hap :: HashedString) -> bool = 0x2a217b297923cd51);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadIdElement(&mut arc, name, &mut v) -> arc.read_id_element(c\"name\", &mut v);"] fn hap_detail_DocumentArchiveZ_ReadIdElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut u32) -> bool = 0xb00740cd91d1401);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadIntElement(&mut arc, name, &mut v) -> arc.read_int_element(c\"name\", &mut v);"] fn hap_detail_DocumentArchiveZ_ReadIntElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pValue : * mut i32) -> bool = 0x70c1f2e429b247aa);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadLocationElement(&mut arc, name, &mut loc) -> arc.read_location_element(c\"name\", &mut loc);"] fn hap_detail_DocumentArchiveZ_ReadLocationElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pLocation : * mut hap :: LocationMixin) -> bool = 0x7aa79710af5e0efa);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadMultiConditionElement(&mut arc, name, &mut conds) -> arc.read_multi_condition_element(c\"name\", &mut conds);"] fn hap_detail_DocumentArchiveZ_ReadMultiConditionElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pConditions : * mut hap :: ConditionMixins :: MultiConditionMixin) -> bool = 0xd9675240556bf390);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadPuidElement(&mut arc, name, &mut puid) -> arc.read_puid_element(c\"name\", &mut puid);"] fn hap_detail_DocumentArchiveZ_ReadPuidElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pPuid : * mut hap :: Puid) -> bool = 0x88e1447e76456cad);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadScriptElement(&mut arc, name, &mut script) -> arc.read_script_element(c\"name\", &mut script);"] fn hap_detail_DocumentArchiveZ_ReadScriptElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pScript : * mut hap :: ScriptMixin) -> bool = 0x6b7a9fa7a7f01266);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadStateBody(&mut arc, &mut state) -> arc.read_state_body(&mut state);"] fn hap_detail_DocumentArchiveZ_ReadStateBody (archive : * mut lib :: Archive , pState : * mut hap :: State) -> bool = 0xc4f68b46a9bd056d);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadStateElement(&mut arc, name, &mut state) -> arc.read_state_element(c\"name\", &mut state);"] fn hap_detail_DocumentArchiveZ_ReadStateElement (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pState : * mut hap :: State) -> bool = 0x3b29eefcc8222dfb);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadTextIntoHashedString(&mut arc, &mut v) -> arc.read_text_into_hashed_string(&mut v);"] fn hap_detail_DocumentArchiveZ_ReadTextIntoHashedString (archive : * mut lib :: Archive , pValue : * mut hap :: HashedString) -> bool = 0x54714865d00ca4ce);
    ghidra_func ! (# [deprecated = "hap_detail_DocumentArchiveZ_ReadVector(&mut arc, &mut v) -> arc.read_vector(&mut v);"] fn hap_detail_DocumentArchiveZ_ReadVector (archive : * mut lib :: Archive , pValue : * mut Math :: cVec4) -> bool = 0xa716e8bada032c85);
    ghidra_func ! (# [deprecated = "hap_novel_Player_Create(&mut slot, data, size, &mut options) -> Player::create(&mut slot, data, size, &mut options);"] fn hap_novel_Player_Create (out : * mut * mut hap :: novel :: Player , data : * mut crate :: c_str , size : u64 , options : * mut hap :: novel :: PlayerOptions) -> bool = 0x7ec0fa6a8ba888cc);
    ghidra_func ! (# [deprecated = "hap_novel_Player_Tick(&mut slot) -> Player::tick(&mut slot);"] fn hap_novel_Player_Tick (player : * mut * mut hap :: novel :: Player) -> bool = 0xcef8349f8f5153e1);
    ghidra_func ! (fn hap_scene_state_SceneStateSystem_has (ssss : * mut hap :: scene_state :: SceneStateSystem , state_crc : hap :: crc) -> bool = 0xc90846d1d8af21a2);
    ghidra_func ! (fn hap_scene_state_SceneStateSystem_has_2 (sssssss : * mut hap :: scene_state :: SceneStateSystem , scene_state_name : * mut hap :: HashedString) -> bool = 0xe8995d32af026b51);
    ghidra_func ! (fn hap_scene_state_SceneStateSystem_rebuild (this : * mut hap :: scene_state :: SceneStateSystem , event : * mut hap :: scene_state :: DocumentModifiesEvent) -> () = 0x6d15d3629003936b);
    ghidra_func ! (fn hap_scene_state_SceneStateSystem_reset (ssss : * mut hap :: scene_state :: SceneStateSystem , scene_state_name : * mut hap :: SceneStateName) -> bool = 0xab34e5f313a3ef09);
    ghidra_func ! (fn hap_scene_state_SceneStateSystem_set (system : * mut hap :: scene_state :: SceneStateSystem , SCENE_STATE : * mut hap :: HashedString) -> bool = 0xc0bdaca797c2ac63);
    ghidra_func ! (fn hap_scene_state_SceneState_AddToActiveStates (this : * mut crate :: generics :: DynamicArray < hap :: SceneState >, new : * mut hap :: SceneState) -> () = 0x902b5e052023e694);
    ghidra_func ! (fn hap_scene_state_SceneState_GetSceneStateCombinedByCRC (array : * mut crate :: generics :: DynamicArray < hap :: SceneState >, crc : * mut hap :: crc) -> * mut hap :: SceneState = 0xa87debbac9f441d4);
    ghidra_func ! (fn hap_scene_state_SceneState_exists_check (hashed_scene_state : * mut hap :: HashedString , array : * mut crate :: generics :: DynamicArray < hap :: SceneState >) -> * mut hap :: SceneState = 0x54f599746ca8ea86);
    ghidra_func ! (# [deprecated = "hasReachedSubPhase(&mut phase, cstr_sub, true) -> phase.has_reached_subphase(c\"Sub\");"] fn hasReachedSubPhase (this : * mut sys :: GlobalPhase , subPhase : * mut crate :: c_str , inclusive : BOOL) -> BOOL = 0xdbf2828338b86849);
    ghidra_func ! (# [deprecated = "initializeFadeAnimation(fade_id, sort_layer, start_color, end_color, duration, name, param) -> FadeManager::start(fade_id, sort_layer, start_color, end_color, duration, c\"Name\", param);"] fn initializeFadeAnimation (fade_id : i32 , fadeFlag : i32 , startColor : i32 , endColor : i32 , duration : u32 , animationType : * mut crate :: c_str , additionalParam : u32) -> i32 = 0x1381f412f064a58c);
    ghidra_func ! (# [deprecated = "isCurrentSubPhase(&mut phase, cstr_sub) -> phase.is_current_subphase(c\"Sub\");"] fn isCurrentSubPhase (this : * mut sys :: GlobalPhase , subPhase : * mut crate :: c_str) -> BOOL = 0xb9c671a92f486c58);
    ghidra_func ! (# [deprecated = "isHackingBgObjId(obj_id) -> enemy.is_bg_object();"] fn isHackingBgObjId (obj_id : app :: Enums :: eObj) -> bool = 0x6d0d72c1a980edc0);
    ghidra_func ! (fn isItemRequiredByActiveQuest (itemId : cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0x20e993f4337b3a4d);
    ghidra_func ! (fn isQuestCompletable (quest_id : app :: QuestManager :: QuestID , quest_state : app :: QuestManager :: QuestStateValue) -> i32 = 0x98a33ec8df006f06);
    ghidra_func ! (# [deprecated = "isSubPhaseInRange(&mut phase, cstr_start, cstr_end) -> phase.subphase_in_range(c\"Start\", c\"End\");"] fn isSubPhaseInRange (this : * mut sys :: GlobalPhase , start : * mut crate :: c_str , end : * mut crate :: c_str) -> BOOL = 0x75af40bdfb7a43c9);
    ghidra_func ! (fn kh_get_iv (mrb : * mut hap :: mruby :: value_h :: mrb_state , h : * mut mruby :: mruby_h :: object_h :: iv_tbl , key : u32) -> u32 = 0xc1858bb31ac520e9);
    ghidra_func ! (fn lib_DynamicArray_lt_hap_ActionVariable_gt__Insert (this : * mut crate :: generics :: DynamicArray < hap :: Actions :: ActionVariable >, new : * mut hap :: Actions :: ActionVariable) -> bool = 0x1f693b44da1e73c9);
    ghidra_func ! (fn lib_DynamicArray_lt_hap_Action_ptr_hap_configure_Allocator_gt__ResetArray (array : * mut crate :: generics :: DynamicArray < * mut hap :: Action >) -> () = 0x90c583a83d87a459);
    ghidra_func ! (fn lib_DynamicArray_lt_hap_BezierCurveAction_MyNode_gt__dtor (this : * mut crate :: generics :: DynamicArray < hap :: MyNode >) -> () = 0xf58c9ff448a126d7);
    ghidra_func ! (# [deprecated = "lib_HashedString_AssignReference(&mut target, &mut source) -> target = HashedStr::from_handle(&source, token)?.into_handle(); // an owned HashedStr is copied with .clone() (gameext/runtime/hashed_str.rs)"] fn lib_HashedString_AssignReference (target : * mut hap :: HashedString , source : * mut hap :: HashedString) -> () = 0x40739f32fa062b1a);
    ghidra_func ! (# [deprecated = "lib_HashedString_GetActionStateStringByCrc(state) -> action_state_text(state);"] fn lib_HashedString_GetActionStateStringByCrc (crc : hap :: hap_action_state) -> * mut crate :: c_str = 0x11b7b25ecc4570d1);
    ghidra_func ! (fn lib_HashedString_InsertStringToHashMap (hash : * mut hap :: HashedString , pString : * mut crate :: c_str) -> () = 0xc3101aad82611a9a);
    ghidra_func ! (fn lib_HashedString_ReleaseHashedString (hashed_string : * mut hap :: HashedString) -> () = 0x663e3c598b8c5c4);
    ghidra_func ! (# [deprecated = "lib_message_slot_MessageSlot_Emit_Void(&mut slot) -> slot.signal();"] fn lib_message_slot_MessageSlot_Emit_Void (slot : * mut crate :: generics :: MessageSlot < () , () >) -> bool = 0x403ebe022584253c);
    ghidra_func ! (# [deprecated = "lib_message_slot_MessageSlot_Emit_VoidBool(&mut slot, value) -> slot.signal(value);"] fn lib_message_slot_MessageSlot_Emit_VoidBool (slot : * mut crate :: generics :: MessageSlot < () , (bool ,) >, value : bool) -> () = 0x4500ec5cd49927b1);
    ghidra_func ! (# [deprecated = "lib_message_slot_MessageSlot_Emit_VoidFloatInt(&mut slot, value, frame) -> slot.signal(value, frame);"] fn lib_message_slot_MessageSlot_Emit_VoidFloatInt (ms : * mut crate :: generics :: MessageSlot < () , (f32 , i32 ,) >, f : f32 , i : i32) -> () = 0x4a8b9d269ed7001b);
    ghidra_func ! (# [deprecated = "lib_message_slot_MessageSlot_Emit_VoidRef(&mut slot, rri) -> slot.signal(rri);"] fn lib_message_slot_MessageSlot_Emit_VoidRef (slot : * mut crate :: generics :: MessageSlot < () , (* mut hap :: cRoomReadInfo ,) >, cRoomReadInfo : * mut hap :: cRoomReadInfo) -> () = 0x5e292bbb939c574b);
    ghidra_func ! (# [deprecated = "lib_message_slot_SlotRegistryList_DisconnectOwner(list, &mut owner) -> drop(listener); // SlotListener"] fn lib_message_slot_SlotRegistryList_DisconnectOwner (list : * mut lib :: message_slot :: SlotRegistryList , ownerId : * mut * mut ()) -> () = 0xad7db3a392fcd21a);
    ghidra_func ! (fn lib_message_slot_SlotRegistryList_Get () -> * mut lib :: message_slot :: SlotRegistryList = 0xe6cfb82b28733b51);
    ghidra_func ! (# [deprecated = "lib_message_slot_Slot_AddListener_Void(&mut slot, &mut function, &mut owner, priority) -> slot.listen(&scene, priority, callback);"] fn lib_message_slot_Slot_AddListener_Void (slot : * mut lib :: message_slot :: Slot , function : * mut lib :: tr :: Function , ownerId : * mut * mut () , priority : i32) -> bool = 0x4eedb851c9283e1e);
    ghidra_func ! (# [deprecated = "lib_message_slot_Slot_AddListener_VoidBool(&mut slot, &mut function, &mut owner, priority) -> slot.listen(&scene, priority, callback);"] fn lib_message_slot_Slot_AddListener_VoidBool (slot : * mut lib :: message_slot :: Slot , function : * mut lib :: tr :: Function , ownerId : * mut * mut () , priority : i32) -> bool = 0x6d10bf7d8ce7978f);
    ghidra_func ! (# [deprecated = "lib_message_slot_Slot_AddListener_VoidFloatInt(&mut slot, &mut function, &mut owner, priority) -> slot.listen(&scene, priority, callback);"] fn lib_message_slot_Slot_AddListener_VoidFloatInt (slot : * mut lib :: message_slot :: Slot , function : * mut lib :: tr :: Function , ownerId : * mut * mut () , priority : i32) -> bool = 0xdf015aa82631b46b);
    ghidra_func ! (# [deprecated = "lib_message_slot_Slot_AddListener_VoidRoomReadInfo(&mut slot, &mut function, &mut owner, priority) -> slot.listen(&scene, priority, callback);"] fn lib_message_slot_Slot_AddListener_VoidRoomReadInfo (slot : * mut lib :: message_slot :: Slot , function : * mut lib :: tr :: Function , ownerId : * mut * mut () , priority : i32) -> bool = 0xcfc505a17f8c7410);
    ghidra_func ! (# [deprecated = "lib_tr_SerializeClassMixin_lt_app_area_Area_gt__SerializePtr(archive, &mut slot) -> Area::serialize(&mut slot, archive);"] fn lib_tr_SerializeClassMixin_lt_app_area_Area_gt__SerializePtr (archive : * mut lib :: Archive , area : * mut * mut app :: area :: Area) -> bool = 0x90c92ed77a738d24);
    ghidra_func ! (fn lib_tr_VariantCore_find_variant_by_crc (crc : u32) -> * mut lib :: variants :: VariantCore = 0x7388d99d0a09034a);
    ghidra_func ! (# [deprecated = "lib_tr_Variant_GetIntPtr(&mut variant) -> variant.int_mut();"] fn lib_tr_Variant_GetIntPtr (variant : * mut lib :: variants :: Variant) -> * mut i32 = 0x28714e7753caa017);
    ghidra_func ! (# [deprecated = "load_or_get_texture_resources(&mut out, wta, wtp) -> cTextureResource::load_or_get(wta, wtp); // (gameext/hw/graphics/texture.rs)"] fn load_or_get_texture_resources (out : * mut * mut Hw :: Texture :: cTextureResource , wta : * mut Hw :: Texture :: WTBHeader , wtp : * mut Hw :: Texture :: WTBHeader) -> BOOL = 0xf51f331ac49833ae);
    ghidra_func ! (# [deprecated = "load_subfile(&mut archive, name, index) -> unsafe { archive.load_subfile::<T>(\"name\", index) };"] fn load_subfile (ext_info : * mut Hw :: cFmerge , file_extension : * mut crate :: c_str , index : u32) -> * mut hap :: SubFileInfo = 0x8e2360a84ba1022);
    ghidra_func ! (fn memfree (addr : * mut () , amount : u64) -> () = 0x84dd196cc30a0b66);
    ghidra_func ! (fn model_manager_load_wmb (pWmb : * mut () , bSkipLookup : u32) -> * mut cModel :: cModelWork :: cModelData = 0x5e0576bfda844553);
    ghidra_func ! (# [deprecated = "mrb_ary_ref(&mut out, state, &mut ary, index) -> out = ary_ref(state, &ary, index);"] fn mrb_ary_ref (ret : * mut mruby :: boxing_no_h :: mrb_value , mrb : * mut hap :: mruby :: value_h :: mrb_state , ary : * mut mruby :: boxing_no_h :: mrb_value , n : i32) -> * mut mruby :: boxing_no_h :: mrb_value = 0x8c474874c8f46c62);
    ghidra_func ! (fn mrb_class_get (mrb : * mut hap :: mruby :: value_h :: mrb_state , name : * mut crate :: c_str) -> * mut mruby :: mruby_h :: object_h :: RClass = 0x75a14b7a717f9264);
    ghidra_func ! (fn mrb_class_name (mrb : * mut hap :: mruby :: value_h :: mrb_state , c : * mut mruby :: mruby_h :: object_h :: RClass) -> * mut crate :: c_str = 0x308e0bdbd5670ba6);
    ghidra_func ! (# [deprecated = "mrb_const_get(&mut out, state, &mut module, sym) -> out = const_get(state, &module, sym);"] fn mrb_const_get (ret : * mut mruby :: boxing_no_h :: mrb_value , mrb : * mut hap :: mruby :: value_h :: mrb_state , module : * mut mruby :: boxing_no_h :: mrb_value , sym : u32) -> * mut mruby :: boxing_no_h :: mrb_value = 0xd6c566eead868c17);
    ghidra_func ! (fn mrb_data_object_alloc (mrb : * mut hap :: mruby :: value_h :: mrb_state , klass : * mut mruby :: mruby_h :: object_h :: RClass , datap : * mut () , _type : * mut mruby :: mrb_data_type) -> * mut mruby :: RData = 0x26a7137a2a41c810);
    ghidra_func ! (fn mrb_define_class_method (mrb : * mut hap :: mruby :: value_h :: mrb_state , c : * mut mruby :: mruby_h :: object_h :: RClass , name : * mut crate :: c_str , func : func_ptr :: mrb_func_t) -> () = 0x9e56885f787b4a4b);
    ghidra_func ! (# [deprecated = "mrb_define_method(state, class, name.as_ptr(), func) -> define_method(state, class, name, func);"] fn mrb_define_method (mrb : * mut hap :: mruby :: value_h :: mrb_state , c : * mut mruby :: mruby_h :: object_h :: RClass , name : * mut crate :: c_str , func : func_ptr :: mrb_func_t) -> () = 0x88685b4a159784d7);
    ghidra_func ! (fn mrb_funcall_with_block (__return_storage_ptr__ : * mut mruby :: boxing_no_h :: mrb_value , mrb : * mut hap :: mruby :: value_h :: mrb_state , self_ : * mut mruby :: boxing_no_h :: mrb_value , mid : u32 , argc : i32 , argv : * mut mruby :: boxing_no_h :: mrb_value , blk : * mut mruby :: boxing_no_h :: mrb_value) -> * mut mruby :: boxing_no_h :: mrb_value = 0xb5af5d48be9931d4);
    ghidra_func ! (# [deprecated = "mrb_get_args(mrb, format) -> get_args()(mrb, format, ...); (the binding has no variadic tail)"] fn mrb_get_args (mrb : * mut hap :: mruby :: value_h :: mrb_state , format : * mut crate :: c_str) -> i32 = 0x80a5577bf830a10d);
    ghidra_func ! (fn mrb_intern_cstr (mrb_state : * mut hap :: mruby :: value_h :: mrb_state , name : * mut crate :: c_str) -> u32 = 0xa18c37955ed1d36c);
    ghidra_func ! (fn mrb_malloc_simple (mrb : * mut hap :: mruby :: value_h :: mrb_state , len : u64) -> * mut () = 0xe791c3ff12ff5daf);
    ghidra_func ! (fn mrb_obj_classname (mrb : * mut hap :: mruby :: value_h :: mrb_state , obj : * mut mruby :: boxing_no_h :: mrb_value) -> * mut crate :: c_str = 0x3c17431a78682923);
    ghidra_func ! (# [deprecated = "mrb_singleton_class(&mut out, state, &mut value) -> out = singleton_class(state, &value);"] fn mrb_singleton_class (ret : * mut mruby :: boxing_no_h :: mrb_value , mrb : * mut hap :: mruby :: value_h :: mrb_state , v : * mut mruby :: boxing_no_h :: mrb_value) -> * mut mruby :: boxing_no_h :: mrb_value = 0x814e0032842458ce);
    ghidra_func ! (# [deprecated = "mrb_str_new(&mut out, state, bytes.as_ptr(), bytes.len()) -> out = new_string(state, bytes);"] fn mrb_str_new (__return_storage_ptr__ : * mut mruby :: boxing_no_h :: mrb_value , mrb : * mut hap :: mruby :: value_h :: mrb_state , p : * mut crate :: c_str , len : u64) -> * mut mruby :: boxing_no_h :: mrb_value = 0x6d02ca3a02ece62a);
    ghidra_func ! (fn mrb_str_new_cstr (__return_storage_ptr__ : * mut mruby :: boxing_no_h :: mrb_value , mrb : * mut hap :: mruby :: value_h :: mrb_state , p : * mut crate :: c_str) -> * mut mruby :: boxing_no_h :: mrb_value = 0x83e66e3069820761);
    ghidra_func ! (fn mrb_top_self (__return_storage_ptr__ : * mut mruby :: boxing_no_h :: mrb_value , mrb : * mut hap :: mruby :: value_h :: mrb_state) -> * mut mruby :: boxing_no_h :: mrb_value = 0xc971ed44847f3881);
    ghidra_func ! (# [deprecated = "notifyItemAcquired(item, not_added) -> show_item_notice(ui, item, not_added.get()); // (gameext/ui/item_notice.rs)"] fn notifyItemAcquired (item : cModel :: Behavior :: BAB :: EItemId , not_added : BOOL) -> () = 0x9463780965fb8f5a);
    ghidra_func ! (# [deprecated = "phase_jump_starting(&mut scene_mgr, pg, label) -> phase_jump(&subphase);"] fn phase_jump_starting (isSceneMainStarted : * mut cModel :: Behavior :: SceneManager , globalPhaseIdentifier : i32 , phaseLabel : * mut crate :: c_str) -> BOOL = 0x55392edfaf8c7766);
    ghidra_func ! (# [deprecated = "phase_jump_with_loadscreen(&mut scene_mgr, pg, label, &mut settings) -> phase_jump_with_settings(&subphase, &mut settings);"] fn phase_jump_with_loadscreen (scene_manger : * mut cModel :: Behavior :: SceneManager , phaseIdentifier : i32 , phaseLabel : * mut crate :: c_str , settings : * mut cModel :: PhaseJumpSettings) -> BOOL = 0x7c4cddb94bff703d);
    ghidra_func ! (# [deprecated = "phasejump_confident(pg, label) -> phase_jump_with_mode(&subphase, PhaseJumpMode::InPlace);"] fn phasejump_confident (phase_group : i32 , subphase : * mut crate :: c_str) -> () = 0xd09344fd1db381f7);
    ghidra_func ! (fn powf (_X : f32 , _Y : f32) -> f32 = 0x2f3c471f125045ae);
    ghidra_func ! (fn raycast_geometry (hit_result : * mut Fw :: RaycastHit , from : * mut Math :: cVec4 , to : * mut Math :: cVec4 , layer_mask : i32) -> BOOL = 0x573527aebc9159c1);
    ghidra_func ! (fn read_controller_state () -> () = 0x7b2bf5e8f21a8ec9);
    ghidra_func ! (fn remote_control_machines (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , entity_handle : * mut cModel :: Entity :: EntityHandle , play_control_effect : i32 , updateSaveData : i32) -> () = 0x3c9b0bfd182b00eb);
    ghidra_func ! (fn setSceneEntity (pString : * mut crate :: c_str , entity : * mut cModel :: Behavior :: Entity) -> bool = 0xfe571a500a40c6b2);
    ghidra_func ! (fn spawn_main_character (phase_group : i32) -> () = 0x17abe750fb7c8f38);
    ghidra_func ! (fn spawn_menu_message_dialog (text : * mut crate :: c_wstr , param_2 : i32) -> i32 = 0x4fe5485e6f69471a);
    ghidra_func ! (fn strcat_s (_Dst : * mut crate :: c_str , _SizeInBytes : u64 , _Src : * mut crate :: c_str) -> i32 = 0x10f293367229f66b);
    ghidra_func ! (fn strcpy_s (_Dst : * mut crate :: c_str , _SizeInBytes : u64 , _Src : * mut crate :: c_str) -> i32 = 0x4fdcc3c4b6133647);
    ghidra_func ! (fn theSystem_handlePendingHaps (system : * mut hap :: System) -> () = 0x9fe1c82b6d6a5ed3);
    ghidra_func ! (fn theSystem_invalidate_caches (system : * mut hap :: System) -> () = 0x7179d092c463964b);
    #[doc = r" The slot and binding ID of every binding above; `nierbindings::hooks::resolve_bindings`"]
    #[doc = r" writes the address the host knows for each ID into its slot."]
    #[allow(deprecated)]
    static BINDING_SLOTS: &[(&AtomicUsize, u64)] = &[
        (&Achievement_IsSecretTrophy.0, 0x9c2408370cd51064),
        (&Achievement_has.0, 0x7e85f60fcd322d3f),
        (&Achievement_increment.0, 0x6da9908fd3de585f),
        (&Achievement_set.0, 0x73599a211d3841df),
        (&ActEventManager_PushEvent.0, 0xcabd8f330e952979),
        (&AllocParticleEmitterMaybe.0, 0xf91291c81a485adc),
        (&Allocate.0, 0x7d3532ce4ad38703),
        (&AnimalRespawnManager_ClearLists.0, 0xcf9f820e4a41b1f9),
        (&AnimalRespawnManager_CountBySource.0, 0x76b8129370b65983),
        (&AnimationManagerNodes_GetSlotDuration.0, 0x582c07458672c895),
        (
            &AnimationManagerNodes_GetSlotSequenceNode.0,
            0x7fa3029cfd341aef,
        ),
        (&AnimationManagerNodes_GetSlotTime.0, 0xa4ad66c79acde175),
        (&AnimationManagerNodes_ReleaseSlotSeqs.0, 0x293b40aee0ad6680),
        (&AnimationManagerNodes_SetSpeed.0, 0x546676813717eef3),
        (&AnimationManagerNodes_StopSlot.0, 0x4f90a96408e617e5),
        (&AnimationManager_AttachSeqToSlot.0, 0xe3250103a4011974),
        (
            &AnimationManager_FindMotForAnimationMaybe.0,
            0xe57dc9b5c2084665,
        ),
        (&AnimationManager_FindSeqFile.0, 0x538f699050e1c0f0),
        (&AnimationManager_IsSourceBound.0, 0xa21595d203f3b84c),
        (&AnimationManager_JumpSlotTo.0, 0xf7582f824896fbd3),
        (&AnimationManager_LoadSeqFile.0, 0x8b749e9758871f64),
        (&AnimationManager_PlayAnimation.0, 0xf71d7bd13d85a52b),
        (&AnimationManager_PlayMot.0, 0xd7fa08044d2277b),
        (&AnimationManager_SweepSlotTo.0, 0x34103036234b85fe),
        (&Animation_Motion_Node_Destroy.0, 0xbf97babfe88ec32),
        (&ApplyNodeShootingParamsToGun.0, 0x60b77f01b6fb46df),
        (&ApplyRequestedDisplayMode.0, 0x8b8551217f1ee0cf),
        (&AssignMetaParamHandle.0, 0x10f37e82862ee516),
        (&AutoLockonList_ResetBonusTimer.0, 0x3bd6ba7d7b64e52),
        (
            &AutoLockonStruct_FindNearestEntityInLocalSpace.0,
            0x25f448f930c573ed,
        ),
        (
            &AutoLockonStruct_FindNearestEntityWithinRange.0,
            0x3fcb8b5efe319953,
        ),
        (
            &AutoLockonStruct_IsLockonDisableExpired.0,
            0xc4790eeae64f3199,
        ),
        (
            &AutoLockonStruct_NoticeEnemiesInRadius.0,
            0xd8610ce62deee185,
        ),
        (
            &AutoLockonStruct_RequestDisableInputPopup.0,
            0xcafd3b918175887e,
        ),
        (&BaBreakable_vGetHealth.0, 0x1b06765ace03f852),
        (&BaBreakable_vGetHpRatio.0, 0xd7cccf56faab8d62),
        (&BaBreakable_vGetMaxHealth.0, 0xbc4930ccd898842),
        (&BaBreakable_vIsAlive.0, 0x8b7ef6754bb62215),
        (&Baa000_FindSafeFleeDirectionRaycast.0, 0xca8b48472df26161),
        (&Baa000_InitCorpseState.0, 0xf5efec1671fbffab),
        (&Baa000_IsThreatInViewRange.0, 0xd3f3a6e2d7bdbc8a),
        (&Baa000_StartFleeFromPosition.0, 0x23767e8490aa16d0),
        (&Baa000_TurnTowardPoint.0, 0xada85ee50a33257a),
        (&Baa000_setEscapePos.0, 0x30450473e6d5c49d),
        (&Baa000_setProwl.0, 0x1323a6f9787bb11a),
        (&Baa010_ClearRideInteractionTarget.0, 0xcee3c97836a0f043),
        (&Baa010_SetMoveTargetAndIdleTimer.0, 0x2e9116fed0ff95c0),
        (&BehaviorAnim_ctor.0, 0x2b6449ded36ec386),
        (&BehaviorAppBase_ClearPathRequest.0, 0x1df8c74c09f7dcef),
        (&BehaviorAppBase_ClearRouteRequest.0, 0xb068f260139e8072),
        (&BehaviorAppBase_InitHealth.0, 0xc5a05f3119bd0bde),
        (&BehaviorAppBase_SetHealth.0, 0xfeaf866843932ee5),
        (&BehaviorAppBase_SetMaxHealth.0, 0xddd0788d8f858a75),
        (
            &BehaviorAppBase_TickAnimWithRootMotion.0,
            0x1c38b3bd35b37bf1,
        ),
        (&BehaviorAppBase_ctor.0, 0xb3a62007b4ecb8eb),
        (&BehaviorAppBase_setLevel.0, 0x37526398dbbddb03),
        (&BehaviorAppBase_vHeal.0, 0x1929b3e0b80dd2bc),
        (&BehaviorAppBase_vHurt.0, 0xf2570cad5f7e9293),
        (&BehaviorAppBase_vSetSpeed.0, 0xb14b672b35c30c57),
        (&BehaviorAutoDoor_SetHeldOpen.0, 0x9d00cccc3f411c61),
        (&BehaviorAutoDoor_SetLocked.0, 0x82c961a3398019b1),
        (
            &BehaviorAutoDoor_vSetKeylockMeshVisible.0,
            0xb2cf27976f6d21b3,
        ),
        (&BehaviorBh_CountBreakableMeshStages.0, 0xaf88ef3454df856c),
        (&BehaviorBh_EmitBreakParticleAtOffset.0, 0xeacbeac90fd55ea0),
        (
            &BehaviorBh_SetBreakStageMeshAndEffects.0,
            0x12e7250ca22b2b02,
        ),
        (&BehaviorBullet_SetHomingPosition.0, 0xe1f9403c059da4c2),
        (&BehaviorBullet_SetHomingTarget.0, 0x1847e2d4df0328f5),
        (
            &BehaviorBullet_SetHomingTargetViaPosition.0,
            0xc536c5d0b2262db8,
        ),
        (&BehaviorDoor_Close.0, 0x4e92ccb270d43b3),
        (&BehaviorDoor_IsPlayedCharOutsideArea.0, 0xd3b923fd1b8a7239),
        (&BehaviorDoor_Open.0, 0xdffa240e0792c6dd),
        (&BehaviorDoor_SetClosed.0, 0x68464bb9929ce2ee),
        (&BehaviorDoor_SetOpened.0, 0xd86b498c85d0f0b7),
        (&BehaviorDoor_isOpen.0, 0x15c7026f430e89b6),
        (&BehaviorDrop_vActivateDrop.0, 0x7ea083e2e0e805e),
        (&BehaviorExtensionInfo_GetByTypeId.0, 0x5c1b80587049d9f),
        (&BehaviorExtension_Attach.0, 0x729ac688755c3285),
        (&BehaviorFishingArea_GetCastDirection.0, 0x3e9c93a5ce5ee220),
        (&BehaviorFlightUnit_ResetPitchBank.0, 0xe4b0d6698af65554),
        (&BehaviorFlightUnit_ResetRollBank.0, 0x9cc1df64b0c792f9),
        (&BehaviorFlightUnit_SetPodShow.0, 0xf7d610acaf2ceaa8),
        (&BehaviorFlightUnit_SetRider.0, 0xbc8ac32eb421f5b4),
        (
            &BehaviorFlightUnit_changeBodyColorBlackToWhite.0,
            0x306f7f45c0218c55,
        ),
        (&BehaviorFlightUnit_offMissilePod.0, 0x88147433e7f14ddc),
        (&BehaviorFlightUnit_setBodyColorBlack.0, 0xb56fccd948ecc7ac),
        (&BehaviorFlightUnit_setBodyColorWhite.0, 0x47c2bed500e066c6),
        (&BehaviorFunnel_CanFire.0, 0xbfc614d0e410c4a6),
        (&BehaviorFunnel_ClearStopAtPos.0, 0x9b4f74e635dba077),
        (&BehaviorFunnel_ConsumeShot.0, 0xa4e5720e5aec3f91),
        (
            &BehaviorFunnel_GetBulletLaunchPosition.0,
            0xfe6ebc68f4606cd1,
        ),
        (
            &BehaviorFunnel_GetProgramChargeStepProgress.0,
            0x4e149e9022b49a3d,
        ),
        (&BehaviorFunnel_GetShotBulletCount.0, 0x67f0741d52e0aba1),
        (&BehaviorFunnel_ResetChargeLv1.0, 0xd4f56df1ee24fa11),
        (&BehaviorFunnel_ResetChargeLv2.0, 0x6175c5262b358e51),
        (&BehaviorFunnel_ResetFishingState.0, 0x9fd0953f576a0e39),
        (&BehaviorFunnel_ResetProgram.0, 0x34d1ae95da35e074),
        (&BehaviorFunnel_ResetProgramCharge.0, 0x4082377e6b33bd3f),
        (&BehaviorFunnel_ScheduleProgramEnd.0, 0xb19b22b03714cb58),
        (&BehaviorFunnel_SetLookAtPoint.0, 0xd59711e1b3f334f5),
        (&BehaviorFunnel_StartProgram.0, 0x4a2adf80d662fcd7),
        (&BehaviorFunnel_StopAtPos.0, 0xac5aefcdc7b8871f),
        (&BehaviorHacking_endLock.0, 0x5a78b74bdb387ccd),
        (&BehaviorHacking_startLock.0, 0xcbfbd0093ce88da8),
        (&BehaviorInstance_SetupInstance.0, 0x575d2a85e8d4b495),
        (&BehaviorItem_Ctor.0, 0x94b97f0230c7d042),
        (
            &BehaviorLibraryAccessPoint_vCanInteract.0,
            0x7fda77b77bf2828e,
        ),
        (&BehaviorPodLaser_SetDamageParam.0, 0x4f3feafc001f98e),
        (&BehaviorPodLaser_SetOriginEntityBone.0, 0x9c1c3e79c9996294),
        (&BehaviorPodLaser_SetTargetEntityBone.0, 0xd94d44acb3234a21),
        (&BehaviorPodLaser_SetTargetWorldPos.0, 0x65cd9be0f033de61),
        (&BehaviorSetItem_EnterPickedUpState.0, 0xb628686bb52a69dd),
        (&BehaviorSetItem_OnPickup.0, 0x848a1e398da6b6c5),
        (&BehaviorSetItem_ctor.0, 0xfefb3d4d28a14bdd),
        (&BehaviorSetItem_pick.0, 0x46fa5f678e756311),
        (
            &BehaviorTransporterBa_vClearActivateRequest.0,
            0x783409426724c10f,
        ),
        (
            &BehaviorTransporterBa_vRequestActivate.0,
            0xc55404e89c888d77,
        ),
        (&BehaviorWeapoin_FromHandle.0, 0x3eca91c7d4386cde),
        (&BehaviorWeapon_AttachToParent.0, 0x69f66446c832fa0c),
        (&BehaviorWeapon_EmitDisappearEffect.0, 0x14e32c010643c823),
        (&BehaviorWeapon_EndFlyToPoint.0, 0x3103ece8e05beb71),
        (&BehaviorWeapon_EndLaunch.0, 0x570d7d263e96b05a),
        (&BehaviorWeapon_EndThrow.0, 0x73abcf462dc6bef6),
        (&BehaviorWeapon_PlayMotion.0, 0xa6e7370254dd96b1),
        (&BehaviorWeapon_ReleaseThrow.0, 0x71ddb5737e0c2fc),
        (&BehaviorWeapon_SetOwner.0, 0x9531074ad8b683c8),
        (&BehaviorWeapon_SetRootMotionXzScale.0, 0xbbd17d26043414b1),
        (&BehaviorWeapon_Sheathe.0, 0xca7b70473801e9c1),
        (&BehaviorWeapon_StartFlyToPoint.0, 0xfb8fa50fe36dc11d),
        (&BehaviorWeapon_StartLaunch.0, 0x5faea6d0f81c5520),
        (&BehaviorWeapon_StartThrow.0, 0x8fc628cb41306b80),
        (&Behavior_InitModelWork.0, 0x27df9d07bd52cef4),
        (&Behavior_LoadCollision.0, 0x3b32b4c802c06f56),
        (&Behavior_RegisterAliasByCRC.0, 0xc9e3494f83c7e714),
        (&Behavior_SetLayoutUserSlotBit.0, 0xdefa33f2ca28e75b),
        (&Behavior_StateEquals.0, 0xc516e5bcd94e337f),
        (&Behavior_ctor.0, 0x5b2ecce355e7298d),
        (&Behavior_isSuspend.0, 0xc40d76df158e985b),
        (&Behavior_offCollision.0, 0xc584f5f9f57d8817),
        (&Behavior_onCollision.0, 0x60234a2f265a45db),
        (&Behavior_signal.0, 0xed4cec8af2537eed),
        (&BlitTextureToRenderTarget.0, 0x4488c21f58521578),
        (&BodyManager_CanRecordOwnBody.0, 0x5db15234cedace6),
        (&BodyManager_ClearActiveBody.0, 0x8e8a7acbaa3ee705),
        (&BodyManager_ClearSavedOwnBody.0, 0xfd25a1e41fa77406),
        (&BodyManager_GetOwnBodyPosition.0, 0xd3cece7d480a3aa3),
        (&BodyManager_IsBodyRecordingBlocked.0, 0xb9bd7b12a5cc1ea6),
        (&BodyManager_SetActiveBody.0, 0xdaae911b69b90383),
        (&BoneLookAtController_ClearLookAt.0, 0xd5737fe7a398f53d),
        (&BoneLookAtController_SetLookLimits.0, 0x5cb25dcdf1f40315),
        (
            &BoneLookAtController_SetLookLimitsAsymmetric.0,
            0x9b68b670af843b90,
        ),
        (&BuildSaveStateSnapshot.0, 0x5bdf037aa5271bef),
        (&BuildTutorialTextAt.0, 0x86940d5f3780cc92),
        (&ButtonHelpBar_SetHelpId.0, 0x2c7cf2fcdcb44f82),
        (&CCameraGame_SetTargetHandle.0, 0xb7ce6041901266a6),
        (&CModelDataList_FreeNode.0, 0xd09c2dca010f9592),
        (&CameraRequest_SetDistance.0, 0x6b12ea16bf297c88),
        (&CameraRequest_SetFovy.0, 0x4291326359c56f78),
        (&CameraRequest_SetOffset.0, 0xbf068f539c071868),
        (&CameraRequest_SetPosition.0, 0xe2d94367c45c9fc8),
        (&CameraRequest_SetRotationX.0, 0x722830363aa62aa8),
        (&CameraRequest_SetRotationY.0, 0x1985875a20ba0918),
        (&CameraRequest_SetRotationZ.0, 0x95fae44a62fbb208),
        (&CameraRequest_SetTarget.0, 0x1270413aa53d5af8),
        (&CameraRequest_SetTargetOverwrite.0, 0x97f9d008c31c0445),
        (&CameraRequest_SetUpVector.0, 0x90e489e9479f5625),
        (&CanUseRecoveryItem.0, 0x3e11fbd94fb6a554),
        (
            &CharacterController_GetGamepadCameraBasis.0,
            0xea97b40e7f039794,
        ),
        (
            &CharacterController_GetSelf_DestructHeldTime.0,
            0xa16cf31b10af5be1,
        ),
        (&CharacterController_GetTurnInput.0, 0x8ca7938248201a8e),
        (&CharacterController_IsCameraResetHeld.0, 0x8e94a9a85c00bc20),
        (
            &CharacterController_IsCameraResetPressed.0,
            0x8a8c5095053ce601,
        ),
        (
            &CharacterController_IsHeavyAttackBuffered.0,
            0x73a8093b0681635b,
        ),
        (
            &CharacterController_IsInteractBuffered.0,
            0x52272d3725d0a22b,
        ),
        (&CharacterController_IsInteractHeld.0, 0xc51fe965a703b9ea),
        (&CharacterController_IsJumpBuffered.0, 0x6fa5446ea2421847),
        (
            &CharacterController_IsLightAttackBuffered.0,
            0xfb20c6ff29dcdac4,
        ),
        (&CharacterController_IsLockOnHeld.0, 0x282515e6ce13236d),
        (
            &CharacterController_IsLockOnSwitchLeftPressed.0,
            0x57f0b79f3fb86e90,
        ),
        (
            &CharacterController_IsLockOnSwitchPressed.0,
            0x9a8d3ea246144dc7,
        ),
        (
            &CharacterController_IsLockOnSwitchRightPressed.0,
            0x661b43de36b1cad0,
        ),
        (
            &CharacterController_IsPodProgramBuffered.0,
            0x82d8b1d2e38aa410,
        ),
        (&CharacterController_IsPodProgramHeld.0, 0x500ffab2922977dd),
        (
            &CharacterController_IsSelf_DestructHeld.0,
            0xe7e1f2d3bf807326,
        ),
        (&CharacterController_IsShooting.0, 0x6c9e44be9e7203e0),
        (
            &CharacterController_SetControlledPlayer.0,
            0xdb71f1dbdba5a385,
        ),
        (
            &CharacterController_SetPressBufferFrames.0,
            0x3ec4ccb592d5d57c,
        ),
        (&CharacterController_ctor.0, 0xdc644bb937f3dfc3),
        (
            &ClusterAlbedoData_InitialiseAlbedoBufferFromTexture.0,
            0x16624cc5e84e87ed,
        ),
        (&CoCreateGuidWrapper.0, 0x371bdd8dc3417884),
        (&ComputeGridXZ.0, 0xea042e63849d3bab),
        (&ConvertLocalizationToWchar.0, 0x1aaf51406364a173),
        (&CreateComputeShaderFromBlob.0, 0xd1ba153d12ac4dbc),
        (&CreateConstantBufferWithData.0, 0xdd7b3c2f298b5527),
        (&CreateFixedSizeDepthSurface.0, 0x72b11b233498b912),
        (&CreatePixelShaderFromBytecode.0, 0x4d4d84d6cdbbd759),
        (&CreateSceneStateNameFromString.0, 0x53a3ab5ab7317649),
        (&CreateSoundEventAtPosition.0, 0x7e3854121f639c26),
        (&CreateTextureResourceFromDesc.0, 0xe37e2c6e72add7f3),
        (&CreateUILayerByID.0, 0xcce2bcc42680120c),
        (&CurveMixin_IsCurveClosed.0, 0x9cef7ea88df3d848),
        (&CurveMixin_IsCurveRoundTrip.0, 0x70e57e82f069ab5d),
        (&DeathManager_Start.0, 0x88bc6c7497856b75),
        (&DestroyRenderTargetContainer.0, 0x75a7a5caf3f4d06f),
        (&DeteleLayouts.0, 0xb5b9127a7b88d474),
        (&DialogUI_GetDialogResult.0, 0xd281c3d8f7c4369a),
        (&DialogUI_WorkWhite_Hide.0, 0x18e7a9d13324aa7e),
        (&DidMouseMoveWithoutClick.0, 0x514ce0f8516083c1),
        (&DisableMapGrid.0, 0x200a2e63129993d6),
        (&DrawTexturedQuadWithViewport.0, 0x238b9ad927a115f4),
        (&DropDataManager_GetActiveDropCount.0, 0xd3162a696c74b853),
        (
            &DropDataManager_HasActiveDropWithinRadius.0,
            0xc9b8ac3363a54e7a,
        ),
        (&DropDataManager_ResetPickupCount.0, 0xc779e34b41c690e1),
        (&DxgiFormatBytesPerPixel.0, 0x6228a370638177e1),
        (&DynamicVec3Array_Parse.0, 0x752126d79a60ab7),
        (&EffectArea_ClearAreaFlags.0, 0x39833ee70369b849),
        (&EffectArea_SetAreaActive.0, 0x9d740626612a04fe),
        (&EffectContainerId_GetObjIdAsString.0, 0x80cb04106ee890ba),
        (&EffectHandle_SetParticleSocket.0, 0x18731cf94da946f9),
        (&EffectResourceEntry_Allocate.0, 0x8ff22841dde03b26),
        (&EffectResourceEntry_InsertIntoBTree.0, 0xc1da5466249c7f12),
        (&EffectResourceId_EffFileExists.0, 0x343fb5a8d097a99),
        (&EffectResourceId_Find.0, 0x6a5a76ce3272068f),
        (&EffectResourceId_RegisterSimple.0, 0x3364ec8341918f19),
        (&Effect_ControllerBase_Destroy.0, 0x3292424a2030c16c),
        (
            &Effect_ControllerBase_add_to_effect_chain.0,
            0xa5b4eb7a961a584c,
        ),
        (&Effect_ControllerNormalImpl_disable.0, 0x94a8c6787180b381),
        (&Effect_NodeFree.0, 0x288c286fcfa6d88b),
        (&Effect_NodeTreeInsert.0, 0xf0b0f8e88762a0ed),
        (
            &EmBaseManagerImplement_vHasControlledEnemy.0,
            0x37f3aa88a0b8fe31,
        ),
        (&EmBaseManagerImplement_vIsHijacked.0, 0xb42396082eb7b0ba),
        (&EmBase_ApplyCombustEffect.0, 0x2b153e73fd891dfe),
        (&EmBase_ApplyStunEffect.0, 0x637f1030db024151),
        (&EmBase_CalculateDamage.0, 0x85c6f76d08a489f0),
        (&EmBase_CanBeStunned.0, 0x6fc495fb349dc88b),
        (&EmBase_CanBeTaunted.0, 0x5b36458c1695cc05),
        (&EmBase_ClearHateTarget.0, 0xa9d19b34a4d7fb3e),
        (&EmBase_EndVoltEffect.0, 0xda90048554738432),
        (&EmBase_GetCharacterController.0, 0xafd2c35ccdf7dc29),
        (&EmBase_IsVoltEffectActive.0, 0xae4c9e8887aea0e0),
        (&EmBase_KillAfterHackOver.0, 0x4e89c814a5c0027d),
        (&EmBase_OnAccBoostHijacked.0, 0x24b74e32d0d7d13e),
        (&EmBase_OnHijacked.0, 0xe0eb45a53b9b7bb2),
        (
            &EmBase_ResetRecoveryCollisionPositions.0,
            0xb414eee0048f6271,
        ),
        (&EmBase_SetHateTarget.0, 0x39c94c4cf355b20d),
        (&EmBase_SetMoveLockTimer.0, 0xb0a7e6da4da1e73d),
        (&EmBase_SetTargetHandle.0, 0x86d800e222f617bf),
        (&EmBase_SetupViewerPlacement.0, 0xf16995325587447c),
        (&EmBase_TickAnimWithRootMotion.0, 0x965915d08ea4324c),
        (&EmBase_TryEnterStunState.0, 0xa9056df1fdb6bd2d),
        (&EmBase_TryNotice.0, 0x104149f72fac38fa),
        (&EmBase_activate_taunt.0, 0x8611914360ba12fe),
        (&EmBase_changeEnemy.0, 0xb57e6bdbb4b0b685),
        (&EmBase_changeNPC.0, 0x667086f397425cd2),
        (&EmBase_clearDispHpBar.0, 0x49b79eb857fcb628),
        (&EmBase_ctor.0, 0x9da4542fd2ec1ede),
        (&EmBase_endCoverBoar.0, 0x3364df154c64d5b1),
        (&EmBase_endSleep.0, 0x35f99ad1494cbe16),
        (&EmBase_goRomeoJuliet.0, 0xd068a8985f77eabb),
        (&EmBase_offAlwaysSuperArmor.0, 0x71e9df7b49bca5fb),
        (&EmBase_offHackingEnable.0, 0x35f023d8d067e135),
        (&EmBase_onAlwaysSuperArmor.0, 0xc13c53db8e494e38),
        (&EmBase_onHackingEnable.0, 0x1721cad4d3dad619),
        (&EmBase_setDieRtn.0, 0x17e755de7ca848e3),
        (&EmBase_setSandAppearWaitClear.0, 0xfc2b6e828e8ad41),
        (&EmBase_startSlide.0, 0x96142c3026472926),
        (&EmBase_stopRomeoJuliet.0, 0x720d86ad5cb47ddc),
        (&EmBase_update_bounds.0, 0xba84a295a0e51ba1),
        (&EmBase_vSearchOn.0, 0xdd8f77429544adcc),
        (&EmBase_vUpdateCameraAlpha.0, 0x1ff526336b65aace),
        (&EnableMapSystem.0, 0x86972298d1730d56),
        (&EnlightenCommandRing_Alloc.0, 0xd61d44f55a9e3f8a),
        (&EnlightenCommandRing_Commit.0, 0xacfbefc7a606916f),
        (&EnlightenDynamicObjectInput_ctor.0, 0x64e752e54fb63c1b),
        (&EnlightenManagerInner_UnloadGridScene.0, 0x31e0aa6b673e1a0b),
        (&EnlightenManager_ParseEnlMeta.0, 0x109061bce7e415dd),
        (&EnlightenManager_ParseRssVolumes.0, 0xf9537724175542a8),
        (&EnlightenMeta_Free.0, 0xc78ecf8bebc6850c),
        (
            &Enlighten_CpuDynamicObject_SetTransform.0,
            0xe0e500310ad05521,
        ),
        (
            &Enlighten_CreateMultithreadCpuUpdateManager.0,
            0x90040548869d49e3,
        ),
        (&Enlighten_EnlCubeMap_SetInputTextures.0, 0x3497ce00a34e7585),
        (&Enlighten_EnlCubeMap_SetLightGuid.0, 0x65c748feca3bfe68),
        (&Enlighten_EnlCubeMap_SetUpdatePeriod.0, 0x18e8e9e168db10a8),
        (&Enlighten_EnlProbeSet_SetUpdatePeriod.0, 0xe951ec0e87fa5578),
        (&Enlighten_EnlSystem_CallVSlot8.0, 0x7828f5d09bf459fd),
        (&Enlighten_EnlSystem_SetFloat48.0, 0x8d714893a3d29d45),
        (&Enlighten_EnlSystem_SetLightGuid.0, 0xb9baee3ba7199a48),
        (&Enlighten_EnlSystem_SetUpdatePeriod.0, 0x49cded537e89e15f),
        (
            &Enlighten_IUpdateManager_EnqueueRemoveDynamicObjects.0,
            0x243e64470e42e80a,
        ),
        (
            &Enlighten_IUpdateManager_EnqueueSetDynamicObjectTransform.0,
            0x1468cbf188521276,
        ),
        (&Enlighten_InputLightFalloffTable_ctor.0, 0x8d2dc8f2b2e677b3),
        (&EntityHandle_Destroy.0, 0x8018dd4ebe861eb5),
        (&EntityHandle_GetBehaviorIfLoaded.0, 0x3f3d939facacec70),
        (&EntityHandle_GetExLockOn.0, 0xc1a411368480c2d7),
        (&EntityHandle_GetExLockon.0, 0x3ffe6e9bcb70e577),
        (&EntityHandle_GetExWeaponInfo.0, 0x8d14d86d9d96622e),
        (&EntityHandle_GetHandlePtr.0, 0x2c6403c178a50a80),
        (&EntityHandle_RequestHpGauge.0, 0x457dc60c61c79b74),
        (&EntityHandle_Reset.0, 0x6957470955dab5f7),
        (&EntityHandle_ShowDamageNumber.0, 0xa89e539eeeb2294e),
        (
            &EntityHandle_ShowDamageNumberAtPosition.0,
            0x21d513d67fd2aaaf,
        ),
        (&EntityHandle_ShowRecoveryNumber.0, 0x97bdf8ede16f3dae),
        (&EntityHandle_copy.0, 0x168e29f23e2786b1),
        (&EntitySpawnParams_ctor.0, 0xf9d0bbfd914ead71),
        (&Entity_GetAnimationManager.0, 0xf8fd68058e24a250),
        (&Entity_GetTimeScale.0, 0xf7fa7679f5981777),
        (&Entity_IsNotDestroyed.0, 0x458a6c880f9e5cc4),
        (&Entity_SetPosition.0, 0x598f5dbc566ec7f),
        (&Entity_SetRotation.0, 0xac08256a7617635f),
        (&Entity_SetScale.0, 0xcfdad97e9e6ceabf),
        (&Entity_SetTimeScale.0, 0xe374a0f559126447),
        (&Entity_StartHacking.0, 0xa9c4e549eeacaea5),
        (&Entity_StartHitStop.0, 0x1f867915a074467),
        (&Entity_TryGetPosition.0, 0x1be1f4848116c220),
        (&Entity_TryGetRotation.0, 0xa9c78846f04a1b00),
        (&Entity_UpdateTimeScale.0, 0x42587db968d15497),
        (&EquipAccessory.0, 0x7be3d997257b38c0),
        (&EspLight_RegisterType0.0, 0x71acac05843203ae),
        (&Event_SetEntitySuspend.0, 0xec3fb7fdb84208dd),
        (&Event_SetEntityTransform.0, 0xa21fe6419aa55ceb),
        (&ExAtkCombo_Advance.0, 0x3fef32356035f085),
        (&ExAtkCombo_NextPart.0, 0xc2f04f1a4a3fb72c),
        (&ExAtkCombo_Reset.0, 0x6babad03af0c8292),
        (&ExAtkCombo_SetComboState.0, 0x2e4a4446b309ea5a),
        (&ExAttack_3fbe90_reset_hits.0, 0x7e80d4057302769d),
        (&ExAttack_GetHitByIndex.0, 0x15c6360a697afab1),
        (&ExAttack_Init.0, 0xd927babe3435ac05),
        (&ExAttack_ctor.0, 0x819d925a9315698a),
        (&ExAttack_dtor.0, 0x67a73ca17758599f),
        (&ExCatch_Link.0, 0xb5609ef3e5b90e2f),
        (
            &ExCollision_update_bounds_from_OOB_check.0,
            0xc3ed7e4b02e4a70,
        ),
        (&ExDamage_407380_reset_hit_count.0, 0x6c89d9f2f6b520f1),
        (&ExDamage_DmgWkCount.0, 0xe4fa078a1cdbcb51),
        (&ExDamage_GetCDmgByIndex.0, 0x16983c8441c1e640),
        (&ExDamage_GetDmgHitWkByIndex.0, 0x847ac752e905cfb2),
        (&ExExpInfo_CalculateLevel.0, 0xccb8dde788dd4db1),
        (&ExLockOn_AddToLockonList.0, 0x69736824b2f731f8),
        (&ExLockOn_GetLockonLocation.0, 0xafe6687a96b78cc7),
        (&ExLockOn_GetLookAtLocation.0, 0xf7fa701eabf53b72),
        (&ExLockOn_SetLockonPoint.0, 0x66fe7f6a4aae0b13),
        (&ExLockOn_SetLookAtPoint.0, 0xde792dfaaebefa40),
        (&ExLockOn_SetMode.0, 0xc862e9e92fd4c3dc),
        (&ExecCommandEx.0, 0xd45e86aebeaddcdf),
        (&FADE_MANAGER_CheckFadeIDIsActive.0, 0x40b8fbc75c9f0a07),
        (
            &FADE_MANAGER_SearchFadeIDExistDoneMaybe.0,
            0x11c83530b6d9a7f2,
        ),
        (&FadeManager_GetActiveCount.0, 0xb88beedd7c63368d),
        (&FileRead_Manager_findWork.0, 0xa4432a5f4c04228f),
        (&FileRead_Manager_getData.0, 0x69abdfa872bb0927),
        (&FileRead_Manager_isReadEnd.0, 0x83480f8e2a9d183a),
        (&FileRead_Manager_requestEnd.0, 0xa1cbd62a2b91f85a),
        (&FileRead_Manager_requestStart.0, 0xe31a13e76fbf701a),
        (&FileRead_Manager_useCountDown.0, 0xddff9aabbb545447),
        (&FileRead_Manager_useCountUp.0, 0xd5e217995abab667),
        (&FileSystem_FileExists.0, 0x61c89cf772036b79),
        (&FileSystem_FindSlotForPath.0, 0x548150d563e7a816),
        (&FileSystem_GetSize.0, 0xfa8452e3645e9099),
        (&FlightStateNPC_RemoveNpcAndFlightUnit.0, 0x45c022811032733),
        (
            &FlightUnitManagerImplement_vCountUnitsInRange.0,
            0xa8b70d591c74d726,
        ),
        (
            &FlightUnitManagerImplement_vGetNearestFlightUnit.0,
            0x69021274fd515f6a,
        ),
        (
            &Fw_cCameraBase_739500_project_3d_space_to_screen.0,
            0x947723de29519cac,
        ),
        (&Fw_cCameraBase_set_cam_block.0, 0xb36baa343cf2a753),
        (&Fw_cCameraTransform_GetAspectRatio.0, 0x6ef12d26dfc9a5f0),
        (
            &Fw_cCameraTransform_UpdateSourceFromViewangles.0,
            0x19d8c4b16c97029f,
        ),
        (
            &Fw_cCameraTransform_UpdateTargetFromViewangles.0,
            0x14c35248770ea9ef,
        ),
        (
            &Fw_cCameraTransform_UpdateUpFromViewangles.0,
            0xefd9ebf7a12c72ea,
        ),
        (&GeoEvent_Signal.0, 0x485a2e9fde247297),
        (&GeoMap_Clear.0, 0xb11115efd173d43),
        (&GeoMemory_Alloc.0, 0xa345ea1cb60a99ab),
        (&GeoMemory_Free.0, 0x3b5662b1104ea3eb),
        (&GeoMemory_SetHooks.0, 0xebbce2a694539c7),
        (&GeoSphericalHarmonics_Clear.0, 0xe662fb6bcfd661a1),
        (&GeoSphericalHarmonics_Get.0, 0xdbf30b4184eba55e),
        (&GeoString_Format.0, 0x363f9a6d93187dc3),
        (&GeoString_Free.0, 0x12c811b953da407d),
        (&Geo_GeoGuid_FromString.0, 0xf0b39a9bd7bf3cc5),
        (&GetActionNodeByCRC32.0, 0xd58e3795d89e5ccf),
        (&GetActionNodeByTypeId.0, 0xb1bb8381b048d56f),
        (&GetActiveFollowNpcBehavior.0, 0xb4dd7f18c5d8727d),
        (&GetAttackManager.0, 0xb80708909eb44a2c),
        (&GetCMsgCtrByIndex.0, 0x395437491100e098),
        (&GetChipDefaultCapacity.0, 0xc3756c8dc06f8be9),
        (&GetConstructionInfoFromObjId.0, 0x5c0f5ddef93b6d2a),
        (&GetControlledCharacterType.0, 0xc97ebd78d5aa28c5),
        (&GetCurSlotId.0, 0xeddac85b46a436f3),
        (&GetCurrentPhase.0, 0x83147bdb80fe31ee),
        (&GetCurrentSubPhase.0, 0x9da25c3b6458c07a),
        (&GetCurvePositionInCreationSpace.0, 0xfa3a7803f0afdd28),
        (&GetDirTypeForNode.0, 0xd267a87baf5b5314),
        (&GetEmBaseManager.0, 0x34ec7469664f02cc),
        (&GetEndAttackForNode.0, 0x8823b699ebdb9e24),
        (&GetEntityGetMixinByNode.0, 0x29a898ac130c422f),
        (&GetFilterMode.0, 0x32891c7b7d67623),
        (&GetGameDirIfTrue.0, 0x5db9db6e41b69c89),
        (&GetGameFileParts.0, 0xbc8f565616e1e1b2),
        (&GetGameFileSize.0, 0x8ba46be329ed2966),
        (&GetGridNr.0, 0x26681ea43f4ae096),
        (&GetHackingEnemyManager.0, 0x138bf936fed24bb3),
        (&GetHapCommandSend.0, 0x758e4251e468e523),
        (&GetHighresGridNrForLocation.0, 0x1c8442ea8a953bd6),
        (&GetHorizontalCamRotationSpeed.0, 0x8bb312afa321f700),
        (&GetItemHelpHash.0, 0x22afecf7388ac1dc),
        (&GetItemNameById.0, 0x1a6e791bbd1e2499),
        (&GetItemNameHash.0, 0xd5b3182126b63e26),
        (&GetItemPrice.0, 0xc8680ae07729f871),
        (&GetItemSlot.0, 0xa8241c90b22da137),
        (&GetLanguage.0, 0x4568a95c19dd1ba1),
        (&GetMicrosoftUnixRand.0, 0x922e40ba7410ae72),
        (&GetMinimapZoomScale.0, 0xd131d3b3498f7c17),
        (&GetMoveRadiusForNode.0, 0x25c52cda9da60571),
        (&GetMoveSpeedForNode.0, 0xa328b160154b15f1),
        (&GetMoveTypeForNode.0, 0x32b2154bb4cf82ec),
        (&GetNPCManager.0, 0x6ec210ac9bb6b6c5),
        (&GetNieRSavePath.0, 0xdf64995c5a5fd3d7),
        (&GetNodePositionInCreationSpace.0, 0x48b01abcbe9740af),
        (&GetNoticeAreaManager.0, 0x9e1830362b14678c),
        (&GetObjId.0, 0x5eb1816a4c7c3f0c),
        (&GetPerformanceCounter.0, 0x69014d7e803b2e77),
        (&GetPerformanceFrequency.0, 0x9d7023d08bbd33d7),
        (&GetPhaseIDByCameraVPosition.0, 0xd0f7edd5dbdfb730),
        (&GetPhaseIndex.0, 0x8914ed0d718e6a73),
        (&GetPictureBookCollectionRate.0, 0xb8082cb1d736bb79),
        (&GetPlayedCharacter.0, 0x68d8a6e80addf185),
        (&GetPlayerLocation.0, 0x573e9ea7357636a2),
        (&GetQuestStatistics.0, 0x929a7c095f4e9b70),
        (&GetRoomIdFromGrid.0, 0xdf227a14d2d91370),
        (&GetRotRateForNode.0, 0xb1ac482e57e8628a),
        (&GetScaledFrametime.0, 0x51a40813cf27ac81),
        (&GetScreenBrightnessFromSave.0, 0x79987e7d5816022c),
        (&GetScreenHeight.0, 0xd5be8d0da6ddd4c1),
        (&GetShopInfoXml.0, 0x898dbb0a36ef5eca),
        (&GetShotIntervalForNode.0, 0xb94eac3a56297520),
        (&GetShotReloadForNode.0, 0xe436a66df9fbaaa0),
        (&GetShotShakeAngleForNode.0, 0x116dae2266360f1b),
        (&GetShotShakeRadiusForNode.0, 0x3c55a8560a08449b),
        (&GetShotSpeedScaleForNode.0, 0x1e5a96937d5f8c96),
        (&GetShotStrongRateForNode.0, 0x494290c72131c216),
        (&GetShotTimeForNode.0, 0xad13554cae4fc301),
        (&GetShotTypeForNode.0, 0xd7fb4f805221f881),
        (&GetShotWaitForNode.0, 0x62124167af1837ec),
        (&GetSpeedForNode.0, 0x301a5168622e927c),
        (&GetStartAttackForNode.0, 0x5d51591cce68f6f7),
        (&GetStayTimeForNode.0, 0x41f927b653b2e257),
        (&GetSteamAchievementApiName.0, 0x2b69ddca14ffcde2),
        (&GetTextureIconScales.0, 0x16ad44b3e8f5cf48),
        (&GetTutorialCollectionRate.0, 0x7babdcd16d641619),
        (&GetTutorialTitleCRC.0, 0x9d0af49645791419),
        (&GetTypeID_LocationMixin.0, 0x3b685b4b054c26d6),
        (&GetTypeID_MultiConditionMixin.0, 0xd8cad711e463cc02),
        (&GetTypeID_app_Puid.0, 0x43c561033571f4c7),
        (&GetTypeID_hapState.0, 0xf8fe346a67b83155),
        (&GetTypeId_ExActionState.0, 0xc85b1f748ab214ae),
        (&GetTypeId_ExAnimationTable.0, 0x3959d2fe6002c9b5),
        (&GetTypeId_ExAtkCombo.0, 0x6441cd3203d4ff35),
        (&GetTypeId_ExAttack.0, 0xfa4d6cabdd0ff39e),
        (&GetTypeId_ExBaseInfo.0, 0x253566df80e2291e),
        (&GetTypeId_ExBezierPath.0, 0x94198f049b392123),
        (&GetTypeId_ExCatch.0, 0x200cd01662f62fae),
        (&GetTypeId_ExCollision.0, 0xbf0189383f0b56a3),
        (&GetTypeId_ExDamage.0, 0x7cc669f593e038d3),
        (&GetTypeId_ExEmInfo.0, 0xd0247d37799ab5d4),
        (&GetTypeId_ExEnemyAreas.0, 0x94c94bd1a5a9fea),
        (&GetTypeId_ExExpInfo.0, 0x4ca578ccdf582453),
        (&GetTypeId_ExHackingEnemyInfo.0, 0xfb0c776b1d6ceb54),
        (&GetTypeId_ExHackingEt0022Info.0, 0x1ebe86193ee0c6d9),
        (&GetTypeId_ExHackingEt0023Info.0, 0x49a6804ce2b2fc59),
        (&GetTypeId_ExHackingEt0024Info.0, 0x761652b4adb429c2),
        (&GetTypeId_ExHackingInfo.0, 0xa0fe4ce851865f42),
        (&GetTypeId_ExIK.0, 0x8e169ec552169e57),
        (&GetTypeId_ExLayoutParent.0, 0x1852a6efd1d7a4b9),
        (&GetTypeId_ExLockOn.0, 0xa95f12ac10422d78),
        (&GetTypeId_ExNpc.0, 0xb8fe98f8f5e8d3d7),
        (&GetTypeId_ExPartsRegionTable.0, 0xb58930525878b2f8),
        (&GetTypeId_ExSendCommand.0, 0x95b62b75497cb539),
        (&GetTypeId_ExUVAnim.0, 0xe0712a85fc4ae878),
        (&GetTypeId_ExWaypoint.0, 0x17a9e9b8a52d562d),
        (&GetTypeId_ExWeaponInfo.0, 0x4291e3ec48ff8bad),
        (&GetTypeId_sys_String.0, 0xd3d82986c3bb22a7),
        (&GetUIHeap.0, 0x52f4a19cae3223c9),
        (&GetVerticalCamRotationSpeed.0, 0x10e9f9090542ccc0),
        (&GetWeaponStoryCollectionRate.0, 0x43f25d3f2b6b5956),
        (&GiveQuestReward.0, 0xd631295f7a4337f4),
        (&GlobalPhase_Copy.0, 0xfdd2186fe0516623),
        (&GlobalPhase_Group.0, 0x66906707701a570b),
        (&GlobalPhase_IsInPhaseGroup.0, 0x5d962616d7ab09e2),
        (&Group_getGroupByID.0, 0xadfb2235b04a6bd7),
        (&HackingEnemy_disableDamage.0, 0xd0b6f39d8d28b7ea),
        (&HackingEnemy_enableDamage.0, 0x901282b80d716938),
        (&HackingEnemy_setDieRtn.0, 0xdad9d19b2201fd8c),
        (&HackingManager_GetExitActiveFlag.0, 0xfba8f4085243159e),
        (&HapAction_ReadAreaProperty.0, 0xcee7b28506a41e1e),
        (&HapAction_ReadBoolProperty.0, 0x68ce8ce7aac633e4),
        (&HapAction_ReadBoolPropertyOrDefault.0, 0x93335376efe83845),
        (&HapAction_ReadConditionProperty.0, 0xb890667192e2ae5d),
        (&HapAction_ReadEntityLayoutsProperty.0, 0xcef321163d28d8b4),
        (&HapAction_ReadEntityLayoutsValues.0, 0xae2178ab0ce9fa9),
        (&HapAction_ReadFloatProperty.0, 0xcad4873165f81175),
        (&HapAction_ReadFloatPropertyOrDefault.0, 0xacf4d6803f2a7dc7),
        (
            &HapAction_ReadFloatRangePropertyOrDefault.0,
            0x2f8745c40d8de9bd,
        ),
        (&HapAction_ReadIdPropertyOrDefault.0, 0xec44287f2337a34a),
        (&HapAction_ReadIntProperty.0, 0xfad6faa0be3562c8),
        (&HapAction_ReadIntPropertyOrDefault.0, 0x6bbba03b4049edb1),
        (
            &HapAction_ReadIntRangePropertyOrDefault.0,
            0xf173133d79f5fec0,
        ),
        (&HapAction_ReadParamPropertyOrDefault.0, 0xfb2b58b4097875c),
        (&HapAction_ReadParentPropertyOrDefault.0, 0xd5e16dda78f178f3),
        (
            &HapAction_ReadStateLabelPropertyOrDefault.0,
            0xd2734069d840bbef,
        ),
        (&HapAction_ReadVectorPropertyOrDefault.0, 0x25079ef6133c36e8),
        (&HapGridGroup_LoadHapGrids.0, 0x329e6f768a28d0f0),
        (&HapGridGroup_updateLoadByID.0, 0xce698bb2ff860b78),
        (&HapHeap_Allocate.0, 0xf6fd1aa4135e1a65),
        (&HapSystem_GenerateUniqueActionID.0, 0x7c825b96be117ad6),
        (&HapSystem_LoadActionIntoSystem.0, 0x7324d596a7d1323c),
        (&Hap_Init.0, 0x7b75182ccb0548a2),
        (&Hap_reset.0, 0x765ee071a7733e50),
        (&HasActiveVolumetricLight.0, 0x8736e2827a0ab17c),
        (&HasAnyPictureBook.0, 0x671da6e288c20bb4),
        (&HashedString_insert.0, 0xccd9539553bb6f42),
        (&Hw_cConstantBufferImpl_BeginWrite.0, 0xf64175d73e8cee1c),
        (&Hw_cConstantBufferImpl_CommitWrite.0, 0x6a392d4d3182f7e7),
        (&Hw_cConstantBufferImpl_GetCapacity.0, 0x6bb5f717fc1b4b2c),
        (&Hw_cCriticalSection_Init.0, 0x5442eb99d2478c9e),
        (&Hw_cDisplayImpl_dtor.0, 0xc5014f619c918131),
        (&Hw_cFmerge_Set.0, 0xdbeffc63349c409f),
        (
            &Hw_cGraphicDeviceDx11_CreateTextureResources.0,
            0x9c07f54106cc4f29,
        ),
        (&Hw_cGraphicDeviceDx11_dtor.0, 0xd3992bea3f2ad08),
        (
            &Hw_cGraphicDeviceResources_BuildContentTextureFromDds.0,
            0xd43668d69583dd02,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateBlendState.0,
            0x5612330da26f026f,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateConstantBufferStorage.0,
            0xa492b574af6b55e8,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateIndirectArgsBuffer.0,
            0x2754eb4d549e6f2c,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateInputLayout.0,
            0x8349647ab1fd95de,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateOffscreenRenderTarget.0,
            0xb22a29b46f71d20e,
        ),
        (
            &Hw_cGraphicDeviceResources_CreatePixelShader.0,
            0xe6cfb7cf777fbaa2,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateRwBuffer.0,
            0x8d7dfdc6f816e880,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateSamplerState.0,
            0x3f28a8166493f9a3,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateTextureResource.0,
            0x25f50ea70fc2a63e,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateTextureWithSrv.0,
            0x5d568ef067684306,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateVertexBufferResource.0,
            0xd7f10c7eb09d0d4a,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateVertexBufferWithData.0,
            0xf1646615b71e5521,
        ),
        (
            &Hw_cGraphicDeviceResources_CreateVertexShader.0,
            0x5733cc0b3a9a7f69,
        ),
        (
            &Hw_cGraphicDeviceResources_InitBlitResources.0,
            0x9f8de0b98ed0a729,
        ),
        (&Hw_cHeapInstance_largest_free_block.0, 0x57d19c81e3f6a54a),
        (&Hw_cTargetTexture_GetHeight.0, 0x7bfffb0e338b3570),
        (&Hw_cTargetTexture_GetMipCount.0, 0x132d474ee3c13c40),
        (&Hw_cTargetTexture_GetWidth.0, 0x6cbe17c03310c560),
        (&Hw_cTextureImpl_ReleaseResources.0, 0x825a9fdd2e16a8e4),
        (&Hw_cTextureImpl_ctor.0, 0x4e4963d1fa02ab3e),
        (&Hw_cTextureResource_Destroy.0, 0x8b8ec7be47103d01),
        (&Hw_cTextureResource_GetTextureByKey.0, 0x113d6018f473f53b),
        (&Hw_cTexture_GetD3DResource.0, 0x226f2a9ce43bac50),
        (&Hw_cTexture_ctor.0, 0xb52a68d689d68aad),
        (
            &Hw_cVec3_CalculateNormalizedVectorAngleRadians.0,
            0xeba07107a29595d4,
        ),
        (&Hw_cVec3_CrossProduct.0, 0x5be05e0b1443743a),
        (&Hw_cVec4_Copy.0, 0x933d7b9ca713b0ac),
        (&Hw_cVec4_RotateByViewangles.0, 0x6f06e5cc635d2920),
        (&Hw_cVec4_TransformCoord.0, 0x1ceada7ee615edf6),
        (
            &Hw_cVertexLayoutImpl_CacheStridesAndElements.0,
            0xaaff53394fe7ccf6,
        ),
        (&InsertSceneState.0, 0xabfd5af439a00b96),
        (&IsAspectNarrowerThan5To4.0, 0x290a2c9bdefa99a0),
        (&IsDlcInstalled.0, 0xdc35edda27544586),
        (&IsFastTravelLocationUnlocked.0, 0x3cd596ace1cf29fd),
        (&IsMapGridReady.0, 0x7fd1607c0dd3b52c),
        (&IsPlayerOriginAttack.0, 0x81b1fe394dacce86),
        (&IsPodProgramObtained.0, 0x37ce99e965aa11e1),
        (&IsQuestComplete.0, 0x202a95eb8663faa1),
        (&IsQuestCompletedByString.0, 0xa9689825912e45ce),
        (&IsSaveLoadBusy.0, 0x28f8ebe622da0eef),
        (&IsTrialVersion.0, 0x5ad0a21424d505fd),
        (&ItemCompositionTable_GetUpgradePrice.0, 0x2439730802f13dbf),
        (&ItemIconCache_GetStoryTextureID.0, 0xae64bbf1c8d4caac),
        (&ItemIconCache_IsTextureReady.0, 0x9da799d90ac8eb4a),
        (&ItemIconCache_ReleaseAllThumbnails.0, 0x74d26803d94b21b0),
        (
            &ItemIconCache_ReleaseUnpinnedThumbnails.0,
            0xa166b5153c619362,
        ),
        (&ItemManager_GetIdByName.0, 0x6ef1f2d4bec6d841),
        (&ItemManager_GetItemIdType.0, 0x946e3b6cf6e909c0),
        (&ItemManager_GetItemSellPrice.0, 0x1d7d4a2dff0d9358),
        (&ItemManager_IsItemUsable.0, 0xcd6a5a32f58f80e4),
        (&ItemManager_UseItem.0, 0x1ebeaf763141751e),
        (&JobManager_Run.0, 0x83e17cf15e305d16),
        (&JobManager_SetJob.0, 0x3c6a9496b40838c6),
        (&KeyboardBindings_GetKeyCodeForAction.0, 0x132f377944e3bbe3),
        (
            &LadderManagerImplement_vHasNearbyLadder.0,
            0xe9f11e284bfcb107,
        ),
        (&LayoutData_BindSceneState.0, 0x88a8ee8c87dd8e2),
        (&LayoutData_GetByGridNr.0, 0xd9688ae22ea4fba8),
        (&LayoutData_SpawnLayouts.0, 0x9fafb178b3390fb),
        (&LayoutData_ctor.0, 0xcc8c5556ef06c047),
        (&LerpAngle.0, 0x1eba14e072042b0e),
        (&LinkMixinToAction_lt_TE_gt_.0, 0x5447ff23247007cb),
        (&LoadFileToMemory.0, 0xba201dd19e513ab5),
        (&LoadItemThumbnail.0, 0x61a9e7046a5d3de3),
        (&LoopElevatorManager_Lock.0, 0x4f4806cabd7cebdd),
        (
            &LoopElevatorManager_PressInsideSwitchFloor0.0,
            0x7c8bf4d97dcd2899,
        ),
        (
            &LoopElevatorManager_PressInsideSwitchFloor1.0,
            0x29c98581e8803a9,
        ),
        (
            &LoopElevatorManager_PressOutsideSwitchFloor0.0,
            0x9d3313b81fe3e479,
        ),
        (
            &LoopElevatorManager_PressOutsideSwitchFloor1.0,
            0xd4ce7b4da90748e4,
        ),
        (&LoopElevatorManager_StartTowerAscent.0, 0xbf848d2461b7fd78),
        (&LoopElevatorManager_Unlock.0, 0x3a37ffeda7ab6814),
        (&LoopElevatorManager_WarpBuddy.0, 0x75c5878f1496903f),
        (&MailManager_GetMailSlotEntry.0, 0xc28dc137a364b297),
        (&MailManager_GetVisibleMailCount.0, 0x48e6f9e19a5c0047),
        (&MailManager_IsReadMail.0, 0x3ffc03211347e227),
        (&MailManager_OnMailRead.0, 0x26c9a2af48a31789),
        (&MailManager_SendMail.0, 0xa486b200e8c77558),
        (&MapChunkLoaderIsInactive.0, 0xaf9787db77009840),
        (&MapGridInfoWrapper_GridIsReady.0, 0xdbff2aa448c37acb),
        (&MappedControllerInputs_GetBoundButton.0, 0x903c03d8b375eff5),
        (
            &MappedControllerInputs_GetBoundButtons.0,
            0x47a455409458b9b5,
        ),
        (&Matrix4x4f_BuildPerspectiveProjection.0, 0xfad2907a9ce2a460),
        (&Matrix4x4f_BuildRotationX.0, 0xe4e3ab810121e6b2),
        (&Matrix4x4f_BuildRotationY.0, 0xbbd80077c8168052),
        (&Matrix4x4f_FromCameraPTU.0, 0x8e7771a31d2839c4),
        (&Matrix4x4f_Identity.0, 0x7836007f73d11e15),
        (&Matrix4x4f_Inverse.0, 0x990c67949dab0d6),
        (&Matrix4x4f_LookAtRH.0, 0x568f8668246fa8ad),
        (&Matrix4x4f_RotationTowards.0, 0x5cbf27a6f97c1754),
        (&Matrix4x4f_TransformFirstRowByMatrix.0, 0x3a8b74c73cfccaa6),
        (&Matrix4x4f_Transpose.0, 0x5c63fd90c1a59dbd),
        (&MatrixGet_GetByNode.0, 0x81c79a942318dc2a),
        (&MemorySystem_CreateChildHeap.0, 0x69085844df1006aa),
        (&MemorySystem_CreateChildHeapEx.0, 0xf0e1704eeb856912),
        (&MemorySystem_CreateFixedPoolChildHeap.0, 0x7469f9d755c0923a),
        (&MemorySystem_CreateHeap.0, 0x1a680337ee687260),
        (
            &MenuInputState_GetMouseMoveXNormalized.0,
            0x34019ea1acb4508d,
        ),
        (
            &MenuInputState_GetMouseMoveYNormalized.0,
            0x214e185c851b9a8a,
        ),
        (&MenuInputState_GetMousePosXNormalized.0, 0x3fd1def886107aaa),
        (&MenuInputState_GetMousePosYNormalized.0, 0x9c17320322fac4ca),
        (&MenuInputState_PlayEraseSound.0, 0x7937a3d57f9387fe),
        (&MenuInputState_ReleaseHorizontalLatch.0, 0xa92ebea305d0b842),
        (&MenuInputState_ReleasePageLatch.0, 0x111e460eab8cae02),
        (&MenuInputState_ReleaseVerticalLatch.0, 0x6a7aebc49b6926c2),
        (&MenuInputState_WasButtonPressed.0, 0xf5b7ede1f616da48),
        (&MenuInputState_WasCancelPressed.0, 0xb1c6dd369523788b),
        (
            &MenuInputState_WasCancelPressedOrRightClicked.0,
            0x6d8d6f7476c1dc5e,
        ),
        (
            &MenuInputState_WasCancelPressedOrRightClickedSilent.0,
            0x1a34615fedb5d14e,
        ),
        (&MenuInputState_WasConfirmPressed.0, 0xd2b5518c08b3c190),
        (
            &MenuInputState_WasConfirmPressedOrTargetClicked.0,
            0x94017ead9e4c3010,
        ),
        (&MenuInputState_WasDownInputPressed.0, 0x817500a06f624412),
        (
            &MenuInputState_WasDownInputPressedSilent.0,
            0x77823d093861565,
        ),
        (&MenuInputState_WasLeftInputPressed.0, 0x3bf4dc8aea808691),
        (&MenuInputState_WasNextPagePressed.0, 0x97fb3fd134d5f4b9),
        (&MenuInputState_WasPrevPagePressed.0, 0x83053f7515c33cfc),
        (&MenuInputState_WasRightInputPressed.0, 0x9d5dc667f39795eb),
        (&MenuInputState_WasUpInputPressed.0, 0x72d4b5430357583a),
        (&MenuInputState_WasUpInputPressedSilent.0, 0xff818d69dc6c2fd),
        (&MenuNovel_Close.0, 0x2d0b3db140cd736),
        (&Minimap_AddEntityHandle.0, 0xc947f38bfc830156),
        (&ModelIndex_EmitParticle.0, 0x68a3361f6a39631),
        (&ModelInfoExt_GetModelInfoFloat0x90.0, 0xb0797b3196e212e9),
        (&MovieQueue_GetStatusById.0, 0x8d4b06c0ec0806ef),
        (&MovieQueue_HasActiveFrame.0, 0xe43bc165a8a183df),
        (&MovieQueue_IsEmpty.0, 0x4d7579e453def816),
        (&MovieQueue_PlayById.0, 0x2025ab6375a8ad0a),
        (&MovieQueue_SetVolume.0, 0x492e33696ea1988f),
        (&MovieQueue_Start.0, 0x299d2363e1f12ae5),
        (&MovieQueue_StopById.0, 0x11936824d21ab830),
        (&NPCManagerImplement_vGetMainNpcState.0, 0x41ddaa5a3fb04874),
        (
            &NPCManagerImplement_vGetPartnerNpcState.0,
            0xbe53074a81f1f164,
        ),
        (&NPC_IsPl1020ActiveFollowable.0, 0xac0c88223aecc3b5),
        (&NPC_ResetAtPosRot.0, 0x69b6db45af03edf6),
        (&NPC_SetTarget.0, 0x9b55c0b5b049a30d),
        (&NPC_TeleportAndResetWaypoint.0, 0x16692065aea277c4),
        (&NPC_changeSetTypeFollow.0, 0xb4042b592d443e8),
        (&NPC_changeSetTypeIdle.0, 0xae915e149bc3fa63),
        (&NPC_dieDevola.0, 0xe18477e378138a8),
        (&NPC_vIsPartnerControlled.0, 0x70274d3acdd97b65),
        (&NPC_vRequestMove.0, 0xf804a556a759ec92),
        (&NPC_vRequestPath.0, 0x1e881105c0f9152),
        (&NPC_vRequestRoute.0, 0x706dc6820c776d8d),
        (&NPC_vRequestTurn.0, 0xe3ed6f4dcf66d94d),
        (&NPC_vShowModel.0, 0xba901ef07d8a104e),
        (&NormalizeAngle.0, 0x26b8bb3795294db),
        (&ParticleSocket_DestroyMaybe.0, 0xed36b2cc1d706b30),
        (&ParticleSocket_FadeOut.0, 0x6f0aabd78aa284bb),
        (&ParticleSocket_FadeOutEffects.0, 0x2dec2d9c71badce6),
        (&ParticleSocket_IsActive.0, 0xb7748460e5060dff),
        (&ParticleSocket_SetColor.0, 0x339afffaa5a9c10a),
        (&ParticleSocket_detach_or_stop_maybe.0, 0x6f0aabd78aa284bb),
        (&ParticleSocket_dtor.0, 0xfce17083a11ae3c9),
        (&ParticleTargetInfo_AssignTarget.0, 0xab5f8a7d9043e5b5),
        (&ParticleTargetInfo_Emit.0, 0xd538cb7f36a09d37),
        (&ParticleTargetInfo_EmitToTargets.0, 0xf91291c81a485adc),
        (&ParticleTargetInfo_SetActive.0, 0x35e9c9884df2a32a),
        (&ParticleTargetInfo_SetSocket.0, 0xb25f267890344c1a),
        (&ParticleTargetInfo_SetTargetPos.0, 0x546d90244ee7834a),
        (&ParticleTargetInfo_ctor.0, 0x576f0843f378c4b0),
        (&ParticleTargetType_FindEffectEntry.0, 0xf20c64b1b0554ebf),
        (
            &PauseMapEffectController_SetObjectivesVisible.0,
            0xad005fed6008ab2d,
        ),
        (&PauseMapManager_CanShowPauseMap.0, 0xd62ca3a60cb0055e),
        (
            &PauseMapManager_ClearWaypointAndEntity.0,
            0x358b97a67156a237,
        ),
        (
            &PauseMapManager_IsMapIconCategoryHidden.0,
            0xa1c6c8fc230c5932,
        ),
        (&PauseMapManager_IsMapIconEntryVisible.0, 0x420eda008da38982),
        (&PauseMapManager_IsReadyToDrawMap.0, 0x59e79c2d98add460),
        (
            &PauseMapManager_SetMapIconCategoryHidden.0,
            0x9443ac1a7ce6ab3d,
        ),
        (&PauseMapManager_SetMapIconEntryHidden.0, 0xb8f98c824f4a360d),
        (&PauseMapManager_SetWaypoint.0, 0x25f6d081761c0cc),
        (
            &PauseMapManager_SetWaypointAtCameraTarget.0,
            0xc12636c3188130b6,
        ),
        (&PauseMenu_IsInOpeningState.0, 0xceb7de823aa7b768),
        (&PhysicsManager_Update.0, 0xce1088edc152f9e0),
        (&PhysicsManager_apply_clh.0, 0x1e5442f9f580ab3f),
        (&PhysicsManager_apply_clp.0, 0x9dabf63585fb6f9b),
        (&PhysicsManager_apply_clw.0, 0xc98e9578cb9aa065),
        (&PhysicsManager_ctor.0, 0x8fd453900177b40f),
        (&PhysicsManager_dtor.0, 0xce10746d209c6315),
        (&Pl0000_AddRandomDrugSFXDistortion.0, 0x150c8a20038a7ca0),
        (&Pl0000_AddStateAbnormality.0, 0xdec1b55c5edb32c9),
        (&Pl0000_AggregatePassiveSkillBonus.0, 0x92e258991ac71478),
        (&Pl0000_ApplyKnockbackFromPosition.0, 0xfa4e3910b6a382a3),
        (&Pl0000_CanJumpOnAnimal.0, 0x131e8c5d7ac9588a),
        (&Pl0000_CanStartRiding.0, 0xd3ceb28e4ad645c6),
        (&Pl0000_CancelPodProgram.0, 0xf5b03901048543f2),
        (&Pl0000_CancelPodProgramUntilRelease.0, 0x1a95d8eb022e9ead),
        (
            &Pl0000_ClearInputBuffersAndSetInteractionCooldown.0,
            0x23f0de940e9bcc7d,
        ),
        (&Pl0000_ClearItemBuffsAndVfx.0, 0xdb832b7eec3c50d3),
        (&Pl0000_ClearMusicDistortion.0, 0xa10f8e556f8deb51),
        (&Pl0000_ClearPodStopAtPos.0, 0xa10866e8b19e1ce3),
        (&Pl0000_ClearSelf_DestructWeakness.0, 0x4e23da9adcfc0e80),
        (&Pl0000_ConsumeLiquor.0, 0x1a5d1c7703c9a50b),
        (&Pl0000_CurWeaponType.0, 0x421d5d6fad27042d),
        (&Pl0000_CureAllStatuses.0, 0x526c83703ec6a513),
        (&Pl0000_CureAudioAbnormalities.0, 0xe4449bb183f65c05),
        (&Pl0000_CureControl.0, 0x28c73aefe530eede),
        (&Pl0000_CureMosaicBlind.0, 0x1d4ae86634115870),
        (&Pl0000_EndOverclockEffect.0, 0xcc46555ef4477feb),
        (&Pl0000_GetActiveMeleeAttackMultiplier.0, 0x2d671084ac7e88d8),
        (
            &Pl0000_GetActiveRangedAttackMultiplier.0,
            0x851a007f589208a4,
        ),
        (&Pl0000_GetAttackMultiplier.0, 0x1d874fadbe6eba2e),
        (&Pl0000_GetBaseAttack.0, 0xf761ad31bc123568),
        (&Pl0000_GetChipLevel.0, 0xaf4e56bae51b2243),
        (&Pl0000_GetExp.0, 0x3af99329b03fda04),
        (&Pl0000_GetFishingAreaCastDirection.0, 0x54abe73a8973e3fc),
        (&Pl0000_GetFlightUnit.0, 0x1fc2511bf53a1970),
        (&Pl0000_GetLockonProximityAnimSpeed.0, 0xee3ea3bc18625b1a),
        (&Pl0000_GetNextLevelExp.0, 0xaae18d087b868154),
        (&Pl0000_GetPartnerNavAnchorPos.0, 0x14c86d4025b4832e),
        (&Pl0000_GetPassiveSkillBonusAtLevel.0, 0x3f47421a6f06325c),
        (&Pl0000_GetPassiveSkillOrDefault.0, 0x33218ef5f915ebf3),
        (&Pl0000_GetPodFireRay.0, 0xf8a45ee5064eb4b3),
        (&Pl0000_GetTransform.0, 0x8a0e6eb33cbff5ce),
        (&Pl0000_GetWeaponsExAtkCombo.0, 0x5ac276f3b39a3cbf),
        (&Pl0000_HandlePickupAnimsOnPl.0, 0xc8d9d41676656feb),
        (&Pl0000_HandleWeaponParentAttachment.0, 0xc90a298e44a4e7dd),
        (&Pl0000_HasDoneTutorialAction.0, 0x87cb43cab7f2d93d),
        (&Pl0000_HasStateAbnormality.0, 0x45c2f99f82f34ccb),
        (&Pl0000_InflictRandomStateAbnormality.0, 0x8c7869f5bfd3f2aa),
        (&Pl0000_IsAutoChipsBuffActive.0, 0xca19f2f329400f82),
        (&Pl0000_IsCooldownReductionActive.0, 0x14dbfe94afa49e5f),
        (&Pl0000_IsFlightSuitAnimDone.0, 0x8ee9f9189ee3857d),
        (&Pl0000_IsFootprintSuppressedState.0, 0xe8671e10dbd081fa),
        (&Pl0000_IsGoldMultiplierActive.0, 0xf319204b577b93b2),
        (&Pl0000_IsInDieMoveOrStaggerState.0, 0x9bb3f23bdbf22351),
        (&Pl0000_IsInHitOrKnockdownStateRange.0, 0xc6c66f6717747ff9),
        (&Pl0000_IsMeleeAttackMultiplierActive.0, 0xb088be4efcb3648f),
        (&Pl0000_IsMeleeDefenseMultiplierActive.0, 0xb76571576c2bc752),
        (
            &Pl0000_IsMovementSpeedMultiplierActive.0,
            0xb24f16f650cf6b6f,
        ),
        (&Pl0000_IsPodProgramUnavailable.0, 0x23817a7d7de67c4e),
        (&Pl0000_IsPodShootLockedUntilRelease.0, 0x372f477776b16d5),
        (&Pl0000_IsRangedAttackMultiplierActive.0, 0xde895c5b25ba2d4),
        (&Pl0000_IsRangedDefenseMultiplierActive.0, 0x6071a99824cd7e2),
        (&Pl0000_IsRecoveredChipsActive.0, 0xcceee9392e912032),
        (&Pl0000_IsStaggerImmunityActive.0, 0xc442dfe035f68b7a),
        (&Pl0000_IsType40BladeMaxLevel.0, 0xd2ec228b8d64c662),
        (&Pl0000_IsUninteractable.0, 0x7bb42896023ca44a),
        (&Pl0000_IsWeakened.0, 0xfe2da6f90a5c7a0c),
        (&Pl0000_Kill.0, 0x31c6badf9684402),
        (&Pl0000_LockOnTo.0, 0x8bdee86d9c7d97b2),
        (&Pl0000_ProcessForceBreakFree.0, 0x11e1107dc98c254e),
        (&Pl0000_RecoverAndResetPosition.0, 0xc0fb6f36f32367ca),
        (&Pl0000_ReleaseLockOn.0, 0x65f71d019638651e),
        (&Pl0000_ReleasePodProgram.0, 0xcf316a62d194ff4f),
        (&Pl0000_ResetPlayerAtPosRot.0, 0xc3d39e13ec180c2d),
        (&Pl0000_SetArtilleryHandleAndTimer.0, 0x65c22e62cc89a5d8),
        (&Pl0000_SetAutoChipsBuff.0, 0xb89829d38c7b8028),
        (&Pl0000_SetCooldownReduction.0, 0x471aac1417e6570c),
        (&Pl0000_SetFlightModeFighter.0, 0xb52c606f47766862),
        (&Pl0000_SetFlightModeRobot.0, 0xefb438ac2fde2689),
        (&Pl0000_SetGoldMultiplier.0, 0xc27e8c3f94a71bb7),
        (&Pl0000_SetInteractionTimeout.0, 0x6acf851b1a307b50),
        (&Pl0000_SetLeaderPlayerHandle.0, 0xc850fe05ce1cf8fb),
        (&Pl0000_SetMeleeAttackMultiplier.0, 0xad8cfd77f3648074),
        (&Pl0000_SetMeleeDefenseMultiplier.0, 0x5e68ecf65826cdca),
        (&Pl0000_SetMovementSpeedMultiplier.0, 0xa0a01506dc3b02f9),
        (&Pl0000_SetPassiveSkill.0, 0xb24cc10796806b9),
        (&Pl0000_SetRangedAttackMultiplier.0, 0x910a13d7c68cf441),
        (&Pl0000_SetRangedDefenseMultiplier.0, 0x85ab95fff1d5e4ea),
        (&Pl0000_SetStaggerImmunity.0, 0xb71f4202e65c7d5b),
        (&Pl0000_SetTutorialActionDone.0, 0x52c83b565b326741),
        (&Pl0000_ShortenPodCooldowns.0, 0x1ac62e62d06e169f),
        (&Pl0000_ShouldShowGunCursor.0, 0x52583a932ced1257),
        (&Pl0000_SpawnFlightUnitBullet.0, 0xf55c36578a9e98c9),
        (&Pl0000_SpawnFlightUnitBurstMissile.0, 0x572af8d20acf84a6),
        (&Pl0000_SpawnFlightUnitMissile.0, 0xfd60d652cb14da8c),
        (&Pl0000_StartMShield.0, 0x549fbac58162d5d6),
        (&Pl0000_StartOverclockEffect.0, 0x98f0d9b3e14522bc),
        (&Pl0000_StartPShield.0, 0xc6435e68b08ea06b),
        (&Pl0000_StartPodProgramCooldown.0, 0xeb0c55c2b6291293),
        (&Pl0000_StartRiding.0, 0xf1b4c4a29fa2f4e2),
        (&Pl0000_SteerAirVelocity.0, 0xb24a09c84849cc47),
        (&Pl0000_StopPodAtPos.0, 0xc32b89e43f4ff9b7),
        (&Pl0000_StopPodProgramChargeEffect.0, 0x7c56621fba110686),
        (&Pl0000_StopWeaponParentsFollowing.0, 0x9828e5705ba5160d),
        (&Pl0000_TickAnimWithRootMotion.0, 0x4ee476724bf9c43),
        (&Pl0000_TryCastPodProgram.0, 0x3d31de63f5f806a3),
        (&Pl0000_TryGetOnFlightUnit.0, 0x19a5eff5a75ef1f0),
        (&Pl0000_UpdateChipEffects.0, 0x6bff1a6ee7e08712),
        (&Pl0000_addRedGirl.0, 0x77375d86b056dd76),
        (&Pl0000_calculatePlayerDamage.0, 0x44d1d03e4179b935),
        (&Pl0000_changePlayer.0, 0xb0e1c05cd8ff74c9),
        (&Pl0000_changePlayerFinal.0, 0xc27258b7e10c302e),
        (&Pl0000_clear2BDieFilter.0, 0xc2632ad27dd876b1),
        (&Pl0000_clearControlHacked.0, 0xb01fcf64d8ccc53b),
        (&Pl0000_clearForceEmpNoise.0, 0xb04f257ea32e885),
        (&Pl0000_clearUINoiseFilter.0, 0xd69529c802bfda2),
        (&Pl0000_clearUIPollutionGauge.0, 0x3e6400ea734e1772),
        (&Pl0000_clearWalkTarget.0, 0xcce2d85772c0863a),
        (&Pl0000_destroy_buddy.0, 0xa85706e02af6cabe),
        (&Pl0000_dispWeaponIn.0, 0x9d2adbbcc9daebb5),
        (&Pl0000_dispWeaponInNoEff.0, 0x79f040d6af9f2ceb),
        (&Pl0000_dispWeaponOut.0, 0x79aa33cc70a6b3d6),
        (&Pl0000_dispWeaponOutNoEff.0, 0x733a8016d450faa6),
        (&Pl0000_endA2Break.0, 0xedd3dfdf2ea62fa2),
        (&Pl0000_endBehindFreeShooting.0, 0x17b0fb91af8c0bc3),
        (&Pl0000_endControlHack.0, 0x324566560252e353),
        (&Pl0000_endControlHackNoBomb.0, 0x19f49f0317abfff),
        (&Pl0000_endPhaseEventFlightUnit.0, 0xd26e32e01ec79c18),
        (&Pl0000_endTraining.0, 0x635fc55b433cedc1),
        (&Pl0000_endVirusMode.0, 0xc963e38059cdf051),
        (&Pl0000_endWeakMode.0, 0x38d4cac2ec708d21),
        (&Pl0000_hasBuddy.0, 0xb360c317a160594f),
        (&Pl0000_initBehindFreeShooting.0, 0xdbdc3b566ea89b24),
        (&Pl0000_isRoboOilFull.0, 0x7ce1e1adc026f80f),
        (&Pl0000_is_electricity_immune.0, 0x39575395567cfebf),
        (&Pl0000_lostRedGirl.0, 0x3be842338095ae26),
        (&Pl0000_offCameraShakeEff.0, 0x2b7dbac5d827683a),
        (&Pl0000_offFlashLight.0, 0x4f424fddd32e0f41),
        (&Pl0000_offFlightUnitMissilePod.0, 0x3eeec06e8222b151),
        (&Pl0000_offTowerMode.0, 0x3e8f416a2b97117b),
        (&Pl0000_onFlashLight.0, 0xda00cd6d2f1f7283),
        (&Pl0000_onTowerMode.0, 0xf8543e9161d4dab1),
        (&Pl0000_set2BBlackOut.0, 0x4e91f18ef3c1bfcc),
        (&Pl0000_set2BDieFilterLv0.0, 0x8d99fc3c5d6912f0),
        (&Pl0000_set2BDieFilterLv1.0, 0x9b1586e309c77c20),
        (&Pl0000_set2BDieFilterLv2.0, 0xdec19312180461e7),
        (&Pl0000_set2BDieFilterLv3.0, 0x53dcc213e83f397),
        (&Pl0000_setAnimationStateAuto.0, 0x2572e55c6c26b54),
        (&Pl0000_setFlightUnitBlack.0, 0xf26ab88222d49fe5),
        (&Pl0000_setFlightUnitWhite.0, 0x37f23ac02eff0dbd),
        (&Pl0000_setForceEmpNoise.0, 0x7ea2b3fd6cc529e),
        (&Pl0000_setStateMosaic.0, 0xf995a37de3153bc8),
        (&Pl0000_setTurnTarget.0, 0xdc038d5c0d98db21),
        (&Pl0000_setUINoiseFilterLv0.0, 0x8f252e3eac37ed61),
        (&Pl0000_setUINoiseFilterLv1.0, 0x922243a68bf3ce71),
        (&Pl0000_setUINoiseFilterLv2.0, 0xc31cf1f47f15e841),
        (&Pl0000_setUINoiseFilterLv3.0, 0x739e7d0a8afeee51),
        (&Pl0000_setUINoiseFilterMax.0, 0xc101c92bc4a52526),
        (&Pl0000_setUIPollutionGaugeLv1.0, 0xdf858fc7c59a0546),
        (&Pl0000_setUIPollutionGaugeLv2.0, 0xa9c7736a9ea00386),
        (&Pl0000_setUIPollutionGaugeLv3.0, 0x5ce9144d3d3f15c6),
        (&Pl0000_setUIPollutionGaugeLv4.0, 0x272af7f016451406),
        (&Pl0000_setUIPollutionGaugeLv5.0, 0x2e1f98a98ae0164b),
        (&Pl0000_setUIPollutionGaugeLv6.0, 0x8ec5af3a55ac4d8b),
        (&Pl0000_setUIPollutionGaugeLv7.0, 0xab831d2f028526cb),
        (&Pl0000_setVirusMode.0, 0x5ac33ca192976f10),
        (&Pl0000_setWalkTarget.0, 0x552a7a4990376fb5),
        (&Pl0000_startLaserKill.0, 0xc217f44f8832e8e8),
        (&Pl0000_startPhaseEventFlightUnit.0, 0x16e26af67c71d),
        (&Pl0000_startPhaseEventFlightUnitNoWep.0, 0xd8ea9b9270fb520d),
        (&Pl0000_startTraining.0, 0xa44def31a0bf9fb1),
        (&Pl0000_startVirusLv1.0, 0xd2e7ab5327d8cf41),
        (&Pl0000_startVirusLv2.0, 0x4c745d4b8127f961),
        (&Pl0000_startWeakMode.0, 0x59efe7f22d866291),
        (&Pl0000_sync_to_hack_target.0, 0x518f06f6d37da0dc),
        (&Pl0000_vMakeParticleTargetInfo.0, 0xac860e03392ab046),
        (&Pl0000_vSetHitStop.0, 0x31c9b97fbb650f72),
        (&PlFaceMask_UpdateVisibilityAndEffects.0, 0x9eea3054b9b87716),
        (&PlParts_HideArmorHeadAndSyncOwner.0, 0x40062aeb197fd9df),
        (&PlParts_ShowArmorHeadAndSyncOwner.0, 0x16ade0a9249ed2a5),
        (&PlParts_UpdateVisibilityFromOwner.0, 0xbfeed043ab181912),
        (&PlaySound.0, 0x3d0d9ae0f663aab6),
        (&PlaySoundWithCharacterSuffix.0, 0x578907568dba32aa),
        (
            &PlayerDataManager_BuildEnemyCategoryRows.0,
            0xb71336b3ad5bdd9,
        ),
        (&PlayerDataManager_BuildEnemyModelList.0, 0xfe66c3f92f43fe8),
        (
            &PlayerDataManager_BuildEnemyRowDetailText.0,
            0xd45076c5e8c00720,
        ),
        (
            &PlayerDataManager_CollapseEnemyCategory.0,
            0x8463eb438ed6dc93,
        ),
        (
            &PlayerDataManager_DespawnEnemyViewerSphere.0,
            0xc8d5644c6d56d6dc,
        ),
        (&PlayerDataManager_ExpandEnemyCategory.0, 0x6e2f12763c42c76e),
        (
            &PlayerDataManager_GetCurrentEnemyModelNameCRC.0,
            0x606ff61e6ffe463,
        ),
        (
            &PlayerDataManager_GetDisplayedEnemyCounter.0,
            0xaa3dea119b9b0aa9,
        ),
        (
            &PlayerDataManager_GetEnemyCategoryRowText.0,
            0xe64bfc5acce99c42,
        ),
        (
            &PlayerDataManager_GetEnemyListUnlockRate.0,
            0x9fd328719fbf6e9c,
        ),
        (&PlayerDataManager_MarkEnemyRowViewed.0, 0xff7a00146b6861e0),
        (
            &PlayerDataManager_RequestDisplayedEnemyAction.0,
            0x274f34bc1b43133f,
        ),
        (
            &PlayerDataManager_RequestEnemyModelUnload.0,
            0x3afabd4a8171a6a7,
        ),
        (
            &PlayerDataManager_RequestEnemyRowModel.0,
            0xfc948d7cd7b3284d,
        ),
        (
            &PlayerDataManager_SelectNextEnemyModel.0,
            0x1fa8c445f34d7fdf,
        ),
        (
            &PlayerDataManager_SpawnEnemyViewerSphere.0,
            0x625a392f05dda473,
        ),
        (
            &PlayerDataManager_UpdateEnemyRowNewFlag.0,
            0x30120c5ac7ec60ff,
        ),
        (
            &PlayerFootPrintManagerImplement_vClearFootprints.0,
            0x6e713f2bb8f6413d,
        ),
        (&PlayerInventoryWithCounters_AddChip.0, 0x2a5d7c58af18438b),
        (
            &PlayerInventoryWithCounters_ApplyChipSetToControlledPlayerAndBuddy.0,
            0x16e36b98daea15f7,
        ),
        (
            &PlayerInventoryWithCounters_ApplyChipSetToPlayer.0,
            0xf5b032a5bae267ed,
        ),
        (
            &PlayerInventory_GetUnlockedHackingStageId.0,
            0xb8423db6ac08b210,
        ),
        (
            &PlayerInventory_HasMultipleChipsEquippedInSet.0,
            0x6f17831e87575262,
        ),
        (&PlayerInventory_HasWeaponAtLevel.0, 0xc54b1564be961d28),
        (
            &PlayerInventory_IsArchiveSlotCategoryHeader.0,
            0x55c86d0a806a6678,
        ),
        (&PlayerInventory_IsFastTravelAvailable.0, 0x38dbd5894b456554),
        (
            &PlayerInventory_IsHackingStageStatusOne.0,
            0xb2b96e963ae61dd4,
        ),
        (
            &PlayerInventory_UnlockChipStorageExpansion.0,
            0x9dfd77d09427fe9c,
        ),
        (&PlayerItemManager_AddItem.0, 0xcb4e0c5b024efca8),
        (&PlayerItemManager_AddItemByName.0, 0x1bf2a76a58a2043a),
        (&PlayerItemManager_AddMoney.0, 0x979b2e7a63754ac),
        (&PlayerItemManager_FindItemSlot.0, 0x96cc3aaa0fd6841e),
        (&PlayerItemManager_FindNearestFeedItem.0, 0xbbed5c49997cfa1),
        (&PlayerItemManager_GetItemCount.0, 0x1920d282312f1d33),
        (&PlayerItemManager_GetItemCountByName.0, 0x18c1537ddaa37d5d),
        (&PlayerItemManager_HasActiveSetItem.0, 0x9133a26661be3466),
        (
            &PlayerItemManager_IncrementItemGetCount.0,
            0x80b18b5f5cbf0d45,
        ),
        (&PreventLastEnemyDeath.0, 0xdb0328a773bed4a6),
        (&PrimAtData_IsOutside.0, 0x8512fc1443600c76),
        (&PrivateVideoCardArray_dtor.0, 0x2c5b36e3927cebc2),
        (&ProjectPointOntoCurve.0, 0x1ac7894ef07def99),
        (&PuidCall.0, 0x544d12ac769882f8),
        (&Puid_create.0, 0xa24e8197fea101c),
        (&QuestManager_clearQuestItem.0, 0x88bdb28465eb2cf5),
        (&QuestManager_getQuestClearRatePrecice.0, 0x87768829f254b3cd),
        (&QuestManager_getQuestClearRateRounded.0, 0x198fa1b631c54768),
        (&QuestTranslateSaveState.0, 0x858e5f336abe608),
        (&RadSystemCore_GetTextureSize.0, 0xa95257afc1b4d55d),
        (&RandomRange_Init.0, 0x14de91c6f7f9fec2),
        (&RandomRange_Roll.0, 0x40ebd7f17e5478c8),
        (&RefreshUnlockedTutorialList.0, 0x75270e10eb582e48),
        (&ReleaseBlitResources.0, 0xd286df2c575d9088),
        (&ReleaseMetaParamHandle.0, 0x715e67b751179333),
        (&RenderBloomChain.0, 0x2f03762a7334b541),
        (&RequestCameraShake.0, 0x1eb0ac69012689a2),
        (&RequestCameraShakePulse.0, 0xcb46fa81f7f04712),
        (&RequestCursorLock.0, 0x7587bea46f92f8d3),
        (&RequestMapGridLoad.0, 0xb7ee2c3079274ac3),
        (&RequestShowCursor.0, 0xdda5c5ddbbd1d903),
        (&RequestSlotRewrite.0, 0x4a312af49fdd7ebe),
        (&RequestTalkMark.0, 0xb3c41e1683b5ee47),
        (&ResetCamera.0, 0xe7dd9677444deed5),
        (&ResetShootingGuns.0, 0xb4d871eabd52d355),
        (&ResolveBoxDropReward.0, 0x70a20b61f45cef5f),
        (&ResolveEnemyDropReward.0, 0x73e7ae2b1ce4644e),
        (&RoomLightWork_Init.0, 0x61d920250d8b2349),
        (&RoomLightWork_ctor.0, 0x9a7278ceb9fb2b6f),
        (&RotateVectorAboutAxis.0, 0xb76ed42af54d8e17),
        (&RouteGraph_FindEnabledNodeById.0, 0x4125c5f4aa689d1f),
        (&RouteGraph_FindNearestNode.0, 0x2b5f20661cc1aed2),
        (&SAPAxis_InsertEndpoints.0, 0x88ae5a8aae6fc3d5),
        (&SaveData_ctor.0, 0xd17737b608a5b916),
        (&ScenarioFlags_set.0, 0xcdaa9aff060b539),
        (&SceneEntityMap_bindEntity.0, 0xc95d9db0780f4911),
        (&SceneEntityMap_contains.0, 0x227071086394ee7f),
        (&SceneEntityMap_puidFromState.0, 0xc5244c1d6bd91a40),
        (
            &SceneEntityMap_signalGlobalStateExcept.0,
            0xc1d3ebf04b138641,
        ),
        (&SceneEntityMap_signalStateExcept.0, 0x2d389112b6ef1f17),
        (&SceneEntityMap_signalStateForAlias.0, 0x8669e27fafb30861),
        (&SceneEntityMap_upsert.0, 0xf48ad22e37a38c9c),
        (&SceneEntitySystem_IsEmpty.0, 0xf2174b729af41c14),
        (&SeqDataWrapper_GetAttackSequence.0, 0xfc0ee894c690e6fe),
        (&SetAllUsersVibrationEnabled.0, 0xce6984fc04efaec4),
        (&SetCursorClientPos.0, 0x17d0e313e4e1640e),
        (&SetGameDifficulity.0, 0x92420882c97ed52b),
        (&SetHapSaveStatePoint.0, 0x60e2db706c7835c5),
        (&SetItemIconRefFlag.0, 0xf54ecf3f962cb0aa),
        (&SetMapFilter.0, 0xb80ea1de44056c54),
        (&SetMinimapZoomScale.0, 0x213111a37f8f133),
        (&SetPadVibrationRunning.0, 0xe8fdefc057b68654),
        (&SetPinnedItemThumbnail.0, 0x89d296854838ad2a),
        (&SetSomeSaveFlagConditionally.0, 0xad445a82f707d3bd),
        (&SetSoundVolume_1.0, 0x37c31e45eaec1e92),
        (&SetUserVibration.0, 0xf9517f2fa8c1e444),
        (&SetWeaponLevel.0, 0x2f272b262c4cc739),
        (&ShaderStruct2_AssignShaderPair.0, 0x8623e93eaf8a24b9),
        (
            &ShortcutPlayableUI_cItemShortcutItem_EndAnim.0,
            0xef6bcd397cf5e2dd,
        ),
        (
            &ShortcutPlayableUI_cItemShortcut_useSelectedItem.0,
            0x93cfd01424be628f,
        ),
        (&ShowMovementTutorialUI.0, 0x7f3b454206fca650),
        (&SkillTable_ComputeChipSlotCost.0, 0xc101202444c2e910),
        (&SkillTable_GetChipCategory.0, 0x6b09731e46449fa7),
        (&SkillTable_GetChipFusionCost.0, 0x708d9270f58c51aa),
        (&SloMoManager_SetLowHealthSlow.0, 0x77f7a1437ae05df3),
        (&SloMoManager_SetPlayerHitSlow.0, 0xb870054468bb2397),
        (&SloMoManager_Start.0, 0xa747f503ce451aa4),
        (&SloMoManager_StartBgmSlow.0, 0xb7208e6dfe651ae0),
        (&SloMoManager_StartFinishSlow.0, 0xa35acf4ab480b073),
        (&SloMoManager_StartNow.0, 0x7c86148fa11d9db8),
        (&SoundSource_IsAlive.0, 0xb346127c17e4cf20),
        (&Sound_GetEffectVolume.0, 0x656abeb5223a19),
        (&Sound_GetIdFromHash.0, 0xfd59b6b01a95eadf),
        (&Sound_GetMusicVolume.0, 0x612596ad2fa7f989),
        (&Sound_GetVoiceVolume.0, 0xebdf953a189c86e9),
        (&Sound_SetSourceWorldPosition.0, 0x182a076c0804452a),
        (&Sound_StopEvent.0, 0x68855bc718e0bde7),
        (&SpawnDropItem.0, 0x30c455c270192495),
        (&SpawnManager_CreateEntity.0, 0x564133f49a417d6c),
        (
            &SpawnManager_FindEntityByObjectIdExcluding.0,
            0x99457909f8bbd2a0,
        ),
        (&SpawnManager_SpawnEntityEx.0, 0x539a34bdef401a17),
        (&SpawnShootingBullet.0, 0x9b14e323c0ad9a02),
        (&SpawnShootingBulletBurst.0, 0xbdd6569c3630ab37),
        (&SpawnSystemDialog.0, 0x7da9b293ec15b1cf),
        (&SquaredEuclidianDistance.0, 0xef1ae6dc488b55db),
        (&StateMachineNodeArray_HasState.0, 0xe58a99ea133336a9),
        (
            &StateMachineNode_PropagateUpdateToChildren.0,
            0x80b61118ca523fdb,
        ),
        (&StopUserVibration.0, 0x2998c0ac1d1bca8f),
        (&StoreLayoutStateFloat.0, 0x5f874e145e95b86f),
        (&Str_AnsiToUtf8.0, 0xa350a6c94c61b75d),
        (&Str_AnsiToUtf8Length.0, 0xb4f28035c1827e22),
        (&TestWinFocusFlags.0, 0xb785da4ea3c430d9),
        (&TextureResourceTree_Insert.0, 0x477eb01a7a1e281a),
        (&UICoreMenuItemBg_SetItemTitleByCrc.0, 0x2d0f3faa4cee22a4),
        (
            &UICoreMenuItemDescription_SetTextByCrc.0,
            0x3a6033ebd3c04fee,
        ),
        (
            &UICoreMenuItemDescription_SetTextByFormat.0,
            0xeb1f4a6aa2892909,
        ),
        (&UICoreMenuItemHead_SetPercentage.0, 0xac6525617410b8ee),
        (&UICoreMenuItemHead_SetSelectable.0, 0x75cb61d95896bfca),
        (
            &UICoreMenuItemLayout_DrawVirtualSelectedAnimation.0,
            0xd724bbdeafca7c4a,
        ),
        (
            &UICoreMenuItemLayout_GetHeadUnderMouse.0,
            0xcb706d7d46e11309,
        ),
        (&UICoreMenuItemLayout_IsHeadSelectable.0, 0x3d852984e7f53a41),
        (
            &UICoreMenuItemLayout_IsMouseClickOnLayoutElement.0,
            0x8968d47f5028221d,
        ),
        (&UICoreMenuItemLayout_ResetHeadsAndShow.0, 0x66ba6cbe15e16e0),
        (&UICoreMenuItemLayout_SetItemCount.0, 0xe46ca4ad5b764468),
        (&UICoreMenuItemScrollBar_DragThumbBy.0, 0x3a8fecb7046fc325),
        (
            &UICoreMenuItemScrollBar_IsMouseOverDownButton.0,
            0xae9908f2270c2d0,
        ),
        (
            &UICoreMenuItemScrollBar_IsMouseOverThumb.0,
            0x2bc126d428aa46d5,
        ),
        (
            &UICoreMenuItemScrollBar_IsMouseOverUpButton.0,
            0xa3f1c25676f035db,
        ),
        (
            &UICoreMenuItemScrollBar_SetDownButtonPressed.0,
            0x4d390b8a1df7b8f5,
        ),
        (&UICoreMenuItemScrollBar_SetRange.0, 0xb25086631195db34),
        (
            &UICoreMenuItemScrollBar_SetThumbDragging.0,
            0x327fc0f1df00016c,
        ),
        (
            &UICoreMenuItemScrollBar_SetUpButtonPressed.0,
            0x6c7ef9608617593,
        ),
        (
            &UICoreMenuItemScrollBar_set_scroll_distance.0,
            0xc7038837910bfdec,
        ),
        (&UICoreMenuItemScrollItem_SetBoxSprite.0, 0x31b9fd1311b50c00),
        (
            &UICoreMenuItemScrollItem_SetLabelByCrc.0,
            0x65283278527a1707,
        ),
        (&UICoreMenuItemScrollItem_SetNewMark.0, 0x851266d6024d65cd),
        (
            &UICoreMenuItemScrollItem_SetNewMarkImmediate.0,
            0x5a97284ea43d87f0,
        ),
        (
            &UICoreMenuItemScrollMenu_GetHoveredItemIndex.0,
            0x1f605277f6c2602e,
        ),
        (
            &UICoreMenuItemScrollMenu_GetItemHoveredByMouseMove.0,
            0x1305cbec52704dfe,
        ),
        (
            &UICoreMenuItemScrollMenu_IsMouseOverAnyItem.0,
            0x52301b71528241f7,
        ),
        (
            &UICoreMenuItemScrollMenu_PlayScrollAnimFromFraction.0,
            0xa8f6ab9238417b65,
        ),
        (
            &UICoreMenuItemScrollMenu_PoseScrollAnimAtFraction.0,
            0x452cf2e61cd2d4ba,
        ),
        (&UICoreMenuItemScrollMenu_ResetItems.0, 0xecce2255530f0ad8),
        (
            &UICoreMenuItemScrollMenu_ResetItemsAboveBelow.0,
            0x588f547ac2a82376,
        ),
        (
            &UICoreMenuItemScrollMenu_SetSelectedItem.0,
            0xbdf2775be259a689,
        ),
        (
            &UICoreMenuItemScrollMenu_SetVisibleItemCount.0,
            0x98fcf14c97ac1968,
        ),
        (
            &UICoreMenuItemScrollMenu_StopScrollAnimation.0,
            0x7e8badb419680b39,
        ),
        (&UICtrlImplPool_FreeCompleted.0, 0x6f548dc9a9db158f),
        (&UICurrentList_DestroyAllWorks.0, 0x634478131c315ed7),
        (&UICurrentList_FreeCompleted.0, 0x96e2817b28f2d094),
        (
            &UIDataMenuManager_BuildWeaponStoryRows.0,
            0x6a1de717b6014660,
        ),
        (&UIDataMenuManager_EnterEnemyModelView.0, 0xa3a9e7106cb88d56),
        (
            &UIDataMenuManager_FillWeaponStoryPanel.0,
            0x2e96b2b420017edd,
        ),
        (
            &UIDataMenuManager_IsListDownArrowClicked.0,
            0x1d9ba6b0275c07b0,
        ),
        (
            &UIDataMenuManager_IsListUpArrowClicked.0,
            0x1798b670de3984e4,
        ),
        (&UIDataMenuManager_ScrollListDown.0, 0x944463feb5c3a377),
        (&UIDataMenuManager_ScrollListUp.0, 0xfcf487d185454bd0),
        (
            &UIDataMenuManager_UpdateDetailTextScroll.0,
            0x42da5615f67e2c0d,
        ),
        (&UIDataMenuManager_WasCancelClicked.0, 0x8e01ce73a54a9f09),
        (&UIDataMenu_ConfirmNovel.0, 0x4f6cfb1f4a6462a1),
        (&UIDataMenu_ConfirmPictureBook.0, 0x15531efa8e68e2f6),
        (&UIDataMenu_GetFishCollectionRate.0, 0xdf23c0dc0325d64e),
        (&UIDrawTextOnButton.0, 0xe2f5d66408da6f83),
        (&UIEtcHudManager_AddHpGaugeRequest.0, 0xaa847323938108c9),
        (&UIGlobalFilterData_EnalbeFilterByFlag.0, 0xcffdacdd7b53d589),
        (&UIGlobalFilterData_ResetFilter.0, 0xd218d5a635c498a4),
        (&UIManager_SetGroupEnabled.0, 0x646c86f483128e0a),
        (&UIMapIcon_MarkerManager_ClearWaypoint.0, 0x5b4828ee08f5b6c7),
        (
            &UIMapIcon_MarkerManager_LoadWaypointFromSaveData.0,
            0x6859f18ebd4394ea,
        ),
        (
            &UIMapIcon_MarkerManager_RefillMinimapBucketsFromProgress.0,
            0x10336feb40fe7b14,
        ),
        (
            &UIMapIcon_MarkerManager_UpdateWorldMapTravelPoints.0,
            0xcd5890078b54b7c0,
        ),
        (&UIMiniMapManager_CanShow.0, 0x2a9db73e6874ec85),
        (&UIOptionMenuItemCategory_ctor.0, 0x8d7d4d511bb74e58),
        (&UIOptionMenuItemCategory_dtor.0, 0x320e9c69292bbbe4),
        (&UIOptionMenuItemHead_SetEnabled.0, 0xfc1a41edfa78096b),
        (&UIOptionMenuItemHead_SetLabel.0, 0xbda61713cc75cccc),
        (&UIOptionMenuItemHead_SetSliderValue.0, 0x2fa85ed570926cbd),
        (&UIOptionMenuItemHead_SetWidgetType.0, 0x9f218ac9ec83ba5b),
        (&UIOptionMenuItemHead_ShowSliderBar.0, 0x4f2a182af70841ca),
        (&UIOptionMenu_SetRowCount.0, 0x3c85fd167660bb2f),
        (&UIOptionMenu_SnapCursorToSlot.0, 0x7f62c15bfa3495f0),
        (
            &UIPauseMenuItemDataDetailsWindow_HidePicture.0,
            0x1bf70a221d776490,
        ),
        (
            &UIPauseMenuItemDataDetailsWindow_LayoutText.0,
            0xb5d8e5205f341545,
        ),
        (
            &UIPauseMenuItemDataDetailsWindow_SetHasPicture.0,
            0xdd3fd808421a6457,
        ),
        (
            &UIPauseMenuItemDataDetailsWindow_SetItemPicture.0,
            0x67b91295748b8af9,
        ),
        (
            &UIPauseMenuItemDataDetailsWindow_SetPictureModeText.0,
            0x528e45e4d2a0e4d8,
        ),
        (
            &UIPauseMenuItemDataDetailsWindow_SetSubtitleByCrc.0,
            0x182f9bb2fa88d035,
        ),
        (
            &UIPauseMenuItemDataDetailsWindow_SetText.0,
            0xaacbbf2af55565fb,
        ),
        (
            &UIPauseMenuItemDataDetailsWindow_SetTextByCrc.0,
            0x1a2666af1a6593b8,
        ),
        (
            &UIPauseMenuItemDataDetailsWindow_SetTitleByCrc.0,
            0x59989f43cacf6a4d,
        ),
        (
            &UIPauseMenuItemDataDetailsWindow_ShowCapturedPicture.0,
            0x1096a07a1e18dfba,
        ),
        (
            &UIPauseMenuItemDataModelViewTitle_SetTitle.0,
            0x8d23935f068e45e4,
        ),
        (
            &UIPauseMenuItemWeaponStory_SetDisplayMode.0,
            0xb81a254bcc343e64,
        ),
        (
            &UIPauseMenuItemWeaponStory_SetStoryTexture.0,
            0x71d18c90d249e505,
        ),
        (&UIPauseMenu_ResetItemTitle.0, 0xf0540dcddb1362d8),
        (&UIPhaseEventList_SetSubtitleVisible.0, 0xf8c38001fabfd94f),
        (
            &UIPhaseEventList_SetSubtitleVisibleAnimated.0,
            0x323e5beb54718bcf,
        ),
        (&UIPlHudManager_QueueGoldNotice.0, 0x3b81073b8cee9a97),
        (&UIReadRequest_Begin.0, 0x34dbc1838ec3c0b2),
        (&UIReadRequest_Commit.0, 0xa70c2444363b3012),
        (&UIReadRequest_IsPending.0, 0xc7b34322d851ebf2),
        (&UIReadRequest_RequestLoadByIndex.0, 0xed6fd46a6ff10082),
        (&UIRenderShopTitelHash.0, 0x16b590787dce5d79),
        (&UISettingsMenuManager_EnterCategory.0, 0x6dbc9f815b3e1280),
        (
            &UISettingsMenuManager_RefreshVisibleRows.0,
            0x4e2005574bc87612,
        ),
        (
            &UISettingsMenuManager_UpdateRowHelpText.0,
            0x7fd9b1adec01cf8e,
        ),
        (
            &UISettingsMenuManager_WasCancelPressed.0,
            0xd83a36e847ec2693,
        ),
        (
            &UISettingsMenuManager_WasDecidePressed.0,
            0xcb62fef6f5f1ccd8,
        ),
        (&UISettingsMenuManager_WasDownPressed.0, 0x856e91b018f4fdc2),
        (&UISettingsMenuManager_WasUpPressed.0, 0xb6f56381f9ad39af),
        (&UIShopMenu_CalcDiscountedItemPrice.0, 0x15c1e064e8ded314),
        (&UIShopMenu_CanTransactItem.0, 0x7f94f87d218f5210),
        (&UIShopMenu_CanUpgradePod.0, 0xc7fef2f511d62b87),
        (&UIShopMenu_CanUpgradeWeapon.0, 0xe46790c8585a488c),
        (&UIShopMenu_GetMaxAffordableBuyCount.0, 0xaab4ea89f7a3d0ee),
        (&UI_File_Reader_Load.0, 0x44a67ae23786a7b2),
        (&UI_File_Reader_LoadMessageData.0, 0x1a5243db703e927c),
        (&UI_File_Reader_LoadTextureAtlas.0, 0x94de5f31cdec30ea),
        (&UI_File_Reader_Sync.0, 0xd4ab89875b9c4e9),
        (&UI_Resource_RegisterUIEntry.0, 0x74b98bff64b1a2f6),
        (&UnloadItemThumbnail.0, 0xeddb803f7f812f2d),
        (&UnloadMapMaybe.0, 0xe12c45dd2301d64e),
        (&UpdateHudElementVisibility.0, 0xaff8dc64e2bb935f),
        (&UpdateShootingGuns.0, 0x94acaf29909060ad),
        (&UpdateShootingLaser.0, 0x7f208def82eabf6d),
        (&UpdateShootingLaserWeave.0, 0xee448b18a09bc35e),
        (&UpdateShootingWeaveAndFire.0, 0xbd9dd14ed04c99f1),
        (&Vector_Add.0, 0x1322532003f5b583),
        (&WasNavigationDownPressed.0, 0x871b8f3aba4fc73c),
        (&WasNavigationDownPressedNotAtEnd.0, 0x44e1aef532008d89),
        (&WasNavigationLeftPressed.0, 0x13e700a73ede73b9),
        (&WasNavigationRightPressed.0, 0x80f6f5bd65782649),
        (&WasNavigationUpPressed.0, 0xdb5af2cad8b8de26),
        (&WasNavigationUpPressedNotAtStart.0, 0x486ae7e0ff5290b6),
        (&WeaponInfoTable_GetWeaponCategory.0, 0xbca384573e62019e),
        (
            &YorhaManagerImplement_vAlertYorhaUnitsAtPos.0,
            0xea6801fa48ea8111,
        ),
        (
            &YorhaManagerImplement_vFindNearestUnit.0,
            0xc51b6b7646e16615,
        ),
        (
            &YorhaManagerImplement_vPruneInvalidEntities.0,
            0x5e2a8dba5f360da8,
        ),
        (&_Matrix4x4f_SetTranslation.0, 0xf7d103da579acc2f),
        (&__libm_sse2_sincosf_.0, 0xdee34ecfb14844f8),
        (&_cUIParts_dtor.0, 0x4bb80fd2dd6811b1),
        (&_free_base.0, 0x1cff9ac6116b49c2),
        (&_purecall.0, 0x3fadb051d8263637),
        (&acquireItem.0, 0xf20f219c9bfede16),
        (&addPlayerExp.0, 0xaa717ed758147302),
        (&allocate.0, 0xae5072b90607b741),
        (&app_EntityLayout_GetByID.0, 0xdab9f187492a0353),
        (&app_EntityLayout_GetState.0, 0x4d470784a288c70e),
        (&app_EntityLayout_ctor.0, 0x7985e2db7be59e81),
        (&app_EntityLayout_get_by_scene_id.0, 0xc9b2f546795671de),
        (&app_Puid_Read.0, 0x5cc88fc2b9663811),
        (&app_Puid_Write.0, 0x79b703495feaa2bc),
        (&app_area_BoxArea_ctor.0, 0x95dffc8840ff3f7d),
        (&app_quest_Loader_LoadQuests.0, 0x744910bea347eed),
        (&app_quest_Loader_request.0, 0x330e70956961a689),
        (&app_quest_Loader_terminate.0, 0x2dc5491d83b0e67f),
        (&areQuestStageConditionsMet.0, 0x64817a47d89c5f98),
        (&cAtHit_InsertInAtHitsInWorldMaybe.0, 0x2d457c22f273822b),
        (&cAtHit_setParams.0, 0x4879fa8ec73956b4),
        (&cBinaryXml_read.0, 0xa4b1e512abe3b5f9),
        (&cBoundingBox_overlapsOther.0, 0xe16a1691d5764c7b),
        (&cCameraApp_ApplyUpVectorRotations.0, 0xd412baed87f5a86d),
        (&cCameraApp_SyncViewangles.0, 0x51764d9856ae73b3),
        (&cCameraApp_SyncViewanglesAndDistance.0, 0x95517cf8a394a559),
        (&cCameraGame_Default.0, 0x9aaeee3b9b6c47f3),
        (&cCameraGame_FreezeCamera.0, 0xa29e9b9ae83fb986),
        (&cCameraGame_GetSpectatedUnit.0, 0x4f3c040e58c00cab),
        (&cCameraGame_IsBossCameraLimitActive.0, 0xe29cd50d8e7560a7),
        (&cCameraGame_IsShootingTopFixed.0, 0xafafaba001c99e11),
        (&cCameraGame_IsTopDownView.0, 0xc5cee6116bc9d3b1),
        (&cCameraGame_RequestCameraReset.0, 0x2ba336334f0dcae1),
        (&cCameraGame_RequestLookAt.0, 0xaf3266c687d03348),
        (&cCameraGame_SetAnimCamera.0, 0xc84b6307e102113c),
        (&cCameraGame_SetBaseMatrixOverride.0, 0x9f53e4910ba8c80c),
        (&cCameraGame_SetCameraMode.0, 0x5a155d045ac9e933),
        (&cCameraGame_SetCameraParamsForObj.0, 0x11518f369227015),
        (&cCameraGame_SetDistanceOverride.0, 0x98093627d1ab282b),
        (&cCameraGame_SetFovOverride.0, 0x436f89b817e1846),
        (&cCameraGame_SetInterpSpeedOverride.0, 0xb412f147ae402966),
        (&cCameraGame_SetOffset.0, 0xfaabab9ffde52d4a),
        (&cCameraGame_SetPathCameraInterpRate.0, 0xdbb03471757b6d6c),
        (&cCameraGame_SetPositionOverride.0, 0x6fb3778fbf540ebc),
        (&cCameraGame_SetSpectateTarget.0, 0x2f1ef2cf25504dc6),
        (&cCameraGame_SetTargetOffsetOverride.0, 0xc85b2ce27fdece16),
        (&cCameraGame_SetTargetOverride.0, 0xc82a275086333cab),
        (&cCameraGame_SetUpOverride.0, 0xd20e030a3ae8e16b),
        (&cCameraGame_SetViewAngleXMax.0, 0xa72608d69716abeb),
        (&cCameraGame_SetViewAngleXMin.0, 0x6ac9b8f62d44068b),
        (&cCameraGame_SetViewAnglesOverride.0, 0x6b4a3d1d957761bb),
        (&cCameraGame_SyncSpectatedUnitYaw.0, 0x616f718ca356acfa),
        (&cCameraGame_TransformCameraByMatrix.0, 0xedbec32ee6bbafcf),
        (&cCameraGame_UpdateOrbitViewer.0, 0x49f554356f2438d6),
        (&cCameraInstance_GetFOV.0, 0x4c5535d34313f8c0),
        (
            &cCameraInstance_auto_calc_inverse_view_proj.0,
            0xddc59f3a9a137688,
        ),
        (
            &cCollisionDataObjectImpl_RegisterCollision.0,
            0x9db3abcdd974074f,
        ),
        (
            &cCollisionDataObjectImpl_SetCollisionEnabled.0,
            0xeb16f7ef131a3e24,
        ),
        (&cCollisionDataObjectImpl_SetUnload.0, 0xd2cb91a62739b152),
        (&cComputeBufferHandle_Recreate.0, 0x30fcda587416347d),
        (&cConstantBufferSlot_FreeOwned.0, 0x10ee69e6212be7dc),
        (&cConstantBufferSlot_FreeOwned_1.0, 0x78ddf151c6e7dd9c),
        (&cConstantBufferSlot_Init.0, 0x8cf0a9c6efac1dbb),
        (&cD3DBufferWrapper_Release.0, 0xcb49069b5646bb92),
        (&cDmgHitWk_ClearAtHitHitFlag.0, 0x9d740cdd5bc061b2),
        (&cDmgHitWk_GetAtHitIfActive.0, 0x888f4e4a0ba8b6b3),
        (&cEsp_RaycastSegmentPos.0, 0xd9a6f78c1cc27532),
        (&cEsp_RaycastSegmentPosNormal.0, 0xbd0a306c3a994a89),
        (
            &cGraphicsRenderContext_BindCameraConstantBufferToStage.0,
            0x206f26ed6081d24,
        ),
        (
            &cGraphicsRenderContext_BindConstantBuffer.0,
            0x4a753ac2397a3f77,
        ),
        (
            &cGraphicsRenderContext_BindRenderTarget.0,
            0x6276ef88a40cc71d,
        ),
        (
            &cGraphicsRenderContext_BindSingleRenderTargetWithDepth.0,
            0xf46a55c9722f0e57,
        ),
        (
            &cGraphicsRenderContext_CaptureScreenToTexture.0,
            0x6e9780fe70c0d793,
        ),
        (&cGraphicsRenderContext_ClearTextureSrv.0, 0xb354dcf5121bbcd),
        (
            &cGraphicsRenderContext_CopyDepthToTexture.0,
            0x196f24f5bb5d4874,
        ),
        (&cGraphicsRenderContext_DrawPrimitives.0, 0xda9a1a7294bbcb8),
        (&cGraphicsRenderContext_SetBlendState.0, 0xd840393ba9b0880),
        (
            &cGraphicsRenderContext_SetDepthStencilState.0,
            0xf86f8bd988e0699b,
        ),
        (
            &cGraphicsRenderContext_SetRasterizerState.0,
            0x7b0c0754113b591b,
        ),
        (&cGraphicsRenderContext_SetShaderPair.0, 0xa05b70b263729cf5),
        (&cGraphicsRenderContext_SetTextureSrv.0, 0xe9f4d6c57e15533a),
        (&cGraphics_CreateRenderTargetTex.0, 0x13e84805b95ddfa),
        (&cHeapInfo_destroy.0, 0x8c31a4ab970b00ac),
        (&cHeapInfo_free.0, 0xd0e80754dde8041b),
        (&cHitPrim_RecalcWorldPositions.0, 0xa5482ebb3d7d7e9c),
        (&cLightApplyScale_ctor.0, 0x2520ee4a33050c18),
        (&cLightDataMinimum_ctor.0, 0x618c931a0472cd8),
        (&cLightSaveWork_ctor.0, 0x54324d349b72e14f),
        (&cMesh2Info_SetAllMeshVisibility.0, 0xa214ffdc60fa1045),
        (&cModelBoneInfo_GetBone_nParts.0, 0xf9127d477991c411),
        (&cModelDataNode_TreeInsert.0, 0x29ce152c9ccd26e3),
        (&cModelData_GetMeshIndexByName.0, 0xcb3868ed815911a1),
        (&cModelData_ctor.0, 0x58c4bcc481291537),
        (&cModelData_load_from_wmb.0, 0xa30df9b1e045ae5f),
        (&cModelExtendedWork_GetOwnerObjId.0, 0x32db48973ed2e23),
        (&cModel_GetMainBone.0, 0x48919c4c00657c24),
        (&cObjHit_DoCollision.0, 0x4e104233a78215ec),
        (&cObjHit_InitCapsule.0, 0xecb60691741d323e),
        (&cObjHit_IsCollisionActive.0, 0x3a8f2d646f156cd9),
        (&cObjHit_ctor.0, 0xab1fc942cbb96f36),
        (&cObjHit_dtor.0, 0xac3a6bfaa5c6aac8),
        (&cObjReadManager_GetReadInfo.0, 0xa8f40151af44330),
        (&cObjReadManager_getData.0, 0x67f23433c70c204b),
        (&cObjReadManager_isReadEnd.0, 0x5c6af48de1aae083),
        (&cObjReadManager_requestEnd.0, 0xb906e3cf8a741234),
        (&cObjReadManager_requestStart.0, 0xc894865eccc74d22),
        (&cObj_ApplyObjectParams.0, 0xe9acde46c568e555),
        (&cObj_ClearLayoutUserSlotBits.0, 0x61a5844ca587dd8d),
        (&cObj_GetScaledFrametime.0, 0x837740890f669e30),
        (&cObj_SetAnimBlendPoint.0, 0xba4d6ac665e429ed),
        (&cObj_lerp_turn_towards.0, 0xe72de9b1541bbb95),
        (&cObj_terminate.0, 0xb5c48e79a73a4872),
        (&cRenderTargetRequest_Ctor.0, 0x2939de5464202f74),
        (&cRenderTargetRequest_SetTarget.0, 0xe7eba0971ff2b7b4),
        (
            &cSelectCubeTexManager_UploadCubeMapSlots.0,
            0xe824d6b61329e3d1,
        ),
        (&cShaderLibrary_FindPixelShader.0, 0x3df6858fe73de8d4),
        (&cShaderLibrary_FindVertexShader.0, 0x21a7fc62ee8c52a1),
        (&cShaderLibrary_InitMaps.0, 0x445d578b4bc16bcc),
        (&cShaderLibrary_LoadShader.0, 0x1b00072df9e4a2cd),
        (
            &cTargetSizeConstants_BuildTargetSizeConstants.0,
            0x2029cc9556bf587,
        ),
        (&cTextureLookupNode_Destroy.0, 0x896676ce3e1f58e4),
        (&cTextureLookupTable_Insert.0, 0xf0a76dcb1ebaadf0),
        (&cTextureViews_dtor.0, 0x9181cb21489830b3),
        (&cUICtrlImpl_PlayAnimationImpl.0, 0xdc695ff9ec035c4e),
        (&cUICtrl_GetLinkedCtrlImpl.0, 0x97168f90294aeab9),
        (&cUICtrl_GetPartByIndex.0, 0x1b407995fcb5b4d2),
        (&cUICtrl_HasAnimation.0, 0x586a51497cc5f08e),
        (&cUICtrl_IsAnimationDone.0, 0x734a7405c7756723),
        (&cUICtrl_IsNotReady.0, 0xfcbcb2f9fbc0d4b2),
        (&cUICtrl_PlayAnimation.0, 0x5b6bc969215731f4),
        (&cUICtrl_SetChildEnabled.0, 0x4cb88850b611ad99),
        (&cUICtrl_SetSortLayerRecursive.0, 0x38a15247de1e9a54),
        (&cUILayerMessage_LoadStringByHash.0, 0x8e95f6cad5f05b03),
        (&cUILayerString_SetText.0, 0x35f3e3e45efde17a),
        (&cUIMessageWindow_vIsBlockedByFade.0, 0x30a5c219af49c7e1),
        (&cUIMessageWindow_vIsWorkActive.0, 0xb3bd339958901515),
        (&cUIMessageWindow_vSetWindowAlpha.0, 0x544b22ddc6698404),
        (&cUIParts_GetBoundingRect.0, 0x7c7211612580027),
        (&cUIParts_GetExtensionByTypeId.0, 0x3d4e8e624a844d48),
        (&cUIParts_GetImageDisplaySize.0, 0xa9658ffe3b753dc3),
        (&cUIParts_LoadStringByHash.0, 0x870371d179299d70),
        (&cUIParts_PropagateSortLayer.0, 0x7884e8e8a0f8f15d),
        (&cUIParts_RenderSTRMsgDynamic.0, 0xeaf217bf75f5dd7c),
        (&cUIParts_RenderTXTMsgDynamic.0, 0x6c09e4e52457dedb),
        (&cUIParts_SetMSGTextByCRC.0, 0x4a66be65c580a22f),
        (&cUIParts_ctor.0, 0xfe4c39ea6944d562),
        (&cUIParts_dtor.0, 0x6535a3cb38e31ef),
        (&cUIRect_IsMouseInside.0, 0xd29b463645f5963),
        (&cUIWork_Destroy.0, 0x82b452bc97b5d3f5),
        (&cVec4_FromXYZW.0, 0xf6448459dde8d22c),
        (&cVec4_Normalize.0, 0x4a4655ca3edbb957),
        (&cVec4_RotateAboutX.0, 0xe009590616505dbd),
        (&cVec4_RotateByDegrees.0, 0x2678046ddb5b924d),
        (&cVec4_Scale.0, 0x9085d7a57b9ac603),
        (&cVec4_TransformDirection.0, 0x2f73a75d3f6495d3),
        (&cWetObjectManager_SetWetLevel.0, 0xd1b11138940346a2),
        (&cWetObjectManager_UnregisterEntity.0, 0x5ee26b0d48f3db9a),
        (&cXmlBinary_Destructor.0, 0x817de911a1cad6fe),
        (
            &cXmlBinary_GetAttributeValueStringAnsi.0,
            0xb1371028ccd5bed5,
        ),
        (&cXmlBinary_GetNodeValueStringAnsi.0, 0x2536c1cba0f20218),
        (&cXmlBinary_Initialize.0, 0x7f4e4ec64506d440),
        (&cXmlBinary_ctor.0, 0xeb17cb0ae74429dd),
        (&call_background_music.0, 0x12d55b3ce8e3e28d),
        (&compute_per_slot_budget.0, 0x52a1567bbc34f02b),
        (&control_pl0000_entities_by_handle.0, 0xff2bc27d32e44e19),
        (&cosf.0, 0xa57692f597bff4de),
        (&crc32.0, 0x7c96aacf198de997),
        (&createRotationMatrixFromAxisAngle.0, 0x200ccfbab202aeff),
        (&criCpkTocInfo_GetNumFiles.0, 0xe93c24511821a324),
        (&criFsBinder_Find.0, 0x51a871cad862813),
        (
            &criFsBinder_GetContentsFileInfoByIndexForInternal.0,
            0x2efc4c2128fafcb9,
        ),
        (&crifsbinder_getBinderFromBID.0, 0x723a8ca6af22cce),
        (&define_module.0, 0x6c89445904aef999),
        (&eObj_IsBgd.0, 0xe1612dc4f21a38e0),
        (&format_dialog_body.0, 0x53e9117bb9a248a),
        (&getQuestIndexFromProgressInfo.0, 0xa308349f9ee316fd),
        (&get_physics_file_from_dat.0, 0x70221d66cd898aac),
        (
            &hap_ActionAreaMixin_GetTypeID_ActionAreaMixin.0,
            0xfbf4bf6dd807c961,
        ),
        (&hap_ActionAreaMixin_ParseArea.0, 0x38433c54feb68e3e),
        (&hap_ActionAreaMixin_vFree.0, 0xc5b7e64906f60cf4),
        (&hap_ActionAreas_Default.0, 0xba7b1dd381e004a9),
        (&hap_ActionAreas_IsHit.0, 0x48b60161e4e9a795),
        (&hap_ActionAreas_ParseAreas.0, 0x3e3fd1e814705250),
        (&hap_ActionCreateMixin_GetTypeID.0, 0x26dcb9a17bd9fee1),
        (&hap_ActionVariablesMixin_Parse.0, 0xda8f458e700cae95),
        (&hap_Action_Reset.0, 0x3527f255d8075f3),
        (&hap_Action_isEnabled.0, 0xcd6c65f0a2f274b5),
        (&hap_Action_set_state_by_key_value.0, 0x64774b6b26da8a7d),
        (
            &hap_BezierCurveMixinT_lt_hap_BezierCurveAction_MyNode_gt__Parse.0,
            0xb2892e566f443e0b,
        ),
        (&hap_BezierCurveMixin_dtor.0, 0xb35bd23447022fb3),
        (&hap_ConditionMixin_dtor.0, 0x392ae09870378a2d),
        (&hap_DocumentSystem_rebuild_fully.0, 0x1c7f6e1f07ad8f6),
        (&hap_EntityLayoutAction_Allocate.0, 0x3f3182068ef5511a),
        (&hap_EntityLayoutsMixin_vGetTypeID.0, 0x694d1f9b00963eee),
        (
            &hap_FastTravel_ResolveTravelPointTransform.0,
            0xbf83b9bc8d28608,
        ),
        (&hap_FastTravel_transporterIsEnabled.0, 0x78c905c87eceeacf),
        (&hap_FastTravel_travel.0, 0xc008f90ee8adb600),
        (
            &hap_GroupImpl_applyTokenCategoryConditions.0,
            0x6e62114655c287c0,
        ),
        (&hap_GroupImpl_isEnabled.0, 0xd9871dd38d8d56fe),
        (&hap_Hap_CleanupAllActions.0, 0xa49472fcbbee037),
        (&hap_Hap_CleanupAllGroupContent.0, 0x56bb78cc7ce63f9a),
        (
            &hap_Hap_DocumentRecordNode_ParseChildSection.0,
            0xea3e966d5677132c,
        ),
        (&hap_Hap_DocumentRecord_ParseDoc.0, 0x8b35cc67655a897b),
        (&hap_Hap_DocumentRecord_vFree.0, 0xd642559495ad2bda),
        (&hap_Hap_create_action_on_parse.0, 0xbacfbd299956b48d),
        (&hap_Hap_is_enabled.0, 0xd271d7b41210a8de),
        (&hap_Hap_read_hap_doc.0, 0x78e1b7b89f20b9e6),
        (&hap_Hap_write_hap_doc.0, 0xbc05c86135bc7288),
        (&hap_LocationMixin_Default.0, 0x5b3792ae90856ae8),
        (&hap_LocationMixin_ParsePosRot.0, 0x4783132defe7091f),
        (&hap_LocationMixin_vFree.0, 0xbb6cf097f42f5504),
        (&hap_MetaParamMixin_Parse.0, 0x5cf7a5e1b3d64b37),
        (&hap_MrbValueToPuid.0, 0x6577a8b1643732e6),
        (&hap_MultiConditionMixin_Parse.0, 0x9542556e8a03c7e1),
        (&hap_MultiConditionMixin_dtor.0, 0x38c117241ba9a10e),
        (&hap_PhaseEventAction_stop.0, 0x37e3bdac591e6f17),
        (&hap_PuidCondition_check.0, 0x8de32d5cef4e88ed),
        (&hap_SignalManager_has_signal.0, 0x354fc6e6d94cb7a5),
        (&hap_SignalManager_signal.0, 0xe8013d4da6524607),
        (&hap_SignalManager_try_add_signal.0, 0xd11feff5a63c10a6),
        (&hap_Signal_arr_free.0, 0xcd0868fcec44810a),
        (&hap_State_Copy.0, 0x35b96db536104f33),
        (&hap_State_init_state_by_crc.0, 0x4a9528fb6965f476),
        (&hap_System_ClearGameState.0, 0xc5108b6c56d8f574),
        (&hap_System_IsGroupLoading.0, 0xd04273d7ebe68d1e),
        (&hap_System_get_action_by_id.0, 0xf39d62d8ec109df5),
        (&hap_System_reset_haps.0, 0xb5b521ff4f084887),
        (&hap_VariantMap_ctor.0, 0xb1902712facbe689),
        (&hap_VariantMap_dtor.0, 0x65f0924175d89b6b),
        (&hap_VariantMap_put.0, 0x7a09ab626ab4f59a),
        (
            &hap_detail_DocumentArchiveZ_ExtractSerializedString.0,
            0x83ecf94c3ad551c3,
        ),
        (
            &hap_detail_DocumentArchiveZ_GetActionElementAttribute.0,
            0x2dd01aa66bb21bab,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadAreaElement.0,
            0xbc69a36656871600,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadBoolElement.0,
            0x4f21d31d5cc6104d,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadConditionElement.0,
            0x76946bbd0eb20251,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadFloatElement.0,
            0xd6b10990faf66290,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadHashedStringElement.0,
            0x2a217b297923cd51,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadIdElement.0,
            0xb00740cd91d1401,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadIntElement.0,
            0x70c1f2e429b247aa,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadLocationElement.0,
            0x7aa79710af5e0efa,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadMultiConditionElement.0,
            0xd9675240556bf390,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadPuidElement.0,
            0x88e1447e76456cad,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadScriptElement.0,
            0x6b7a9fa7a7f01266,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadStateBody.0,
            0xc4f68b46a9bd056d,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadStateElement.0,
            0x3b29eefcc8222dfb,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadTextIntoHashedString.0,
            0x54714865d00ca4ce,
        ),
        (
            &hap_detail_DocumentArchiveZ_ReadVector.0,
            0xa716e8bada032c85,
        ),
        (&hap_novel_Player_Create.0, 0x7ec0fa6a8ba888cc),
        (&hap_novel_Player_Tick.0, 0xcef8349f8f5153e1),
        (&hap_scene_state_SceneStateSystem_has.0, 0xc90846d1d8af21a2),
        (
            &hap_scene_state_SceneStateSystem_has_2.0,
            0xe8995d32af026b51,
        ),
        (
            &hap_scene_state_SceneStateSystem_rebuild.0,
            0x6d15d3629003936b,
        ),
        (
            &hap_scene_state_SceneStateSystem_reset.0,
            0xab34e5f313a3ef09,
        ),
        (&hap_scene_state_SceneStateSystem_set.0, 0xc0bdaca797c2ac63),
        (
            &hap_scene_state_SceneState_AddToActiveStates.0,
            0x902b5e052023e694,
        ),
        (
            &hap_scene_state_SceneState_GetSceneStateCombinedByCRC.0,
            0xa87debbac9f441d4,
        ),
        (
            &hap_scene_state_SceneState_exists_check.0,
            0x54f599746ca8ea86,
        ),
        (&hasReachedSubPhase.0, 0xdbf2828338b86849),
        (&initializeFadeAnimation.0, 0x1381f412f064a58c),
        (&isCurrentSubPhase.0, 0xb9c671a92f486c58),
        (&isHackingBgObjId.0, 0x6d0d72c1a980edc0),
        (&isItemRequiredByActiveQuest.0, 0x20e993f4337b3a4d),
        (&isQuestCompletable.0, 0x98a33ec8df006f06),
        (&isSubPhaseInRange.0, 0x75af40bdfb7a43c9),
        (&kh_get_iv.0, 0xc1858bb31ac520e9),
        (
            &lib_DynamicArray_lt_hap_ActionVariable_gt__Insert.0,
            0x1f693b44da1e73c9,
        ),
        (
            &lib_DynamicArray_lt_hap_Action_ptr_hap_configure_Allocator_gt__ResetArray.0,
            0x90c583a83d87a459,
        ),
        (
            &lib_DynamicArray_lt_hap_BezierCurveAction_MyNode_gt__dtor.0,
            0xf58c9ff448a126d7,
        ),
        (&lib_HashedString_AssignReference.0, 0x40739f32fa062b1a),
        (
            &lib_HashedString_GetActionStateStringByCrc.0,
            0x11b7b25ecc4570d1,
        ),
        (
            &lib_HashedString_InsertStringToHashMap.0,
            0xc3101aad82611a9a,
        ),
        (&lib_HashedString_ReleaseHashedString.0, 0x663e3c598b8c5c4),
        (
            &lib_message_slot_MessageSlot_Emit_Void.0,
            0x403ebe022584253c,
        ),
        (
            &lib_message_slot_MessageSlot_Emit_VoidBool.0,
            0x4500ec5cd49927b1,
        ),
        (
            &lib_message_slot_MessageSlot_Emit_VoidFloatInt.0,
            0x4a8b9d269ed7001b,
        ),
        (
            &lib_message_slot_MessageSlot_Emit_VoidRef.0,
            0x5e292bbb939c574b,
        ),
        (
            &lib_message_slot_SlotRegistryList_DisconnectOwner.0,
            0xad7db3a392fcd21a,
        ),
        (&lib_message_slot_SlotRegistryList_Get.0, 0xe6cfb82b28733b51),
        (
            &lib_message_slot_Slot_AddListener_Void.0,
            0x4eedb851c9283e1e,
        ),
        (
            &lib_message_slot_Slot_AddListener_VoidBool.0,
            0x6d10bf7d8ce7978f,
        ),
        (
            &lib_message_slot_Slot_AddListener_VoidFloatInt.0,
            0xdf015aa82631b46b,
        ),
        (
            &lib_message_slot_Slot_AddListener_VoidRoomReadInfo.0,
            0xcfc505a17f8c7410,
        ),
        (
            &lib_tr_SerializeClassMixin_lt_app_area_Area_gt__SerializePtr.0,
            0x90c92ed77a738d24,
        ),
        (
            &lib_tr_VariantCore_find_variant_by_crc.0,
            0x7388d99d0a09034a,
        ),
        (&lib_tr_Variant_GetIntPtr.0, 0x28714e7753caa017),
        (&load_or_get_texture_resources.0, 0xf51f331ac49833ae),
        (&load_subfile.0, 0x8e2360a84ba1022),
        (&memfree.0, 0x84dd196cc30a0b66),
        (&model_manager_load_wmb.0, 0x5e0576bfda844553),
        (&mrb_ary_ref.0, 0x8c474874c8f46c62),
        (&mrb_class_get.0, 0x75a14b7a717f9264),
        (&mrb_class_name.0, 0x308e0bdbd5670ba6),
        (&mrb_const_get.0, 0xd6c566eead868c17),
        (&mrb_data_object_alloc.0, 0x26a7137a2a41c810),
        (&mrb_define_class_method.0, 0x9e56885f787b4a4b),
        (&mrb_define_method.0, 0x88685b4a159784d7),
        (&mrb_funcall_with_block.0, 0xb5af5d48be9931d4),
        (&mrb_get_args.0, 0x80a5577bf830a10d),
        (&mrb_intern_cstr.0, 0xa18c37955ed1d36c),
        (&mrb_malloc_simple.0, 0xe791c3ff12ff5daf),
        (&mrb_obj_classname.0, 0x3c17431a78682923),
        (&mrb_singleton_class.0, 0x814e0032842458ce),
        (&mrb_str_new.0, 0x6d02ca3a02ece62a),
        (&mrb_str_new_cstr.0, 0x83e66e3069820761),
        (&mrb_top_self.0, 0xc971ed44847f3881),
        (&notifyItemAcquired.0, 0x9463780965fb8f5a),
        (&phase_jump_starting.0, 0x55392edfaf8c7766),
        (&phase_jump_with_loadscreen.0, 0x7c4cddb94bff703d),
        (&phasejump_confident.0, 0xd09344fd1db381f7),
        (&powf.0, 0x2f3c471f125045ae),
        (&raycast_geometry.0, 0x573527aebc9159c1),
        (&read_controller_state.0, 0x7b2bf5e8f21a8ec9),
        (&remote_control_machines.0, 0x3c9b0bfd182b00eb),
        (&setSceneEntity.0, 0xfe571a500a40c6b2),
        (&spawn_main_character.0, 0x17abe750fb7c8f38),
        (&spawn_menu_message_dialog.0, 0x4fe5485e6f69471a),
        (&strcat_s.0, 0x10f293367229f66b),
        (&strcpy_s.0, 0x4fdcc3c4b6133647),
        (&theSystem_handlePendingHaps.0, 0x9fe1c82b6d6a5ed3),
        (&theSystem_invalidate_caches.0, 0x7179d092c463964b),
    ];
    pub fn binding_slots() -> &'static [(&'static AtomicUsize, u64)] {
        BINDING_SLOTS
    }
}
