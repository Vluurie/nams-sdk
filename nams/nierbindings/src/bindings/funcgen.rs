pub mod Funcs {
    use crate::bindings::*;
    use crate::hooks::ProxyT;
    use std::sync::atomic::AtomicUsize;
    /// Declares one bound function resolved by binding ID at plugin load time.
    macro_rules ! ghidra_func { (fn $ name : ident ($ ($ pname : ident : $ pty : ty) , * $ (,) ?) -> $ ret : ty = $ id : expr) => { # [doc = concat ! ("Binding id `" , stringify ! ($ id) , "`")] pub static $ name : ProxyT < ($ ($ pty ,) *) , unsafe extern "C" fn ($ ($ pname : $ pty) , *) -> $ ret , $ ret > = ProxyT :: new () ; } ; (# [deprecated = $ note : expr] fn $ name : ident ($ ($ pname : ident : $ pty : ty) , * $ (,) ?) -> $ ret : ty = $ id : expr) => { # [doc = concat ! ("Binding id `" , stringify ! ($ id) , "`")] # [deprecated (note = $ note)] pub static $ name : ProxyT < ($ ($ pty ,) *) , unsafe extern "C" fn ($ ($ pname : $ pty) , *) -> $ ret , $ ret > = ProxyT :: new () ; } ; }
    ghidra_func ! (# [deprecated = "Achievement_IsSecretTrophy(id).get() -> is_secret_achievement(achievement); // (gameext/progress/achievements.rs)"] fn Achievement_IsSecretTrophy (achievement_id : u32) -> BOOL = 0x9c2408370cd51064);
    ghidra_func ! (# [deprecated = "Achievement_has(achievement) != 0 -> has_achievement(scene, achievement); // (gameext/progress/achievements.rs)"] fn Achievement_has (archievement : UI :: Achievement_ALL) -> i32 = 0x7e85f60fcd322d3f);
    ghidra_func ! (# [deprecated = "Achievement_increment(achievement) -> increment_achievement_progress(scene, achievement); // (gameext/progress/achievements.rs)"] fn Achievement_increment (achievement : UI :: Achievement_ALL) -> () = 0x6da9908fd3de585f);
    ghidra_func ! (# [deprecated = "Achievement_set(achievement).get() -> unlock_achievement(scene, achievement); // (gameext/progress/achievements.rs)"] fn Achievement_set (achievement : UI :: Achievement_ALL) -> BOOL = 0x73599a211d3841df);
    ghidra_func ! (# [deprecated = "ActEventManager_IgnoreCategories(&mut mgr, bits) -> mgr.ignore_categories(bits); // (gameext/object/act_event.rs)"] fn ActEventManager_IgnoreCategories (mgr : * mut Hw :: ActEventManager , category_bits : u32) -> () = 0x7f0b77f635969c4e);
    ghidra_func ! (# [deprecated = "ActEventManager_IsCategoryIgnored(&mut mgr, category) != 0 -> mgr.is_category_ignored(category); // (gameext/object/act_event.rs)"] fn ActEventManager_IsCategoryIgnored (mgr : * mut Hw :: ActEventManager , category : u32) -> i32 = 0xac24ac9e279ccae4);
    ghidra_func ! (# [deprecated = "ActEventManager_PushEvent(&mut game_globals().ACT_EVENT_MANAGER, event_type, source, null_mut()) -> game_globals().ACT_EVENT_MANAGER.push_event(event_type, source);"] fn ActEventManager_PushEvent (mgr : * mut Hw :: ActEventManager , event__type : Hw :: ActEventType , source : * mut cModel :: Behavior :: Entity , second_entity : * mut cModel :: Behavior :: Entity) -> () = 0xcabd8f330e952979);
    ghidra_func ! (# [deprecated = "ActEventManager_PushEventAt(&mut mgr, event_type, source, &mut pos, &mut rot, param) -> mgr.push_event_at(event_type, source, pos, rot, param); // (gameext/object/act_event.rs)"] fn ActEventManager_PushEventAt (mgr : * mut Hw :: ActEventManager , event__type : Hw :: ActEventType , source : * mut cModel :: Behavior :: Entity , position : * mut Hw :: cVec3 , rotation : * mut Hw :: cVec3 , event_param : u32) -> () = 0xc6dd8144619c40f);
    ghidra_func ! (# [deprecated = "AddItemOrChip(&mut shop, item_id) -> shop.add_item_or_chip(item_id); // (gameext/ui/shop.rs)"] fn AddItemOrChip (shop : * mut UI :: ShopMenu , item : cModel :: Behavior :: BAB :: EItemId) -> () = 0x268615a0628a388f);
    ghidra_func ! (# [deprecated = "AllLightSources_checkFlashLightState(list, &mut pos).get() -> is_in_flashlight_zone(scene, pos); // (gameext/world/map.rs)"] fn AllLightSources_checkFlashLightState (pAllLightSources : * mut Hw :: AllLightSources , Position : * mut Hw :: cVec3) -> BOOL = 0x23df9dde527b41cc);
    ghidra_func ! (# [deprecated = "renamed to ParticleTargetInfo_EmitToTargets"] fn AllocParticleEmitterMaybe (container : * mut Effect :: EffectContainerId , effect_no : i32 , emit_matrix : * mut Math :: Matrix4x4f , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> i32 = 0xf91291c81a485adc);
    ghidra_func ! (# [deprecated = "AnimalRespawnManager_ClearLists(&mut g_AnimalRespawn) -> AnimalRespawnMut::of(scene).forget_all(); // (gameext/world/animals.rs)"] fn AnimalRespawnManager_ClearLists (this : * mut Hw :: Graphics :: AnimalRespawnManager) -> () = 0xcf9f820e4a41b1f9);
    ghidra_func ! (# [deprecated = "AnimalRespawnManager_CountBySource(&mut g_AnimalRespawn, &mut source) -> AnimalRespawnRef::of(scene).count_from(&source); // u32, a negative count reads 0 (gameext/world/animals.rs)"] fn AnimalRespawnManager_CountBySource (this : * mut Hw :: Graphics :: AnimalRespawnManager , source : * mut hap :: Puid) -> i32 = 0x76b8129370b65983);
    ghidra_func ! (# [deprecated = "AnimalRespawnManager_RegisterTrackedAnimal(mgr, &mut handle) -> AnimalRespawnMut::of(scene).register_tracked(handle); // (gameext/world/animals.rs)"] fn AnimalRespawnManager_RegisterTrackedAnimal (this : * mut Hw :: Graphics :: AnimalRespawnManager , baa_handle : * mut cModel :: Entity :: EntityHandle) -> BOOL = 0x96a576d0066f0d67);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_GetSlotDuration(this, ..) -> this.slot_duration_raw(..);"] fn AnimationManagerNodes_GetSlotDuration (nodes : * mut Animation :: AnimationManagerNodes , slot : u32) -> f32 = 0x582c07458672c895);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_GetSlotSequenceNode(&mut am.nodes, slot) -> am.seq_node(slot); // or am.seq_node_mut(slot); slot: AnimSlot (gameext/animations/seqs.rs)"] fn AnimationManagerNodes_GetSlotSequenceNode (nodes : * mut Animation :: AnimationManagerNodes , slot : u32) -> * mut Animation :: Motion :: NodeSequence = 0x7fa3029cfd341aef);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_GetSlotSpeed(&mut am.nodes, slot) -> am.slot_speed(slot); // slot: AnimSlot; None while unbound (gameext/animations/actors.rs)"] fn AnimationManagerNodes_GetSlotSpeed (this : * mut Animation :: AnimationManagerNodes , slot : u32) -> f32 = 0x1f39821df87b7fe3);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_GetSlotTime(this, ..) -> this.slot_time_raw(..);"] fn AnimationManagerNodes_GetSlotTime (nodes : * mut Animation :: AnimationManagerNodes , slot : u32) -> f32 = 0xa4ad66c79acde175);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_IsSlotFinished(&mut nodes, slot) -> nodes.is_slot_finished(AnimSlot::from_raw(slot as i32)); // (gameext/animations/slots.rs)"] fn AnimationManagerNodes_IsSlotFinished (nodes : * mut Animation :: AnimationManagerNodes , slot : u32) -> BOOL = 0xc8d56b0367ed3390);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_ReleaseSlotSeqs(&mut am.nodes, slot) -> am.release_seqs(slot); // slot: AnimSlot (gameext/animations/seqs.rs)"] fn AnimationManagerNodes_ReleaseSlotSeqs (nodes : * mut Animation :: AnimationManagerNodes , slot : u32) -> () = 0x293b40aee0ad6680);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_SetBlendPoint(&mut am.nodes, slot, x, y, z).get() -> am.set_blend_point(slot, x, y, z); // slot: AnimSlot (gameext/animations/actors.rs)"] fn AnimationManagerNodes_SetBlendPoint (nodes : * mut Animation :: AnimationManagerNodes , slot : u32 , x : f32 , y : f32 , z : f32) -> BOOL = 0x3de029e27c7784e4);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_SetSpeed(this, ..) -> this.set_slot_speed_raw(..);"] fn AnimationManagerNodes_SetSpeed (nodes : * mut Animation :: AnimationManagerNodes , slot : u32 , speed : f32) -> BOOL = 0x546676813717eef3);
    ghidra_func ! (# [deprecated = "AnimationManagerNodes_StopSlot(&mut am.nodes, &mut am.motion_info, slot, fade_secs) -> am.stop_slot(slot, fade_secs); // slot: AnimSlot (gameext/animations/actors.rs)"] fn AnimationManagerNodes_StopSlot (nodes : * mut Animation :: AnimationManagerNodes , motion_info : * mut Animation :: MotionInfo , slot : u32 , fade_secs : f32) -> () = 0x4f90a96408e617e5);
    ghidra_func ! (# [deprecated = "AnimationManager_AddMotionPack(am, archive_obj, prefix_obj).get() -> am.add_motion_pack(archive_obj, prefix_obj); // (gameext/animations/actors.rs)"] fn AnimationManager_AddMotionPack (this : * mut Animation :: AnimationManager , archive_obj : app :: Enums :: eObj , prefix_obj : app :: Enums :: eObj) -> BOOL = 0xc9ec1d401579e335);
    ghidra_func ! (# [deprecated = "AnimationManager_AttachSeqToSlot(am, bxm, name, slot) -> am.attach_seq(bxm, name, slot); // bxm: &[u8]; -1 = None; also rejects names over 31 bytes and incomplete bxm files (gameext/animations/seqs.rs)"] fn AnimationManager_AttachSeqToSlot (am : * mut Animation :: AnimationManager , bxm : * mut crate :: c_str , seq_name : * mut crate :: c_str , slot : u32) -> i32 = 0xe3250103a4011974);
    ghidra_func ! (# [deprecated = "AnimationManager_BindSourceArchives(am, archive_obj, prefix_obj) -> am.bind_source_archives(archive_obj, prefix_obj); // (gameext/animations/actors.rs)"] fn AnimationManager_BindSourceArchives (this : * mut Animation :: AnimationManager , archive_obj : app :: Enums :: eObj , prefix_obj : app :: Enums :: eObj) -> () = 0x669fa3122a61cb4e);
    ghidra_func ! (# [deprecated = "AnimationManager_BindSourceArchivesIfNeeded(am, archive_obj, prefix_obj) -> am.bind_source_archives_if_needed(archive_obj, prefix_obj); // (gameext/animations/actors.rs)"] fn AnimationManager_BindSourceArchivesIfNeeded (this : * mut Animation :: AnimationManager , obj1 : app :: Enums :: eObj , obj2 : app :: Enums :: eObj) -> () = 0x47f3144ccf1fdeb8);
    ghidra_func ! (# [deprecated = "AnimationManager_FindMotHeader(am, name) -> am.find_mot(name); // lookup only; am.play_mot(name, slot, fade_secs) additionally plays it (gameext/animations/clips.rs)"] fn AnimationManager_FindMotHeader (this : * mut Animation :: AnimationManager , name : * mut crate :: c_str) -> * mut Animation :: Motion :: MotHeader = 0xe57dc9b5c2084665);
    ghidra_func ! (# [deprecated = "AnimationManager_FindSeqFile(am, name) -> am.seq_file(name); // Option<(pack, file name, bytes)>; SeqFile::from_bxm(bytes) reads it, NodeSequenceData::to_seq_file() reads a loaded seq, SeqFile::to_bxm() writes one (gameext/animations/seqs.rs, seq_file.rs)"] fn AnimationManager_FindSeqFile (am : * mut Animation :: AnimationManager , seq_name : * mut crate :: c_str) -> * mut crate :: c_str = 0x538f699050e1c0f0);
    ghidra_func ! (# [deprecated = "AnimationManager_HasNodeFlag(am, slot, flag).get() -> am.has_node_flag(slot, flag); // slot: AnimSlot (gameext/animations/actors.rs)"] fn AnimationManager_HasNodeFlag (am : * mut Animation :: AnimationManager , slot : u32 , flags : Animation :: Motion :: MotionNodeFlags) -> BOOL = 0x48c01506fb5e8931);
    ghidra_func ! (# [deprecated = "AnimationManager_IsSlotFinishedOrEmpty(&mut am, slot).get() -> am.is_slot_finished(slot); // (gameext/animations/slots.rs)"] fn AnimationManager_IsSlotFinishedOrEmpty (am : * mut Animation :: AnimationManager , slot_idx : u32) -> BOOL = 0x64f49044a0d3f546);
    ghidra_func ! (# [deprecated = "AnimationManager_IsSourceBound(am).get() -> am.is_source_bound(); // (gameext/animations/actors.rs)"] fn AnimationManager_IsSourceBound (this : * mut Animation :: AnimationManager) -> BOOL = 0xa21595d203f3b84c);
    ghidra_func ! (# [deprecated = "AnimationManager_JumpSlotTo(am, slot, secs) -> am.jump_slot_to(slot, secs); // slot: AnimSlot; bab.jump_slot_to(slot, secs) on a bab (gameext/animations/actors.rs)"] fn AnimationManager_JumpSlotTo (am : * mut Animation :: AnimationManager , slot : u32 , time : f32) -> () = 0xf7582f824896fbd3);
    ghidra_func ! (# [deprecated = "AnimationManager_LoadSeqFile(am, name, slot) -> am.load_seq(name, slot); // slot: AnimSlot; -1 = None; also rejects names that overrun the game's file name buffers (gameext/animations/seqs.rs)"] fn AnimationManager_LoadSeqFile (am : * mut Animation :: AnimationManager , seq_name : * mut crate :: c_str , slot : u32) -> i32 = 0x8b749e9758871f64);
    ghidra_func ! (# [deprecated = "AnimationManager_PlayAnimation(am, name, slot, fade_secs, weight, flags, start_secs, speed) -> am.play_animation(name, slot, fade_secs, flags, weight, start_secs, speed); // slot: Option<AnimSlot>, -1 = None; bab.play_animation(..) goes through the class's vtable (gameext/animations/actors.rs)"] fn AnimationManager_PlayAnimation (am : * mut Animation :: AnimationManager , name : * mut crate :: c_str , slot : u32 , fade_secs : f32 , weight : f32 , flags : Animation :: Motion :: MotionNodeFlags , start_secs : f32 , speed : f32) -> i32 = 0xf71d7bd13d85a52b);
    ghidra_func ! (# [deprecated = "AnimationManager_PlayMot(am, mot, name, slot, fade_secs, 1.0, MotionNodeFlags::None, -1.0, 1.0) -> am.play_mot(name, slot, fade_secs); // mot = am.find_mot(name); slot: Option<AnimSlot>; also returns the clip length (gameext/animations/clips.rs)"] fn AnimationManager_PlayMot (am : * mut Animation :: AnimationManager , mot : * mut Animation :: Motion :: MotHeader , name : * mut crate :: c_str , slot : u32 , fade_secs : f32 , weight : f32 , flags : Animation :: Motion :: MotionNodeFlags , start_secs : f32 , speed : f32) -> i32 = 0xd7fa08044d2277b);
    ghidra_func ! (# [deprecated = "AnimationManager_SetSourceBoundFlag(am, BOOL::from(bound)) -> am.set_source_bound(bound); // (gameext/animations/actors.rs)"] fn AnimationManager_SetSourceBoundFlag (this : * mut Animation :: AnimationManager , bound : BOOL) -> () = 0x8391cf3602fed82c);
    ghidra_func ! (# [deprecated = "AnimationManager_SweepSlotTo(am, slot, secs) -> am.sweep_slot_to(slot, secs); // slot: AnimSlot; bab.sweep_slot_to(slot, secs) on a bab (gameext/animations/actors.rs)"] fn AnimationManager_SweepSlotTo (am : * mut Animation :: AnimationManager , slot : u32 , time : f32) -> () = 0x34103036234b85fe);
    ghidra_func ! (# [deprecated = "AnimationManager_Tick(am) -> am.tick(); // (gameext/animations/actors.rs)"] fn AnimationManager_Tick (anim_mgr : * mut Animation :: AnimationManager) -> () = 0x304aad972b046722);
    ghidra_func ! (fn Animation_Motion_Node_Destroy (unused : * mut Animation :: Motion :: Node , node : * mut Animation :: Motion :: Node) -> * mut Animation :: Motion :: Node = 0xbf97babfe88ec32);
    ghidra_func ! (# [deprecated = "ApplyNodeShootingParamsToGun(&mut em, node, gun) -> em.apply_node_shooting_params_to_gun(node, gun);"] fn ApplyNodeShootingParamsToGun (em : * mut cModel :: Behavior :: EmBase :: EmBase , nodeIndex : i32 , gunIndex : i32) -> () = 0x60b77f01b6fb46df);
    ghidra_func ! (# [deprecated = "ApplyRequestedDisplayMode(&mut req) -> req.apply(); (or request_display_mode(|req| ..) / reapply_display_mode() to rebuild the request from the device)"] fn ApplyRequestedDisplayMode (gds : * mut Hw :: GraphicsDeviceStruct) -> BOOL = 0x8b8551217f1ee0cf);
    ghidra_func ! (# [deprecated = "ArchiveItemsManager_can_sell(mgr) -> game_globals().can_sell_archive(); // (gameext/inventory/archives.rs)"] fn ArchiveItemsManager_can_sell (this : * mut * mut Hw :: SaveData :: PlayerData) -> i32 = 0xc8da9a20065622eb);
    ghidra_func ! (# [deprecated = "ArchiveItemsManager_sell(mgr) -> game_globals().sell_archive(); // (gameext/inventory/archives.rs)"] fn ArchiveItemsManager_sell (this : * mut * mut Hw :: SaveData :: PlayerData) -> () = 0x15b011df4828ffcc);
    ghidra_func ! (# [deprecated = "AssignMetaParamHandle(&mut destination, &mut source) -> edit.commit();"] fn AssignMetaParamHandle (destination : * mut hap :: MetaParamHandle , source : * mut hap :: MetaParamHandle) -> * mut hap :: MetaParamHandle = 0x10f37e82862ee516);
    ghidra_func ! (# [deprecated = "Audio_GetExpressionVolume() -> audio_expression_volume(); // (gameext/audio/sound.rs)"] fn Audio_GetExpressionVolume () -> i32 = 0xf673b5b073a5d8d1);
    ghidra_func ! (# [deprecated = "AutoLockonList_ResetBonusTimer(&mut game_globals().g_AUTOLOCKON_LIST) -> auto_lockon_list().reset_bonus_timer();"] fn AutoLockonList_ResetBonusTimer (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct) -> () = 0x3bd6ba7d7b64e52);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_CanLockOnToObjId(&mut als, id) -> als.can_lock_on_to(token, id);"] fn AutoLockonStruct_CanLockOnToObjId (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , obj_id : app :: Enums :: eObj) -> BOOL = 0x15725c06800dfc6f);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_CountEnemiesInRadius(als, &mut pos, r, f, a, u, id, h) -> als.count_enemies_in_radius(scene, pos, r, f != 0, a != 0, u != 0, id, h != 0); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_CountEnemiesInRadius (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , pos : * mut Hw :: cVec3 , radius : f32 , exclude_friendly_and_npc : i32 , exclude_animals : i32 , include_untargetable : i32 , filter_obj_id : app :: Enums :: eObj , require_hostile_check : i32) -> i32 = 0x14744139b96d29c0);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_FindBestTargetInConeExcluding(als, &mut dir, &mut orig, d, a, m, ex, n, los) -> als.find_best_target_in_cone_excluding(scene, dir, orig, d, a, m, excluded, los.get()); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_FindBestTargetInConeExcluding (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , search_dir : * mut Hw :: cVec3 , origin : * mut Hw :: cVec3 , max_distance : f32 , max_cone_angle_rad : f32 , target_list_mode : u32 , excluded_entities : * mut * mut cModel :: Behavior :: Entity , excluded_count : i32 , check_line_of_sight : BOOL) -> * mut cModel :: Behavior :: Entity = 0xfb3201599c5a8970);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_FindEntityByObjId(als, id, ex) -> als.find_entity_by_obj_id(scene, id, ex); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_FindEntityByObjId (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , objId : app :: Enums :: eObj , exclude : * mut cModel :: Behavior :: Entity) -> * mut cModel :: Behavior :: Entity = 0x36150a63b72f1de2);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_FindNearestEntityInLocalSpace(&mut list, entity) -> list.find_nearest_entity_in_local_space(entity); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_FindNearestEntityInLocalSpace (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , ref_entity : * mut cModel :: Behavior :: Entity) -> * mut cModel :: Behavior :: Entity = 0x25f448f930c573ed);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_FindNearestEntityWithinRange(&mut list, entity, max_dist) -> list.find_nearest_entity_within_range(entity, max_dist); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_FindNearestEntityWithinRange (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , ref_entity : * mut cModel :: Behavior :: Entity , max_dist : f32) -> * mut cModel :: Behavior :: Entity = 0x3fcb8b5efe319953);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_FindNearestFightListEnemy(&mut als, &mut pos, radius, exclude, include_untargetable) -> als.find_nearest_fight_list_enemy(token, pos, radius, exclude, include_untargetable != 0);"] fn AutoLockonStruct_FindNearestFightListEnemy (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , pos : * mut Hw :: cVec3 , radius : f32 , exclude : * mut cModel :: Behavior :: Entity , include_untargetable : i32) -> * mut cModel :: Behavior :: Entity = 0x16890e9ede8e2cc3);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_IsLockonDisableExpired(&mut list) -> list.is_lockon_disable_expired(); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_IsLockonDisableExpired (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct) -> BOOL = 0xc4790eeae64f3199);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_NoticeEnemiesInRadius(&mut g_AUTOLOCKON_LIST, &mut pos, radius) -> notice_enemies_in_radius(scene, pos, radius); (negative radius clamps to 0)"] fn AutoLockonStruct_NoticeEnemiesInRadius (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , pos : * mut Hw :: cVec3 , radius : f32) -> () = 0xd8610ce62deee185);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_RaiseCombatAlertTimer(als, frames) -> als.raise_combat_alert_timer(frames); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_RaiseCombatAlertTimer (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , frames : i32) -> () = 0x71d8969fcf37bbda);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_RequestDisableInputPopup(&mut list, kind) -> list.request_disable_input_popup(kind);"] fn AutoLockonStruct_RequestDisableInputPopup (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , inputKind : i32) -> () = 0xcafd3b918175887e);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_SetLockonDisableTimer(als, secs) -> als.disable_temporarily(secs); // (gameext/camera/ccameragameext.rs)"] fn AutoLockonStruct_SetLockonDisableTimer (this : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , duration : f32) -> () = 0x4f5a7b6c6b67f3d3);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_ShowDamageNumber(&mut als, dmg, target, bone, &mut offset, crit) -> als.show_damage_number(scene, dmg, target, bone, offset, crit.get());"] fn AutoLockonStruct_ShowDamageNumber (als : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , damage : i32 , target : * mut cModel :: Behavior :: Entity , bone_id : i32 , lockon_offset : * mut Hw :: cVec3 , is_critical : BOOL) -> () = 0xa7d2b62d3f4e05b5);
    ghidra_func ! (# [deprecated = "AutoLockonStruct_ShowDamageNumberAtPosition(&mut als, dmg, target, &mut pos, crit) -> als.show_damage_number_at_position(scene, dmg, target, pos, crit.get());"] fn AutoLockonStruct_ShowDamageNumberAtPosition (als : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , damage : i32 , target : * mut cModel :: Behavior :: Entity , position : * mut Hw :: cVec3 , is_critical : BOOL) -> () = 0x1045e48ceee9830a);
    ghidra_func ! (# [deprecated = "BaAnimal_ApplyDamageHit(&mut animal, hit, show_hud) -> animal.apply_damage_hit(scene, hit, show_hud.get());"] fn BaAnimal_ApplyDamageHit (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: BaAnimal , hit : * mut cModel :: cDmgHitWk , show_hud : BOOL) -> BOOL = 0x9557de0020a04018);
    ghidra_func ! (# [deprecated = "BaAnimal_ClearRideInteractionTarget(&mut animal) -> animal.clear_ride_interaction_target(scene);"] fn BaAnimal_ClearRideInteractionTarget (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: BaAnimal) -> () = 0xcee3c97836a0f043);
    ghidra_func ! (# [deprecated = "BaAnimal_DismountRider(&mut animal) -> animal.dismount_rider(scene); // (gameext/world/animals.rs)"] fn BaAnimal_DismountRider (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: BaAnimal) -> () = 0x352f2e9316a44483);
    ghidra_func ! (# [deprecated = "BaAnimal_ShouldIgnoreDamageFrom(&mut animal, hit) -> animal.should_ignore_damage_from(scene, hit);"] fn BaAnimal_ShouldIgnoreDamageFrom (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: BaAnimal , hit : * mut cModel :: cDmgHitWk) -> BOOL = 0x6a6474df9555cf53);
    ghidra_func ! (# [deprecated = "BaAnimal_SpawnFootstepParticle(&mut animal, call_id, bone_id, floor_attr, &mut socket) -> animal.spawn_footstep_particle(scene, call_id, bone_id, floor_attr, &mut socket);"] fn BaAnimal_SpawnFootstepParticle (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: BaAnimal , call_id : i32 , bone_id : i32 , floor_attribute : u32 , socket : * mut Effect :: ParticleSocket) -> () = 0x19fd1cb50ce1f557);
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
    ghidra_func ! (# [deprecated = "Baa010_ApplyRiddenVelocity(&mut baa, speed, instant, fast_damp) -> baa.apply_ridden_velocity(speed, instant != 0, fast_damp != 0); // (gameext/world/animals.rs)"] fn Baa010_ApplyRiddenVelocity (self_ : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa010 , speed : f32 , instant : i32 , fast_damp : i32) -> () = 0x4533c886f64e9672);
    ghidra_func ! (# [deprecated = "Baa010_DismountRider(&mut moose) -> moose.dismount_rider(scene);"] fn Baa010_DismountRider (ba010 : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa010) -> () = 0x4c8e94f377b85273);
    ghidra_func ! (# [deprecated = "Baa010_SetMoveTargetAndIdleTimer(&mut moose, &mut target) -> moose.set_move_target(target); // (gameext/world/animals.rs)"] fn Baa010_SetMoveTargetAndIdleTimer (this : * mut cModel :: Behavior :: BAB :: BaAnimal :: Baa010 , target_pos : * mut Math :: cVec4) -> () = 0x2e9116fed0ff95c0);
    ghidra_func ! (fn BehaviorAnim_ctor (this : * mut hap :: BehaviorAnim) -> * mut hap :: BehaviorAnim = 0x2b6449ded36ec386);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_AddMotionPack(bab, archive_obj, prefix_obj) -> bab.add_motion_pack(archive_obj, prefix_obj); // (gameext/animations/actors.rs)"] fn BehaviorAppBase_AddMotionPack (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , archive_obj : app :: Enums :: eObj , prefix_obj : app :: Enums :: eObj) -> () = 0x7dd251bc04f590af);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_BindAnimSourceArchives(bab, archive_obj, prefix_obj) -> bab.bind_anim_source_archives(archive_obj, prefix_obj); // (gameext/animations/actors.rs)"] fn BehaviorAppBase_BindAnimSourceArchives (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , model_index_2 : app :: Enums :: eObj , model_index_3 : app :: Enums :: eObj) -> () = 0xaab26a32edd0b624);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_CheckBehaviorFlag(&mut bab, bit).get() -> bab.has_seq_flag(bit); // (gameext/object/babext.rs)"] fn BehaviorAppBase_CheckBehaviorFlag (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , flag_bit : i32) -> BOOL = 0xf9f8cd55c59943ba);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_ClearMoveRequest(&mut bab) -> bab.clear_move_request(); // (gameext/object/babext.rs)"] fn BehaviorAppBase_ClearMoveRequest (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> () = 0x865dd79d8c91c9bf);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_ClearPathRequest(&mut bab) -> bab.clear_path_request(); // (gameext/object/babext.rs)"] fn BehaviorAppBase_ClearPathRequest (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> () = 0x1df8c74c09f7dcef);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_ClearRouteRequest(&mut bab) -> bab.clear_route_request(); // (gameext/object/babext.rs)"] fn BehaviorAppBase_ClearRouteRequest (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> () = 0xb068f260139e8072);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_ClearTurnRequest(&mut bab) -> bab.clear_turn_request(); // (gameext/object/babext.rs)"] fn BehaviorAppBase_ClearTurnRequest (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> () = 0x51910bfd864a37f9);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_HasMotion(&mut bab, name).get() -> bab.has_motion(name); // (gameext/object/babext.rs)"] fn BehaviorAppBase_HasMotion (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , anim_name : * mut crate :: c_str) -> BOOL = 0x8694870a2c52ff0d);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_InitHealth(&mut actor, health) -> actor.init_health(health);"] fn BehaviorAppBase_InitHealth (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , health : i32) -> () = 0xc5a05f3119bd0bde);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_ReleaseSlotSeqsAndClearFlags(bab, slot) -> bab.release_slot_seqs_and_clear_flags(slot); // slot: AnimSlot (gameext/animations/actors.rs)"] fn BehaviorAppBase_ReleaseSlotSeqsAndClearFlags (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , slot_index : u32) -> () = 0x2868813dbcaf00aa);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_SetHealth(&mut actor, health) -> actor.set_health(health);"] fn BehaviorAppBase_SetHealth (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , health : i32) -> () = 0xfeaf866843932ee5);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_SetMaxHealth(&mut actor, max_health) -> actor.set_max_health(max_health);"] fn BehaviorAppBase_SetMaxHealth (bab : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , max_health : i32) -> () = 0xddd0788d8f858a75);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_TickAnimWithRootMotion(&mut bab, anim_speed, xz, y) -> bab.tick_anim_with_root_motion(anim_speed, xz, y);"] fn BehaviorAppBase_TickAnimWithRootMotion (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , animSpeed : f32 , xzMoveScale : f32 , yMoveScale : f32) -> () = 0x1c38b3bd35b37bf1);
    ghidra_func ! (fn BehaviorAppBase_ctor (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> * mut cModel :: Behavior :: BAB :: BehaviorAppBase = 0xb3a62007b4ecb8eb);
    ghidra_func ! (# [deprecated = "BehaviorAppBase_doDrops(&mut bab).get() -> bab.do_drops(scene);"] fn BehaviorAppBase_doDrops (this : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> BOOL = 0x77176f4d806b2877);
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
    ghidra_func ! (# [deprecated = "BehaviorBullet_AttachAnchor0ToEntityBone(&mut bullet, entity, bone_id, &mut offset) -> bullet.attach_anchor0_to_bone(entity, bone_id, offset); // (gameext/object/bulletext.rs)"] fn BehaviorBullet_AttachAnchor0ToEntityBone (this : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , entity : * mut cModel :: Behavior :: Entity , bone_id : i32 , offset : * mut Hw :: cVec3) -> () = 0xe25c6a13e821acb4);
    ghidra_func ! (# [deprecated = "BehaviorBullet_AttachAnchor1ToEntityBone(&mut bullet, entity, bone_id, &mut offset) -> bullet.attach_anchor1_to_bone(entity, bone_id, offset); // (gameext/object/bulletext.rs)"] fn BehaviorBullet_AttachAnchor1ToEntityBone (this : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , entity : * mut cModel :: Behavior :: Entity , bone_id : i32 , offset : * mut Hw :: cVec3) -> () = 0x15a9948d1cf5ef81);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetAnchor1WorldPos(&mut bullet, &mut pos) -> bullet.set_anchor1_world_pos(pos); // (gameext/object/bulletext.rs)"] fn BehaviorBullet_SetAnchor1WorldPos (this : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , offset : * mut Hw :: cVec3) -> () = 0xd33f976522b628f4);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetEffectByContainerId(&mut bullet, &mut container, effect_id) -> bullet.set_effect_by_container(scene, container, effect_id);"] fn BehaviorBullet_SetEffectByContainerId (this : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , container_id : * mut Effect :: EffectContainerId , effect_no : i32) -> () = 0x7f64a3bcb536db7c);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetExplodeEffectIds(&mut bullet, obj, id) -> bullet.set_explode_effect(obj, id); // (gameext/object/bulletext.rs)"] fn BehaviorBullet_SetExplodeEffectIds (this : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , effect_obj : app :: Enums :: eObj , effect_id : i32) -> () = 0xfdafc572f2d30a88);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetHitEffectIds(&mut bullet, obj, id) -> bullet.set_hit_effect(obj, id); // (gameext/object/bulletext.rs)"] fn BehaviorBullet_SetHitEffectIds (this : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , effect_obj : app :: Enums :: eObj , effect_id : u32) -> () = 0x6ff8b17e2a229c18);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetHomingPosition(&mut bullet, &mut position, homing_time, turn_rate, max_turn_angle, homing_delay) -> bullet.set_homing_position(&position, homing_time, turn_rate, max_turn_angle, homing_delay); (negative times clamp to 0)"] fn BehaviorBullet_SetHomingPosition (bullet : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , position : * mut Hw :: cVec3 , homing_time : f32 , turn_rate : f32 , max_turn_angle : f32 , homing_delay : f32) -> () = 0xe1f9403c059da4c2);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetHomingTarget(&mut bullet, &mut target, homing_time, turn_rate, max_turn_angle, homing_delay) -> bullet.set_homing_target(&mut target, homing_time, turn_rate, max_turn_angle, homing_delay); (negative times clamp to 0)"] fn BehaviorBullet_SetHomingTarget (bullet : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , target : * mut cModel :: Behavior :: Entity , homing_time : f32 , turn_rate : f32 , max_turn_angle : f32 , homing_delay : f32) -> () = 0x1847e2d4df0328f5);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetHomingTargetViaPosition(&mut bullet, &mut target, &mut position, position_time, homing_time, turn_rate, max_turn_angle, homing_delay) -> bullet.set_homing_target_via_position(&mut target, &position, position_time, homing_time, turn_rate, max_turn_angle, homing_delay); (negative times clamp to 0)"] fn BehaviorBullet_SetHomingTargetViaPosition (bullet : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , target : * mut cModel :: Behavior :: Entity , position : * mut Hw :: cVec3 , position_time : f32 , homing_time : f32 , turn_rate : f32 , max_turn_angle : f32 , homing_delay : f32) -> () = 0xc536c5d0b2262db8);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetImpactSoundName(&mut bullet, name) -> bullet.set_impact_sound(name); // (gameext/object/bulletext.rs)"] fn BehaviorBullet_SetImpactSoundName (this : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , sound_name : * mut crate :: c_str) -> () = 0x4ba646f1246e1910);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetScaleAndRootMotionScale(&mut bullet, &mut scale) -> bullet.set_scale_with_root_motion(scale); // (gameext/object/bulletext.rs)"] fn BehaviorBullet_SetScaleAndRootMotionScale (this : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , scale : * mut Hw :: cVec3) -> () = 0xec4e575bd4f97865);
    ghidra_func ! (# [deprecated = "BehaviorBullet_SetupBullet(&mut bullet, shooter, &mut container, effect_id, lifetime, use_disp) -> bullet.setup(scene, shooter, container, effect_id, lifetime, use_disp != 0);"] fn BehaviorBullet_SetupBullet (this : * mut cModel :: Behavior :: BAB :: BehaviorBullet :: BehaviorBullet , shooter_entity : * mut cModel :: Behavior :: Entity , container_id : * mut Effect :: EffectContainerId , effect_no : i32 , lifetime : f32 , use_player_displacement : i32) -> () = 0x1c9bdd95183783e3);
    ghidra_func ! (# [deprecated = "BehaviorDoor_Close(&mut door) -> door.close(false); // (gameext/world/doors.rs)"] fn BehaviorDoor_Close (door : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> () = 0x4e92ccb270d43b3);
    ghidra_func ! (# [deprecated = "BehaviorDoor_IsPlayedCharOutsideArea(&mut door).get() -> door.is_played_character_outside_area(); // (gameext/world/doors.rs)"] fn BehaviorDoor_IsPlayedCharOutsideArea (this : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> BOOL = 0xd3b923fd1b8a7239);
    ghidra_func ! (# [deprecated = "BehaviorDoor_Open(&mut door) -> door.open(false); // (gameext/world/doors.rs)"] fn BehaviorDoor_Open (door : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> () = 0xdffa240e0792c6dd);
    ghidra_func ! (# [deprecated = "BehaviorDoor_SetClosed(&mut door) -> door.close(true); // (gameext/world/doors.rs)"] fn BehaviorDoor_SetClosed (door : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> () = 0x68464bb9929ce2ee);
    ghidra_func ! (# [deprecated = "BehaviorDoor_SetOpened(&mut door) -> door.open(true); // (gameext/world/doors.rs)"] fn BehaviorDoor_SetOpened (door : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> () = 0xd86b498c85d0f0b7);
    ghidra_func ! (# [deprecated = "BehaviorDoor_isOpen(&mut door) -> door.is_open(); // (gameext/world/doors.rs)"] fn BehaviorDoor_isOpen (this : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorDoor) -> bool = 0x15c7026f430e89b6);
    ghidra_func ! (# [deprecated = "BehaviorDrop_UpdateDropGravityAndBounce(&mut drop) -> drop.update_gravity_and_bounce(); // (gameext/world/world_items.rs)"] fn BehaviorDrop_UpdateDropGravityAndBounce (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorDrop) -> BOOL = 0x4c55f3b714a04c50);
    ghidra_func ! (# [deprecated = "BehaviorDrop_vActivateDrop(&mut drop) -> drop.activate(); // (gameext/world/world_items.rs)"] fn BehaviorDrop_vActivateDrop (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorDrop) -> () = 0x7ea083e2e0e805e);
    ghidra_func ! (# [deprecated = "BehaviorExtensionInfo_GetByTypeId(this, ..) -> this.get_by_type_id_ptr(..);"] fn BehaviorExtensionInfo_GetByTypeId (info : * mut cModel :: Behavior :: BehaviorExtensionInfo , _type_id : lib :: TypeId) -> * mut cModel :: BehaviorEx :: BehaviorExtension = 0x5c1b80587049d9f);
    ghidra_func ! (# [deprecated = "BehaviorExtension_Attach(&mut ext.base, owner) -> ext.attach(owner); // ExAttack::attach, CommandReceiver::attach"] fn BehaviorExtension_Attach (this : * mut cModel :: BehaviorEx :: BehaviorExtension , behav : * mut cModel :: Behavior :: Behavior) -> bool = 0x729ac688755c3285);
    ghidra_func ! (# [deprecated = "BehaviorExtension_Detach(&mut ext) -> ext.detach(); // (gameext/extension/mod.rs)"] fn BehaviorExtension_Detach (self_ : * mut cModel :: BehaviorEx :: BehaviorExtension) -> () = 0x2ec3f328f2b50481);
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
    ghidra_func ! (# [deprecated = "BehaviorFunnel_EmitAppearEffectAndSnapToOwner(&mut pod) -> pod.emit_appear_effect(scene); // (gameext/player/pod.rs)"] fn BehaviorFunnel_EmitAppearEffectAndSnapToOwner (funnel : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x9864d9319c6cd2df);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_EmitDisappearEffect(&mut pod) -> pod.emit_disappear_effect(); // (gameext/player/pod.rs)"] fn BehaviorFunnel_EmitDisappearEffect (funnel : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0xc06893a68b79ca04);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_FirePodLaser(&mut pod) -> pod.fire_pod_laser(scene); // (gameext/player/pod.rs)"] fn BehaviorFunnel_FirePodLaser (funnel : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0xa1a14cd74a3ef52d);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_GetBulletLaunchPosition(&mut pod, &mut position) -> pod.bullet_launch_position();"] fn BehaviorFunnel_GetBulletLaunchPosition (pod : * mut cModel :: Behavior :: BehaviorFunnel , out_pos : * mut Hw :: cVec3) -> * mut Hw :: cVec3 = 0xfe6ebc68f4606cd1);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_GetProgramChargeStepProgress(&mut pod) -> pod.program_charge_progress();"] fn BehaviorFunnel_GetProgramChargeStepProgress (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> f32 = 0x4e149e9022b49a3d);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_GetShotBulletCount(&mut pod) -> pod.shot_bullet_count();"] fn BehaviorFunnel_GetShotBulletCount (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> i32 = 0x67f0741d52e0aba1);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_IsInPodGlideOrAirActionState(&mut pod).get() -> pod.is_in_glide_or_air_action(); // (gameext/player/pod.rs)"] fn BehaviorFunnel_IsInPodGlideOrAirActionState (funnel : * mut cModel :: Behavior :: BehaviorFunnel) -> BOOL = 0xbac073b0e9e286e2);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_RequestMotionState(&mut pod, state) -> pod.request_motion_state(state); // (gameext/player/pod.rs)"] fn BehaviorFunnel_RequestMotionState (pod : * mut cModel :: Behavior :: BehaviorFunnel , state : i32) -> () = 0x276383f476bf8200);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetChargeLv1(&mut pod) -> pod.clear_charge();"] fn BehaviorFunnel_ResetChargeLv1 (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0xd4f56df1ee24fa11);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetChargeLv2(&mut pod) -> pod.clear_charge();"] fn BehaviorFunnel_ResetChargeLv2 (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x6175c5262b358e51);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetFireCooldownOnPress(&mut pod) -> pod.reset_fire_cooldown_on_press(); // (gameext/player/pod.rs)"] fn BehaviorFunnel_ResetFireCooldownOnPress (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0xdd9a42cbe49687a2);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetFishingState(&mut pod) -> pod.reset_fishing();"] fn BehaviorFunnel_ResetFishingState (funnel : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x9fd0953f576a0e39);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetProgram(&mut pod) -> pod.reset_program();"] fn BehaviorFunnel_ResetProgram (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x34d1ae95da35e074);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ResetProgramCharge(&mut pod) -> pod.reset_program_charge();"] fn BehaviorFunnel_ResetProgramCharge (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x4082377e6b33bd3f);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_ScheduleProgramEnd(&mut pod) -> pod.schedule_program_end();"] fn BehaviorFunnel_ScheduleProgramEnd (pod : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0xb19b22b03714cb58);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_SetActive(&mut pod, active) -> pod.set_active(active != 0); // (gameext/player/pod.rs)"] fn BehaviorFunnel_SetActive (funnel : * mut cModel :: Behavior :: BehaviorFunnel , active : i32) -> () = 0xba94b8cedae05900);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_SetLockOnTarget(&mut pod, target) -> pod.set_lock_on_target(target.as_mut()); // (gameext/player/pod.rs)"] fn BehaviorFunnel_SetLockOnTarget (pod : * mut cModel :: Behavior :: BehaviorFunnel , target : * mut cModel :: Behavior :: Entity) -> () = 0x51c47dc19a05ce12);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_SetLookAtPoint(&mut pod, &mut point) -> pod.set_look_at_point(point);"] fn BehaviorFunnel_SetLookAtPoint (pod : * mut cModel :: Behavior :: BehaviorFunnel , point : * mut Hw :: cVec3) -> () = 0xd59711e1b3f334f5);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_SetProgramCooldown(&mut pod, reduction, base) -> pod.set_program_cooldown(scene, reduction, base);"] fn BehaviorFunnel_SetProgramCooldown (pod : * mut cModel :: Behavior :: BehaviorFunnel , cooldown_reduction : f32 , base_cooldown : f32) -> () = 0x803394fcf38b8647);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_StartProgram(&mut pod, program, slot) -> pod.start_program(program, slot); (slot clamps to 0..=2)"] fn BehaviorFunnel_StartProgram (pod : * mut cModel :: Behavior :: BehaviorFunnel , program : Hw :: SaveData :: EPodProgram , slot : i32) -> () = 0x4a2adf80d662fcd7);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_StopAllProgramLoopSounds(&mut pod) -> pod.stop_all_program_loop_sounds(scene);"] fn BehaviorFunnel_StopAllProgramLoopSounds (funnel : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0x27351fba1c7d0bbe);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_StopAtPos(&mut pod, &mut pos) -> pod.stop_at(pos);"] fn BehaviorFunnel_StopAtPos (pod : * mut cModel :: Behavior :: BehaviorFunnel , pos : * mut Hw :: cVec3) -> () = 0xac5aefcdc7b8871f);
    ghidra_func ! (# [deprecated = "BehaviorFunnel_StopLaserChargeEffectAndSound(&mut pod) -> pod.stop_laser_charge(); // (gameext/player/pod.rs)"] fn BehaviorFunnel_StopLaserChargeEffectAndSound (funnel : * mut cModel :: Behavior :: BehaviorFunnel) -> () = 0xc2f2f071e9a8d255);
    ghidra_func ! (# [deprecated = "BehaviorHackingGround_EmitHazardParticle(&mut ground, &mut socket, effect_id, ptr, count) -> ground.emit_hazard_particle(&mut socket, effect_id, mesh_indices); // (gameext/hacking/hacking_enemy.rs)"] fn BehaviorHackingGround_EmitHazardParticle (this : * mut cModel :: Behavior :: BehaviorHackingGround , socket : * mut Effect :: ParticleSocket , effect_id : i32 , mesh_indices : * mut u8 , mesh_count : i32) -> () = 0xbd22f0dd62f25515);
    ghidra_func ! (# [deprecated = "BehaviorHacking_ApplyHackingClearedState(&mut bh) -> bh.apply_hacking_cleared_state(); // (gameext/hacking/behavior_hacking.rs)"] fn BehaviorHacking_ApplyHackingClearedState (this_ptr : * mut cModel :: Behavior :: BehaviorHacking :: BehaviorHacking) -> () = 0xc498f6116ab10935);
    ghidra_func ! (# [deprecated = "BehaviorHacking_SetExActionState(&mut bh, state, value) -> bh.set_ex_action_state(state, value); // (gameext/hacking/behavior_hacking.rs)"] fn BehaviorHacking_SetExActionState (this : * mut cModel :: Behavior :: BehaviorHacking :: BehaviorHacking , state : hap :: hap_action_state , value : i32) -> () = 0x40b711f8451f6669);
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
    ghidra_func ! (fn BehaviorSetItem_ctor (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorSetItem) -> * mut cModel :: Behavior :: BehaviorItem :: BehaviorSetItem = 0xfefb3d4d28a14bdd);
    ghidra_func ! (# [deprecated = "BehaviorSetItem_pick(&mut item) -> item.pick();"] fn BehaviorSetItem_pick (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorSetItem) -> () = 0x46fa5f678e756311);
    ghidra_func ! (# [deprecated = "BehaviorSetItem_vOnPickup(&mut item) -> item.on_pickup();"] fn BehaviorSetItem_vOnPickup (this : * mut cModel :: Behavior :: BehaviorItem :: BehaviorSetItem) -> () = 0x848a1e398da6b6c5);
    ghidra_func ! (# [deprecated = "BehaviorTransporterBa_vClearActivateRequest(&mut ap) -> ap.clear_activate_request(); // (gameext/world/access_points.rs)"] fn BehaviorTransporterBa_vClearActivateRequest (this : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorTransporterBa) -> () = 0x783409426724c10f);
    ghidra_func ! (# [deprecated = "BehaviorTransporterBa_vRequestActivate(&mut ap) -> ap.request_activate(); // (gameext/world/access_points.rs)"] fn BehaviorTransporterBa_vRequestActivate (this : * mut cModel :: Behavior :: BehaviorBa :: BehaviorParentedBa :: BehaviorTransporterBa) -> () = 0xc55404e89c888d77);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_AttachToParent(weapon, parent, stay_drawn) -> weapon.attach_to_parent(parent, stay_drawn != 0); // weapon.is_drawn() reads it back (gameext/animations/weapons.rs)"] fn BehaviorWeapon_AttachToParent (weapon : * mut cModel :: Behavior :: BehaviorWeapon , parent : * mut cModel :: Behavior :: Entity , stay_drawn : BOOL) -> () = 0x69f66446c832fa0c);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_DetachFromOwnerHands(&mut wp) -> wp.detach_from_owner_hands(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_DetachFromOwnerHands (wp : * mut cModel :: Behavior :: BehaviorWeapon , force : BOOL) -> () = 0x18eab19cd7ea31da);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_EmitDisappearEffect(weapon) -> weapon.emit_disappear_effect(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_EmitDisappearEffect (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x14e32c010643c823);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_EndFlyToPoint(weapon) -> weapon.end_fly_to_point(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_EndFlyToPoint (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x3103ece8e05beb71);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_EndLaunch(weapon) -> weapon.end_launch(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_EndLaunch (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x570d7d263e96b05a);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_EndThrow(weapon) -> weapon.end_throw(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_EndThrow (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x73abcf462dc6bef6);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_HideWithParticle(&mut wp) -> wp.hide_with_particle(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_HideWithParticle (weapon : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0xc25293dba3812974);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_IsHeldOrTransitioning(&mut wp).get() -> wp.is_held_or_transitioning(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_IsHeldOrTransitioning (this : * mut cModel :: Behavior :: BehaviorWeapon) -> BOOL = 0xf39cb91a0a476081);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_IsMaxCharged(&mut wp).get() -> wp.is_max_charged(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_IsMaxCharged (this : * mut cModel :: Behavior :: BehaviorWeapon) -> BOOL = 0xf60431570382d4);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_PlayIdleMotion(&mut wp) -> wp.play_idle_motion(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_PlayIdleMotion (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x392007457ac57640);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_PlayMotion(weapon, name, seq_name, flags, fade_secs, start_secs) -> weapon.play_motion(name, seq_name, flags, fade_secs, start_secs); // weapon.motion_name() reads the name back (gameext/animations/weapons.rs)"] fn BehaviorWeapon_PlayMotion (weapon : * mut cModel :: Behavior :: BehaviorWeapon , name : * mut crate :: c_str , seq_name : * mut crate :: c_str , flags : Animation :: Motion :: MotionNodeFlags , fade_secs : f32 , start_secs : f32) -> () = 0xa6e7370254dd96b1);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_ReleaseThrow(weapon, target, variant) -> weapon.release_throw(target.as_mut(), variant); // target: Option<&mut Entity>, null = None; weapon.throw_target() reads it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_ReleaseThrow (this : * mut cModel :: Behavior :: BehaviorWeapon , target : * mut cModel :: Behavior :: Entity , variant : u32) -> () = 0x71ddb5737e0c2fc);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_SetOwner(weapon, owner, mount_bone) -> weapon.set_owner(owner, Some(mount_bone as i16)); // None = -1, the owner's root; weapon.play_owner_clip(name, flags, fade) + weapon.follow_owner_clip() each frame keep a drawn weapon on the owner's clip (gameext/animations/weapons.rs)"] fn BehaviorWeapon_SetOwner (this : * mut cModel :: Behavior :: BehaviorWeapon , owner : * mut cModel :: Behavior :: Entity , mount_bone : i32) -> () = 0x9531074ad8b683c8);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_SetRootMotionXzScale(weapon, scale, hold_secs) -> weapon.set_root_motion_xz_scale(scale, hold_secs); // hold_secs clamped at 0; weapon.root_motion_xz_scale() and weapon.root_motion_xz_scale_secs() read it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_SetRootMotionXzScale (this : * mut cModel :: Behavior :: BehaviorWeapon , scale : f32 , hold_secs : f32) -> () = 0xbbd17d26043414b1);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_Sheathe(weapon) -> weapon.sheathe(); // (gameext/animations/weapons.rs)"] fn BehaviorWeapon_Sheathe (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0xca7b70473801e9c1);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_ShowWithParticle(&mut wp) -> wp.show_with_particle(); // (gameext/player/weapon.rs)"] fn BehaviorWeapon_ShowWithParticle (weapon : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x7f297660b5535259);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_StartFlyToPoint(weapon, &mut target) -> weapon.start_fly_to_point(target); // target: cVec3 by value; weapon.is_flying_to_point() and weapon.flight_anchor_pos() read it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_StartFlyToPoint (this : * mut cModel :: Behavior :: BehaviorWeapon , target : * mut Hw :: cVec3) -> () = 0xfb8fa50fe36dc11d);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_StartLaunch(weapon, &mut dir) -> weapon.launch(dir); // dir: cVec3 by value; weapon.is_launched() and weapon.launch_dir() read it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_StartLaunch (this : * mut cModel :: Behavior :: BehaviorWeapon , dir : * mut Hw :: cVec3) -> () = 0x5faea6d0f81c5520);
    ghidra_func ! (# [deprecated = "BehaviorWeapon_StartThrow(weapon) -> weapon.start_throw(); // weapon.is_thrown() reads it back (gameext/player/weapon.rs)"] fn BehaviorWeapon_StartThrow (this : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0x8fc628cb41306b80);
    ghidra_func ! (# [deprecated = "Behavior_DetachSoundSources(&mut behav) -> behav.detach_sound_sources(); // (gameext/object/behaviorext.rs)"] fn Behavior_DetachSoundSources (this : * mut cModel :: Behavior :: Behavior) -> () = 0x989cbb771b1e0365);
    ghidra_func ! (# [deprecated = "Behavior_GetScenePropIndex(&mut behav) -> behav.scene_prop_index(); // (gameext/object/behaviorext.rs)"] fn Behavior_GetScenePropIndex (this : * mut cModel :: Behavior :: Behavior) -> u32 = 0x3fe5a0054c042025);
    ghidra_func ! (# [deprecated = "Behavior_HasLayoutUserSlotBit(&mut behav, slot).get() -> behav.has_layout_user_slot_bit(slot); // (gameext/object/behaviorext.rs)"] fn Behavior_HasLayoutUserSlotBit (behav : * mut cModel :: Behavior :: Behavior , slot : i16) -> BOOL = 0x44b91d96bf40e8c0);
    ghidra_func ! (# [deprecated = "Behavior_InitModelWork(&mut behav, &mut model_data, has_no_meshes, &mut behav.cObj, instance_count, unique_model_data) -> behav.init_model_work(&mut model_data, instance_count, unique_model_data);"] fn Behavior_InitModelWork (behav : * mut cModel :: Behavior :: Behavior , model_data : * mut cModel :: cModelWork :: cModelData , has_no_meshes : u32 , owner : * mut cModel :: Behavior :: cObj , instance_count : i32 , unique_model_data : u32) -> BOOL = 0x27df9d07bd52cef4);
    ghidra_func ! (# [deprecated = "Behavior_LoadCollision(&mut behav, register) -> behav.load_collision(bool); // the map instance's own collision, from the `col` of its archive"] fn Behavior_LoadCollision (behav : * mut cModel :: Behavior :: Behavior , register_immediately : BOOL) -> BOOL = 0x3b32b4c802c06f56);
    ghidra_func ! (# [deprecated = "Behavior_RegisterAliasByCRC(&mut behav, crc32_ci(name)) -> behav.register_alias(name);"] fn Behavior_RegisterAliasByCRC (this : * mut cModel :: Behavior :: Behavior , crc : u32) -> () = 0xc9e3494f83c7e714);
    ghidra_func ! (# [deprecated = "Behavior_SetCameraAlpha(&mut behav, alpha).get() -> behav.set_camera_alpha(alpha); // (gameext/object/behaviorext.rs)"] fn Behavior_SetCameraAlpha (this : * mut cModel :: Behavior :: Behavior , alpha : f32) -> BOOL = 0x55fb4feb9cb631ed);
    ghidra_func ! (# [deprecated = "Behavior_SetDocumentNodeInt(&mut behav, path, &mut value) -> behav.set_saved_scene_int_property(token, path, value);"] fn Behavior_SetDocumentNodeInt (this : * mut cModel :: Behavior :: Behavior , path : * mut crate :: c_str , value : * mut i32) -> bool = 0xe143c03e7cf51f5a);
    ghidra_func ! (# [deprecated = "Behavior_SetLayoutUserSlotBit(&mut behav, slot, set) -> behav.set_layout_user_slot_bit(slot, set);"] fn Behavior_SetLayoutUserSlotBit (this : * mut cModel :: Behavior :: Behavior , slot : i16 , on : bool) -> () = 0xdefa33f2ca28e75b);
    ghidra_func ! (# [deprecated = "Behavior_StateEquals(&mut behav, state) -> behav.state_equals(state); // (gameext/object/behaviorext.rs)"] fn Behavior_StateEquals (behav : * mut cModel :: Behavior :: Behavior , compare_state : app :: Enums :: AnimationState) -> BOOL = 0xc516e5bcd94e337f);
    ghidra_func ! (# [deprecated = "Behavior_ctor(this, ..) -> this.construct_in_place(..);"] fn Behavior_ctor (this : * mut cModel :: Behavior :: Behavior) -> * mut cModel :: Behavior :: Behavior = 0x5b2ecce355e7298d);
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
    ghidra_func ! (# [deprecated = "BoneAttachment_AttachToEntityBone(&mut ba, entity, bone_id) -> ba.attach_to_entity_bone(entity, bone_id); // (gameext/object/NPC.rs)"] fn BoneAttachment_AttachToEntityBone (this : * mut cModel :: Behavior :: BAB :: Player :: BoneAttachment , entity : * mut cModel :: Behavior :: Entity , bone_id : i32) -> () = 0xa6f28fffd7d1386f);
    ghidra_func ! (# [deprecated = "BoneAttachment_CopyFrom(&mut dst, &mut src) -> dst.copy_from(src); // (gameext/object/NPC.rs)"] fn BoneAttachment_CopyFrom (this : * mut cModel :: Behavior :: BAB :: Player :: BoneAttachment , other : * mut cModel :: Behavior :: BAB :: Player :: BoneAttachment) -> () = 0xbd47ec449b63a93c);
    ghidra_func ! (# [deprecated = "BoneAttachment_GetTargetEntity(&mut att) -> att.target_entity(); // (gameext/object/NPC.rs)"] fn BoneAttachment_GetTargetEntity (this : * mut cModel :: Behavior :: BAB :: Player :: BoneAttachment) -> * mut cModel :: Behavior :: Entity = 0xb8e0b734d5471407);
    ghidra_func ! (# [deprecated = "BoneAttachment_RegisterOwner(&mut ba, owner).get() -> ba.register_owner(owner); // (gameext/object/NPC.rs)"] fn BoneAttachment_RegisterOwner (this : * mut cModel :: Behavior :: BAB :: Player :: BoneAttachment , owner : * mut cModel :: Behavior :: Entity) -> BOOL = 0x482f89b9b090fb3c);
    ghidra_func ! (# [deprecated = "BoneAttachment_Reset(&mut ba) -> ba.reset(); // (gameext/object/NPC.rs)"] fn BoneAttachment_Reset (this : * mut cModel :: Behavior :: BAB :: Player :: BoneAttachment) -> () = 0xcdff6482b359e4bb);
    ghidra_func ! (# [deprecated = "BoneLookAtController_ClearLookAt(&mut ctrl) -> ctrl.clear_look_at(); // (gameext/entity/entityhandleext.rs)"] fn BoneLookAtController_ClearLookAt (this : * mut cModel :: Entity :: BoneLookAtController) -> () = 0xd5737fe7a398f53d);
    ghidra_func ! (# [deprecated = "BoneLookAtController_InitBones(&mut ctrl, entity, bone_a, bone_b) -> ctrl.init_bones(entity, bone_a, bone_b); // (gameext/entity/entityhandleext.rs)"] fn BoneLookAtController_InitBones (this : * mut cModel :: Entity :: BoneLookAtController , entity : * mut cModel :: Behavior :: Entity , head_bone_id : i32 , neck_bone_id : i32) -> () = 0x244facc6d7d4517c);
    ghidra_func ! (# [deprecated = "BoneLookAtController_SetLookLimits(&mut ctrl, &mut offset, max_yaw, max_pitch, reset) -> ctrl.set_look_limits(offset, max_yaw, max_pitch, reset); // (gameext/entity/entityhandleext.rs)"] fn BoneLookAtController_SetLookLimits (this : * mut cModel :: Entity :: BoneLookAtController , base_euler_offset : * mut Math :: cVec4 , max_yaw_rad : f32 , max_pitch_rad : f32 , reset_vel : BOOL) -> () = 0x5cb25dcdf1f40315);
    ghidra_func ! (# [deprecated = "BoneLookAtController_SetLookLimitsAsymmetric(&mut ctrl, &mut offset, max_yaw, max_pitch, min_yaw, min_pitch, reset) -> ctrl.set_look_limits_asymmetric(offset, max_yaw, max_pitch, min_yaw, min_pitch, reset); // (gameext/entity/entityhandleext.rs)"] fn BoneLookAtController_SetLookLimitsAsymmetric (this : * mut cModel :: Entity :: BoneLookAtController , base_euler_offset : * mut Math :: cVec4 , max_yaw_rad : f32 , max_pitch_rad : f32 , min_yaw_rad : f32 , min_pitch_rad : f32 , reset_offset : BOOL) -> () = 0x9b68b670af843b90);
    ghidra_func ! (# [deprecated = "BuildSaveStateSnapshot(buf, 0, 0) -> capture_hap_state(hap);"] fn BuildSaveStateSnapshot (outStateText : * mut crate :: c_str , mode : i32 , chapterSelectId : i32) -> bool = 0x5bdf037aa5271bef);
    ghidra_func ! (# [deprecated = "BuildTransformationMatrix(&mut mat, &mut pos, &mut rot, &mut scale) -> mat = Matrix4x4f::from_trs(pos, rot, scale); // (gameext/math/mathext.rs)"] fn BuildTransformationMatrix (transform : * mut Math :: Matrix4x4f , position : * mut Hw :: cVec3 , rotation : * mut Hw :: cVec3 , scale : * mut Hw :: cVec3) -> () = 0x433a7ed92ed30957);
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
    ghidra_func ! (# [deprecated = "ChapterSelect_JumpToPhase(phase, sub_phase, chapter_index_1based) -> chapter_select_jump(scene, chapter_index, character); // (gameext/progress/chapters.rs)"] fn ChapterSelect_JumpToPhase (phase : u32 , sub_phase : * mut crate :: c_str , chapter_index_1based : u32) -> BOOL = 0xaf3e5c14f7605912);
    ghidra_func ! (# [deprecated = "CharacterController_ClearInputBuffers(&mut cc) -> cc.clear_input_buffers(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_ClearInputBuffers (cc : * mut cModel :: CharaterController :: CharacterController) -> () = 0x737276dcf3b8c1f7);
    ghidra_func ! (# [deprecated = "CharacterController_ClearLockOnDevicePress(&mut cc) -> cc.clear_lock_on_device_press(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_ClearLockOnDevicePress (cc : * mut cModel :: CharaterController :: CharacterController) -> () = 0xb0acecf5aa9da902);
    ghidra_func ! (# [deprecated = "CharacterController_GetGamepadCameraBasis(&cc, &mut out) -> cc.gamepad_camera_basis(); (Some(out) while gamepad input is on)"] fn CharacterController_GetGamepadCameraBasis (cc : * mut cModel :: CharaterController :: CharacterController , out_basis : * mut Math :: Matrix4x4f) -> * mut Math :: Matrix4x4f = 0xea97b40e7f039794);
    ghidra_func ! (# [deprecated = "CharacterController_GetMoveAngle(&mut cc) -> cc.move_angle(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_GetMoveAngle (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0xecf78e3df675f96c);
    ghidra_func ! (# [deprecated = "CharacterController_GetMoveMagnitude(&mut cc) -> cc.move_magnitude(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_GetMoveMagnitude (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0xb924db275ea6eadc);
    ghidra_func ! (# [deprecated = "CharacterController_GetMoveMagnitudeSq(&mut cc) -> cc.move_magnitude_sq(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_GetMoveMagnitudeSq (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0xc2b7addde727b109);
    ghidra_func ! (# [deprecated = "CharacterController_GetMoveYaw(&mut cc) -> cc.move_yaw(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_GetMoveYaw (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0xcc506f5f545f3d8c);
    ghidra_func ! (# [deprecated = "CharacterController_GetSelf_DestructHeldTime(&cc) -> cc.self_destruct_held_seconds();"] fn CharacterController_GetSelf_DestructHeldTime (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0xa16cf31b10af5be1);
    ghidra_func ! (# [deprecated = "CharacterController_GetTurnAngle(&mut cc) -> cc.turn_angle(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_GetTurnAngle (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0xcf4d84c7341b1e9c);
    ghidra_func ! (# [deprecated = "CharacterController_GetTurnInput(&cc, &mut delta) -> delta = cc.camera_turn_input();"] fn CharacterController_GetTurnInput (cc : * mut cModel :: CharaterController :: CharacterController , out_turn : * mut cModel :: cModelWork :: Camera :: CamMovementDelta) -> * mut cModel :: cModelWork :: Camera :: CamMovementDelta = 0x8ca7938248201a8e);
    ghidra_func ! (# [deprecated = "CharacterController_GetTurnMagnitude(&mut cc) -> cc.turn_magnitude(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_GetTurnMagnitude (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0x2bb8e16add7494a9);
    ghidra_func ! (# [deprecated = "CharacterController_GetTurnMagnitudeSq(&mut cc) -> cc.turn_magnitude_sq(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_GetTurnMagnitudeSq (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0x506ec1d2afd81f79);
    ghidra_func ! (# [deprecated = "CharacterController_GetTurnYaw(&mut cc) -> cc.turn_yaw(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_GetTurnYaw (cc : * mut cModel :: CharaterController :: CharacterController) -> f32 = 0xb627c5bf7eeb09cc);
    ghidra_func ! (# [deprecated = "CharacterController_IsCameraResetHeld(&mut cc).get() -> cc.camera_reset_held(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsCameraResetHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x8e94a9a85c00bc20);
    ghidra_func ! (# [deprecated = "CharacterController_IsCameraResetPressed(&cc) != 0 -> cc.camera_reset_pressed();"] fn CharacterController_IsCameraResetPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x8a8c5095053ce601);
    ghidra_func ! (# [deprecated = "CharacterController_IsDashBuffered(&mut cc).get() -> cc.dash_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsDashBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> i32 = 0xf16480f1a177c7f1);
    ghidra_func ! (# [deprecated = "CharacterController_IsHeavyAttackBuffered(&mut cc).get() -> cc.heavy_attack_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsHeavyAttackBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x73a8093b0681635b);
    ghidra_func ! (# [deprecated = "CharacterController_IsHeavyAttackHeld(&mut cc) -> cc.heavy_attack_held(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsHeavyAttackHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> cModel :: CharaterController :: HeldFlags = 0x6a59004ec621b967);
    ghidra_func ! (# [deprecated = "CharacterController_IsHeavyAttackPressed(&mut cc) -> cc.heavy_attack_pressed(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsHeavyAttackPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> cModel :: CharaterController :: CCFlags = 0x77d7cef948289dd1);
    ghidra_func ! (# [deprecated = "CharacterController_IsInteractBuffered(&mut cc).get() -> cc.interact_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsInteractBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x52272d3725d0a22b);
    ghidra_func ! (# [deprecated = "CharacterController_IsInteractHeld(&cc).get() -> cc.interact_held();"] fn CharacterController_IsInteractHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0xc51fe965a703b9ea);
    ghidra_func ! (# [deprecated = "CharacterController_IsJumpBuffered(&mut cc).get() -> cc.jump_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsJumpBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x6fa5446ea2421847);
    ghidra_func ! (# [deprecated = "CharacterController_IsLightAttackBuffered(&mut cc).get() -> cc.light_attack_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLightAttackBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0xfb20c6ff29dcdac4);
    ghidra_func ! (# [deprecated = "CharacterController_IsLightAttackHeld(&mut cc) -> cc.light_attack_held(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLightAttackHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> cModel :: CharaterController :: HeldFlags = 0xdbafa5ea2eff2377);
    ghidra_func ! (# [deprecated = "CharacterController_IsLightAttackPressed(&mut cc) -> cc.light_attack_pressed(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLightAttackPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> cModel :: CharaterController :: CCFlags = 0xa4dc8ff8722688aa);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnBuffered(&mut cc).get() -> cc.lock_on_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLockOnBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> i32 = 0xc72e18416cf55dcd);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnDeviceBuffered(&mut cc).get() -> cc.is_lock_on_device_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLockOnDeviceBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0xcaffd5d67554c644);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnHeld(&mut cc).get() -> cc.lock_on_held(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLockOnHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x282515e6ce13236d);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnSwitchLeftPressed(&mut cc).get() -> cc.lock_on_switch_left_pressed(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLockOnSwitchLeftPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x57f0b79f3fb86e90);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnSwitchPressed(&cc).get() -> cc.lock_on_switch_pressed();"] fn CharacterController_IsLockOnSwitchPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x9a8d3ea246144dc7);
    ghidra_func ! (# [deprecated = "CharacterController_IsLockOnSwitchRightPressed(&mut cc).get() -> cc.lock_on_switch_right_pressed(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsLockOnSwitchRightPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x661b43de36b1cad0);
    ghidra_func ! (# [deprecated = "CharacterController_IsPodProgramBuffered(&mut cc).get() -> cc.pod_program_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsPodProgramBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0x82d8b1d2e38aa410);
    ghidra_func ! (# [deprecated = "CharacterController_IsPodProgramHeld(&cc) != 0 -> cc.pod_program_held();"] fn CharacterController_IsPodProgramHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> cModel :: CharaterController :: HeldFlags = 0x500ffab2922977dd);
    ghidra_func ! (# [deprecated = "CharacterController_IsSelf_DestructHeld(&mut cc).get() -> cc.self_destruct_held(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsSelf_DestructHeld (cc : * mut cModel :: CharaterController :: CharacterController) -> BOOL = 0xe7e1f2d3bf807326);
    ghidra_func ! (# [deprecated = "CharacterController_IsShootBuffered(&mut cc).get() -> cc.shoot_buffered(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsShootBuffered (cc : * mut cModel :: CharaterController :: CharacterController) -> i32 = 0x6579bb81bd24041a);
    ghidra_func ! (# [deprecated = "CharacterController_IsShooting(&cc) -> cc.is_shooting();"] fn CharacterController_IsShooting (cc : * mut cModel :: CharaterController :: CharacterController) -> cModel :: CharaterController :: HeldFlags = 0x6c9e44be9e7203e0);
    ghidra_func ! (# [deprecated = "CharacterController_IsSwitchWeaponSetPressed(&mut cc) -> cc.switch_weapon_set_pressed(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsSwitchWeaponSetPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> cModel :: CharaterController :: CCFlags = 0xe8474b6af8254129);
    ghidra_func ! (# [deprecated = "CharacterController_IsUseItemPressed(&mut cc).get() -> cc.use_item_pressed(); // (gameext/object/chactercontroller_ext.rs)"] fn CharacterController_IsUseItemPressed (cc : * mut cModel :: CharaterController :: CharacterController) -> i32 = 0xacbafca202d96f8c);
    ghidra_func ! (# [deprecated = "CharacterController_SetControlledPlayer(&mut cc, pl0000) -> cc.set_controlled_player(pl0000);"] fn CharacterController_SetControlledPlayer (cc : * mut cModel :: CharaterController :: CharacterController , character : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> () = 0xdb71f1dbdba5a385);
    ghidra_func ! (# [deprecated = "CharacterController_SetPressBufferFrames(&mut cc, frames) -> cc.set_press_buffer_frames(frames);"] fn CharacterController_SetPressBufferFrames (cc : * mut cModel :: CharaterController :: CharacterController , frames : i32) -> () = 0x3ec4ccb592d5d57c);
    ghidra_func ! (# [deprecated = "CharacterController_ctor(&mut cc) -> CharacterController::new();"] fn CharacterController_ctor (cc : * mut cModel :: CharaterController :: CharacterController) -> * mut cModel :: CharaterController :: CharacterController = 0xdc644bb937f3dfc3);
    ghidra_func ! (# [deprecated = "CheckTriggers_FindHitDisabledArea(&mut pos) -> find_hit_disabled_area(scene, pos);"] fn CheckTriggers_FindHitDisabledArea (vec3f : * mut Hw :: cVec3) -> * mut hap :: Action = 0x72850d8740d52ea6);
    ghidra_func ! (# [deprecated = "Collision_SweepCapsuleByChannelPreset(&mut hit, &mut s, &mut e, r, ch) -> sweep_capsule(scene, s, e, r, ch); // (gameext/physics/collision.rs)"] fn Collision_SweepCapsuleByChannelPreset (out_hit : * mut Fw :: CollisionHitInfo , sweep_start : * mut Math :: cVec4 , sweep_end : * mut Math :: cVec4 , radius : f32 , channel : Fw :: CollisionChannel) -> bool = 0xe77c6828e0cd87e);
    ghidra_func ! (fn ComputeGridXZ (out_vec : * mut Hw :: cVec3 , q : * mut i32 , r : * mut i32 , in_pos_xz : * mut Math :: cVec4) -> () = 0xea042e63849d3bab);
    ghidra_func ! (# [deprecated = "ConvertLocalizationToWchar(&mut game_globals().g_TextLoadManager, hash, bank) -> game_globals().g_TextLoadManager.localize(hash, bank);"] fn ConvertLocalizationToWchar (this : * mut Hw :: TextLoadManager , hash : u32 , index : u32) -> * mut crate :: c_wstr = 0x1aaf51406364a173);
    ghidra_func ! (# [deprecated = "CreateComputeShaderFromBlob(&mut mgr.m_ComputeShader, blob, size) + ring Recreate loop -> select_cube_tex_manager.init_buffers(blob, size, slot_count); (cSelectCubeTexManager::Init)"] fn CreateComputeShaderFromBlob (outSlot : * mut Hw :: Graphics :: cOwningResourceSlot , pShaderBytes : * mut () , nShaderSize : u32) -> i32 = 0xd1ba153d12ac4dbc);
    ghidra_func ! (# [deprecated = "CreateConstantBufferWithData(&mut slot, &mut data, size_of(data), &mut heap) -> slot.create_with_data(&mut data, &mut heap);"] fn CreateConstantBufferWithData (slot : * mut Hw :: Graphics :: cConstantBufferSlot , initialData : * mut () , byteSize : u32 , heap : * mut Hw :: cHeapInfo) -> u32 = 0xdd7b3c2f298b5527);
    ghidra_func ! (# [deprecated = "CreateFixedSizeDepthSurface(&mut container, w, h, msaa, stencil_format, stencil_mode, 0) -> container.create_fixed_size(w, h, msaa, stencil_format != 0, stencil_mode);"] fn CreateFixedSizeDepthSurface (container : * mut Hw :: Graphics :: DepthSurfaceContainer , uWidth : u32 , uHeight : u32 , iMsaaLevelIndex : i32 , bUseStencilFormat : u32 , uStencilMode : u32 , uUnknown0x1c : u32) -> BOOL = 0x72b11b233498b912);
    ghidra_func ! (# [deprecated = "CreatePixelShaderFromBytecode(&mut handle, bytes, len) -> handle.create_pixel_shader(bytes);"] fn CreatePixelShaderFromBytecode (outHandle : * mut Hw :: Graphics :: cShaderHandle , pBytecode : * mut () , uByteSize : u64) -> BOOL = 0x4d4d84d6cdbbd759);
    ghidra_func ! (fn CreateSceneStateNameFromString (scene_State : * mut hap :: SceneState , scene_state_name : * mut crate :: c_str) -> * mut hap :: SceneState = 0x53a3ab5ab7317649);
    ghidra_func ! (# [deprecated = "CreateSoundEvent(name, source, bone, flags) -> create_sound_event(name, source, bone, flags); // (gameext/audio/sound.rs)"] fn CreateSoundEvent (soundName : * mut crate :: c_str , source : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , boneIndex : u32 , soundFlags : cModel :: Behavior :: SoundEventFlags) -> u32 = 0xa0f8740cd1543273);
    ghidra_func ! (# [deprecated = "CreateSoundEventAtPosition(name, &mut position, null_mut(), -1, SoundEventFlags::SOUND_EVENT_FLAG_NONE) -> WorldSound::play(scene, name, position); // position: cVec3 with w 1; None where the raw call returns 0 (gameext/audio/world_sound.rs)"] fn CreateSoundEventAtPosition (soundName : * mut crate :: c_str , position : * mut Math :: cVec4 , source : * mut cModel :: Behavior :: BAB :: BehaviorAppBase , boneIdx : i32 , flags : cModel :: Behavior :: SoundEventFlags) -> u32 = 0x7e3854121f639c26);
    ghidra_func ! (# [deprecated = "CreateTextureResourceFromDesc(&mut texture, &mut desc) -> texture.create_from_desc(&mut desc);"] fn CreateTextureResourceFromDesc (texture : * mut Hw :: Graphics :: cTexture , desc : * mut Hw :: Texture :: Request :: TextureDesc) -> i32 = 0xe37e2c6e72add7f3);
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
    ghidra_func ! (# [deprecated = "DropManager_ClearActiveDropsAndPickups() -> clear_active_drops(scene);"] fn DropManager_ClearActiveDropsAndPickups () -> () = 0x5b71076278badd73);
    ghidra_func ! (# [deprecated = "DropManager_ClearSecondaryDrops() -> clear_secondary_drops(scene);"] fn DropManager_ClearSecondaryDrops () -> () = 0xb9b9ad99220964f9);
    ghidra_func ! (# [deprecated = "DxgiFormatBytesPerPixel(format) -> dxgi_format_bytes_per_pixel(format); (gameext/hw/graphics/texture.rs)"] fn DxgiFormatBytesPerPixel (format : crate :: DXGI_FORMAT) -> i32 = 0x6228a370638177e1);
    ghidra_func ! (# [deprecated = "DynamicVec3Array_Parse(&mut arc, &mut values) -> arc.read_vec3_array(&mut values);"] fn DynamicVec3Array_Parse (archive : * mut lib :: Archive , pValues : * mut crate :: generics :: DynamicArray < Hw :: cVec3 >) -> bool = 0x752126d79a60ab7);
    ghidra_func ! (# [deprecated = "EffectArea_ClearAreaFlags(room, area_no) -> effect_area::clear_effect_area_request(room, area_no);"] fn EffectArea_ClearAreaFlags (filter_phase_group : i32 , area_index : u16) -> () = 0x39833ee70369b849);
    ghidra_func ! (# [deprecated = "EffectArea_SetAreaActive(room, area_no, active, instant) -> effect_area::set_effect_area_active(room, area_no, active, instant);"] fn EffectArea_SetAreaActive (filter_phase_group : i32 , area_index : u16 , active : i32 , instant : i32) -> () = 0x9d740626612a04fe);
    ghidra_func ! (# [deprecated = "EffectContainerId_FindEffectEntry(&mut container) -> container.find_entry(); // (gameext/effects/effect_resource.rs)"] fn EffectContainerId_FindEffectEntry (container : * mut Effect :: EffectContainerId) -> * mut Hw :: EffectResource = 0xf20c64b1b0554ebf);
    ghidra_func ! (fn EffectContainerId_GetObjIdAsString (buffer : * mut crate :: c_str , buffer_len : u64 , container : * mut Effect :: EffectContainerId) -> i32 = 0x80cb04106ee890ba);
    ghidra_func ! (# [deprecated = "renamed to ParticleSocket_CreateController"] fn EffectHandle_SetParticleSocket (this : * mut Effect :: ParticleSocket) -> BOOL = 0x18731cf94da946f9);
    ghidra_func ! (fn EffectResourceEntry_Allocate () -> * mut Hw :: EffectResourceEntry = 0x8ff22841dde03b26);
    ghidra_func ! (fn EffectResourceEntry_InsertIntoBTree (unused : * mut Hw :: EffectResourceEntry , entry : * mut Hw :: EffectResourceEntry) -> i32 = 0xc1da5466249c7f12);
    ghidra_func ! (# [deprecated = "EffectResourceId_EffFileExists(&mut id) -> id.file_exists(); // EffectResourceId::grid_effect(grid_nr) builds the kind-6 id"] fn EffectResourceId_EffFileExists (this : * mut Effect :: EffectContainerId) -> BOOL = 0x343fb5a8d097a99);
    ghidra_func ! (# [deprecated = "renamed to EffectContainerId_FindInEntryTree"] fn EffectResourceId_Find (container : * mut Effect :: EffectContainerId) -> * mut Hw :: EffectResourceEntry = 0x6a5a76ce3272068f);
    ghidra_func ! (# [deprecated = "EffectResourceId_HasSstRemapped(container, sst_id) -> container.has_sst(sst_id);"] fn EffectResourceId_HasSstRemapped (container : * mut Effect :: EffectContainerId , sst_id : i32) -> i32 = 0x830e2841f91f5097);
    ghidra_func ! (# [deprecated = "EffectResourceId_RegisterSimple(&mut id) -> id.register_simple();"] fn EffectResourceId_RegisterSimple (id : * mut Effect :: EffectContainerId) -> () = 0x3364ec8341918f19);
    ghidra_func ! (# [deprecated = "Effect_ControllerBase_AddEffect(controller, esp) -> controller.add_to_effect_chain(esp);"] fn Effect_ControllerBase_AddEffect (this : * mut Effect :: ControllerBase , esp : * mut Effect :: cEspBase) -> () = 0xa5b4eb7a961a584c);
    ghidra_func ! (# [deprecated = "Effect_ControllerBase_DestroyAllEffects(controller) -> controller.destroy();"] fn Effect_ControllerBase_DestroyAllEffects (this : * mut Effect :: ControllerBase) -> () = 0x3292424a2030c16c);
    ghidra_func ! (# [deprecated = "renamed to ParticleSocket_FadeOutAreaEffects"] fn Effect_ControllerNormalImpl_disable (this : * mut Effect :: ParticleSocket , area_data : * mut Effect :: EffectAreaScrPlayerData , fade_length : f32) -> () = 0x94a8c6787180b381);
    ghidra_func ! (fn Effect_NodeFree (unused : u64 , node : * mut Hw :: EffectNode) -> i32 = 0x288c286fcfa6d88b);
    ghidra_func ! (fn Effect_NodeTreeInsert (tree_root : * mut * mut Hw :: EffectNode , node : * mut Hw :: EffectNode) -> i32 = 0xf0b0f8e88762a0ed);
    ghidra_func ! (# [deprecated = "Em0030Parts_TriggerSuicideExplosion(&mut part) -> part.trigger_suicide_explosion(scene); // (gameext/enemy/em_variants.rs)"] fn Em0030Parts_TriggerSuicideExplosion (this : * mut cModel :: Behavior :: Em0030Parts) -> () = 0xcf18074572fc94b2);
    ghidra_func ! (# [deprecated = "Em0030Parts_UpdateWeaponAndBulletSpawns(&mut part) -> part.fire_gun_bullet(scene); // (gameext/enemy/em_variants.rs)"] fn Em0030Parts_UpdateWeaponAndBulletSpawns (this : * mut cModel :: Behavior :: Em0030Parts) -> () = 0x162a2c47259291a8);
    ghidra_func ! (# [deprecated = "Em0030_CountActiveSubUnits(&mut em, mode) -> em.active_sub_unit_count(filter); // (gameext/enemy/em_variants.rs)"] fn Em0030_CountActiveSubUnits (this : * mut cModel :: Behavior :: EmBase :: Em0030 , filter_mode : i32) -> i32 = 0x7efdc2d286bd3e4);
    ghidra_func ! (# [deprecated = "Em0090_vApplyShieldDamage(&mut em, &mut hit, dmg, part_id) -> em.apply_shield_damage(hit, dmg, slot); // (gameext/enemy/em_variants.rs)"] fn Em0090_vApplyShieldDamage (this : * mut cModel :: Behavior :: EmBase :: Em0090 , hit : * mut cModel :: cDmgHitWk , damage : i32 , part_id : i32) -> () = 0x5f450e27f26c7858);
    ghidra_func ! (# [deprecated = "Em0090_vTryPartnerAction(&mut em).get() -> em.try_partner_action(scene); // (gameext/enemy/em_variants.rs)"] fn Em0090_vTryPartnerAction (this : * mut cModel :: Behavior :: EmBase :: Em0090) -> BOOL = 0x9d2311ff869f3de5);
    ghidra_func ! (# [deprecated = "Em1080_ReleaseCorpseBody(&mut em) -> em.release_corpse_body(scene); // (gameext/enemy/em_variants.rs)"] fn Em1080_ReleaseCorpseBody (this : * mut cModel :: Behavior :: EmBase :: Em1080) -> () = 0x8730817afcff16bd);
    ghidra_func ! (# [deprecated = "Em1080_SetCorpseVisualMode(&mut em, prev, mode) -> em.set_corpse_visual_mode(prev, mode); // (gameext/enemy/em_variants.rs)"] fn Em1080_SetCorpseVisualMode (this : * mut cModel :: Behavior :: EmBase :: Em1080 , prev_mode : i32 , mode : i32) -> () = 0x3e361d120874305f);
    ghidra_func ! (# [deprecated = "EmBaseManagerImplement_vHasControlledEnemy(&mut mgr, null_mut()) -> mgr.has_tracked_enemy();"] fn EmBaseManagerImplement_vHasControlledEnemy (this : * mut cModel :: Behavior :: EmBase :: EmBaseManagerImplement , unused : * mut cModel :: Behavior :: EmBase :: EmBase) -> i32 = 0x37f3aa88a0b8fe31);
    ghidra_func ! (# [deprecated = "EmBaseManagerImplement_vIsHijacked(&mut mgr, &mut em) -> mgr.is_hijacked(em);"] fn EmBaseManagerImplement_vIsHijacked (this : * mut cModel :: Behavior :: EmBase :: EmBaseManagerImplement , em : * mut cModel :: Behavior :: EmBase :: EmBase) -> i32 = 0xb42396082eb7b0ba);
    ghidra_func ! (# [deprecated = "EmBase_1406b7880(&mut em) -> em.update_controlled_ai_input(scene);"] fn EmBase_1406b7880 (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x6569c84a2be698fb);
    ghidra_func ! (# [deprecated = "renamed to EmBase_UpdateTimeScale"] fn EmBase_1406faaa0 (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x2eaeeaf94b811b79);
    ghidra_func ! (# [deprecated = "EmBase_ApplyCombustEffect(&mut em, seconds) -> em.apply_combust_effect(seconds);"] fn EmBase_ApplyCombustEffect (this : * mut cModel :: Behavior :: EmBase :: EmBase , seconds : f32) -> () = 0x2b153e73fd891dfe);
    ghidra_func ! (# [deprecated = "EmBase_ApplyStunEffect(&mut em, seconds) -> em.apply_stun_effect(seconds);"] fn EmBase_ApplyStunEffect (this : * mut cModel :: Behavior :: EmBase :: EmBase , seconds : f32) -> () = 0x637f1030db024151);
    ghidra_func ! (# [deprecated = "EmBase_CalculateDamage(&mut enemy, base_damage, level_difference) -> enemy.calculate_damage(base_damage, level_difference);"] fn EmBase_CalculateDamage (this : * mut cModel :: Behavior :: EmBase :: EmBase , base_dmg : i32 , level_diff : i32) -> i32 = 0x85c6f76d08a489f0);
    ghidra_func ! (# [deprecated = "EmBase_CanBeStunned(&em).get() -> em.can_be_stunned();"] fn EmBase_CanBeStunned (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> BOOL = 0x6fc495fb349dc88b);
    ghidra_func ! (# [deprecated = "EmBase_CanBeTaunted(&mut em) -> em.can_be_taunted();"] fn EmBase_CanBeTaunted (enemy : * mut cModel :: Behavior :: EmBase :: EmBase) -> BOOL = 0x5b36458c1695cc05);
    ghidra_func ! (# [deprecated = "EmBase_ClearHateTarget(&mut enemy) -> enemy.clear_hate_target();"] fn EmBase_ClearHateTarget (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xa9d19b34a4d7fb3e);
    ghidra_func ! (# [deprecated = "EmBase_EmitViewerParticle(&mut em, id, prop) -> em.emit_viewer_particle(scene, id, prop.get());"] fn EmBase_EmitViewerParticle (this : * mut cModel :: Behavior :: EmBase :: EmBase , effect_id : i32 , propagate_em0030_parts : BOOL) -> () = 0x504f99a30fdd1d7a);
    ghidra_func ! (# [deprecated = "EmBase_EndVoltEffect(&mut em) -> em.end_volt_shock();"] fn EmBase_EndVoltEffect (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xda90048554738432);
    ghidra_func ! (# [deprecated = "EmBase_FireAimedBulletFromBone(&mut em, bone, &mut off, spd, aim, alt, out, rnd, spread) -> em.fire_aimed_bullet_from_bone(scene, bone, off, spd, aim, alt, spread, out); // (gameext/enemy/em_base.rs)"] fn EmBase_FireAimedBulletFromBone (this : * mut cModel :: Behavior :: EmBase :: EmBase , bone_id : i32 , offset : * mut Math :: cVec4 , speed_scale : f32 , aim_at_target : BOOL , use_alt_weapon__type : BOOL , out_spawn_pos : * mut Math :: cVec4 , apply_spread : BOOL , spread_scale : f32) -> () = 0xeb4e5ae51473276);
    ghidra_func ! (# [deprecated = "EmBase_FireBone130Bullet(&mut em, mode) -> em.fire_bone_130_bullet(scene, mode);"] fn EmBase_FireBone130Bullet (this : * mut cModel :: Behavior :: EmBase :: EmBase , mode : u32) -> () = 0x60fe0c06dde99ec);
    ghidra_func ! (# [deprecated = "EmBase_FireControlledHeadBullet(&mut em) -> em.fire_controlled_head_bullet(scene);"] fn EmBase_FireControlledHeadBullet (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xbced00ed65f1823);
    ghidra_func ! (# [deprecated = "EmBase_FireControlledWeaponShot(&mut em) -> em.fire_controlled_weapon_shot(scene);"] fn EmBase_FireControlledWeaponShot (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x485f5299e6901aa);
    ghidra_func ! (# [deprecated = "EmBase_FireHoverFlightBullet(&mut em) -> em.fire_hover_flight_bullet(scene);"] fn EmBase_FireHoverFlightBullet (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xb70ecd5652dc0100);
    ghidra_func ! (# [deprecated = "EmBase_FireRingSpread21Bullets(&mut em, bone, &mut off, out) -> em.fire_ring_spread_21_bullets(scene, bone, off, out);"] fn EmBase_FireRingSpread21Bullets (this : * mut cModel :: Behavior :: EmBase :: EmBase , bone_id : i32 , offset : * mut Math :: cVec4 , direction : * mut Math :: cVec4) -> () = 0x19de8a1f5eed1ab0);
    ghidra_func ! (# [deprecated = "EmBase_GetAttackDamageScale(&mut em) -> em.attack_damage_scale(); // (gameext/enemy/em_base.rs)"] fn EmBase_GetAttackDamageScale (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> f32 = 0xd5bddb2906b037dd);
    ghidra_func ! (# [deprecated = "EmBase_GetCharacterController(&em) -> em.character_controller(); (em.character_controller_mut() for a mutable one)"] fn EmBase_GetCharacterController (emb : * mut cModel :: Behavior :: EmBase :: EmBase) -> * mut cModel :: CharaterController :: CharacterController = 0xafd2c35ccdf7dc29);
    ghidra_func ! (# [deprecated = "EmBase_GetExpInfoByLevel(&mut em) -> em.exp_base_attack_for_level(); // (gameext/enemy/em_base.rs)"] fn EmBase_GetExpInfoByLevel (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> i32 = 0xb4c73847acbc2607);
    ghidra_func ! (# [deprecated = "EmBase_IsVoltEffectActive(&em).get() -> em.is_volt_shocked();"] fn EmBase_IsVoltEffectActive (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> BOOL = 0xae4c9e8887aea0e0);
    ghidra_func ! (# [deprecated = "EmBase_KillAfterHackOver(&mut em) -> em.kill_after_hack_over();"] fn EmBase_KillAfterHackOver (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x4e89c814a5c0027d);
    ghidra_func ! (# [deprecated = "EmBase_OnAccBoostHijacked(&mut enemy, &mut player) -> enemy.on_accessory_hijacked(&mut player);"] fn EmBase_OnAccBoostHijacked (this : * mut cModel :: Behavior :: EmBase :: EmBase , player_entity : * mut cModel :: Behavior :: Entity) -> () = 0x24b74e32d0d7d13e);
    ghidra_func ! (# [deprecated = "EmBase_OnHijacked(&mut em, &mut player_handle, hack_type) -> em.on_hijacked(&mut player_handle, hack_type);"] fn EmBase_OnHijacked (this : * mut cModel :: Behavior :: EmBase :: EmBase , player_handle : * mut cModel :: Entity :: EntityHandle , hack__type : i32) -> () = 0xe0eb45a53b9b7bb2);
    ghidra_func ! (# [deprecated = "EmBase_ResetRecoveryCollisionPositions(&mut em, &mut pos) -> em.reset_recovery_collision_positions(pos); // (gameext/enemy/em_base.rs)"] fn EmBase_ResetRecoveryCollisionPositions (this : * mut cModel :: Behavior :: EmBase :: EmBase , pos : * mut Math :: cVec4) -> () = 0xb414eee0048f6271);
    ghidra_func ! (# [deprecated = "EmBase_SetClosestAvoidEntity(&mut em, &mut handle) -> em.set_closest_avoid_entity(scene, handle);"] fn EmBase_SetClosestAvoidEntity (this : * mut cModel :: Behavior :: EmBase :: EmBase , handle : * mut cModel :: Entity :: EntityHandle) -> () = 0x9fcc38e2dc3789e8);
    ghidra_func ! (# [deprecated = "EmBase_SetHateTarget(&mut em, &mut source) -> em.set_hate_target(&mut source);"] fn EmBase_SetHateTarget (this : * mut cModel :: Behavior :: EmBase :: EmBase , source : * mut cModel :: Behavior :: cObj) -> () = 0x39c94c4cf355b20d);
    ghidra_func ! (# [deprecated = "EmBase_SetMoveLockTimer(&mut enemy, duration) -> enemy.lock_movement_for(duration);"] fn EmBase_SetMoveLockTimer (this : * mut cModel :: Behavior :: EmBase :: EmBase , seconds : f32) -> () = 0xb0a7e6da4da1e73d);
    ghidra_func ! (# [deprecated = "EmBase_SetTargetHandle(&mut enemy, &mut target) -> enemy.set_target(target);"] fn EmBase_SetTargetHandle (this : * mut cModel :: Behavior :: EmBase :: EmBase , target : * mut cModel :: Entity :: EntityHandle) -> () = 0x86d800e222f617bf);
    ghidra_func ! (# [deprecated = "EmBase_SetupViewerPlacement(&mut em) -> em.setup_viewer_placement();"] fn EmBase_SetupViewerPlacement (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xf16995325587447c);
    ghidra_func ! (# [deprecated = "EmBase_SpawnFootstepParticle(&mut em, ty, bone, flags) -> em.spawn_footstep_particle(ty, bone, flags); // (gameext/enemy/em_base.rs)"] fn EmBase_SpawnFootstepParticle (this : * mut cModel :: Behavior :: EmBase :: EmBase , footStepType : i32 , bone : i32 , materialFlags : u32) -> () = 0xf9fad9cad4e338e9);
    ghidra_func ! (# [deprecated = "EmBase_SpawnShockwaveRingBullet(&mut em, &mut pos, spd, life, &mut rot, rad, alt) -> em.spawn_shockwave_ring(scene, pos, spd, life, rot, rad, alt != 0); // (gameext/enemy/em_base.rs)"] fn EmBase_SpawnShockwaveRingBullet (this : * mut cModel :: Behavior :: EmBase :: EmBase , position : * mut Math :: cVec4 , speed : f32 , lifetime_frames : f32 , rotation : * mut Math :: cVec4 , radius : f32 , is_alt__type : BOOL) -> () = 0xcc2f5dbc4dd8189e);
    ghidra_func ! (# [deprecated = "EmBase_TickAnimWithRootMotion(em, anim_speed, xz, y, turn) -> em.tick_anim_with_root_motion(anim_speed, xz, y, turn);"] fn EmBase_TickAnimWithRootMotion (this : * mut cModel :: Behavior :: EmBase :: EmBase , anim_speed : f32 , xz_move_scale : f32 , y_move_scale : f32 , turn_scale : f32) -> () = 0x965915d08ea4324c);
    ghidra_func ! (# [deprecated = "EmBase_TryEnterStunState(&mut em).get() -> em.try_enter_stun();"] fn EmBase_TryEnterStunState (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> BOOL = 0xa9056df1fdb6bd2d);
    ghidra_func ! (# [deprecated = "EmBase_TryNotice(&mut em) -> em.try_notice();"] fn EmBase_TryNotice (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x104149f72fac38fa);
    ghidra_func ! (# [deprecated = "EmBase_UpdateAggroTarget(&mut em) -> em.update_aggro_target(scene);"] fn EmBase_UpdateAggroTarget (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x3c9e366eb4bad9d8);
    ghidra_func ! (# [deprecated = "EmBase_UpdateAttachedLaserBeam(&mut em) -> em.update_attached_laser_beam(scene);"] fn EmBase_UpdateAttachedLaserBeam (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x354b4fae73c0c084);
    ghidra_func ! (# [deprecated = "EmBase_UpdateAttackHitboxes(&mut em) -> em.update_attack_hitboxes(scene);"] fn EmBase_UpdateAttackHitboxes (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x267be6c3b0c86374);
    ghidra_func ! (# [deprecated = "EmBase_UpdateBuddyFootPrintFollow(&mut em) -> em.update_buddy_footprint_follow(scene);"] fn EmBase_UpdateBuddyFootPrintFollow (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xf4ce67f52b7a9a2b);
    ghidra_func ! (# [deprecated = "EmBase_UpdateCombustEffect(&mut em) -> em.update_combust_effect(scene);"] fn EmBase_UpdateCombustEffect (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x51fa0f684ae76e18);
    ghidra_func ! (# [deprecated = "EmBase_UpdateControlledEnemyCamera(&mut em) -> em.update_controlled_enemy_camera(scene);"] fn EmBase_UpdateControlledEnemyCamera (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xbc11374e1d34adcd);
    ghidra_func ! (# [deprecated = "EmBase_UpdateElectricShieldAttack(&mut em) -> em.update_electric_shield_attack(scene);"] fn EmBase_UpdateElectricShieldAttack (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x7e8719d554c11ddd);
    ghidra_func ! (# [deprecated = "EmBase_UpdateFlashlightTaunt(&mut em) -> em.update_flashlight_taunt(scene);"] fn EmBase_UpdateFlashlightTaunt (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xcaf3a1975fd2d95d);
    ghidra_func ! (# [deprecated = "EmBase_UpdateFootstepSounds(&mut em) -> em.update_footstep_sounds(scene);"] fn EmBase_UpdateFootstepSounds (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x7c6cd3052775029f);
    ghidra_func ! (# [deprecated = "EmBase_UpdateGravityAndTriggerPush(&mut em) -> em.update_gravity_and_trigger_push(scene);"] fn EmBase_UpdateGravityAndTriggerPush (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x713979625cdf77c5);
    ghidra_func ! (# [deprecated = "EmBase_UpdateGravityZoneAndGroundCollision(&mut em) -> em.update_gravity_zone_and_ground_collision(scene);"] fn EmBase_UpdateGravityZoneAndGroundCollision (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x536392ee2d5ad74);
    ghidra_func ! (# [deprecated = "EmBase_UpdateGroundAndWallCollision(&mut em) -> em.update_ground_and_wall_collision(scene);"] fn EmBase_UpdateGroundAndWallCollision (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xd3261f0fc180262e);
    ghidra_func ! (# [deprecated = "EmBase_UpdateGroupFormationAndCooldowns(&mut em) -> em.update_group_formation_and_cooldowns(scene);"] fn EmBase_UpdateGroupFormationAndCooldowns (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x8391e3b6a3b56ef7);
    ghidra_func ! (# [deprecated = "EmBase_UpdateHackedAndSubjugatedState(&mut em) -> em.update_hacked_and_subjugated_state(scene);"] fn EmBase_UpdateHackedAndSubjugatedState (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xd3a2b317ae267620);
    ghidra_func ! (# [deprecated = "EmBase_UpdateHackingPropagationBeam(&mut em) -> em.update_hacking_propagation_beam(scene);"] fn EmBase_UpdateHackingPropagationBeam (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xeb307d56b88979a3);
    ghidra_func ! (# [deprecated = "EmBase_UpdateHijackBoostEffect(&mut em) -> em.update_hijack_boost_effect(scene);"] fn EmBase_UpdateHijackBoostEffect (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x96e838c3c4352ddf);
    ghidra_func ! (# [deprecated = "EmBase_UpdatePlayerControlledEnemy(&mut em) -> em.update_player_controlled_enemy(scene);"] fn EmBase_UpdatePlayerControlledEnemy (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xba1750f3b8291bf7);
    ghidra_func ! (# [deprecated = "EmBase_UpdateRiddenInput(&mut em) -> em.update_ridden_input(scene);"] fn EmBase_UpdateRiddenInput (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x591e9249e29291d9);
    ghidra_func ! (# [deprecated = "EmBase_UpdateSlopePitchRoll(&mut em) -> em.update_slope_pitch_roll(scene);"] fn EmBase_UpdateSlopePitchRoll (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x135205343a0ecc06);
    ghidra_func ! (# [deprecated = "EmBase_UpdateTargetLookAtAngles(&mut em) -> em.update_target_look_at_angles(scene);"] fn EmBase_UpdateTargetLookAtAngles (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xb6b667f5141ff581);
    ghidra_func ! (# [deprecated = "EmBase_UpdateWeaponAutoFire(&mut em) -> em.update_weapon_auto_fire(scene);"] fn EmBase_UpdateWeaponAutoFire (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xded949aba2da9ed1);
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
    ghidra_func ! (# [deprecated = "EmBase_vSetLevel(&mut em, level) -> em.set_level(level); // (gameext/enemy/em_base.rs)"] fn EmBase_vSetLevel (this : * mut cModel :: Behavior :: EmBase :: EmBase , level : i32) -> bool = 0xd0cc899d18f1e989);
    ghidra_func ! (# [deprecated = "EmBase_vUpdateCameraAlpha(&mut em) -> em.update_camera_alpha();"] fn EmBase_vUpdateCameraAlpha (this : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0x1ff526336b65aace);
    ghidra_func ! (# [deprecated = "EmParts_SetOwnerEntity(&mut parts, entity) -> parts.set_owner_entity(entity); // (gameext/object/babext.rs)"] fn EmParts_SetOwnerEntity (emp : * mut lib :: StaticArrays :: EmParts , entity : * mut cModel :: Behavior :: Entity) -> () = 0xb01c9729961cb237);
    ghidra_func ! (# [deprecated = "EmParts_SetSingleBoneAttach(&mut parts, owner_bone, self_bone) -> parts.set_single_bone_attach(owner_bone, self_bone); // (gameext/object/babext.rs)"] fn EmParts_SetSingleBoneAttach (this : * mut lib :: StaticArrays :: EmParts , attach_owner_bone_id : i32 , attach_self_bone_id : i32) -> () = 0x780b6307a2bb04cc);
    ghidra_func ! (# [deprecated = "EmParts_SyncBonesAndResetModel(&mut parts) -> parts.sync_bones_and_reset_model(); // (gameext/object/babext.rs)"] fn EmParts_SyncBonesAndResetModel (emp : * mut lib :: StaticArrays :: EmParts) -> () = 0x7caceb44e9075a08);
    ghidra_func ! (# [deprecated = "EmParts_SyncBonesToOwner(&mut parts) -> parts.sync_bones_to_owner(); // (gameext/object/babext.rs)"] fn EmParts_SyncBonesToOwner (emp : * mut lib :: StaticArrays :: EmParts) -> () = 0xc1454a1666d21b3b);
    ghidra_func ! (# [deprecated = "EnableMapSystem(enabled) -> set_map_system_enabled(bool); // BOOL param, full 4 bytes"] fn EnableMapSystem (enabled : u32) -> BOOL = 0x86972298d1730d56);
    ghidra_func ! (# [deprecated = "renamed to BoneLookAtController_UpdateHeadLookAt"] fn EntityHandleRelated_UpdateHeadLookAt (this : * mut cModel :: Entity :: BoneLookAtController , pos : * mut Hw :: cVec3 , enable_look_at : i32) -> () = 0x2db048008806dada);
    ghidra_func ! (# [deprecated = "EntityHandle_ClearHpGaugeTimer(&mut handle) -> handle.clear_hp_gauge_timer(scene);"] fn EntityHandle_ClearHpGaugeTimer (handle : * mut cModel :: Entity :: EntityHandle) -> () = 0xa1347484a561a74f);
    ghidra_func ! (# [deprecated = "EntityHandle_Destroy(entity) -> entity.destroy(); — or handle.destroy_entity(); (with EntityHandle_Reset)"] fn EntityHandle_Destroy (entity : * mut cModel :: Behavior :: Entity) -> () = 0x8018dd4ebe861eb5);
    ghidra_func ! (# [deprecated = "EntityHandle_GetBehaviorIfLoaded(e) -> e.behavior_ptr(); // (gameext/entity/entityinfoext.rs)"] fn EntityHandle_GetBehaviorIfLoaded (ei : * mut cModel :: Behavior :: Entity) -> * mut cModel :: Behavior :: Behavior = 0x3f3d939facacec70);
    ghidra_func ! (# [deprecated = "EntityHandle_GetExLockOn(&mut handle) -> handle.get_ex_lockon();"] fn EntityHandle_GetExLockOn (handle : * mut cModel :: Entity :: EntityHandle) -> * mut cModel :: BehaviorEx :: ExLockOn = 0xc1a411368480c2d7);
    ghidra_func ! (# [deprecated = "EntityHandle_GetExLockon(entity) -> entity.get_ex_lockon(); // (gameext/entity/entityinfoext.rs)"] fn EntityHandle_GetExLockon (ei : * mut cModel :: Behavior :: Entity) -> * mut cModel :: BehaviorEx :: ExLockOn = 0x3ffe6e9bcb70e577);
    ghidra_func ! (# [deprecated = "EntityHandle_GetExWeaponInfo(&mut handle) -> handle.get_ex_weapon_info(); // (gameext/entity/entityhandleext.rs)"] fn EntityHandle_GetExWeaponInfo (handle : * mut cModel :: Entity :: EntityHandle) -> * mut cModel :: BehaviorEx :: ExWeaponInfo = 0x8d14d86d9d96622e);
    ghidra_func ! (# [deprecated = "EntityHandle_RequestHpGauge(&mut handle, with_warning) -> handle.request_hp_gauge(with_warning != 0);"] fn EntityHandle_RequestHpGauge (handle : * mut cModel :: Entity :: EntityHandle , with_warning : BOOL) -> () = 0x457dc60c61c79b74);
    ghidra_func ! (# [deprecated = "EntityHandle_Reset(&mut handle) -> handle.reset();"] fn EntityHandle_Reset (handle : * mut cModel :: Entity :: EntityHandle) -> () = 0x6957470955dab5f7);
    ghidra_func ! (# [deprecated = "EntityHandle_ShowDamageNumber(&mut handle, bone_id, &mut lockon_offset, damage, is_critical, style) -> handle.show_damage_number(ui, damage, is_critical.get(), style, bone, lockon_offset); // style: NumberStyle; bone: Option<u16>, None = -1; the wrapper does nothing once the entity is gone (gameext/ui/floating_numbers.rs)"] fn EntityHandle_ShowDamageNumber (handle : * mut cModel :: Entity :: EntityHandle , bone_id : i32 , lockon_offset : * mut Hw :: cVec3 , damage : i32 , is_critical : BOOL , style : u32) -> () = 0xa89e539eeeb2294e);
    ghidra_func ! (# [deprecated = "EntityHandle_ShowDamageNumberAtPosition(&mut handle, &mut pos, damage, is_critical, style) -> handle.show_damage_number_at(ui, pos, damage, is_critical.get(), style); // the wrapper does nothing once the entity is gone (gameext/ui/floating_numbers.rs)"] fn EntityHandle_ShowDamageNumberAtPosition (handle : * mut cModel :: Entity :: EntityHandle , position : * mut Hw :: cVec3 , damage : i32 , is_critical : BOOL , style : u32) -> () = 0x21d513d67fd2aaaf);
    ghidra_func ! (# [deprecated = "EntityHandle_ShowRecoveryNumber(&mut handle, bone_id, &mut lockon_offset, value, style) -> handle.show_recovery_number(ui, value, style, bone, lockon_offset); // the wrapper does nothing once the entity is gone, where the raw call reads a null entity (gameext/ui/floating_numbers.rs)"] fn EntityHandle_ShowRecoveryNumber (handle : * mut cModel :: Entity :: EntityHandle , bone_id : i32 , lockon_offset : * mut Hw :: cVec3 , value : i32 , style : u32) -> () = 0x97bdf8ede16f3dae);
    ghidra_func ! (# [deprecated = "EntityHandle_UpdateHackingGaugeHud(&mut handle, progress, state, style) -> handle.update_hacking_gauge_hud(ui, progress, state, style);"] fn EntityHandle_UpdateHackingGaugeHud (this : * mut cModel :: Entity :: EntityHandle , progress : f32 , state : i32 , style : i32) -> () = 0x8336c82173e630d5);
    ghidra_func ! (# [deprecated = "EntityInfoPool_AssignEntityInfo(&mut entity, category).get() -> entity.assign_time_scale_group(scene, category);"] fn EntityInfoPool_AssignEntityInfo (entity : * mut cModel :: Behavior :: Entity , category : Effect :: TimeScaleCategoryId) -> BOOL = 0xf15abd5891315d9);
    ghidra_func ! (fn EntitySpawnParams_ctor (this : * mut cModel :: Entity :: EntitySpawnParams) -> * mut cModel :: Entity :: EntitySpawnParams = 0xf9d0bbfd914ead71);
    ghidra_func ! (# [deprecated = "Entity_GetAnimationManager(behavior.entity_info) -> behavior.get_animation_manager_mut(); // null-safe on entity_info"] fn Entity_GetAnimationManager (entity_info : * mut cModel :: Behavior :: Entity) -> * mut Animation :: AnimationManager = 0xf8fd68058e24a250);
    ghidra_func ! (# [deprecated = "Entity_GetTimeScale(entity_info) -> cobj.get_time_scale(); (with &mut g_SceneTimeScaleInfo: scene_time_scale()) (of an entity: entity.time_scale())"] fn Entity_GetTimeScale (entity : * mut * mut cModel :: Behavior :: EntityInfoExt) -> f32 = 0xf7fa7679f5981777);
    ghidra_func ! (# [deprecated = "Entity_SetBaseTimeScale(&mut entity, scale) -> entity.set_base_time_scale(scale); // (gameext/runtime/time_scale.rs)"] fn Entity_SetBaseTimeScale (entity : * mut cModel :: Behavior :: Entity , scale : f32) -> () = 0xff301ed9ae16d26a);
    ghidra_func ! (# [deprecated = "Entity_SetPosition(&mut entity, &mut position) -> entity.set_position(position);"] fn Entity_SetPosition (entity : * mut cModel :: Behavior :: Entity , position : * mut Hw :: cVec3) -> () = 0x598f5dbc566ec7f);
    ghidra_func ! (# [deprecated = "Entity_SetRotation(&mut entity, &mut rotation) -> entity.set_rotation(rotation);"] fn Entity_SetRotation (entity : * mut cModel :: Behavior :: Entity , rotation : * mut Hw :: cVec3) -> () = 0xac08256a7617635f);
    ghidra_func ! (# [deprecated = "Entity_SetScale(&mut entity, &mut scale) -> entity.set_scale(scale);"] fn Entity_SetScale (entity : * mut cModel :: Behavior :: Entity , scale : * mut Hw :: cVec3) -> () = 0xcfdad97e9e6ceabf);
    ghidra_func ! (# [deprecated = "Entity_SetTimeScale(&mut (*cobj.entity_info).ei, scale) -> cobj.set_time_scale(scale);"] fn Entity_SetTimeScale (entity : * mut * mut cModel :: Behavior :: EntityInfoExt , scale : f32) -> () = 0xe374a0f559126447);
    ghidra_func ! (# [deprecated = "Entity_StartHacking(target, hacker, not_encounter) -> hacker.start_hacking(target, not_encounter != 0);"] fn Entity_StartHacking (target : * mut cModel :: Behavior :: Entity , hacker : * mut cModel :: Behavior :: Entity , not_encounter : u32) -> BOOL = 0xa9c4e549eeacaea5);
    ghidra_func ! (# [deprecated = "Entity_StartHitStop(&mut entity, scale, frames, delay) -> entity.start_hit_stop(frames, scale, delay); // also runs Entity_UpdateTimeScale(&mut entity) as every caller does; frames, delay and scale clamp to >= 0, false without a time scale record or for a non-finite scale (gameext/entity/hit_stop.rs)"] fn Entity_StartHitStop (entity : * mut cModel :: Behavior :: Entity , scale : f32 , frames : i32 , delay : i32) -> () = 0x1f867915a074467);
    ghidra_func ! (# [deprecated = "Entity_TryGetPosition(&mut entity) -> entity.try_get_location(); // entity.position() gives None where the raw call returns the shared fallback vector (gameext/entity/entityinfoext.rs, scene_entities.rs)"] fn Entity_TryGetPosition (entity : * mut cModel :: Behavior :: Entity) -> * mut Hw :: cVec3 = 0x1be1f4848116c220);
    ghidra_func ! (# [deprecated = "Entity_TryGetRotation(&mut entity) -> entity.rotation(); // None where the raw call returns the shared fallback vector (gameext/entity/scene_entities.rs)"] fn Entity_TryGetRotation (entity : * mut cModel :: Behavior :: Entity) -> * mut Hw :: cVec3 = 0xa9c78846f04a1b00);
    ghidra_func ! (# [deprecated = "Entity_UpdateTimeScale(&mut entity) -> entity.update_time_scale(); // (gameext/entity/entityinfoext.rs)"] fn Entity_UpdateTimeScale (entity : * mut cModel :: Behavior :: Entity) -> () = 0x42587db968d15497);
    ghidra_func ! (fn EspLight_RegisterType0 (entry : * mut Effect :: EspEntry) -> () = 0x71acac05843203ae);
    ghidra_func ! (# [deprecated = "EspManager_KillAllSubScreenEffects() -> kill_all_subscreen_effects(scene);"] fn EspManager_KillAllSubScreenEffects () -> () = 0xef0b8f99f2f6ee19);
    ghidra_func ! (# [deprecated = "Event_ActorDataHolder_FindActorIndex(this, obj_id, sub_no) -> actor_data.find_actor_index(obj_id, sub_no); // (gameext/event/scene_data.rs)"] fn Event_ActorDataHolder_FindActorIndex (this : * mut Event :: ActorDataHolder , objId : app :: Enums :: eObj , subNo : i32) -> i32 = 0x3b4ec7be08c93091);
    ghidra_func ! (# [deprecated = "Event_ActorDataHolder_FindEventMot(this, actor_idx, mot_no) -> actor_data.find_event_mot(actor_idx, mot_no); // (gameext/event/scene_data.rs)"] fn Event_ActorDataHolder_FindEventMot (this : * mut Event :: ActorDataHolder , actorIdx : i32 , motNo : u32) -> * mut Animation :: Motion :: MotHeader = 0xfe473a8606df7051);
    ghidra_func ! (# [deprecated = "Event_ActorModule_Lookup(this, obj_id, sub_no) -> actor.lookup_behavior(obj_id, sub_no); // (gameext/event/play_work.rs)"] fn Event_ActorModule_Lookup (this : * mut Event :: ActorModule , objId : app :: Enums :: eObj , subNo : i32) -> * mut cModel :: Behavior :: Behavior = 0x4c19f99a8a35b379);
    ghidra_func ! (# [deprecated = "Event_AreAllWorksIdle() -> EventSystemRef::of(scene).are_all_idle(); // (gameext/event/mod.rs)"] fn Event_AreAllWorksIdle () -> BOOL = 0xf55cd24cc6479c26);
    ghidra_func ! (# [deprecated = "Event_CameraDataHolder_FindCameraMot(this, camera_idx, cut_no) -> camera_data.find_camera_mot(camera_idx, cut_no); // (gameext/event/scene_data.rs)"] fn Event_CameraDataHolder_FindCameraMot (this : * mut Event :: CameraDataHolder , cameraIdx : u32 , cutNo : u32) -> * mut Animation :: Motion :: MotHeader = 0x83a76ca3eb4567dd);
    ghidra_func ! (# [deprecated = "Event_CameraSlot_ctor(slot) -> camera_module.alloc_slots(count); // (gameext/event/play_work.rs)"] fn Event_CameraSlot_ctor (this : * mut Event :: CameraSlot) -> * mut Event :: CameraSlot = 0x803c7d6e25f41933);
    ghidra_func ! (# [deprecated = "Event_CameraSlot_dtor(slot) -> camera_module.free_slots(); // (gameext/event/play_work.rs)"] fn Event_CameraSlot_dtor (this : * mut Event :: CameraSlot) -> () = 0xf35f269e9bddb013);
    ghidra_func ! (# [deprecated = "Event_CutDataHolder_Convert30FpsTo60Fps(this) -> cut_data.convert_30fps_to_60fps(); // (gameext/event/scene_data.rs)"] fn Event_CutDataHolder_Convert30FpsTo60Fps (this : * mut Event :: CutDataHolder) -> () = 0x7b7ff17fc0775c8f);
    ghidra_func ! (# [deprecated = "Event_CutDataHolder_RebuildCumulativeFrames(this) -> cut_data.rebuild_cumulative_frames(); // (gameext/event/scene_data.rs)"] fn Event_CutDataHolder_RebuildCumulativeFrames (this : * mut Event :: CutDataHolder) -> BOOL = 0x50e12e6c4739f862);
    ghidra_func ! (# [deprecated = "Event_DataId_GetCurrentCut(this) -> id.current_cut(scene); // (gameext/event/mod.rs)"] fn Event_DataId_GetCurrentCut (this : * mut Event :: DataId) -> i32 = 0xd7549ebe34c19f24);
    ghidra_func ! (# [deprecated = "Event_DataId_GetCurrentCutFrame(this) -> id.current_cut_frame(scene); // (gameext/event/mod.rs)"] fn Event_DataId_GetCurrentCutFrame (this : * mut Event :: DataId) -> f32 = 0x1143c17c227310a9);
    ghidra_func ! (# [deprecated = "Event_DataId_GetCurrentFrame(this) -> id.current_frame(scene); // (gameext/event/mod.rs)"] fn Event_DataId_GetCurrentFrame (this : * mut Event :: DataId) -> f32 = 0xf2bffae0217e3089);
    ghidra_func ! (# [deprecated = "Event_DataId_GetMovieHandleId(this) -> id.movie_handle(scene); // (gameext/event/mod.rs)"] fn Event_DataId_GetMovieHandleId (this : * mut Event :: DataId) -> i32 = 0x7d46743b68db1312);
    ghidra_func ! (# [deprecated = "Event_DataId_GetPlayWork(this, debug_count) -> id.play_work(debug_count, scene); // (gameext/event/mod.rs)"] fn Event_DataId_GetPlayWork (this : * mut Event :: DataId , debugCount : i32) -> * mut Event :: PlayWork = 0x3d04090c93255b05);
    ghidra_func ! (# [deprecated = "Event_DataId_GetTotalFrames(this) -> id.total_frames(scene); // (gameext/event/mod.rs)"] fn Event_DataId_GetTotalFrames (this : * mut Event :: DataId) -> i32 = 0x61b4c7c5bc4cafe2);
    ghidra_func ! (# [deprecated = "Event_DataId_HasPendingNextEvent(this) -> id.has_pending_next_event(scene); // (gameext/event/mod.rs)"] fn Event_DataId_HasPendingNextEvent (this : * mut Event :: DataId) -> BOOL = 0x808cac42d2752eaa);
    ghidra_func ! (# [deprecated = "Event_DataId_Init(this, asset_type, event_no, phase) -> EventId::init(asset_type, event_no, phase); // (gameext/event/mod.rs)"] fn Event_DataId_Init (this : * mut Event :: DataId , assetType : Event :: DataIdType , eventNo : i32 , phase : i32) -> * mut Event :: DataId = 0xd4fa5f8caa6a250b);
    ghidra_func ! (# [deprecated = "Event_DataId_IsCompleted(this) -> id.is_completed(scene); // (gameext/event/mod.rs)"] fn Event_DataId_IsCompleted (this : * mut Event :: DataId) -> BOOL = 0xecd2a80ec0a23d6e);
    ghidra_func ! (# [deprecated = "Event_DataId_IsFinished(this) -> id.is_finished(scene); // (gameext/event/mod.rs)"] fn Event_DataId_IsFinished (this : * mut Event :: DataId) -> BOOL = 0x7024155b3c1ce910);
    ghidra_func ! (# [deprecated = "Event_DataId_IsFullyReady(this) -> id.is_fully_ready(scene); // (gameext/event/mod.rs)"] fn Event_DataId_IsFullyReady (this : * mut Event :: DataId) -> BOOL = 0x4bc0d5426712d25d);
    ghidra_func ! (# [deprecated = "Event_DataId_IsGameplayEvent(this) -> EventId::from_raw(*this).is_gameplay_event(); // (gameext/event/mod.rs)"] fn Event_DataId_IsGameplayEvent (this : * mut Event :: DataId) -> BOOL = 0x57fc2c300eec847c);
    ghidra_func ! (# [deprecated = "Event_DataId_IsLoadedOrRunning(this) -> id.is_loaded_or_running(scene); // (gameext/event/mod.rs)"] fn Event_DataId_IsLoadedOrRunning (this : * mut Event :: DataId) -> BOOL = 0xee2371ab8ca3bfaf);
    ghidra_func ! (# [deprecated = "Event_DataId_IsLoading(this) -> id.is_loading(scene); // (gameext/event/mod.rs)"] fn Event_DataId_IsLoading (this : * mut Event :: DataId) -> BOOL = 0x9a5350facaf3aa1f);
    ghidra_func ! (# [deprecated = "Event_DataId_IsRunning(this) -> id.is_running(scene); // (gameext/event/mod.rs)"] fn Event_DataId_IsRunning (this : * mut Event :: DataId) -> BOOL = 0xa8860e226c6c21c0);
    ghidra_func ! (# [deprecated = "Event_DataId_JumpToCut(this, cut_idx, frame) -> id.jump_to_cut(cut_idx, frame, scene); // (gameext/event/mod.rs)"] fn Event_DataId_JumpToCut (this : * mut Event :: DataId , cutIdx : i32 , frame : f32) -> () = 0x9b3ec2005e505e5d);
    ghidra_func ! (# [deprecated = "Event_DataId_Load(this) -> id.load(scene); // (gameext/event/mod.rs)"] fn Event_DataId_Load (this : * mut Event :: DataId) -> BOOL = 0xacc0c26ba623084c);
    ghidra_func ! (# [deprecated = "Event_DataId_LoadSubEvent(this) -> id.load_sub_event(scene); // (gameext/event/mod.rs)"] fn Event_DataId_LoadSubEvent (this : * mut Event :: DataId) -> BOOL = 0x9d442459ef0d6431);
    ghidra_func ! (# [deprecated = "Event_DataId_Play(this) -> id.play(scene); // (gameext/event/mod.rs)"] fn Event_DataId_Play (this : * mut Event :: DataId) -> BOOL = 0x97a5c4ad70d1171);
    ghidra_func ! (# [deprecated = "Event_DataId_Release(this) -> id.release(scene); // (gameext/event/mod.rs)"] fn Event_DataId_Release (this : * mut Event :: DataId) -> () = 0xc316ac249d574101);
    ghidra_func ! (# [deprecated = "Event_Ease(ease_type, t, power, bias) -> ease(ease_type, t, power, bias); // (gameext/event/mod.rs)"] fn Event_Ease (ease__type : i32 , t : f32 , power : f32 , bias : f32) -> f32 = 0x75333ae1a45cbd1d);
    ghidra_func ! (# [deprecated = "Event_EaseInCosine(t, strength) -> ease_in_cosine(t, strength); // (gameext/event/mod.rs)"] fn Event_EaseInCosine (t : f32 , strength : f32) -> f32 = 0xc890b1d29d7ab612);
    ghidra_func ! (# [deprecated = "Event_EaseOutSine(t, strength) -> ease_out_sine(t, strength); // (gameext/event/mod.rs)"] fn Event_EaseOutSine (t : f32 , strength : f32) -> f32 = 0x412c19328153fdc7);
    ghidra_func ! (# [deprecated = "Event_EffectModule_Setup(effect, param, owner) -> unsafe { owner.setup_effect(param) }; // (gameext/event/play_work.rs)"] fn Event_EffectModule_Setup (this : * mut Event :: EffectModule , param : * mut Event :: PlayWorkSetupParam , playWork : * mut Event :: PlayWork) -> BOOL = 0x153c346a2c32b462);
    ghidra_func ! (# [deprecated = "Event_EvalCardinalSpline(p0, p1, p2, p3, tension, t) -> eval_cardinal_spline(p0, p1, p2, p3, tension, t); // (gameext/event/mod.rs)"] fn Event_EvalCardinalSpline (p0 : f32 , p1 : f32 , p2 : f32 , p3 : f32 , tension : f32 , t : f32) -> f32 = 0x7231c2c1ffcb7bb7);
    ghidra_func ! (# [deprecated = "Event_FindActorBehavior(obj_id, sub_no, id) -> id.find_actor_behavior(obj_id, sub_no, scene); // (gameext/event/mod.rs)"] fn Event_FindActorBehavior (objId : app :: Enums :: eObj , subNo : i32 , id : * mut Event :: DataId) -> * mut cModel :: Behavior :: Behavior = 0xab83d45bd97b1da7);
    ghidra_func ! (# [deprecated = "Event_ForceStopAllWorks() -> EventSystemMut::of(scene).force_stop_all(); // (gameext/event/mod.rs)"] fn Event_ForceStopAllWorks () -> () = 0xe606848ecf03c9d6);
    ghidra_func ! (# [deprecated = "Event_FormatDebugPath(out_buf, buf_size, root_path, id, suffix) -> id.format_debug_path(root_path, suffix); // (gameext/event/mod.rs)"] fn Event_FormatDebugPath (outBuf : * mut crate :: c_str , bufSize : u64 , rootPath : * mut crate :: c_str , id : * mut Event :: DataId , suffix : * mut crate :: c_str) -> () = 0x8a9c584d3730e7eb);
    ghidra_func ! (# [deprecated = "Event_GetDebugModeFlags() -> EventSystemRef::of(scene).debug_mode_flags(); // (gameext/event/mod.rs)"] fn Event_GetDebugModeFlags () -> i32 = 0x3a013c0067339bfb);
    ghidra_func ! (# [deprecated = "Event_GetDefaultCutFrameRate(id) -> id.default_cut_frame_rate(); // (gameext/event/mod.rs)"] fn Event_GetDefaultCutFrameRate (handle : * mut Event :: DataId) -> u8 = 0x5d26e501efb38bf3);
    ghidra_func ! (# [deprecated = "Event_GetFilterMode() -> EventSystemRef::of(scene).filter_mode(); // (gameext/event/mod.rs)"] fn Event_GetFilterMode () -> Hw :: FILTER_MODE = 0x32891c7b7d67623);
    ghidra_func ! (# [deprecated = "Event_GetFrameStep() -> EventSystemRef::of(scene).frame_step(); // (gameext/event/mod.rs)"] fn Event_GetFrameStep () -> i32 = 0x80745fb3a4a549b9);
    ghidra_func ! (# [deprecated = "Event_GetRunningDataIdByIndex(index) -> EventSystemRef::of(scene).running_id(index); // (gameext/event/mod.rs)"] fn Event_GetRunningDataIdByIndex (runningIndex : i32) -> * mut Event :: DataId = 0xf40166839d54ee54);
    ghidra_func ! (# [deprecated = "Event_GetRunningWorkCount() -> EventSystemRef::of(scene).running_count(); // (gameext/event/mod.rs)"] fn Event_GetRunningWorkCount () -> i32 = 0xf5d217c04686f943);
    ghidra_func ! (# [deprecated = "Event_HasActiveNonSubEvent() -> EventSystemRef::of(scene).has_active_non_sub_event(); // (gameext/event/mod.rs)"] fn Event_HasActiveNonSubEvent () -> BOOL = 0x6b1dd0d7a9c849dd);
    ghidra_func ! (# [deprecated = "Event_IsAnyWorkSkipDisabled() -> EventSystemRef::of(scene).is_any_skip_disabled(); // (gameext/event/mod.rs)"] fn Event_IsAnyWorkSkipDisabled () -> BOOL = 0xf3d24409c092a3d3);
    ghidra_func ! (# [deprecated = "Event_ProgressModule_GetEffectiveFrameStep(this) -> progress.effective_frame_step(); // (gameext/event/play_work.rs)"] fn Event_ProgressModule_GetEffectiveFrameStep (this : * mut Event :: ProgressModule) -> i32 = 0x11fc72a24241cbb2);
    ghidra_func ! (# [deprecated = "Event_ProgressModule_IsAtEnd(this, cut_state) -> progress.is_at_end(); // (gameext/event/play_work.rs)"] fn Event_ProgressModule_IsAtEnd (this : * mut Event :: ProgressModule , cutState : * mut Event :: CutFrame) -> BOOL = 0xa92afe97773ab7fd);
    ghidra_func ! (# [deprecated = "Event_ProgressModule_RequestSkip(this) -> progress.request_skip(); // (gameext/event/play_work.rs)"] fn Event_ProgressModule_RequestSkip (this : * mut Event :: ProgressModule) -> () = 0xd5c3a74df39caca2);
    ghidra_func ! (# [deprecated = "Event_ProgressModule_Setup(progress, param, owner) -> unsafe { owner.setup_progress(param) }; // (gameext/event/play_work.rs)"] fn Event_ProgressModule_Setup (this : * mut Event :: ProgressModule , param : * mut Event :: PlayWorkSetupParam , playWork : * mut Event :: PlayWork) -> BOOL = 0x8c3d352b63730b75);
    ghidra_func ! (# [deprecated = "Event_RequestSkipRunningWorks(force) -> EventSystemMut::of(scene).request_skip(force != 0); // (gameext/event/mod.rs)"] fn Event_RequestSkipRunningWorks (force : BOOL) -> () = 0x3a30fb8292796be6);
    ghidra_func ! (# [deprecated = "Event_SceneData_ClampLaunch(this, out_cut, out_frame, seq, frame_step) -> scene_data.clamp_launch(seq, frame_step); // (gameext/event/scene_data.rs)"] fn Event_SceneData_ClampLaunch (this : * mut Event :: SceneData , outCut : * mut i32 , outFrame : * mut i32 , seq : * mut Event :: SeqBase , frameStep : i32) -> BOOL = 0xcb3ccba5462e71f7);
    ghidra_func ! (# [deprecated = "Event_SceneData_IsLaunchInRange(this, seq) -> scene_data.is_launch_in_range(seq); // (gameext/event/scene_data.rs)"] fn Event_SceneData_IsLaunchInRange (this : * mut Event :: SceneData , seq : * mut Event :: SeqBase) -> BOOL = 0x9d0f6c2a5bf88be9);
    ghidra_func ! (# [deprecated = "Event_SceneData_ResolveLaunches(this) -> scene_data.resolve_launches(); // (gameext/event/scene_data.rs)"] fn Event_SceneData_ResolveLaunches (this : * mut Event :: SceneData) -> () = 0x5adf41cdf27ff634);
    ghidra_func ! (# [deprecated = "Event_SceneData_Unload(this) -> scene_data.unload(); // (gameext/event/scene_data.rs)"] fn Event_SceneData_Unload (this : * mut Event :: SceneData) -> () = 0xebc0fbed70114f8e);
    ghidra_func ! (# [deprecated = "Event_SceneData_UnloadEffectsAndAudio(this) -> scene_data.unload_effects_and_audio(); // (gameext/event/scene_data.rs)"] fn Event_SceneData_UnloadEffectsAndAudio (this : * mut Event :: SceneData) -> () = 0x9a275e3ac1899283);
    ghidra_func ! (# [deprecated = "Event_SetControlledPlayerSuspended(suspended) -> EventSystemMut::of(scene).set_controlled_player_suspended(suspended != 0); // (gameext/event/mod.rs)"] fn Event_SetControlledPlayerSuspended (suspended : i32) -> () = 0x9bc31a21a6768178);
    ghidra_func ! (# [deprecated = "Event_SetDualMotorVibration(low_freq, high_freq, duration) -> EventSystemMut::of(scene).set_dual_motor_vibration(low_freq, high_freq, duration); // (gameext/event/mod.rs)"] fn Event_SetDualMotorVibration (low_freq : f32 , high_freq : f32 , duration : i32) -> () = 0xeae89a6bb36e2496);
    ghidra_func ! (# [deprecated = "Event_SetEntitySuspend(&mut entity, suspend.into()) -> entity.set_suspended(suspend);"] fn Event_SetEntitySuspend (entity : * mut cModel :: Behavior :: Entity , suspend : BOOL) -> () = 0xec3fb7fdb84208dd);
    ghidra_func ! (# [deprecated = "Event_SetEntityTransform(&mut entity, &mut position, &mut rotation) -> entity.set_transform(Some(position), Some(rotation));"] fn Event_SetEntityTransform (entity : * mut cModel :: Behavior :: Entity , position : * mut Hw :: cVec3 , rotation : * mut Hw :: cVec3) -> () = 0xa21fe6419aa55ceb);
    ghidra_func ! (# [deprecated = "Event_SetNextEventId(target, next) -> target.set_next_event(next, scene); // (gameext/event/mod.rs)"] fn Event_SetNextEventId (targetId : * mut Event :: DataId , nextEventId : * mut Event :: DataId) -> BOOL = 0xb0ad9d6b86fd432a);
    ghidra_func ! (# [deprecated = "Event_SetPlayerInput(enable) -> EventSystemMut::of(scene).set_player_input(enable != 0); // (gameext/event/mod.rs)"] fn Event_SetPlayerInput (enable : BOOL) -> () = 0xaf0cceb2b1ceda66);
    ghidra_func ! (# [deprecated = "Event_SetStopped(stop) -> EventSystemMut::of(scene).set_stopped(stop != 0); // (gameext/event/mod.rs)"] fn Event_SetStopped (stop : BOOL) -> () = 0xec59beda5ff45598);
    ghidra_func ! (# [deprecated = "Event_StopAllWorks() -> EventSystemMut::of(scene).stop_all(); // (gameext/event/mod.rs)"] fn Event_StopAllWorks () -> () = 0xd8e38fb8ff4bf7cd);
    ghidra_func ! (# [deprecated = "Event_StopVibration() -> EventSystemMut::of(scene).stop_vibration(); // (gameext/event/mod.rs)"] fn Event_StopVibration () -> () = 0xccaa454066bc3add);
    ghidra_func ! (# [deprecated = "Event_WorkRegistry_RegisterLoadedEvent(this, id) -> registry.register_loaded_event(id); // (gameext/event/work.rs)"] fn Event_WorkRegistry_RegisterLoadedEvent (this : * mut Event :: WorkRegistry , id : * mut Event :: DataId) -> () = 0x7da9169eb06cae72);
    ghidra_func ! (# [deprecated = "Event_WorkRegistry_ResetLoadedEvents(this) -> registry.reset_loaded_events(); // (gameext/event/work.rs)"] fn Event_WorkRegistry_ResetLoadedEvents (this : * mut Event :: WorkRegistry) -> () = 0x5ddfecd15b96a737);
    ghidra_func ! (# [deprecated = "Event_WorkRegistry_SetLastUpdatedEvent(this, id) -> registry.set_last_updated_event(id); // (gameext/event/work.rs)"] fn Event_WorkRegistry_SetLastUpdatedEvent (this : * mut Event :: WorkRegistry , id : * mut Event :: DataId) -> () = 0xbfe69848550f204e);
    ghidra_func ! (# [deprecated = "Event_WorkRegistry_SetNextEventWithFallback(this, target, next) -> registry.set_next_event_with_fallback(target, next); // (gameext/event/work.rs)"] fn Event_WorkRegistry_SetNextEventWithFallback (this : * mut Event :: WorkRegistry , targetId : * mut Event :: DataId , nextId : * mut Event :: DataId) -> () = 0x48c8e9533e040601);
    ghidra_func ! (# [deprecated = "Event_WorkRegistry_UnregisterLoadedEvent(this, id) -> registry.unregister_loaded_event(id); // (gameext/event/work.rs)"] fn Event_WorkRegistry_UnregisterLoadedEvent (this : * mut Event :: WorkRegistry , id : * mut Event :: DataId) -> () = 0x3118ed4e7a1ef5b8);
    ghidra_func ! (# [deprecated = "Event_Work_ReleaseAndReset(this) -> work.release_and_reset(); // (gameext/event/work.rs)"] fn Event_Work_ReleaseAndReset (this : * mut Event :: Work) -> () = 0x67ec034036f79085);
    ghidra_func ! (# [deprecated = "ExAnimationTable_HasAnimType(&mut ex, anim_type).get() -> ex.has_anim_type(anim_type); // (gameext/extension/mod.rs)"] fn ExAnimationTable_HasAnimType (eat : * mut cModel :: BehaviorEx :: ExAnimationTable , anim__type : i32) -> BOOL = 0x809ef6747b25064e);
    ghidra_func ! (# [deprecated = "ExAnimationTable_ResetActiveAnim(&mut ex) -> ex.reset_active_anim(); // (gameext/extension/mod.rs)"] fn ExAnimationTable_ResetActiveAnim (eat : * mut cModel :: BehaviorEx :: ExAnimationTable) -> () = 0x17208b204f17f09e);
    ghidra_func ! (# [deprecated = "ExAnimationTable_SelectAnim(&mut ex, anim_type, part, out, var).get() -> ex.select_anim(anim_type, part, var); // (gameext/extension/mod.rs)"] fn ExAnimationTable_SelectAnim (eat : * mut cModel :: BehaviorEx :: ExAnimationTable , anim__type : i32 , part_index : i32 , out_name : * mut crate :: c_str , variant_index : i32) -> BOOL = 0xca6ad9505daa9c84);
    ghidra_func ! (# [deprecated = "ExAtkCombo_Advance(&mut combo, input, context_flags).get() -> combo.advance(input, context_flags);"] fn ExAtkCombo_Advance (this : * mut cModel :: BehaviorEx :: ExAtkCombo , attack_input : i32 , context_flags : u32) -> BOOL = 0x3fef32356035f085);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchAnyInput(&mut ex).get() -> ex.branch_any_input(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchAnyInput (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xb6c1ba3b9c7d3a8b);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchBatting(&mut ex).get() -> ex.branch_batting(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchBatting (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xddb9720e301b6704);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchHit(&mut ex).get() -> ex.branch_hit(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchHit (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xf518d86e912f74f4);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchLand(&mut ex).get() -> ex.branch_land(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchLand (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xeb9707d8cfd0f30a);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchNear(&mut ex).get() -> ex.branch_near(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchNear (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xa83351e471deb8c6);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchOff(&mut ex).get() -> ex.branch_off(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchOff (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xefcdc5dde2be40c9);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchOn(&mut ex).get() -> ex.branch_on(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchOn (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0x741810b52f5d14f9);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchRapid(&mut ex).get() -> ex.branch_rapid(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchRapid (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0x710ed58f42268277);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchRapidOnce(&mut ex).get() -> ex.branch_rapid_once(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchRapidOnce (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xae2f3701ab38e2b0);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchScrHit(&mut ex).get() -> ex.branch_scr_hit(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchScrHit (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0x984dfcc6914a5f11);
    ghidra_func ! (# [deprecated = "ExAtkCombo_BranchTrig(&mut ex).get() -> ex.branch_trig(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_BranchTrig (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xfbb3cca3e5ce282d);
    ghidra_func ! (# [deprecated = "ExAtkCombo_IsLooping(&mut ex).get() -> ex.is_looping(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_IsLooping (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xdcb49cd82b4bc61c);
    ghidra_func ! (# [deprecated = "ExAtkCombo_NextPart(&mut combo).get() -> combo.next_part();"] fn ExAtkCombo_NextPart (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xc2f04f1a4a3fb72c);
    ghidra_func ! (# [deprecated = "ExAtkCombo_PreviewAdvance(&mut ex, input, flags).get() -> ex.preview_advance(input, flags); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_PreviewAdvance (this : * mut cModel :: BehaviorEx :: ExAtkCombo , attack_input : u32 , context_flags : u32) -> BOOL = 0x8a82d22e2fdaab0e);
    ghidra_func ! (# [deprecated = "ExAtkCombo_Reset(&mut combo) -> combo.reset();"] fn ExAtkCombo_Reset (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> () = 0x6babad03af0c8292);
    ghidra_func ! (# [deprecated = "ExAtkCombo_SetComboState(&mut combo, combo_key, combo_length, context_flags) -> combo.set_state(combo_key, combo_length, context_flags);"] fn ExAtkCombo_SetComboState (this : * mut cModel :: BehaviorEx :: ExAtkCombo , combo_key : u32 , combo_length : i32 , context_flags : u32) -> () = 0x2e4a4446b309ea5a);
    ghidra_func ! (# [deprecated = "ExAtkCombo_SetTrigFlag(&mut ex, value) -> ex.set_trig_flag(value); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_SetTrigFlag (this : * mut cModel :: BehaviorEx :: ExAtkCombo , value : u32) -> () = 0xf727da662b4b0490);
    ghidra_func ! (# [deprecated = "ExAtkCombo_TickResetTimer(&mut ex).get() -> ex.tick_reset_timer(); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_TickResetTimer (this : * mut cModel :: BehaviorEx :: ExAtkCombo) -> BOOL = 0xc769fd81a5b5df2a);
    ghidra_func ! (# [deprecated = "ExAtkCombo_TickTimeLimit(&mut ex, dt).get() -> ex.tick_time_limit(dt); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_TickTimeLimit (this : * mut cModel :: BehaviorEx :: ExAtkCombo , dt : f32) -> BOOL = 0xec0ad67132cc8250);
    ghidra_func ! (# [deprecated = "ExAtkCombo_UpdateRapidInput(&mut ex, pressed) -> ex.update_rapid_input(pressed.get()); // (gameext/player/player_combat.rs)"] fn ExAtkCombo_UpdateRapidInput (this : * mut cModel :: BehaviorEx :: ExAtkCombo , pressed : BOOL) -> () = 0x5f9f86b53b08d5ba);
    ghidra_func ! (# [deprecated = "ExAttack_GetFirstHitEntity(&mut ex) -> ex.first_hit_entity_mut(); // (gameext/extension/ex_attack.rs)"] fn ExAttack_GetFirstHitEntity (this : * mut cModel :: BehaviorEx :: ExAttack) -> * mut cModel :: Behavior :: Entity = 0xbf9523bf8b1bca06);
    ghidra_func ! (# [deprecated = "ExAttack_GetHitByIndex(&mut ex, idx) -> ex.get_hit_by_index_mut(idx); // (gameext/extension/ex_attack.rs)"] fn ExAttack_GetHitByIndex (ex_attack : * mut cModel :: BehaviorEx :: ExAttack , index : u32) -> * mut cModel :: cAtHit = 0x15c6360a697afab1);
    ghidra_func ! (# [deprecated = "ExAttack_HasHitConnected(&mut ex).get() -> ex.has_hit_connected(); // (gameext/extension/ex_attack.rs)"] fn ExAttack_HasHitConnected (this : * mut cModel :: BehaviorEx :: ExAttack) -> BOOL = 0xf553401cb215cbc6);
    ghidra_func ! (# [deprecated = "ExAttack_Init(&mut ex, hits, &mut g_SceneWorkHeap) -> ex.attach(owner, hits);"] fn ExAttack_Init (ea : * mut cModel :: BehaviorEx :: ExAttack , count : u32 , heap : * mut Hw :: cHeapInfo) -> BOOL = 0xd927babe3435ac05);
    ghidra_func ! (# [deprecated = "ExAttack_ResetHits(&mut ex) -> ex.reset_hits();"] fn ExAttack_ResetHits (ex_attack : * mut cModel :: BehaviorEx :: ExAttack) -> () = 0x7e80d4057302769d);
    ghidra_func ! (# [deprecated = "ExAttack_ctor(&mut ex) -> let ex = ExAttack::new();"] fn ExAttack_ctor (this : * mut cModel :: BehaviorEx :: ExAttack) -> * mut cModel :: BehaviorEx :: ExAttack = 0x819d925a9315698a);
    ghidra_func ! (# [deprecated = "ExAttack_dtor(&mut ex) -> ex.destroy();"] fn ExAttack_dtor (this : * mut cModel :: BehaviorEx :: ExAttack) -> () = 0x67a73ca17758599f);
    ghidra_func ! (# [deprecated = "ExBezierPath_Clear(&mut ex) -> ex.clear(); // (gameext/extension/mod.rs)"] fn ExBezierPath_Clear (self_ : * mut cModel :: BehaviorEx :: ExBezierPath) -> () = 0x8746c8a7c70ee3e2);
    ghidra_func ! (# [deprecated = "ExBezierPath_LoadEnemyWayBxm(&mut ex, idx, snap) -> ex.load_enemy_way(idx, snap.get()); // (gameext/extension/mod.rs)"] fn ExBezierPath_LoadEnemyWayBxm (self_ : * mut cModel :: BehaviorEx :: ExBezierPath , way_index : u32 , snap_to_nearest : BOOL) -> () = 0xb64deba33981ab45);
    ghidra_func ! (# [deprecated = "ExBezierPath_vAdvancePath(&mut ex, dt) != 0 -> ex.advance_path(dt); // (gameext/extension/mod.rs)"] fn ExBezierPath_vAdvancePath (this : * mut cModel :: BehaviorEx :: ExBezierPath , dt : f32) -> BOOL = 0x257b58b2248daeb4);
    ghidra_func ! (# [deprecated = "ExBezierPath_vAdvancePathGuided(&mut ex, speed, turn) != 0 -> ex.advance_path_guided(speed, turn); // (gameext/extension/mod.rs)"] fn ExBezierPath_vAdvancePathGuided (this : * mut cModel :: BehaviorEx :: ExBezierPath , speed : f32 , turn_rate : f32) -> BOOL = 0x9aac52acf64c39aa);
    ghidra_func ! (# [deprecated = "ExBezierPath_vAdvancePathWithRotation(&mut ex, speed, turn) != 0 -> ex.advance_path_with_rotation(speed, turn); // (gameext/extension/mod.rs)"] fn ExBezierPath_vAdvancePathWithRotation (this : * mut cModel :: BehaviorEx :: ExBezierPath , speed : f32 , turn_rate : f32) -> BOOL = 0x752cbe46db10ae30);
    ghidra_func ! (# [deprecated = "ExCatch_ApplyLinkedTransform(&mut ex, &mut model) -> ex.apply_linked_transform(model); // (gameext/extension/ex_catch.rs)"] fn ExCatch_ApplyLinkedTransform (this : * mut cModel :: BehaviorEx :: ExCatch , target : * mut cModel :: cModel) -> () = 0x87816fa23eda8280);
    ghidra_func ! (# [deprecated = "ExCatch_GetLinkedCatch(&mut ex) -> ex.linked_catch_mut(); // (gameext/extension/ex_catch.rs)"] fn ExCatch_GetLinkedCatch (this : * mut cModel :: BehaviorEx :: ExCatch) -> * mut cModel :: BehaviorEx :: ExCatch = 0x3a8b5f8f3a5f327d);
    ghidra_func ! (# [deprecated = "ExCatch_GetOwnerPosition(&mut ex) -> ex.owner_position(); // (gameext/extension/ex_catch.rs)"] fn ExCatch_GetOwnerPosition (ec : * mut cModel :: BehaviorEx :: ExCatch) -> * mut Hw :: cVec3 = 0xcde688228dcce552);
    ghidra_func ! (# [deprecated = "ExCatch_IsLinkedInState2(&mut ex).get() -> ex.is_linked_in_state2(); // (gameext/extension/ex_catch.rs)"] fn ExCatch_IsLinkedInState2 (this : * mut cModel :: BehaviorEx :: ExCatch) -> BOOL = 0xfd5bbbb6cd6281fc);
    ghidra_func ! (# [deprecated = "ExCatch_IsMutuallyLinked(&mut ex).get() -> ex.is_mutually_linked(); // (gameext/extension/ex_catch.rs)"] fn ExCatch_IsMutuallyLinked (this : * mut cModel :: BehaviorEx :: ExCatch) -> BOOL = 0x55c8511b8336719b);
    ghidra_func ! (# [deprecated = "ExCatch_Link(&mut ex_catch, entity) -> ex_catch.link(entity);"] fn ExCatch_Link (ec : * mut cModel :: BehaviorEx :: ExCatch , entity : * mut cModel :: Behavior :: Entity) -> () = 0xb5609ef3e5b90e2f);
    ghidra_func ! (# [deprecated = "ExCatch_ResetState(&mut ex) -> ex.reset_state(); // (gameext/extension/ex_catch.rs)"] fn ExCatch_ResetState (this : * mut cModel :: BehaviorEx :: ExCatch) -> () = 0x5b90c52c0abc06ca);
    ghidra_func ! (# [deprecated = "ExCollision_ClearFlags(&mut col, flags) -> col.clear_exclude_flags(flags); // (gameext/physics/collision.rs)"] fn ExCollision_ClearFlags (this : * mut cModel :: BehaviorEx :: ExCollision , flags : u32) -> () = 0xa10cdf342a049611);
    ghidra_func ! (# [deprecated = "ExCollision_CommitFramePos(&mut col) -> col.commit_frame_pos(); // (gameext/physics/collision.rs)"] fn ExCollision_CommitFramePos (this : * mut cModel :: BehaviorEx :: ExCollision) -> () = 0x55237cf1268f50ea);
    ghidra_func ! (# [deprecated = "ExCollision_GetOOBMax(&mut col, &mut out) -> out = col.current_anchor_pos(); // (gameext/physics/collision.rs)"] fn ExCollision_GetOOBMax (this : * mut cModel :: BehaviorEx :: ExCollision , out_pos : * mut Math :: cVec4) -> () = 0x4298efc5baaee5ed);
    ghidra_func ! (# [deprecated = "ExCollision_ResetHitResult(&mut col) -> col.reset_hit_result(); // (gameext/physics/collision.rs)"] fn ExCollision_ResetHitResult (this : * mut cModel :: BehaviorEx :: ExCollision) -> () = 0xab197cbbef646b42);
    ghidra_func ! (# [deprecated = "ExCollision_ResetIfDisabled(&mut col) -> col.reset_if_disabled(); // (gameext/physics/collision.rs)"] fn ExCollision_ResetIfDisabled (this : * mut cModel :: BehaviorEx :: ExCollision) -> () = 0x6be4549b5bc764ba);
    ghidra_func ! (# [deprecated = "ExCollision_ResolvePenetrationDisplacement(&mut col) -> col.resolve_penetration(); // (gameext/physics/collision.rs)"] fn ExCollision_ResolvePenetrationDisplacement (this : * mut cModel :: BehaviorEx :: ExCollision) -> () = 0x1dd6e8311702a6ef);
    ghidra_func ! (# [deprecated = "ExCollision_SetFlags(&mut col, flags) -> col.set_exclude_flags(flags); // (gameext/physics/collision.rs)"] fn ExCollision_SetFlags (this : * mut cModel :: BehaviorEx :: ExCollision , flags : u32) -> () = 0x73d7c805cfe031e8);
    ghidra_func ! (# [deprecated = "ExCollision_SetLayerMasks(&mut col, seg, obj) -> col.set_layer_masks(seg, obj); // (gameext/physics/collision.rs)"] fn ExCollision_SetLayerMasks (this : * mut cModel :: BehaviorEx :: ExCollision , seg_mask : u32 , obj_mask : u32) -> () = 0x925c4631c13bf9f);
    ghidra_func ! (# [deprecated = "ExCollision_SetPositions(&mut col, &mut pos) -> col.set_positions(pos); // (gameext/physics/collision.rs)"] fn ExCollision_SetPositions (this : * mut cModel :: BehaviorEx :: ExCollision , pos : * mut Math :: cVec4) -> () = 0xdcc47533d22fbe6b);
    ghidra_func ! (# [deprecated = "ExCollision_SetScenePropIndex(&mut ex_col, scene_prop_index) -> ex_col.set_scene_prop_index(scene_prop_index); // (gameext/physics/collision.rs)"] fn ExCollision_SetScenePropIndex (this : * mut cModel :: BehaviorEx :: ExCollision , scene_prop_index : i32) -> () = 0xf606251de4f8120a);
    ghidra_func ! (# [deprecated = "ExCollision_SetupRayCheck(&mut col, r, &mut dir, bone, &mut off, seg, obj) -> col.setup_ray_check(r, dir, bone, off, seg, obj); // (gameext/physics/collision.rs)"] fn ExCollision_SetupRayCheck (this : * mut cModel :: BehaviorEx :: ExCollision , radius : f32 , direction : * mut Math :: cVec4 , bone_id : i32 , offset : * mut Math :: cVec4 , seg_mask : i32 , obj_mask : i32) -> () = 0x3a1607bdf1e6bd8);
    ghidra_func ! (# [deprecated = "ExCollision_SetupSphereCheck(&mut col, r, bone, &mut off, seg, obj) -> col.setup_sphere_check(r, bone, off, seg, obj); // (gameext/physics/collision.rs)"] fn ExCollision_SetupSphereCheck (this : * mut cModel :: BehaviorEx :: ExCollision , radius : f32 , bone_id : i32 , offset : * mut Math :: cVec4 , seg_mask : i32 , obj_mask : i32) -> () = 0x19aa596466caaefa);
    ghidra_func ! (# [deprecated = "ExCollision_SyncMinFromOOBMax(&mut col) -> col.sync_current_pos(); // (gameext/physics/collision.rs)"] fn ExCollision_SyncMinFromOOBMax (ex_collision : * mut cModel :: BehaviorEx :: ExCollision) -> () = 0x7bc4157249d73364);
    ghidra_func ! (# [deprecated = "ExCollision_TransformPrevPos(&mut col, &mut mat) -> col.transform_prev_pos(&mat); // (gameext/physics/collision.rs)"] fn ExCollision_TransformPrevPos (this : * mut cModel :: BehaviorEx :: ExCollision , matrix : * mut Math :: Matrix4x4f) -> () = 0xdb085168c884e7fc);
    ghidra_func ! (# [deprecated = "ExCollision_UpdateCapsuleSweep(&mut col) -> col.update_capsule_sweep(); // (gameext/physics/collision.rs)"] fn ExCollision_UpdateCapsuleSweep (this : * mut cModel :: BehaviorEx :: ExCollision) -> () = 0x2f63b3c9fd33aa05);
    ghidra_func ! (# [deprecated = "ExCollision_UpdateRayCollision(&mut col).get() -> col.update_ray_collision(); // (gameext/physics/collision.rs)"] fn ExCollision_UpdateRayCollision (this : * mut cModel :: BehaviorEx :: ExCollision) -> BOOL = 0x981682448bc6bb1);
    ghidra_func ! (# [deprecated = "ExCollision_update_bounds_from_OOB_check(ex_col) -> ex_col.update_bounds(); // (gameext/physics/collision.rs)"] fn ExCollision_update_bounds_from_OOB_check (this : * mut cModel :: BehaviorEx :: ExCollision) -> () = 0xc3ed7e4b02e4a70);
    ghidra_func ! (# [deprecated = "ExDamage_AppendCDmgHitWk(&mut ex, &mut hit) -> ex.append_hit(&hit); // (gameext/extension/ex_damage.rs)"] fn ExDamage_AppendCDmgHitWk (ex_damage : * mut cModel :: BehaviorEx :: Damage :: ExDamage , new_dmg : * mut cModel :: cDmgHitWk) -> () = 0xb52605c3140da9a8);
    ghidra_func ! (# [deprecated = "ExDamage_CheckForDamage(&mut ex) != 0 -> ex.check_for_damage(); // (gameext/extension/ex_damage.rs)"] fn ExDamage_CheckForDamage (ex_dmg : * mut cModel :: BehaviorEx :: Damage :: ExDamage) -> u32 = 0x15a0321544c7a96b);
    ghidra_func ! (# [deprecated = "ExDamage_DmgWkCount(&mut ex_dmg) -> ex_dmg.set_receives_hits(enabled); // count + per-index bit-0 flip in one call"] fn ExDamage_DmgWkCount (ex_dmg : * mut cModel :: BehaviorEx :: Damage :: ExDamage) -> u64 = 0xe4fa078a1cdbcb51);
    ghidra_func ! (# [deprecated = "ExDamage_GetCDmgByIndex(&mut ex_dmg, i) -> ex_dmg.set_receives_hits(enabled); // same wrapper covers the receiver loop"] fn ExDamage_GetCDmgByIndex (ex_dmg : * mut cModel :: BehaviorEx :: Damage :: ExDamage , index : u32) -> * mut cModel :: cDmgWk = 0x16983c8441c1e640);
    ghidra_func ! (# [deprecated = "ExDamage_GetDmgHitWkByIndex(&mut ex, idx) -> ex.hit(idx); // (gameext/extension/ex_damage.rs)"] fn ExDamage_GetDmgHitWkByIndex (ex_damage : * mut cModel :: BehaviorEx :: Damage :: ExDamage , index : u32) -> * mut cModel :: cDmgHitWk = 0x847ac752e905cfb2);
    ghidra_func ! (# [deprecated = "ExDamage_Init(&mut ex, recv, hits, heap).get() -> ex.init(recv, hits); // (gameext/extension/ex_damage.rs)"] fn ExDamage_Init (ex_dmg : * mut cModel :: BehaviorEx :: Damage :: ExDamage , dmg_wk_count : u32 , dmg_hit_count : u32 , heap : * mut Hw :: cHeapInfo) -> BOOL = 0xfa32cfd99263fedc);
    ghidra_func ! (# [deprecated = "ExDamage_ResetHitCount(&mut ex_dmg) -> ex_dmg.reset_hits();"] fn ExDamage_ResetHitCount (ex_damage : * mut cModel :: BehaviorEx :: Damage :: ExDamage) -> () = 0x6c89d9f2f6b520f1);
    ghidra_func ! (# [deprecated = "ExEmInfo_BranchHit(&mut ex).get() -> ex.branch_hit(); // (gameext/extension/mod.rs)"] fn ExEmInfo_BranchHit (this : * mut cModel :: BehaviorEx :: ExEmInfo) -> BOOL = 0x24ce53face5af351);
    ghidra_func ! (# [deprecated = "ExEmInfo_BranchLand(&mut ex).get() -> ex.branch_land(); // (gameext/extension/mod.rs)"] fn ExEmInfo_BranchLand (this : * mut cModel :: BehaviorEx :: ExEmInfo) -> BOOL = 0x784cbf1a39127e7);
    ghidra_func ! (# [deprecated = "ExEmInfo_BranchNear(&mut ex, target, dist).get() -> ex.branch_near(target, dist); // (gameext/extension/mod.rs)"] fn ExEmInfo_BranchNear (this : * mut cModel :: BehaviorEx :: ExEmInfo , target : * mut cModel :: Behavior :: Entity , max_dist : f32) -> BOOL = 0xe039d72375098296);
    ghidra_func ! (# [deprecated = "ExEmInfo_BranchScrHit(&mut ex).get() -> ex.branch_scr_hit(); // (gameext/extension/mod.rs)"] fn ExEmInfo_BranchScrHit (this : * mut cModel :: BehaviorEx :: ExEmInfo) -> BOOL = 0xe1b32c1f1b1b4e4a);
    ghidra_func ! (# [deprecated = "ExEmInfo_CalcAttackTurnScale(&mut ex, target) -> ex.calc_attack_turn_scale(target); // (gameext/extension/mod.rs)"] fn ExEmInfo_CalcAttackTurnScale (this : * mut cModel :: BehaviorEx :: ExEmInfo , target : * mut cModel :: Behavior :: Entity) -> f32 = 0xebe6a7ca84e23ddd);
    ghidra_func ! (# [deprecated = "ExEmInfo_GetCurrentEmInfo(&mut ex) -> ex.current_em_info(); // (gameext/extension/mod.rs)"] fn ExEmInfo_GetCurrentEmInfo (this : * mut cModel :: BehaviorEx :: ExEmInfo) -> * mut cModel :: Behavior :: EmBase :: Em_Info = 0xc402ac68d9174092);
    ghidra_func ! (# [deprecated = "ExEmInfo_HasCurrentMoveFlag21(&mut ex).get() -> ex.has_current_move_flag21(); // (gameext/extension/mod.rs)"] fn ExEmInfo_HasCurrentMoveFlag21 (this : * mut cModel :: BehaviorEx :: ExEmInfo) -> BOOL = 0x43ca671e926db68c);
    ghidra_func ! (# [deprecated = "ExEmInfo_IsActiveInfoTurnScaleEnabled(&mut ex).get() -> ex.is_active_info_turn_scale_enabled(); // (gameext/extension/mod.rs)"] fn ExEmInfo_IsActiveInfoTurnScaleEnabled (this : * mut cModel :: BehaviorEx :: ExEmInfo) -> BOOL = 0x408744ac73b95c67);
    ghidra_func ! (# [deprecated = "ExEmInfo_NextPart(&mut ex).get() -> ex.next_part(); // (gameext/extension/mod.rs)"] fn ExEmInfo_NextPart (this : * mut cModel :: BehaviorEx :: ExEmInfo) -> BOOL = 0x4a37af59769a6c6c);
    ghidra_func ! (# [deprecated = "ExEmInfo_PlayCurrentMoveAnim(&mut ex, am, wp) -> ex.play_current_move_anim(am, wp); // (gameext/extension/mod.rs)"] fn ExEmInfo_PlayCurrentMoveAnim (this : * mut cModel :: BehaviorEx :: ExEmInfo , anim_mgr : * mut Animation :: AnimationManager , weapon : * mut cModel :: Behavior :: BehaviorWeapon) -> () = 0xbf4d2b9c8362dcd0);
    ghidra_func ! (# [deprecated = "ExEmInfo_SelectDirectAttack(&mut ex, null, no).get() -> ex.select_direct_attack(no); // (gameext/extension/mod.rs)"] fn ExEmInfo_SelectDirectAttack (this : * mut cModel :: BehaviorEx :: ExEmInfo , unused_dest : * mut cModel :: BehaviorEx :: ExAtkComboInnerStruct , direct_attack_no : i32) -> BOOL = 0x941c27cd0726960);
    ghidra_func ! (# [deprecated = "ExEmInfo_TickCooldownTimer(&mut ex) -> ex.tick_cooldown_timer(); // (gameext/extension/mod.rs)"] fn ExEmInfo_TickCooldownTimer (this : * mut cModel :: BehaviorEx :: ExEmInfo) -> () = 0x75c83055107d097a);
    ghidra_func ! (# [deprecated = "ExEmInfo_TickCurrentMoveTimer(&mut ex, dt).get() -> ex.tick_current_move_timer(dt); // (gameext/extension/mod.rs)"] fn ExEmInfo_TickCurrentMoveTimer (this : * mut cModel :: BehaviorEx :: ExEmInfo , dt : f32) -> BOOL = 0x883423d822debc6d);
    ghidra_func ! (# [deprecated = "ExExpInfo_CalculateLevel(&mut exp_info, exp) -> exp_info.row_for_exp(exp);"] fn ExExpInfo_CalculateLevel (this : * mut cModel :: BehaviorEx :: ExExpInfo , exp : i32) -> * mut cModel :: BehaviorEx :: Level_t = 0xccb8dde788dd4db1);
    ghidra_func ! (# [deprecated = "ExExpInfo_GetExExpInfoByLevel(&mut ex, lv) -> ex.row_for_level(lv); // (gameext/inventory/items.rs)"] fn ExExpInfo_GetExExpInfoByLevel (this : * mut cModel :: BehaviorEx :: ExExpInfo , level : i32) -> * mut cModel :: BehaviorEx :: Level_t = 0xf16ebe4f5b40d881);
    ghidra_func ! (# [deprecated = "ExExpInfo_InitDefaultLevelTable(&mut ex) -> ex.init_default_level_table(); // (gameext/inventory/items.rs)"] fn ExExpInfo_InitDefaultLevelTable (this : * mut cModel :: BehaviorEx :: ExExpInfo) -> () = 0xc704c022085e04a6);
    ghidra_func ! (# [deprecated = "ExIK_ApplyPelvisOffsetY(&mut ex) -> ex.apply_pelvis_offset_y(); // (gameext/extension/mod.rs)"] fn ExIK_ApplyPelvisOffsetY (eik : * mut cModel :: BehaviorEx :: ExIK) -> () = 0x4b70a6c96b853d95);
    ghidra_func ! (# [deprecated = "ExIK_Init(&mut ex, count, heap, entity).get() -> ex.init(count, entity); // (gameext/extension/mod.rs)"] fn ExIK_Init (this : * mut cModel :: BehaviorEx :: ExIK , part_count : u32 , chi : * mut Hw :: cHeapInfo , entity : * mut cModel :: Behavior :: Entity) -> BOOL = 0xe31abda65188ad8e);
    ghidra_func ! (# [deprecated = "ExIK_ResetState(&mut ex) -> ex.reset_state(); // (gameext/extension/mod.rs)"] fn ExIK_ResetState (eik : * mut cModel :: BehaviorEx :: ExIK) -> () = 0xcf5fdd1e33deb106);
    ghidra_func ! (# [deprecated = "ExIK_RestorePelvisOffsetY(&mut ex) -> ex.restore_pelvis_offset_y(); // (gameext/extension/mod.rs)"] fn ExIK_RestorePelvisOffsetY (eik : * mut cModel :: BehaviorEx :: ExIK) -> () = 0x3c3ce189980c5e0a);
    ghidra_func ! (# [deprecated = "ExIK_SetPartParams(&mut ex, idx, &mut pole, u, m, e, min_y, ray, align, ref_b) -> ex.set_part_params(idx, pole, u, m, e, min_y, ray, align != 0, ref_b != 0); // (gameext/extension/mod.rs)"] fn ExIK_SetPartParams (this : * mut cModel :: BehaviorEx :: ExIK , part_idx : u32 , pole_axis : * mut Math :: cVec4 , upper_bone_id : i32 , middle_bone_id : i32 , end_bone_id : i32 , min_offset_y : f32 , raycast_half_length : f32 , align_foot_to_normal : BOOL , use_ref_bone_0xffe : BOOL) -> () = 0xed9f132efadac08f);
    ghidra_func ! (# [deprecated = "ExIK_SetPelvisBone(&mut ex, bone) -> ex.set_pelvis_bone(bone); // -2 -> ex.disable_pelvis_offset() (gameext/extension/mod.rs)"] fn ExIK_SetPelvisBone (this : * mut cModel :: BehaviorEx :: ExIK , bone_id : i32) -> () = 0x669bdb42bc574a0);
    ghidra_func ! (# [deprecated = "ExIK_UpdateFootIK(&mut ex, enabled) -> ex.update_foot_ik(enabled != 0); // (gameext/extension/mod.rs)"] fn ExIK_UpdateFootIK (this : * mut cModel :: BehaviorEx :: ExIK , enable_raycast : BOOL) -> () = 0x1b5e46d97ca0ddd7);
    ghidra_func ! (# [deprecated = "ExLayoutParent_UpdateTransform(&mut ex) -> ex.update_transform(); // (gameext/extension/mod.rs)"] fn ExLayoutParent_UpdateTransform (this : * mut cModel :: BehaviorEx :: ExLayoutParent) -> () = 0x1168a7ab5846cca7);
    ghidra_func ! (# [deprecated = "ExLayoutParent_update_orientation_matrix(&mut ex, &mut dir) -> ex.update_orientation_matrix(dir); // (gameext/extension/mod.rs)"] fn ExLayoutParent_update_orientation_matrix (this : * mut cModel :: BehaviorEx :: ExLayoutParent , target_direction : * mut Math :: cVec4) -> () = 0xcb9031fdd3789914);
    ghidra_func ! (# [deprecated = "ExLayoutParent_update_pos_from_world_pos(&mut ex, &mut pos) -> ex.update_pos_from_world_pos(pos); // (gameext/extension/mod.rs)"] fn ExLayoutParent_update_pos_from_world_pos (this : * mut cModel :: BehaviorEx :: ExLayoutParent , target_world_pos : * mut Math :: cVec4) -> () = 0xffce02bde54f0d09);
    ghidra_func ! (# [deprecated = "ExLockOn_AddToLockonList(&mut ex_lockon, mode) -> ex_lockon.add_to_lockon_list(mode);"] fn ExLockOn_AddToLockonList (this : * mut cModel :: BehaviorEx :: ExLockOn , mode : cModel :: BehaviorEx :: ExLockOnMode) -> () = 0x69736824b2f731f8);
    ghidra_func ! (# [deprecated = "ExLockOn_GetLockonLocation(&mut ex_lockon, &mut out) -> out = ex_lockon.get_lockon_location();"] fn ExLockOn_GetLockonLocation (this : * mut cModel :: BehaviorEx :: ExLockOn , out_pos : * mut Hw :: cVec3) -> * mut Hw :: cVec3 = 0xafe6687a96b78cc7);
    ghidra_func ! (# [deprecated = "ExLockOn_GetLookAtLocation(&mut ex_lockon, &mut out) -> out = ex_lockon.look_at_location();"] fn ExLockOn_GetLookAtLocation (lock_on : * mut cModel :: BehaviorEx :: ExLockOn , out : * mut Hw :: cVec3) -> * mut Hw :: cVec3 = 0xf7fa701eabf53b72);
    ghidra_func ! (# [deprecated = "ExLockOn_GetSecondaryWorldPosition(&mut ex, &mut out) -> out = ex.secondary_world_position(); // (gameext/extension/lock_on.rs)"] fn ExLockOn_GetSecondaryWorldPosition (this : * mut cModel :: BehaviorEx :: ExLockOn , out_pos : * mut Math :: cVec4) -> * mut Math :: cVec4 = 0x3a2792af70a849cb);
    ghidra_func ! (# [deprecated = "ExLockOn_GetWorldPosition(&mut ex, &mut out) -> out = ex.screen_check_world_position(); // (gameext/extension/lock_on.rs)"] fn ExLockOn_GetWorldPosition (this : * mut cModel :: BehaviorEx :: ExLockOn , out_pos : * mut Math :: cVec4) -> * mut Math :: cVec4 = 0xe0f6414277e46081);
    ghidra_func ! (# [deprecated = "ExLockOn_IsOnScreen(&mut ex).get() -> ex.is_on_screen(); // (gameext/extension/lock_on.rs)"] fn ExLockOn_IsOnScreen (this : * mut cModel :: BehaviorEx :: ExLockOn) -> BOOL = 0x72b6c4a229badc46);
    ghidra_func ! (# [deprecated = "ExLockOn_SetBoneAndOffset0x38(&mut lock_on, bone_id, &mut offset) -> lock_on.set_bone_and_offset(bone_id, offset); // (gameext/extension/lock_on.rs)"] fn ExLockOn_SetBoneAndOffset0x38 (this : * mut cModel :: BehaviorEx :: ExLockOn , bone_id : i32 , offset : * mut Math :: cVec4) -> () = 0x382e200067bf8f1a);
    ghidra_func ! (# [deprecated = "ExLockOn_SetLockonPoint(&mut ex_lockon, bone_id, &mut offset, radius, 0.0, max_distance) -> ex_lockon.set_lockon_point(bone_id, offset, radius, max_distance); // bone_id: Option<u16>, -1 = None; max_distance: Option<f32>, 0 = None"] fn ExLockOn_SetLockonPoint (this : * mut cModel :: BehaviorEx :: ExLockOn , bone_id : i32 , offset : * mut Hw :: cVec3 , radius : f32 , value_0x34 : f32 , max_distance : f32) -> () = 0x66fe7f6a4aae0b13);
    ghidra_func ! (# [deprecated = "ExLockOn_SetLookAtPoint(&mut ex_lockon, bone_id, &mut offset) -> ex_lockon.set_look_at_point(bone_id, offset); // bone_id: Option<u16>, -1 = None"] fn ExLockOn_SetLookAtPoint (this : * mut cModel :: BehaviorEx :: ExLockOn , bone_id : i32 , offset : * mut Hw :: cVec3) -> () = 0xde792dfaaebefa40);
    ghidra_func ! (# [deprecated = "ExLockOn_SetMode(&mut ex_lockon, mode) -> ex_lockon.set_mode(mode);"] fn ExLockOn_SetMode (this : * mut cModel :: BehaviorEx :: ExLockOn , mode : cModel :: BehaviorEx :: ExLockOnMode) -> () = 0xc862e9e92fd4c3dc);
    ghidra_func ! (# [deprecated = "ExLockOn_SetSecondaryBoneAndOffset(&mut ex, bone, &mut off) -> ex.set_secondary_point(bone, off); // (gameext/extension/lock_on.rs)"] fn ExLockOn_SetSecondaryBoneAndOffset (this : * mut cModel :: BehaviorEx :: ExLockOn , bone_id : i32 , offset : * mut Math :: cVec4) -> () = 0x52918532c0dad53f);
    ghidra_func ! (# [deprecated = "ExLockOn_vOnDetach(&mut lock_on) -> lock_on.detach(scene);"] fn ExLockOn_vOnDetach (this : * mut cModel :: BehaviorEx :: ExLockOn) -> () = 0xacd47c65c08cd064);
    ghidra_func ! (# [deprecated = "ExNpc_ClearAndSaveFlags(&mut ex) -> ex.clear_and_save_flags(); // (gameext/extension/mod.rs)"] fn ExNpc_ClearAndSaveFlags (this : * mut cModel :: BehaviorEx :: ExNpc) -> () = 0x7c49251c19e6ce0a);
    ghidra_func ! (# [deprecated = "ExNpc_EnableAndSaveFlags(&mut ex) -> ex.enable_and_save_flags(); // (gameext/extension/mod.rs)"] fn ExNpc_EnableAndSaveFlags (this : * mut cModel :: BehaviorEx :: ExNpc) -> () = 0x548ace84d762e1ab);
    ghidra_func ! (# [deprecated = "ExPartsRegionTable_ApplyDamageToPart(&mut ex, &mut hit).get() -> ex.apply_damage_to_part(hit); // (gameext/extension/mod.rs)"] fn ExPartsRegionTable_ApplyDamageToPart (this : * mut cModel :: BehaviorEx :: ExPartsRegions :: ExPartsRegionTable , hit : * mut cModel :: cDmgHitWk) -> BOOL = 0x2faca95ac17854b);
    ghidra_func ! (# [deprecated = "ExWaypoint_CreateRouteMove(&mut ex, graph_idx) -> ex.create_route(graph_idx); // (gameext/extension/mod.rs)"] fn ExWaypoint_CreateRouteMove (this : * mut cModel :: BehaviorEx :: ExWaypoint , nGraphIndex : i32) -> () = 0xa3cba9850092cd1b);
    ghidra_func ! (# [deprecated = "ExWaypoint_PreUpdate(&mut ex) -> ex.pre_update(); // (gameext/extension/mod.rs)"] fn ExWaypoint_PreUpdate (this : * mut cModel :: BehaviorEx :: ExWaypoint) -> () = 0x132dcec37eb3a8d2);
    ghidra_func ! (# [deprecated = "ExWaypoint_ResetPathState(&mut ex) -> ex.reset_path_state(); // (gameext/extension/mod.rs)"] fn ExWaypoint_ResetPathState (this : * mut cModel :: BehaviorEx :: ExWaypoint) -> () = 0x60ba94f2b2d48901);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_AdvanceMuzzle(&mut ex) -> ex.advance_muzzle(); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_AdvanceMuzzle (ewi : * mut cModel :: BehaviorEx :: ExWeaponInfo) -> () = 0x1b54b3f206880c19);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_AllocSpawnedEntityArray(&mut ex, heap, cap).get() -> ex.alloc_spawned_entity_slots(cap); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_AllocSpawnedEntityArray (this : * mut cModel :: BehaviorEx :: ExWeaponInfo , heap : * mut Hw :: cHeapInfo , capacity : i32) -> BOOL = 0x2cb1825c50aee19);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_DestroySpawnedEntities(&mut ex) -> ex.destroy_spawned_entities(); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_DestroySpawnedEntities (this : * mut cModel :: BehaviorEx :: ExWeaponInfo) -> () = 0xae17d1d853e331cd);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_DetachBullets(&mut ex) -> ex.detach_bullets(); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_DetachBullets (this : * mut cModel :: BehaviorEx :: ExWeaponInfo) -> () = 0xc9e5d77033bb3bf5);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_EmitMuzzleEffect(&mut ex, fallback) -> ex.emit_muzzle_effect(fallback.get()); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_EmitMuzzleEffect (ewi : * mut cModel :: BehaviorEx :: ExWeaponInfo , use_core_fallback : BOOL) -> () = 0xd8552505b38b7523);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_GetCurrentMuzzle(&mut ex, &mut out).get() -> ex.current_muzzle(); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_GetCurrentMuzzle (ewi : * mut cModel :: BehaviorEx :: ExWeaponInfo , out_slot : * mut cModel :: BehaviorEx :: ExWeaponMuzzleSlot) -> BOOL = 0x5fd9ee635bef2c8c);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_RegisterSpawnedEntity(&mut ex, entity) -> ex.register_spawned_entity(entity); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_RegisterSpawnedEntity (ewi : * mut cModel :: BehaviorEx :: ExWeaponInfo , entity : * mut cModel :: Behavior :: Entity) -> () = 0x7b83b7e698b038d9);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_ScheduleSpawnedBulletsDespawn(&mut ex, delay) -> ex.schedule_spawned_bullets_despawn(delay); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_ScheduleSpawnedBulletsDespawn (this : * mut cModel :: BehaviorEx :: ExWeaponInfo , base_delay : f32) -> () = 0x8ee964360ec45f83);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_TransformSpawnedEntities(&mut ex, &mut mat) -> ex.transform_spawned_entities(&mat); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_TransformSpawnedEntities (this : * mut cModel :: BehaviorEx :: ExWeaponInfo , transform : * mut Math :: Matrix4x4f) -> () = 0x8a9cf49e23cd6bf7);
    ghidra_func ! (# [deprecated = "ExWeaponInfo_TransformSpawnedEntitiesByMatrix(&mut ex, &mut mat) -> ex.transform_spawned_entities_by_matrix(&mat); // (gameext/player/weapon.rs)"] fn ExWeaponInfo_TransformSpawnedEntitiesByMatrix (this : * mut cModel :: BehaviorEx :: ExWeaponInfo , matrix : * mut Math :: Matrix4x4f) -> () = 0xb020573524b2b27c);
    ghidra_func ! (# [deprecated = "ExecCommandEx(key.as_cptr(), msg_table) -> set_menu_title(key, msg_table);"] fn ExecCommandEx (key : * mut crate :: c_str , msg_table : i32) -> () = 0xd45e86aebeaddcdf);
    ghidra_func ! (# [deprecated = "FADE_MANAGER_CheckFadeIDIsActive(fade_id) -> FadeManager::finish(fade_id);"] fn FADE_MANAGER_CheckFadeIDIsActive (fadeID : i32) -> () = 0x40b8fbc75c9f0a07);
    ghidra_func ! (# [deprecated = "renamed to FadeManager_IsFadeDone"] fn FADE_MANAGER_SearchFadeIDExistDoneMaybe (fade_id : i32) -> BOOL = 0x11c83530b6d9a7f2);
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
    ghidra_func ! (# [deprecated = "Fw_cCameraBase_Project3DToScreen(&mut cam, &mut out, &mut pos) -> cam.try_world_to_screen(pos); // (gameext/camera/ccameragameext.rs)"] fn Fw_cCameraBase_Project3DToScreen (ccb : * mut cModel :: cModelWork :: Camera :: cCameraBase , out_screen_pos : * mut Math :: cVec4 , world_pos : * mut Hw :: cVec3) -> BOOL = 0x947723de29519cac);
    ghidra_func ! (# [deprecated = "Fw_cCameraBase_UsesInvProj(&mut cam, &mut out, &mut screen) -> cam.screen_to_world(screen); // (gameext/camera/ccameragameext.rs)"] fn Fw_cCameraBase_UsesInvProj (this : * mut cModel :: cModelWork :: Camera :: cCameraBase , out_world : * mut Math :: cVec4 , screen_pos : * mut Hw :: cVec3) -> () = 0xd412c912df096333);
    ghidra_func ! (# [deprecated = "Fw_cCameraBase_set_cam_block(&mut base, &mut src, &mut target, &mut up) -> app.commit_cam_block();"] fn Fw_cCameraBase_set_cam_block (this : * mut cModel :: cModelWork :: Camera :: cCameraBase , src : * mut Hw :: cVec3 , target : * mut Hw :: cVec3 , up : * mut Hw :: cVec3) -> () = 0xb36baa343cf2a753);
    ghidra_func ! (# [deprecated = "Fw_cCameraTransform_GetAspectRatio(&mut camera.cam_instance) -> camera.aspect_ratio();"] fn Fw_cCameraTransform_GetAspectRatio (this : * mut * mut cModel :: cModelWork :: Camera :: cCameraInstance) -> f32 = 0x6ef12d26dfc9a5f0);
    ghidra_func ! (# [deprecated = "Fw_cCameraTransform_UpdateSourceFromViewangles(&mut transform) -> app.update_source_from_viewangles();"] fn Fw_cCameraTransform_UpdateSourceFromViewangles (this : * mut cModel :: cModelWork :: Camera :: cCameraTransform) -> () = 0x19d8c4b16c97029f);
    ghidra_func ! (# [deprecated = "Fw_cCameraTransform_UpdateTargetFromViewangles(&mut transform) -> app.update_target_from_viewangles();"] fn Fw_cCameraTransform_UpdateTargetFromViewangles (this : * mut cModel :: cModelWork :: Camera :: cCameraTransform) -> () = 0x14c35248770ea9ef);
    ghidra_func ! (# [deprecated = "Fw_cCameraTransform_UpdateUpFromViewangles(&mut transform) -> app.update_up_from_viewangles();"] fn Fw_cCameraTransform_UpdateUpFromViewangles (this : * mut cModel :: cModelWork :: Camera :: cCameraTransform) -> () = 0xefd9ebf7a12c72ea);
    ghidra_func ! (# [deprecated = "Fw_cCollisionDataObjectImpl_SetSubmeshCollisionEnabled(&mut cdo, name, enabled).get() -> behavior.set_submesh_collision(name, enabled); // (gameext/object/behaviorext.rs)"] fn Fw_cCollisionDataObjectImpl_SetSubmeshCollisionEnabled (p_cdo : * mut * mut Fw :: cCollisionDataObjectImpl , mesh_name : * mut crate :: c_str , enabled : BOOL) -> BOOL = 0x85274439f3529dd4);
    ghidra_func ! (# [deprecated = "GetActionNodeByCRC32(crc) -> HapActionNode::by_crc32(crc); // (gameext/hap/action_class.rs)"] fn GetActionNodeByCRC32 (name_crc32 : hap :: crc) -> * mut hap :: hapArea :: HapActionNode = 0xd58e3795d89e5ccf);
    ghidra_func ! (fn GetActionNodeByTypeId (_type_id : lib :: TypeId) -> * mut hap :: hapArea :: HapActionNode = 0xb1bb8381b048d56f);
    ghidra_func ! (# [deprecated = "GetActiveFollowNpcBehavior() -> active_follow_npc(scene); // (gameext/object/NPC.rs)"] fn GetActiveFollowNpcBehavior () -> * mut cModel :: Behavior :: Behavior = 0xb4dd7f18c5d8727d);
    ghidra_func ! (# [deprecated = "GetAttackManager() -> AttackManagerRef::get(scene);"] fn GetAttackManager () -> * mut sys :: AttackManagerImplement = 0xb80708909eb44a2c);
    ghidra_func ! (# [deprecated = "GetCMsgCtrByIndex(index).as_mut() -> message_table(index);"] fn GetCMsgCtrByIndex (index : i32) -> * mut UI :: cMsgCtrl = 0x395437491100e098);
    ghidra_func ! (# [deprecated = "GetCameraZoomSpeedSetting() -> camera_zoom_speed_scale(); // (gameext/camera/ccameragameext.rs)"] fn GetCameraZoomSpeedSetting () -> f32 = 0x5214b23a2e42be30);
    ghidra_func ! (fn GetChipDefaultCapacity (skill_table : * mut cModel :: Behavior :: BAB :: Player :: SkillTable , chip_id : i32) -> i32 = 0xc3756c8dc06f8be9);
    ghidra_func ! (fn GetConstructionInfoFromObjId (obj_id : app :: Enums :: eObj) -> * mut cModel :: CConstructionInfo = 0x5c0f5ddef93b6d2a);
    ghidra_func ! (fn GetControlledCharacterType () -> Hw :: SaveData :: PlayerCharacterType = 0xc97ebd78d5aa28c5);
    ghidra_func ! (# [deprecated = "GetControlledPlayer() -> controlled_player_entity(scene);"] fn GetControlledPlayer () -> * mut cModel :: Behavior :: Entity = 0xc0b2dac2fecdf688);
    ghidra_func ! (# [deprecated = "GetControlledPlayerPascal() -> buddy_pascal(scene);"] fn GetControlledPlayerPascal () -> * mut cModel :: Behavior :: Behavior = 0xc4a098171dc059f2);
    ghidra_func ! (# [deprecated = "GetCurSlotId() -> current_slot(); (negative is None)"] fn GetCurSlotId () -> Hw :: SaveData :: SaveSlot = 0xeddac85b46a436f3);
    ghidra_func ! (fn GetCurrentPhase () -> i32 = 0x83147bdb80fe31ee);
    ghidra_func ! (fn GetCurrentSubPhase () -> u32 = 0x9da25c3b6458c07a);
    ghidra_func ! (# [deprecated = "GetCurvePositionInCreationSpace(&mut action, &mut out, distance, progress) -> out = action.curve_position(distance, progress);"] fn GetCurvePositionInCreationSpace (this : * mut hap :: ShootingEnemyCurveAction , out : * mut Math :: cVec4 , distance : f32 , progress : f32) -> f32 = 0xfa3a7803f0afdd28);
    ghidra_func ! (# [deprecated = "GetDifficulty() -> current_difficulty(scene);"] fn GetDifficulty () -> i32 = 0xc85428d31ba05297);
    ghidra_func ! (# [deprecated = "GetDirTypeForNode(&mut action, node) -> action.shooting_params_for_node(node).dir_type; (one call reads all 14 node values)"] fn GetDirTypeForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> i32 = 0xd267a87baf5b5314);
    ghidra_func ! (# [deprecated = "GetEmBaseManager() -> em_base_manager();"] fn GetEmBaseManager () -> * mut cModel :: Behavior :: EmBase :: EmBaseManagerImplement = 0x34ec7469664f02cc);
    ghidra_func ! (# [deprecated = "GetEndAttackForNode(&mut action, node) -> action.end_attack_for_node(node);"] fn GetEndAttackForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> bool = 0x8823b699ebdb9e24);
    ghidra_func ! (# [deprecated = "GetEntityGetMixinByNode(node) -> puid.entity(); // (gameext/puid/mod.rs)"] fn GetEntityGetMixinByNode (node : * mut hap :: hapArea :: HapActionNode) -> * mut app :: EntityGet = 0x29a898ac130c422f);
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
    ghidra_func ! (fn GetMetaParams_Dynamic (id : u32) -> * mut hap :: MetaParamValues = 0xb7fe092fdad6778);
    ghidra_func ! (fn GetMetaParams_Static (id : u32) -> * mut hap :: MetaParamValues = 0xbc95b7b944e0fd20);
    ghidra_func ! (fn GetMicrosoftUnixRand () -> u32 = 0x922e40ba7410ae72);
    ghidra_func ! (# [deprecated = "GetMinimapZoomScale() -> MinimapRef::of(scene).zoom_scale();"] fn GetMinimapZoomScale () -> f32 = 0xd131d3b3498f7c17);
    ghidra_func ! (# [deprecated = "GetMiscTexturePtr(&mut game_globals().g_TextLoadManager.scr_heap_container, handle) -> misc_texture_ptr(handle);"] fn GetMiscTexturePtr (this : * mut hap :: Scr_Related_Heap , item_id : u32) -> * mut Hw :: Graphics :: cTexture = 0x844f872ee1b05658);
    ghidra_func ! (# [deprecated = "GetMoveRadiusForNode(&mut action, node) -> action.shooting_params_for_node(node).move_radius; (one call reads all 14 node values)"] fn GetMoveRadiusForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0x25c52cda9da60571);
    ghidra_func ! (# [deprecated = "GetMoveSpeedForNode(&mut action, node) -> action.shooting_params_for_node(node).move_speed; (one call reads all 14 node values)"] fn GetMoveSpeedForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0xa328b160154b15f1);
    ghidra_func ! (# [deprecated = "GetMoveTypeForNode(&mut action, node) -> action.shooting_params_for_node(node).move_type; (one call reads all 14 node values)"] fn GetMoveTypeForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> i32 = 0x32b2154bb4cf82ec);
    ghidra_func ! (# [deprecated = "GetNPCManager() -> NpcManagerRef::of(scene); // (gameext/object/NPC.rs)"] fn GetNPCManager () -> * mut cModel :: NPC :: NPCManagerImplement = 0x6ec210ac9bb6b6c5);
    ghidra_func ! (fn GetNieRSavePath (dest : * mut crate :: c_str , maxLength : u64) -> BOOL = 0xdf64995c5a5fd3d7);
    ghidra_func ! (# [deprecated = "GetNodePositionInCreationSpace(&mut action, &mut out, index) -> out = action.node_position(index);"] fn GetNodePositionInCreationSpace (this : * mut hap :: ShootingEnemyCurveAction , out : * mut Math :: cVec4 , nodeIndex : u64) -> () = 0x48b01abcbe9740af);
    ghidra_func ! (# [deprecated = "GetNoticeAreaManager() -> NoticeAreaManagerRef::get(scene);"] fn GetNoticeAreaManager () -> * mut cModel :: Behavior :: EmBase :: NoticeAreaManagerImplement = 0x9e1830362b14678c);
    ghidra_func ! (# [deprecated = "GetObjId(prefix, suffix) -> prefix.obj_id(); // LayoutPrefixEntry from layout_file.prefix_entries()"] fn GetObjId (prefix : * mut hap :: LayoutPrefixEntry , objid_suffix : u16) -> app :: Enums :: eObj = 0x5eb1816a4c7c3f0c);
    ghidra_func ! (# [deprecated = "GetObjIdByWeaponId(table, weapon) -> weapon_obj_id(scene, weapon); // (gameext/player/weapon.rs)"] fn GetObjIdByWeaponId (this : * mut cModel :: Behavior :: BAB :: WeaponInfoTable , item_id : Hw :: SaveData :: EWeapon) -> app :: Enums :: eObj = 0xd5fd9c63cb3aae5c);
    ghidra_func ! (# [deprecated = "GetPerformanceCounter() -> PerformanceCounter::now();"] fn GetPerformanceCounter () -> i64 = 0x69014d7e803b2e77);
    ghidra_func ! (# [deprecated = "GetPerformanceFrequency() -> PerformanceCounter::frequency();"] fn GetPerformanceFrequency () -> i64 = 0x9d7023d08bbd33d7);
    ghidra_func ! (fn GetPhaseIDByCameraVPosition () -> i32 = 0xd0f7edd5dbdfb730);
    ghidra_func ! (fn GetPhaseIndex (group : i32 , sub_phase : * mut crate :: c_str) -> u32 = 0x8914ed0d718e6a73);
    ghidra_func ! (# [deprecated = "GetPictureBookCollectionRate(&mut game_globals().g_PictureBookManager) -> game_globals().picture_book_collection_rate();"] fn GetPictureBookCollectionRate (player_data : * mut * mut Hw :: SaveData :: PlayerData) -> f32 = 0xb8082cb1d736bb79);
    ghidra_func ! (# [deprecated = "GetPlayedCharacter() -> played_character(); // (gameext/player/playerext.rs)"] fn GetPlayedCharacter () -> * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 = 0x68d8a6e80addf185);
    ghidra_func ! (fn GetPlayerLocation () -> * mut Hw :: cVec3 = 0x573e9ea7357636a2);
    ghidra_func ! (# [deprecated = "GetPodProgramSlotIndex(slots, item_id) -> slots.pod_program_slot(item_id); // (gameext/inventory/items.rs)"] fn GetPodProgramSlotIndex (slots : * mut cModel :: Behavior :: BAB :: Player :: ActiveSkillIdSlots , item_id : cModel :: Behavior :: BAB :: EItemId) -> Hw :: SaveData :: EPodProgram = 0xe11a7e0e7ce25fba);
    ghidra_func ! (# [deprecated = "GetQuestStatistics(&mut stats) -> game_globals().quest_statistics();"] fn GetQuestStatistics (stats : * mut app :: QuestManager :: QuestStats) -> () = 0x929a7c095f4e9b70);
    ghidra_func ! (fn GetRoomIdFromGrid (grid_nr : i32 , phaseGroup : i32) -> i32 = 0xdf227a14d2d91370);
    ghidra_func ! (# [deprecated = "GetRotRateForNode(&mut action, node) -> action.shooting_params_for_node(node).rot_rate; (one call reads all 14 node values)"] fn GetRotRateForNode (this : * mut hap :: ShootingEnemyCurveAction , nodeIndex : i32) -> f32 = 0xb1ac482e57e8628a);
    ghidra_func ! (# [deprecated = "GetScaledFrametime() -> scaled_frametime();"] fn GetScaledFrametime () -> f32 = 0x51a40813cf27ac81);
    ghidra_func ! (# [deprecated = "GetScreenBrightnessFromSave() -> screen_brightness_from_save(); (gameext/hw/graphics/display.rs)"] fn GetScreenBrightnessFromSave () -> f32 = 0x79987e7d5816022c);
    ghidra_func ! (# [deprecated = "GetScreenHeight() -> game_globals().screen_height();"] fn GetScreenHeight () -> i32 = 0xd5be8d0da6ddd4c1);
    ghidra_func ! (# [deprecated = "GetScreenWidth() -> screen_width(ui); // (gameext/camera/screen_size.rs)"] fn GetScreenWidth () -> i32 = 0x4c4e299e20711dd1);
    ghidra_func ! (# [deprecated = "GetSettingCameraDistanceCombat() -> camera_combat_distance_scale(); // (gameext/camera/ccameragameext.rs)"] fn GetSettingCameraDistanceCombat () -> f32 = 0x60d891b7d05cedda);
    ghidra_func ! (# [deprecated = "GetSettingCameraDistanceStrandart() -> camera_standard_distance_scale(); // (gameext/camera/ccameragameext.rs)"] fn GetSettingCameraDistanceStrandart () -> f32 = 0x3e7ad642d2e6addd);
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
    ghidra_func ! (fn GetSystemTimeWrapper (out_time : * mut u16) -> () = 0xe7a6cb77584c4559);
    ghidra_func ! (# [deprecated = "GetTextureIconScales(texture_hash, sprite_id, offset, size, scale) -> find_sprite(scene, texture_hash, sprite_id); (false is None, the three out-pairs are the SpriteRect)"] fn GetTextureIconScales (hash : u32 , iconID : u32 , uOffset : * mut f32 , size_ : * mut f32 , scale_ : * mut f32) -> BOOL = 0x16ad44b3e8f5cf48);
    ghidra_func ! (# [deprecated = "GetTutorialCollectionRate() -> game_globals().tutorial_collection_rate();"] fn GetTutorialCollectionRate () -> f32 = 0x7babdcd16d641619);
    ghidra_func ! (# [deprecated = "GetTutorialTitleCRC(tutorial_id) -> game_globals().tutorial_title_crc(tutorial_id);"] fn GetTutorialTitleCRC (tutorial_id : i32) -> hap :: crc = 0x9d0af49645791419);
    ghidra_func ! (# [deprecated = "GetTypeID_CommandsMixin() -> CommandsMixin::type_id(); // (gameext/hap/mixins.rs)"] fn GetTypeID_CommandsMixin () -> lib :: TypeId = 0xf9957a7ca1a80e32);
    ghidra_func ! (fn GetTypeID_LocationMixin () -> lib :: TypeId = 0x3b685b4b054c26d6);
    ghidra_func ! (# [deprecated = "GetTypeID_MultiConditionMixin() -> MultiConditionMixin::type_id(); // (gameext/hap/mixins.rs)"] fn GetTypeID_MultiConditionMixin () -> lib :: TypeId = 0xd8cad711e463cc02);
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
    ghidra_func ! (# [deprecated = "GetVerticalCamRotationSpeed() -> camera_vertical_turn_speed();"] fn GetVerticalCamRotationSpeed () -> f32 = 0x10e9f9090542ccc0);
    ghidra_func ! (# [deprecated = "GetWeaponLevelParams(&mut table, &mut out, i32::from(obj_id), level).get() -> table.level_params(obj_id, level); // (gameext/player/weapon.rs)"] fn GetWeaponLevelParams (this : * mut cModel :: Behavior :: BAB :: WeaponParamTable , outLevel : * mut cModel :: Behavior :: BAB :: WeaponParamLevel , objId : i32 , weaponLevel : i32) -> BOOL = 0x3c32b9bf91d46652);
    ghidra_func ! (# [deprecated = "GetWeaponStoryCollectionRate(&mut game_globals().P_PLAYER_INVENTORY) -> game_globals().weapon_story_collection_rate();"] fn GetWeaponStoryCollectionRate (player_data : * mut * mut Hw :: SaveData :: PlayerData) -> f32 = 0x43f25d3f2b6b5956);
    ghidra_func ! (# [deprecated = "GiveQuestReward(&mut reward, reward_id) -> GrantedReward::grant(scene, reward_id);"] fn GiveQuestReward (reward_buffer : * mut UI :: RewardData , rewardID : u32) -> BOOL = 0xd631295f7a4337f4);
    ghidra_func ! (# [deprecated = "GlobalPhase_Copy(&mut dst, &mut game_globals().currentGlobalePhase) -> GlobalPhase::current();"] fn GlobalPhase_Copy (a : * mut sys :: GlobalPhase , b : * mut sys :: GlobalPhase) -> * mut sys :: GlobalPhase = 0xfdd2186fe0516623);
    ghidra_func ! (# [deprecated = "GlobalPhase_Group(&mut phase) -> phase.group();"] fn GlobalPhase_Group (this : * mut sys :: GlobalPhase) -> i32 = 0x66906707701a570b);
    ghidra_func ! (# [deprecated = "GlobalPhase_IsInPhaseGroup(&mut phase, phase_group) != 0 -> phase.is_in_phase_group(phase_group);"] fn GlobalPhase_IsInPhaseGroup (globalPhase : * mut sys :: GlobalPhase , phase_group : i32) -> u32 = 0x5d962616d7ab09e2);
    ghidra_func ! (# [deprecated = "GlobalPhase_MatchesPhaseAndSubPhase(&mut gp, phase, subphase) -> gp.matches_phase_and_subphase(phase, subphase); // (gameext/progress/phase.rs)"] fn GlobalPhase_MatchesPhaseAndSubPhase (this : * mut sys :: GlobalPhase , phase_group : i32 , subphase_name : * mut crate :: c_str) -> BOOL = 0x183926d06330c332);
    ghidra_func ! (# [deprecated = "GraphicAdjustInfo_GetActive(&mut info, &mut room_id) -> GraphicAdjustInfo::active(); // (gameext/world/gad.rs)"] fn GraphicAdjustInfo_GetActive (this : * mut * mut sys :: GraphicAdjustInfo , outRoomId : * mut * mut u32) -> i32 = 0x69e5e287f07944f8);
    ghidra_func ! (# [deprecated = "GravityZoneReceiver_InZone(&mut rx).get() -> rx.in_zone(); // (gameext/physics/physics_manager_ext.rs)"] fn GravityZoneReceiver_InZone (this : * mut cModel :: Behavior :: GravityZoneReceiver) -> BOOL = 0xd923e68db5dc95a4);
    ghidra_func ! (# [deprecated = "GravityZoneReceiver_Register(&mut rx, entity, bone_index) -> rx.register(entity, bone_index); // (gameext/physics/physics_manager_ext.rs)"] fn GravityZoneReceiver_Register (this : * mut cModel :: Behavior :: GravityZoneReceiver , entity : * mut cModel :: Behavior :: Entity , boneIndex : u32) -> () = 0x25b93079828c0244);
    ghidra_func ! (# [deprecated = "GravityZoneReceiver_Unregiter(&mut rx) -> rx.unregister(); // (gameext/physics/physics_manager_ext.rs)"] fn GravityZoneReceiver_Unregiter (this : * mut cModel :: Behavior :: GravityZoneReceiver) -> () = 0xf52d2e5de7424069);
    ghidra_func ! (# [deprecated = "GravityZone_InitBox_Fixed_A(&mut zone, entity, bone_index, &mut pos, &mut half_extents, &mut gravity_dir) -> zone.init_box_fixed(scene, entity, bone_index, pos, half_extents, gravity_dir);"] fn GravityZone_InitBox_Fixed_A (this : * mut cModel :: Behavior :: GravityZone , entity : * mut cModel :: Behavior :: Entity , boneIndex : u32 , pos : * mut Math :: cVec4 , rot : * mut Math :: cVec4 , scale : * mut Math :: cVec4) -> () = 0x57db438e49d28d24);
    ghidra_func ! (# [deprecated = "GravityZone_InitCylinder_Pull(&mut zone, entity, upper_bone_index, &mut upper_pos, lower_bone_index, &mut lower_pos, radius) -> zone.init_cylinder_pull(scene, entity, upper_bone_index, upper_pos, lower_bone_index, lower_pos, radius);"] fn GravityZone_InitCylinder_Pull (this : * mut cModel :: Behavior :: GravityZone , entity : * mut cModel :: Behavior :: Entity , upperColor : u32 , upperBounds : * mut Math :: cVec4 , lowerColor : u32 , lowerBounds : * mut Math :: cVec4 , radius : f32) -> () = 0xd0c2fdc84e62f52e);
    ghidra_func ! (# [deprecated = "GravityZone_InitCylinder_Push(&mut zone, entity, upper_bone_index, &mut upper_pos, lower_bone_index, &mut lower_pos, radius) -> zone.init_cylinder_push(scene, entity, upper_bone_index, upper_pos, lower_bone_index, lower_pos, radius);"] fn GravityZone_InitCylinder_Push (this : * mut cModel :: Behavior :: GravityZone , entity : * mut cModel :: Behavior :: Entity , upperColor : u32 , upperBounds : * mut Math :: cVec4 , lowerColor : u32 , lowerBounds : * mut Math :: cVec4 , radius : f32) -> () = 0x639a7f6797f1206e);
    ghidra_func ! (# [deprecated = "GravityZone_InitSphere_Pull(&mut zone, entity, bone_index, &mut pos, radius) -> zone.init_sphere_pull(scene, entity, bone_index, pos, radius);"] fn GravityZone_InitSphere_Pull (this : * mut cModel :: Behavior :: GravityZone , entity : * mut cModel :: Behavior :: Entity , boneIndex : u32 , pos : * mut Math :: cVec4 , radius : f32) -> () = 0x65f48829ebaeb389);
    ghidra_func ! (fn Group_getGroupByID (group : * mut u32) -> * mut hap :: GroupImpl = 0xadfb2235b04a6bd7);
    ghidra_func ! (# [deprecated = "HackingCamParams_ctor(&mut params) -> params.reset(); // or HackingCamParams::new() (gameext/hacking/hacking_manager.rs)"] fn HackingCamParams_ctor (this : * mut cModel :: cModelWork :: Camera :: HackingCamParams) -> () = 0x560d115ef932cc7c);
    ghidra_func ! (# [deprecated = "HackingEnemy_ApplyPlayerHitstop(&mut enemy, hit) -> enemy.apply_player_hitstop(scene, hit);"] fn HackingEnemy_ApplyPlayerHitstop (self_ : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy , hit_wk : * mut cModel :: cDmgHitWk) -> () = 0x59e1d008abc15f9b);
    ghidra_func ! (# [deprecated = "HackingEnemy_FireBulletPattern(&mut enemy, &mut offset) -> enemy.fire_bullet_pattern(scene, offset);"] fn HackingEnemy_FireBulletPattern (self_ : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy , spawn_offset : * mut Hw :: cVec3) -> () = 0x451a508d460c145b);
    ghidra_func ! (# [deprecated = "HackingEnemy_GetTargetPos(&mut enemy, &mut out) -> out = enemy.target_pos(scene);"] fn HackingEnemy_GetTargetPos (this : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy , out_pos : * mut Hw :: cVec3) -> * mut Hw :: cVec3 = 0x2007a6f95d3c9ba9);
    ghidra_func ! (# [deprecated = "HackingEnemy_SetTargetHandle(&mut enemy, &mut handle, bone_id) -> enemy.set_target_handle(scene, handle, bone_id);"] fn HackingEnemy_SetTargetHandle (self_ : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy , target_handle : * mut cModel :: Entity :: EntityHandle , target_bone_id : i32) -> () = 0x7cac77f53dd80392);
    ghidra_func ! (# [deprecated = "HackingEnemy_UpdateAimDirection(&mut enemy) -> enemy.update_aim_direction(scene);"] fn HackingEnemy_UpdateAimDirection (self_ : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy) -> () = 0xa64e5f94c443f9dc);
    ghidra_func ! (# [deprecated = "HackingEnemy_disableDamage(enemy) -> HackingEnemyMut::from_handle(scene, handle)?.disable_damage();"] fn HackingEnemy_disableDamage (this : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy) -> () = 0xd0b6f39d8d28b7ea);
    ghidra_func ! (# [deprecated = "HackingEnemy_enableDamage(enemy) -> HackingEnemyMut::from_handle(scene, handle)?.enable_damage();"] fn HackingEnemy_enableDamage (this : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy) -> () = 0x901282b80d716938);
    ghidra_func ! (# [deprecated = "HackingEnemy_setDieRtn(enemy) -> HackingEnemyMut::from_handle(scene, handle)?.set_die_rtn();"] fn HackingEnemy_setDieRtn (this : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy) -> () = 0xdad9d19b2201fd8c);
    ghidra_func ! (# [deprecated = "HackingEnemy_updateDeath(&mut enemy) -> enemy.update_death(scene);"] fn HackingEnemy_updateDeath (this : * mut cModel :: Behavior :: BAB :: Hacking :: HackingEnemy) -> () = 0x7ba4ed42a9dc3165);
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
    ghidra_func ! (# [deprecated = "HasWeaponTrait(&mut table, weapon_id, trait_id, require_max).get() -> table.has_weapon_trait(scene, weapon_id, trait_id, require_max != 0);"] fn HasWeaponTrait (this : * mut cModel :: Behavior :: BAB :: WeaponParamTable , weaponId : i32 , traitId : i32 , requireMaxLevel : i32) -> BOOL = 0x2c4941c9f41811a);
    ghidra_func ! (# [deprecated = "HashedString_insert(m_map, hash, text_ptr, text.len()) -> HashedStr::new(text); // hash is the text's CRC32; None for a text with a NUL byte or while the pool hands out no string; .into_handle() gives the HashedString a struct field holds (gameext/runtime/hashed_str.rs)"] fn HashedString_insert (sceneEntitySystem : * mut cModel :: Entity :: cSceneEntitySystem , crc : u32 , state_name : * mut crate :: c_str , string_length : u64) -> * mut hap :: HashedStringInner = 0xccd9539553bb6f42);
    ghidra_func ! (# [deprecated = "Hw_cConstantBufferImpl_BeginWrite(&mut slot, &mut ptr, capacity) + row writes + Hw_cConstantBufferImpl_CommitWrite(&mut slot, 0) -> slot.write_rows(|rows| ..); (gameext/hw/graphics/constant_buffer.rs; slot.can_write() / write_slice() / committed_slice() for inspection)"] fn Hw_cConstantBufferImpl_BeginWrite (handle : * mut * mut cModel :: cModelWork :: cConstantBufferImpl , out_write_ptr : * mut * mut () , size : u64) -> BOOL = 0xf64175d73e8cee1c);
    ghidra_func ! (# [deprecated = "Hw_cConstantBufferImpl_BeginWrite(&mut slot, &mut ptr, capacity) + row writes + Hw_cConstantBufferImpl_CommitWrite(&mut slot, 0) -> slot.write_rows(|rows| ..); (gameext/hw/graphics/constant_buffer.rs; slot.can_write() / write_slice() / committed_slice() for inspection)"] fn Hw_cConstantBufferImpl_CommitWrite (handle : * mut * mut cModel :: cModelWork :: cConstantBufferImpl , force : i32) -> () = 0x6a392d4d3182f7e7);
    ghidra_func ! (fn Hw_cConstantBufferImpl_GetCapacity (handle : * mut * mut cModel :: cModelWork :: cConstantBufferImpl) -> i64 = 0x6bb5f717fc1b4b2c);
    ghidra_func ! (# [deprecated = "Hw_cCriticalSection_Init(&mut mutex) -> mutex.init(); (ResourceMutex)"] fn Hw_cCriticalSection_Init (section : * mut sys :: ResourceMutex) -> BOOL = 0x5442eb99d2478c9e);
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
    ghidra_func ! (# [deprecated = "Hw_cVec3_NormalizeAngles(&mut out, &mut angles) -> out = angles.normalize_angles(); // (gameext/math/mathext.rs)"] fn Hw_cVec3_NormalizeAngles (out_angles : * mut Hw :: cVec3 , in_angles : * mut Hw :: cVec3) -> () = 0x90c532066679a3c);
    ghidra_func ! (# [deprecated = "Hw_cVec3_RotateZ(&mut out, &mut v, angle_z) -> out = v.rotate_z(angle_z); // (gameext/math/mathext.rs)"] fn Hw_cVec3_RotateZ (out : * mut Hw :: cVec3 , in_vec : * mut Hw :: cVec3 , angle_z : f32) -> () = 0x19500a34108effdd);
    ghidra_func ! (# [deprecated = "Hw_cVec4_RotateByViewangles(&mut out, &mut vec, &mut viewangles) -> out = vec.rotated_by_viewangles(&mut viewangles);"] fn Hw_cVec4_RotateByViewangles (out : * mut Math :: cVec4 , vec : * mut Math :: cVec4 , viewangles : * mut Math :: cVec4) -> () = 0x6f06e5cc635d2920);
    ghidra_func ! (# [deprecated = "Hw_cVec4_TransformCoord(&mut out, &mut point, &mut matrix) -> out = point.transform_coord(&matrix);"] fn Hw_cVec4_TransformCoord (out : * mut Math :: cVec4 , point : * mut Math :: cVec4 , matrix : * mut Math :: Matrix4x4f) -> () = 0x1ceada7ee615edf6);
    ghidra_func ! (fn Hw_cVertexLayoutImpl_CacheStridesAndElements (this : * mut Hw :: cVertexLayoutImpl , pElementDescs : * mut u16 , uElementCount : u32) -> BOOL = 0xaaff53394fe7ccf6);
    ghidra_func ! (# [deprecated = "renamed to AudioSpectrum_CopyBuffer"] fn InitAudioBuffer (dst : * mut ()) -> () = 0xe204198efb0fb8af);
    ghidra_func ! (fn InsertSceneState (this : * mut crate :: generics :: DynamicArray < hap :: SceneState >, new : * mut hap :: SceneState) -> bool = 0xabfd5af439a00b96);
    ghidra_func ! (# [deprecated = "IsAccessoryEquipped(null_mut(), item_id) -> is_accessory_equipped(item_id); // (gameext/inventory/items.rs)"] fn IsAccessoryEquipped (unused : * mut () , item_id : cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0xafcd1326de3f5c41);
    ghidra_func ! (# [deprecated = "IsAspectNarrowerThan5To4() -> is_aspect_narrower_than_5_to_4(); (gameext/hw/graphics/display.rs)"] fn IsAspectNarrowerThan5To4 () -> BOOL = 0x290a2c9bdefa99a0);
    ghidra_func ! (# [deprecated = "IsBgmBeatPhaseCrossedHalf() -> bgm_beat_crossed_half(); // (gameext/audio/sound.rs)"] fn IsBgmBeatPhaseCrossedHalf () -> BOOL = 0x2fa00da39264525b);
    ghidra_func ! (# [deprecated = "IsBgmBeatPhaseCrossedQuarter() -> bgm_beat_crossed_quarter(); // (gameext/audio/sound.rs)"] fn IsBgmBeatPhaseCrossedQuarter () -> BOOL = 0x4367c516fbcf9bdb);
    ghidra_func ! (# [deprecated = "IsDlcInstalled() -> is_dlc_installed();"] fn IsDlcInstalled () -> BOOL = 0xdc35edda27544586);
    ghidra_func ! (# [deprecated = "IsFastTravelLocationUnlocked(null_mut(), name).get() -> is_fast_travel_unlocked(codename); // (gameext/hap/fast_travel.rs)"] fn IsFastTravelLocationUnlocked (this : * mut UI :: PauseMapManager , fastTravelString : * mut crate :: c_str) -> BOOL = 0x3cd596ace1cf29fd);
    ghidra_func ! (# [deprecated = "IsMapGridReady(grid_id) -> grid_is_ready(scene, grid_id);"] fn IsMapGridReady (grid_nr : i32) -> BOOL = 0x7fd1607c0dd3b52c);
    ghidra_func ! (# [deprecated = "IsPlayerOriginAttack(&mut enemy, &mut hit) -> enemy.is_player_origin_attack(&hit);"] fn IsPlayerOriginAttack (this : * mut cModel :: Behavior :: EmBase :: EmBase , hit_info : * mut cModel :: cDmgHitWk) -> BOOL = 0x81b1fe394dacce86);
    ghidra_func ! (fn IsPodProgramObtained (savedata : * mut * mut Hw :: SaveData :: PlayerData , item_id : cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0x37ce99e965aa11e1);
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
    ghidra_func ! (fn ItemManager_GetItemInfo (this : * mut Hw :: ItemManager , arr : * mut crate :: generics :: Array < cModel :: Behavior :: BAB :: ItemInfo >, item_id : cModel :: Behavior :: BAB :: EItemId) -> * mut cModel :: Behavior :: BAB :: ItemInfo = 0xfe22e28266947d99);
    ghidra_func ! (# [deprecated = "ItemManager_GetItemSellPrice(&mut item_mgr, item, -1) -> item_mgr.sell_price(item); // (gameext/inventory/items.rs)"] fn ItemManager_GetItemSellPrice (this : * mut Hw :: ItemManager , item_id : cModel :: Behavior :: BAB :: EItemId , state_index : i32) -> i32 = 0x1d7d4a2dff0d9358);
    ghidra_func ! (# [deprecated = "ItemManager_IsItemUsable(&mut manager, item, &mut info) -> manager.usable_item_info(item); (false is None)"] fn ItemManager_IsItemUsable (this : * mut Hw :: ItemManager , item_id : cModel :: Behavior :: BAB :: EItemId , info : * mut cModel :: Behavior :: BAB :: Player :: ItemUseInfo) -> BOOL = 0xcd6a5a32f58f80e4);
    ghidra_func ! (# [deprecated = "ItemManager_UseItem(&mut manager, item, healing_multiplier) -> manager.use_item_with_healing_multiplier(item, healing_multiplier);"] fn ItemManager_UseItem (this : * mut Hw :: ItemManager , item_id : cModel :: Behavior :: BAB :: EItemId , healing_multiplier : f32) -> BOOL = 0x1ebeaf763141751e);
    ghidra_func ! (# [deprecated = "ItemManager_UseItemByName(mgr, name) -> mgr.use_item_by_name(name); // (gameext/inventory/items.rs)"] fn ItemManager_UseItemByName (this : * mut Hw :: PlayerItemManager , name : * mut crate :: c_str) -> BOOL = 0x77fc03fb3fb5be49);
    ghidra_func ! (# [deprecated = "ItemManager_getReword(reward_id) -> ItemManager::grant_reward(reward_id); // (gameext/inventory/items.rs)"] fn ItemManager_getReword (rewardID : u32) -> () = 0x331c5ec647d27a8b);
    ghidra_func ! (# [deprecated = "JobManager_Run(&mut jm, thread_count) -> jm.run_job(thread_count);"] fn JobManager_Run (jm : * mut Hw :: JobManager , worker_count : u32) -> () = 0x83e17cf15e305d16);
    ghidra_func ! (# [deprecated = "JobManager_SetJob(&mut jm, func, context, worker) -> jm.schedule_job(func, context, worker);"] fn JobManager_SetJob (jm : * mut Hw :: JobManager , fn_ : func_ptr :: JobFn , context : * mut () , worker : i32) -> () = 0x3c6a9496b40838c6);
    ghidra_func ! (# [deprecated = "KeyboardBindings_GetKeyCodeForAction(null_mut(), action) -> bound_key(action);"] fn KeyboardBindings_GetKeyCodeForAction (unused : * mut () , action : Hw :: SaveData :: EKeyboardAction) -> Hw :: KeyCode = 0x132f377944e3bbe3);
    ghidra_func ! (# [deprecated = "LadderManagerImplement_vHasNearbyLadder(mgr, &mut pos).get() -> LaddersRef::of(scene)?.has_nearby_ladder(pos); // (gameext/world/ladders.rs)"] fn LadderManagerImplement_vHasNearbyLadder (this : * mut cModel :: LadderManagerImplement , pos : * mut Hw :: cVec3) -> BOOL = 0xe9f11e284bfcb107);
    ghidra_func ! (# [deprecated = "LayoutData_BindSceneState(&mut ld, &mut handle, &mut scene_state) -> ld.bind_scene_state(handle, &mut scene_state);"] fn LayoutData_BindSceneState (this : * mut hap :: LayoutData , handle : * mut cModel :: Entity :: EntityHandle , state : * mut hap :: SceneState) -> () = 0x88a8ee8c87dd8e2);
    ghidra_func ! (# [deprecated = "LayoutData_GetByGridNr(grid_nr) -> LayoutSlotRef::by_grid(scene, grid_nr);"] fn LayoutData_GetByGridNr (grid_nr : i32) -> * mut hap :: LayoutData = 0xd9688ae22ea4fba8);
    ghidra_func ! (# [deprecated = "LayoutData_SpawnLayouts(&mut ld) -> ld.spawn_layouts();"] fn LayoutData_SpawnLayouts (ld : * mut hap :: LayoutData) -> () = 0x9fafb178b3390fb);
    ghidra_func ! (fn LayoutData_ctor (this : * mut hap :: LayoutData) -> * mut hap :: LayoutData = 0xcc8c5556ef06c047);
    ghidra_func ! (# [deprecated = "LerpAngle(from, to, rate, max_step) -> from.lerp_angle(to, rate, max_step);"] fn LerpAngle (rad_1 : f32 , rad_2 : f32 , scale_3 : f32 , mindiff : f32) -> f32 = 0x1eba14e072042b0e);
    ghidra_func ! (# [deprecated = "LightAndCameraRelManager_end_commu(mgr, kind) -> mgr.end_commu(kind); // (gameext/camera/camera_instance.rs)"] fn LightAndCameraRelManager_end_commu (this : * mut Hw :: LightAndCameraRelManager , param_2 : i32) -> () = 0xc0944e2ce9887737);
    ghidra_func ! (# [deprecated = "LightAndCameraRelManager_start_commu(mgr, kind) -> mgr.start_commu(kind); // (gameext/camera/camera_instance.rs)"] fn LightAndCameraRelManager_start_commu (param_1 : * mut Hw :: LightAndCameraRelManager , param_2 : i32) -> bool = 0xe9dc9711f618588c);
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
    ghidra_func ! (# [deprecated = "LoopElevatorManager_WarpBuddy(this, ..) -> this.warp_buddy(..);"] fn LoopElevatorManager_WarpBuddy (this : * mut Hw :: LoopElevatorManager , mode : i32) -> () = 0x75c5878f1496903f);
    ghidra_func ! (fn MailManager_GetMailSlotEntry (this : * mut app :: QuestManager :: MailManager , slot_index : u32 , character_index : u32) -> * mut app :: QuestManager :: MailSlotEntry = 0xc28dc137a364b297);
    ghidra_func ! (# [deprecated = "MailManager_GetVisibleMailCount(&mut g_MailManager, bank) -> MailSystemRef::get(scene)?.visible_count(bank);"] fn MailManager_GetVisibleMailCount (this : * mut app :: QuestManager :: MailManager , character_index : u32) -> i32 = 0x48e6f9e19a5c0047);
    ghidra_func ! (# [deprecated = "MailManager_IsReadMail(&mut g_MailManager, mail_no) -> MailSystemRef::get(scene)?.is_read(mail_no);"] fn MailManager_IsReadMail (this : * mut app :: QuestManager :: MailManager , mailNo : i32) -> BOOL = 0x3ffc03211347e227);
    ghidra_func ! (# [deprecated = "MailManager_OnMailRead(&mut g_MailManager, mail_no) -> MailSystemMut::get(scene)?.read(mail_no);"] fn MailManager_OnMailRead (this : * mut app :: QuestManager :: MailManager , mail_no : i32) -> () = 0x26c9a2af48a31789);
    ghidra_func ! (# [deprecated = "MailManager_SendMail(&mut g_MailManager, mail_no) -> MailSystemMut::get(scene)?.send(mail_no);"] fn MailManager_SendMail (this : * mut app :: QuestManager :: MailManager , mailNo : i32) -> () = 0xa486b200e8c77558);
    ghidra_func ! (# [deprecated = "MapChunkLoaderIsInactive() -> map_loader_idle(scene);"] fn MapChunkLoaderIsInactive () -> BOOL = 0xaf9787db77009840);
    ghidra_func ! (# [deprecated = "MapGridInfoWrapper_GridIsReady(&mut game_globals().HIGHMAP_CONTROLLER.base.map_grid_info_wrapper, grid_id) -> game_globals().HIGHMAP_CONTROLLER.grid_ready(grid_id);"] fn MapGridInfoWrapper_GridIsReady (mgiw : * mut hap :: MapGridInfoWrapper , grid_id : i32) -> BOOL = 0xdbff2aa448c37acb);
    ghidra_func ! (# [deprecated = "MapLoadingGridStatus() -> map_loading_grid_status(); // (gameext/world/high_map_controller.rs)"] fn MapLoadingGridStatus () -> BOOL = 0xa32cff973969df7c);
    ghidra_func ! (# [deprecated = "MappedControllerInputs_GetBoundButton(inputs, index) -> input.bound_button(index);"] fn MappedControllerInputs_GetBoundButton (inputs : * mut cModel :: CharaterController :: MappedControllerInputs , index : cModel :: CharaterController :: InputIndex) -> cModel :: CharaterController :: GamePadButton = 0x903c03d8b375eff5);
    ghidra_func ! (# [deprecated = "MappedControllerInputs_GetBoundButtons(inputs, index) -> input.bound_buttons(index);"] fn MappedControllerInputs_GetBoundButtons (inputs : * mut cModel :: CharaterController :: MappedControllerInputs , index : cModel :: CharaterController :: InputIndex) -> cModel :: CharaterController :: GamePadButton = 0x47a455409458b9b5);
    ghidra_func ! (# [deprecated = "Matrix4x4f_BuildPerspectiveProjection(&mut out, fov_y, aspect, near_z, far_z) -> out = Matrix4x4f::perspective_projection(fov_y, aspect, near_z, far_z);"] fn Matrix4x4f_BuildPerspectiveProjection (out : * mut Math :: Matrix4x4f , fovY : f32 , aspect : f32 , nearZ : f32 , farZ : f32) -> () = 0xfad2907a9ce2a460);
    ghidra_func ! (fn Matrix4x4f_BuildRotationX (this : * mut Math :: Matrix4x4f , rad : f32) -> () = 0xe4e3ab810121e6b2);
    ghidra_func ! (# [deprecated = "Matrix4x4f_BuildRotationY(&mut mat, angle) -> Matrix4x4f::from_angle(angle);"] fn Matrix4x4f_BuildRotationY (out : * mut Math :: Matrix4x4f , angle : f32) -> () = 0xbbd80077c8168052);
    ghidra_func ! (# [deprecated = "Matrix4x4f_CalculateZAxisRollMatrix(&mut mat, roll_radians) -> mat = Matrix4x4f::rotation_z(roll_radians); // (gameext/math/mathext.rs)"] fn Matrix4x4f_CalculateZAxisRollMatrix (out : * mut Math :: Matrix4x4f , roll_radians : f32) -> () = 0x20f8f24934997f72);
    ghidra_func ! (# [deprecated = "Matrix4x4f_ExtractEulerAngles(&mut out, &mut mat) -> out = mat.extract_euler_angles(); // (gameext/math/mathext.rs)"] fn Matrix4x4f_ExtractEulerAngles (out_euler : * mut Hw :: cVec3 , mat : * mut Math :: Matrix4x4f) -> () = 0x51ef3ddf62e638ec);
    ghidra_func ! (# [deprecated = "Matrix4x4f_FromAxisAngle(&mut mat, &mut axis, angle) -> mat = Matrix4x4f::from_axis_angle(axis, angle); // (gameext/math/mathext.rs)"] fn Matrix4x4f_FromAxisAngle (out_mat : * mut Math :: Matrix4x4f , axis : * mut Math :: cVec4 , angle : f32) -> () = 0xe937de7ae5b1ac09);
    ghidra_func ! (fn Matrix4x4f_FromCameraPTU (out_mat : * mut Math :: Matrix4x4f , vPos : * mut Hw :: cVec3 , vTarget : * mut Hw :: cVec3 , vUp : * mut Hw :: cVec3) -> () = 0x8e7771a31d2839c4);
    ghidra_func ! (# [deprecated = "Matrix4x4f_Inverse(&mut out, &mut src) -> out = Matrix4x4f::inverse_projection(&mut src);"] fn Matrix4x4f_Inverse (out : * mut Math :: Matrix4x4f , src : * mut Math :: Matrix4x4f) -> () = 0x990c67949dab0d6);
    ghidra_func ! (# [deprecated = "Matrix4x4f_LookAtRH(&mut out, &mut eye, &mut target, &mut up) -> out = Matrix4x4f::look_at_rh(&mut eye, &mut target, &mut up);"] fn Matrix4x4f_LookAtRH (out_matrix : * mut Math :: Matrix4x4f , eye : * mut Math :: cVec4 , target : * mut Math :: cVec4 , up : * mut Hw :: cVec3) -> () = 0x568f8668246fa8ad);
    ghidra_func ! (# [deprecated = "Matrix4x4f_RotationTowards(&mut out, &mut from, &mut to, &mut fallback_from, rate, max_angle) -> out = Matrix4x4f::rotation_towards(&from, &to, &fallback_from, rate, max_angle);"] fn Matrix4x4f_RotationTowards (out : * mut Math :: Matrix4x4f , from : * mut Math :: cVec4 , to : * mut Math :: cVec4 , fallbackAxis : * mut Math :: cVec4 , rate : f32 , maxAngle : f32) -> () = 0x5cbf27a6f97c1754);
    ghidra_func ! (# [deprecated = "Matrix4x4f_TransformFirstRowByMatrix(&mut out, &mut src, &mut rot) -> out = src.with_first_row_transformed(&rot); (in-place: mat.rotate_inplace(&rot))"] fn Matrix4x4f_TransformFirstRowByMatrix (out : * mut Math :: Matrix4x4f , src : * mut Math :: Matrix4x4f , rot : * mut Math :: Matrix4x4f) -> () = 0x3a8b74c73cfccaa6);
    ghidra_func ! (# [deprecated = "Matrix4x4f_Transpose(&mut out, &mut src) -> out = src.transposed(); (in place: mat.transpose_inplace())"] fn Matrix4x4f_Transpose (out_mat : * mut Math :: Matrix4x4f , in_mat : * mut Math :: Matrix4x4f) -> () = 0x5c63fd90c1a59dbd);
    ghidra_func ! (# [deprecated = "MatrixGet_GetByNode(node) -> matrix_puid.set(puid, n_parts); // (gameext/puid/mod.rs)"] fn MatrixGet_GetByNode (node : * mut hap :: hapArea :: HapActionNode) -> * mut app :: MatrixGet = 0x81c79a942318dc2a);
    ghidra_func ! (# [deprecated = "Matrix_related_scale(&mut out, &mut scale, &mut mat) -> out = mat.pre_scaled(scale); // (gameext/math/mathext.rs)"] fn Matrix_related_scale (out_mat : * mut Math :: Matrix4x4f , scale : * mut Hw :: cVec3 , in_mat : * mut Math :: Matrix4x4f) -> () = 0xeabd44b3f8879264);
    ghidra_func ! (# [deprecated = "renamed to hap_FindClosestPathAreaPoint"] fn MaybeCheckTriggerTouched (out_pos : * mut Hw :: cVec3 , pos : * mut Math :: cVec4 , check_tag : BOOL , check_area : BOOL) -> bool = 0x9a9825bee1a69bcb);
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
    ghidra_func ! (# [deprecated = "ModelInfoExt_SetActiveBoneIndex(&mut info, bone_number).get() -> info.set_active_bone_index(bone_number); // (gameext/object/behaviorext.rs)"] fn ModelInfoExt_SetActiveBoneIndex (this : * mut cModel :: Behavior :: ModelInfoExt , bone_number : i32) -> BOOL = 0x4e841e95b09ddf49);
    ghidra_func ! (# [deprecated = "ModelInfoExt_SetAlpha(&mut model.modelInfoExt.base, alpha).get() -> model.set_alpha(alpha); // (gameext/object/cmodelext.rs)"] fn ModelInfoExt_SetAlpha (model_info : * mut cModel :: Behavior :: ModelInfoRef , alpha : f32) -> BOOL = 0x1541adb98529048);
    ghidra_func ! (# [deprecated = "ModelInfoExt_SetTintColor(&mut ext, r, g, b, a) -> ext.set_tint_color(r, g, b, a); // (gameext/object/behaviorext.rs)"] fn ModelInfoExt_SetTintColor (this : * mut cModel :: Behavior :: ModelInfoExt , r : f32 , g : f32 , b : f32 , a : f32) -> BOOL = 0x56b01ebbe7181bcf);
    ghidra_func ! (# [deprecated = "ModelInfoExt_SetWorldTransformUniformScale(&mut ext, &mut pos, scale) -> ext.set_world_transform_uniform_scale(pos, scale); // (gameext/object/behaviorext.rs)"] fn ModelInfoExt_SetWorldTransformUniformScale (this : * mut cModel :: Behavior :: ModelInfoExt , pos : * mut Math :: cVec4 , scale : f32) -> BOOL = 0x9a685f85bbca6f2c);
    ghidra_func ! (# [deprecated = "ModelInfo_MarkDirty(&mut ext.p_model_info) -> ext.mark_dirty(); // (gameext/object/behaviorext.rs)"] fn ModelInfo_MarkDirty (model_info : * mut * mut cModel :: Behavior :: ModelInfo) -> BOOL = 0x6813e061fc3403);
    ghidra_func ! (# [deprecated = "MovieQueue_GetStatusById(handle_id) -> MovieQueueRef::of(scene).status(handle);"] fn MovieQueue_GetStatusById (handle_id : i32) -> Hw :: MovieStatusState = 0x8d4b06c0ec0806ef);
    ghidra_func ! (# [deprecated = "MovieQueue_HasActiveFrame() -> MovieQueueRef::of(scene).has_active_frame();"] fn MovieQueue_HasActiveFrame () -> BOOL = 0xe43bc165a8a183df);
    ghidra_func ! (# [deprecated = "MovieQueue_IsEmpty() -> MovieQueueRef::of(scene).is_empty();"] fn MovieQueue_IsEmpty () -> bool = 0x4d7579e453def816);
    ghidra_func ! (# [deprecated = "MovieQueue_PlayById(handle_id) -> MovieQueueMut::of(scene).play(handle);"] fn MovieQueue_PlayById (handle_id : i32) -> () = 0x2025ab6375a8ad0a);
    ghidra_func ! (# [deprecated = "MovieQueue_SetVolume(volume) -> MovieQueueMut::of(scene).set_volume(volume);"] fn MovieQueue_SetVolume (volume : f32) -> () = 0x492e33696ea1988f);
    ghidra_func ! (# [deprecated = "MovieQueue_Start(path, params, heap) -> MovieQueueMut::of(scene).start(path, params);"] fn MovieQueue_Start (path : * mut crate :: c_str , params : * mut Hw :: MoviePlayParams , heap : * mut Hw :: cHeapInfo) -> i32 = 0x299d2363e1f12ae5);
    ghidra_func ! (# [deprecated = "MovieQueue_StopById(handle_id) -> MovieQueueMut::of(scene).stop(handle);"] fn MovieQueue_StopById (handle_id : i32) -> () = 0x11936824d21ab830);
    ghidra_func ! (# [deprecated = "NPCManagerImplement_vGetMainNpcState(mgr) -> NpcManagerRef::of(scene)?.main_npc_state(); // (gameext/object/NPC.rs)"] fn NPCManagerImplement_vGetMainNpcState (this : * mut cModel :: NPC :: NPCManagerImplement) -> i32 = 0x41ddaa5a3fb04874);
    ghidra_func ! (# [deprecated = "NPCManagerImplement_vGetPartnerNpcState(mgr) -> NpcManagerRef::of(scene)?.partner_npc_state(); // (gameext/object/NPC.rs)"] fn NPCManagerImplement_vGetPartnerNpcState (this : * mut cModel :: NPC :: NPCManagerImplement) -> i32 = 0xbe53074a81f1f164);
    ghidra_func ! (# [deprecated = "NPC_IsHackingEnabled(&mut npc).get() -> npc.is_hacking_enabled(); // (gameext/object/NPC.rs)"] fn NPC_IsHackingEnabled (this : * mut cModel :: Behavior :: BAB :: NPC) -> BOOL = 0xdd23a73f888bf93);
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
    ghidra_func ! (# [deprecated = "NormalizeAngle(angle) -> angle.normalize_angle();"] fn NormalizeAngle (angle : f32) -> f32 = 0x26b8bb3795294db);
    ghidra_func ! (# [deprecated = "OpenShop(name) -> open_shop_by_name(name); // (gameext/ui/shop.rs)"] fn OpenShop (shop_name : * mut crate :: c_str) -> () = 0xd9c3a01c14d15dc5);
    ghidra_func ! (# [deprecated = "ParticleSocket_CreateController(&mut socket).get() -> socket.create_controller(); // (gameext/effects/particlesocketext.rs)"] fn ParticleSocket_CreateController (this : * mut Effect :: ParticleSocket) -> BOOL = 0x18731cf94da946f9);
    ghidra_func ! (# [deprecated = "ParticleSocket_DestroyAllEffects(&mut socket) -> socket.destroy_all_effects(); // (gameext/effects/particlesocketext.rs)"] fn ParticleSocket_DestroyAllEffects (this : * mut Effect :: ParticleSocket) -> () = 0xa122977dfca49892);
    ghidra_func ! (# [deprecated = "ParticleSocket_DestroyEffects(&mut socket) -> socket.destroy_effects(); // (gameext/effects/particlesocketext.rs)"] fn ParticleSocket_DestroyEffects (this : * mut Effect :: ParticleSocket) -> () = 0x4442ad4b0be8bda2);
    ghidra_func ! (# [deprecated = "ParticleSocket_DestroyEffectsByTag(&mut socket, tag) -> socket.destroy_effects_by_tag(tag); // (gameext/effects/particlesocketext.rs)"] fn ParticleSocket_DestroyEffectsByTag (self_ : * mut Effect :: ParticleSocket , tag : i32) -> () = 0xb7c8a241fa39aca7);
    ghidra_func ! (# [deprecated = "renamed to ParticleSocket_ReleaseController"] fn ParticleSocket_DestroyMaybe (unused : * mut Effect :: ParticleSocket , controller : * mut Effect :: ControllerNormalImpl) -> BOOL = 0xed36b2cc1d706b30);
    ghidra_func ! (# [deprecated = "ParticleSocket_FadeOut(&mut socket, length, delay, flag) -> socket.fade_out_with(length, delay, flag); // socket.fade_out() for (0.0, 0.0, 0)"] fn ParticleSocket_FadeOut (this : * mut Effect :: ParticleSocket , fade_length : f32 , fade_delay : f32 , force_all : i32) -> () = 0x6f0aabd78aa284bb);
    ghidra_func ! (# [deprecated = "ParticleSocket_FadeOutEffects(&mut socket, duration, delay) -> socket.fade_out_effects(duration, delay);"] fn ParticleSocket_FadeOutEffects (this : * mut Effect :: ParticleSocket , fade_length : f32 , fade_delay : f32) -> () = 0x2dec2d9c71badce6);
    ghidra_func ! (# [deprecated = "ParticleSocket_FadeOutTagged(&mut socket, tag, len, delay) -> socket.fade_out_tagged(tag, len, delay); // (gameext/effects/particlesocketext.rs)"] fn ParticleSocket_FadeOutTagged (this : * mut Effect :: ParticleSocket , tag : i32 , fade_length : f32 , fade_delay : f32) -> () = 0xae50495c13a708fc);
    ghidra_func ! (# [deprecated = "ParticleSocket_GetEffectCount(&mut socket) -> socket.effect_count(); // (gameext/effects/particlesocketext.rs)"] fn ParticleSocket_GetEffectCount (this : * mut Effect :: ParticleSocket) -> i32 = 0xb1216c03e9f8d270);
    ghidra_func ! (# [deprecated = "ParticleSocket_HasTaggedEffect(&mut socket, tag).get() -> socket.has_tagged_effect(tag); // (gameext/effects/particlesocketext.rs)"] fn ParticleSocket_HasTaggedEffect (this : * mut Effect :: ParticleSocket , tag : i32) -> BOOL = 0x557f27c4fec1da5f);
    ghidra_func ! (# [deprecated = "ParticleSocket_IsActive(&mut socket) -> socket.is_active()"] fn ParticleSocket_IsActive (this : * mut Effect :: ParticleSocket) -> BOOL = 0xb7748460e5060dff);
    ghidra_func ! (# [deprecated = "ParticleSocket_ResetController(&mut socket) -> socket.reset_controller(); // (gameext/effects/particlesocketext.rs)"] fn ParticleSocket_ResetController (this : * mut Effect :: ParticleSocket) -> () = 0xc98eb1c379c215f1);
    ghidra_func ! (# [deprecated = "ParticleSocket_SetColor(&mut socket, r, g, b, a) -> socket.set_color(cVec4::new(r, g, b, a));"] fn ParticleSocket_SetColor (socket : * mut Effect :: ParticleSocket , r : f32 , g : f32 , b : f32 , a : f32) -> () = 0x339afffaa5a9c10a);
    ghidra_func ! (# [deprecated = "renamed to ParticleSocket_FadeOut"] fn ParticleSocket_detach_or_stop_maybe (this : * mut Effect :: ParticleSocket , fade_length : f32 , fade_delay : f32 , force_all : i32) -> () = 0x6f0aabd78aa284bb);
    ghidra_func ! (# [deprecated = "ParticleSocket_dtor(&mut socket) -> socket.destroy(); // (gameext/effects/particlesocketext.rs)"] fn ParticleSocket_dtor (this : * mut Effect :: ParticleSocket) -> () = 0xfce17083a11ae3c9);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_AssignTarget(&mut pti, entity, slot) -> handle.assign_particle_target(&mut pti, slot);"] fn ParticleTargetInfo_AssignTarget (this : * mut cModel :: Behavior :: ParticleTargetInfo , entity : * mut cModel :: Behavior :: Entity , parent_no : u8) -> () = 0xab5f8a7d9043e5b5);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_AssignTargetObj(&mut info, &mut obj, slot) -> info.assign_target_obj(obj, slot); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_AssignTargetObj (this : * mut cModel :: Behavior :: ParticleTargetInfo , obj : * mut cModel :: Behavior :: cObj , parent_no : u8) -> () = 0x848e814d036f97ca);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_ClearTargets(&mut pti) -> pti.clear_targets(); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_ClearTargets (this : * mut cModel :: Behavior :: ParticleTargetInfo) -> () = 0xcdfa421ca836ad6a);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_Emit(&mut target, particle, &mut pti) -> handle.emit_particle_targeted(&mut target, particle); (with ParticleTargetInfo_ctor)"] fn ParticleTargetInfo_Emit (container : * mut Effect :: EffectContainerId , effect_no : i32 , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> () = 0xd538cb7f36a09d37);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_EmitToTargets(container, effect_no, emit_matrix, pti) -> pti.emit_to_targets(container, effect_no, emit_matrix);"] fn ParticleTargetInfo_EmitToTargets (container : * mut Effect :: EffectContainerId , effect_no : i32 , emit_matrix : * mut Math :: Matrix4x4f , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> i32 = 0xf91291c81a485adc);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_EmitWithMatrix(&mut container, effect_id, &mut matrix, &mut pti) -> pti.emit_with_matrix(container, effect_id, &matrix); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_EmitWithMatrix (container : * mut Effect :: EffectContainerId , effect_no : i32 , emit_matrix : * mut Math :: Matrix4x4f , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> () = 0x9e9aabf650e7a071);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_SetDisplacement(&mut pti, &mut pos) -> pti.set_target_pos(&mut pos); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_SetDisplacement (this : * mut cModel :: Behavior :: ParticleTargetInfo , displacement : * mut Hw :: cVec3) -> () = 0x546d90244ee7834a);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_SetEmitFlags(&mut pti, &mut flags) -> pti.set_emit_flags(flags); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_SetEmitFlags (this : * mut cModel :: Behavior :: ParticleTargetInfo , flags : * mut Effect :: EspEmitFlags) -> () = 0x93db5fdc8f3f6bfa);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_SetEspManagerType(&mut pti, manager_type) -> pti.set_esp_manager_type(manager_type); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_SetEspManagerType (this : * mut cModel :: Behavior :: ParticleTargetInfo , esp_manager__type : Effect :: EspManagerType) -> () = 0xbc33820ad79af48);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_SetLocalSpacePartsNo(&mut pti, parts_no) -> pti.set_local_space_parts_no(parts_no); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_SetLocalSpacePartsNo (this : * mut cModel :: Behavior :: ParticleTargetInfo , parts_no : i16) -> () = 0xeb1c19420b62f368);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_SetPlayerControlled(&mut pti, enabled) -> pti.set_active(enabled != 0); // alias of ParticleTargetInfo_SetActive (gameext/player/playerext.rs)"] fn ParticleTargetInfo_SetPlayerControlled (this : * mut cModel :: Behavior :: ParticleTargetInfo , player_controlled : u32) -> () = 0x35e9c9884df2a32a);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_SetScale(&mut pti, scale) -> pti.set_scale(scale); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_SetScale (this : * mut cModel :: Behavior :: ParticleTargetInfo , scale : f32) -> () = 0xcf4723bfb70f83dd);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_SetSocket(&mut info, &mut socket) -> info.set_socket(socket); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_SetSocket (this : * mut cModel :: Behavior :: ParticleTargetInfo , socket : * mut Effect :: ParticleSocket) -> () = 0xb25f267890344c1a);
    ghidra_func ! (# [deprecated = "ParticleTargetInfo_SetTag(&mut info, tag) -> info.set_tag(tag); // (gameext/player/playerext.rs)"] fn ParticleTargetInfo_SetTag (this : * mut cModel :: Behavior :: ParticleTargetInfo , tag : i32) -> () = 0xec7e08b8a92b8d8a);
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
    ghidra_func ! (# [deprecated = "PerformRaceTrace(out, start, end, ty) -> raycast_trace(start, end, ty); // (gameext/physics/raycast.rs)"] fn PerformRaceTrace (out_hit : * mut Math :: cVec4 , ray_start : * mut Math :: cVec4 , ray_end : * mut Math :: cVec4 , channel : Fw :: CollisionChannel) -> BOOL = 0xb25e754b51edb094);
    ghidra_func ! (# [deprecated = "PhysicsManager_ResetClothBones(&mut pm) -> pm.reset_cloth_bones(); // (gameext/physics/physics_manager_ext.rs)"] fn PhysicsManager_ResetClothBones (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager) -> () = 0xcf6c916387d5ac6d);
    ghidra_func ! (# [deprecated = "PhysicsManager_SomeMatrixOp(&mut pm, &mut matrix) -> pm.transform_cloth(&matrix); // (gameext/physics/physics_manager_ext.rs)"] fn PhysicsManager_SomeMatrixOp (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager , matrix : * mut Math :: Matrix4x4f) -> () = 0xeb74a1a4f2dcd127);
    ghidra_func ! (# [deprecated = "PhysicsManager_SuspendUpdatev(&mut pm) -> pm.suspend_update(); // (gameext/physics/physics_manager_ext.rs)"] fn PhysicsManager_SuspendUpdatev (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager) -> () = 0x22dd495b08723c5d);
    ghidra_func ! (# [deprecated = "PhysicsManager_Update(&mut pm, force) -> pm.update(); // (gameext/physics/physics_manager_ext.rs)"] fn PhysicsManager_Update (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager , timescale : f32 , debug_draw : BOOL) -> () = 0xce1088edc152f9e0);
    ghidra_func ! (# [deprecated = "PhysicsManager_apply_clh(&mut pm, clh) -> pm.load_clh(clh); // (gameext/physics/physics_manager_ext.rs)"] fn PhysicsManager_apply_clh (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager , clh_file : * mut crate :: c_str , entity : * mut cModel :: Behavior :: Behavior) -> () = 0x1e5442f9f580ab3f);
    ghidra_func ! (# [deprecated = "PhysicsManager_apply_clp(&mut pm, clp, a, b, blend) -> pm.load_clp(clp, a, blend); // (gameext/physics/physics_manager_ext.rs)"] fn PhysicsManager_apply_clp (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager , physics_file : * mut crate :: c_str , entity : * mut cModel :: Behavior :: Behavior , entityOther : * mut cModel :: Behavior :: Behavior , blendFactor : f32) -> BOOL = 0x9dabf63585fb6f9b);
    ghidra_func ! (# [deprecated = "PhysicsManager_apply_clw(&mut pm, clw) -> pm.load_clw(clw); // (gameext/physics/physics_manager_ext.rs)"] fn PhysicsManager_apply_clw (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager , clw_file : * mut crate :: c_str , entity : * mut cModel :: Behavior :: Behavior) -> () = 0xc98e9578cb9aa065);
    ghidra_func ! (fn PhysicsManager_ctor (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager) -> * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager = 0x8fd453900177b40f);
    ghidra_func ! (fn PhysicsManager_dtor (this : * mut cModel :: Behavior :: BAB :: Player :: PhysicsManager) -> () = 0xce10746d209c6315);
    ghidra_func ! (# [deprecated = "Pl0000_AddPlayerGauge(&mut pl, delta) -> pl.add_player_gauge(delta); // (gameext/player/player_status.rs)"] fn Pl0000_AddPlayerGauge (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , delta : f32) -> () = 0xaacfa2382ca93880);
    ghidra_func ! (# [deprecated = "Pl0000_AddRandomDrugSFXDistortion(&mut player) -> player.add_random_drug_sfx_distortion();"] fn Pl0000_AddRandomDrugSFXDistortion (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x150c8a20038a7ca0);
    ghidra_func ! (# [deprecated = "Pl0000_AddStateAbnormality(&mut player, id, duration) -> player.add_state_abnormality(id, duration); (negative duration clamps to 0)"] fn Pl0000_AddStateAbnormality (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , abnormality_id : i32 , duration : f32) -> () = 0xdec1b55c5edb32c9);
    ghidra_func ! (# [deprecated = "Pl0000_AggregatePassiveSkillBonus(&mut player, chip, 0) -> player.chip_bonus(chip);"] fn Pl0000_AggregatePassiveSkillBonus (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , chip_id : Hw :: SaveData :: ChipId , mode : i32) -> f32 = 0x92e258991ac71478);
    ghidra_func ! (# [deprecated = "Pl0000_ApplyDirectHealthDamage(&mut pl, dmg, non_lethal) -> pl.apply_direct_damage(scene, dmg, non_lethal != 0); // (gameext/player/player_damage.rs)"] fn Pl0000_ApplyDirectHealthDamage (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , damage : u32 , non_lethal : i32) -> () = 0xb998953f20ebe357);
    ghidra_func ! (# [deprecated = "Pl0000_ApplyEDrug(&mut pl, duration) -> pl.apply_e_drug(duration); // (gameext/player/playerext.rs)"] fn Pl0000_ApplyEDrug (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0x1ba1b94316c69877);
    ghidra_func ! (# [deprecated = "Pl0000_ApplyKnockbackFromPosition(&mut player, &mut origin, force) -> player.apply_flight_knockback_from(origin, force); // (gameext/player/flight_unit.rs)"] fn Pl0000_ApplyKnockbackFromPosition (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , origin : * mut Math :: cVec4 , force : f32) -> () = 0xfa4e3910b6a382a3);
    ghidra_func ! (# [deprecated = "Pl0000_AssembleMeshes(&mut pl) -> pl.reassemble_meshes(); // (gameext/player/player_combat.rs)"] fn Pl0000_AssembleMeshes (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x4403a5079315c16a);
    ghidra_func ! (# [deprecated = "Pl0000_CalcAttackMultiplier(&mut pl, combo) -> pl.calc_attack_multiplier(scene, combo != 0); // (gameext/player/player_combat.rs)"] fn Pl0000_CalcAttackMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , includeComboBonus : i32) -> f32 = 0x44f1b764c5db90d1);
    ghidra_func ! (# [deprecated = "Pl0000_CalcRangedAttackMultiplier(&mut pl) -> pl.calc_ranged_attack_multiplier(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_CalcRangedAttackMultiplier (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> f32 = 0x72fa228b232a001b);
    ghidra_func ! (# [deprecated = "Pl0000_CanInteractWithEntity(&mut pl, target, check_facing, check_front, extra_range).get() -> pl.can_interact_with_entity(target, check_facing != 0, check_front != 0, extra_range); // (gameext/player/playerext.rs)"] fn Pl0000_CanInteractWithEntity (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , ei : * mut cModel :: Behavior :: Entity , check_facing_angle : i32 , check_target_front : i32 , extra_range : f32) -> BOOL = 0xb18d117dafe62516);
    ghidra_func ! (fn Pl0000_CanJumpOnAnimal (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , animal : * mut cModel :: Behavior :: Entity) -> BOOL = 0x131e8c5d7ac9588a);
    ghidra_func ! (fn Pl0000_CanStartRiding (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , animal : * mut cModel :: Behavior :: Entity) -> BOOL = 0xd3ceb28e4ad645c6);
    ghidra_func ! (# [deprecated = "Pl0000_CancelPodProgram(&mut player) -> player.cancel_pod_program();"] fn Pl0000_CancelPodProgram (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xf5b03901048543f2);
    ghidra_func ! (# [deprecated = "Pl0000_CancelPodProgramUntilRelease(&mut player) -> player.cancel_pod_program_until_release();"] fn Pl0000_CancelPodProgramUntilRelease (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x1a95d8eb022e9ead);
    ghidra_func ! (# [deprecated = "Pl0000_CheckIsFalling(&mut pl).get() -> pl.check_is_falling(); // (gameext/player/player_movement.rs)"] fn Pl0000_CheckIsFalling (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x3754786edcb6a2a2);
    ghidra_func ! (# [deprecated = "Pl0000_ClearAllAbnormalities(&mut pl) -> pl.clear_all_abnormalities(); // (gameext/player/player_status.rs)"] fn Pl0000_ClearAllAbnormalities (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x537407c7891f9b3b);
    ghidra_func ! (# [deprecated = "Pl0000_ClearInputBuffersAndSetInteractionCooldown(&mut pl, duration) -> pl.clear_input_buffers_with_cooldown(duration); // (gameext/player/player_combat.rs)"] fn Pl0000_ClearInputBuffersAndSetInteractionCooldown (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0x23f0de940e9bcc7d);
    ghidra_func ! (# [deprecated = "Pl0000_ClearItemBuffsAndVfx(&mut player) -> player.clear_item_buffs();"] fn Pl0000_ClearItemBuffsAndVfx (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xdb832b7eec3c50d3);
    ghidra_func ! (# [deprecated = "Pl0000_ClearMusicDistortion(pl, BOOL::TRUE) -> pl.clear_music_distortion();"] fn Pl0000_ClearMusicDistortion (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , stop_bgm_effects : BOOL) -> () = 0xa10f8e556f8deb51);
    ghidra_func ! (# [deprecated = "Pl0000_ClearPodStopAtPos(&mut player) -> player.clear_pod_stop();"] fn Pl0000_ClearPodStopAtPos (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xa10866e8b19e1ce3);
    ghidra_func ! (# [deprecated = "Pl0000_ClearSelf_DestructWeakness(&mut player) -> player.clear_self_destruct_weakness();"] fn Pl0000_ClearSelf_DestructWeakness (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x4e23da9adcfc0e80);
    ghidra_func ! (fn Pl0000_ConsumeLiquor (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x1a5d1c7703c9a50b);
    ghidra_func ! (# [deprecated = "Pl0000_CurWeaponType(&mut pl) -> pl.weapon_type(); // (gameext/player/playerext.rs)"] fn Pl0000_CurWeaponType (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> u32 = 0x421d5d6fad27042d);
    ghidra_func ! (# [deprecated = "Pl0000_CureAllStatuses(&mut player) -> player.cure_all_statuses();"] fn Pl0000_CureAllStatuses (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x526c83703ec6a513);
    ghidra_func ! (# [deprecated = "Pl0000_CureAudioAbnormalities(&mut player) -> player.cure_audio_abnormalities();"] fn Pl0000_CureAudioAbnormalities (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xe4449bb183f65c05);
    ghidra_func ! (# [deprecated = "Pl0000_CureControl(&mut player) -> player.cure_control();"] fn Pl0000_CureControl (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x28c73aefe530eede);
    ghidra_func ! (# [deprecated = "Pl0000_CureMosaicBlind(&mut player) -> player.cure_mosaic_blindness();"] fn Pl0000_CureMosaicBlind (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x1d4ae86634115870);
    ghidra_func ! (# [deprecated = "Pl0000_DestroyEquippedWeaponEntities(&mut pl) -> pl.destroy_equipped_weapons(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_DestroyEquippedWeaponEntities (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x4847dca42803bc32);
    ghidra_func ! (# [deprecated = "Pl0000_EndOverclockEffect(&mut player) -> player.end_overclock_effect();"] fn Pl0000_EndOverclockEffect (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xcc46555ef4477feb);
    ghidra_func ! (# [deprecated = "Pl0000_EquipAccessory(&mut pl, accessory_id) -> pl.equip_accessory(accessory_id);"] fn Pl0000_EquipAccessory (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , equipped_accessory_id : u32) -> () = 0x7be3d997257b38c0);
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
    ghidra_func ! (# [deprecated = "Pl0000_HandleAccessorySpawning(&mut pl) -> pl.sync_accessory_spawn(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_HandleAccessorySpawning (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x95b60873a0bee2f9);
    ghidra_func ! (# [deprecated = "Pl0000_HandlePickupAnimsOnPl(&mut pl, &mut item) -> pl.start_pickup(&mut item); // (gameext/player/player_pickup.rs)"] fn Pl0000_HandlePickupAnimsOnPl (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , item_entity : * mut cModel :: Behavior :: Entity) -> () = 0xc8d9d41676656feb);
    ghidra_func ! (# [deprecated = "Pl0000_HandleWeaponParentAttachment(pl, current, paired) -> pl.attach_weapons_to_parents(current != 0, paired != 0); // (gameext/animations/weapons.rs)"] fn Pl0000_HandleWeaponParentAttachment (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , attach_current : i32 , attach_paired : i32) -> () = 0xc90a298e44a4e7dd);
    ghidra_func ! (# [deprecated = "Pl0000_HasActiveAttackHit(&mut pl).get() -> pl.has_active_attack_hit(); // (gameext/player/player_combat.rs)"] fn Pl0000_HasActiveAttackHit (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x7b3dd34b4bcb1e35);
    ghidra_func ! (# [deprecated = "Pl0000_HasDoneTutorialAction(&mut pl, bits).get() -> pl.has_done_tutorial_action(bits); // (gameext/player/player_combat.rs)"] fn Pl0000_HasDoneTutorialAction (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , actionBits : u32) -> BOOL = 0x87cb43cab7f2d93d);
    ghidra_func ! (# [deprecated = "Pl0000_HasLimitAction(&mut pl, mask).any() -> pl.has_limit_action(mask); // (gameext/player/player_combat.rs)"] fn Pl0000_HasLimitAction (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , mask : app :: Enums :: LimitAction) -> app :: Enums :: LimitAction = 0x61f3d009351fac1a);
    ghidra_func ! (# [deprecated = "Pl0000_HasStateAbnormality(&mut player, id) -> player.has_state_abnormality(id);"] fn Pl0000_HasStateAbnormality (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , abnormality_id : i32) -> BOOL = 0x45c2f99f82f34ccb);
    ghidra_func ! (# [deprecated = "Pl0000_HealHPAndShowPopupWithVfx(&mut pl, amount) -> pl.heal_with_feedback(scene, amount); // (gameext/player/player_damage.rs)"] fn Pl0000_HealHPAndShowPopupWithVfx (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , heal_amount : i32) -> () = 0xb6cb61a3b34ca314);
    ghidra_func ! (# [deprecated = "Pl0000_HealHPWithPopup(&mut pl, amount) -> pl.heal_hp_with_popup(scene, amount);"] fn Pl0000_HealHPWithPopup (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , heal_amount : i32) -> () = 0x6f25f97b62a19454);
    ghidra_func ! (# [deprecated = "Pl0000_HideShowEyemaskAdamGlassesEquipped(&mut pl) -> pl.sync_eyemask_visibility(); // (gameext/player/player_combat.rs)"] fn Pl0000_HideShowEyemaskAdamGlassesEquipped (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xd9a705b173d62ff8);
    ghidra_func ! (# [deprecated = "Pl0000_InflictRandomStateAbnormality(&mut player) -> player.inflict_random_state_abnormality();"] fn Pl0000_InflictRandomStateAbnormality (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x8c7869f5bfd3f2aa);
    ghidra_func ! (# [deprecated = "Pl0000_IsAutoChipsBuffActive(&mut player) -> player.is_auto_chips_buff_active();"] fn Pl0000_IsAutoChipsBuffActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xca19f2f329400f82);
    ghidra_func ! (# [deprecated = "Pl0000_IsCooldownReductionActive(&mut player) -> player.is_cooldown_reduction_active();"] fn Pl0000_IsCooldownReductionActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x14dbfe94afa49e5f);
    ghidra_func ! (# [deprecated = "Pl0000_IsEquippedCombatBracer(&mut pl).get() -> pl.is_equipped_combat_bracer(); // (gameext/player/player_combat.rs)"] fn Pl0000_IsEquippedCombatBracer (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x56e969b72bf95f66);
    ghidra_func ! (# [deprecated = "Pl0000_IsEquippedSmallSword(&mut pl).get() -> pl.is_equipped_small_sword(); // (gameext/player/player_combat.rs)"] fn Pl0000_IsEquippedSmallSword (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xdbd67e0e3ab6e283);
    ghidra_func ! (# [deprecated = "Pl0000_IsEquippedSpear(&mut pl).get() -> pl.is_equipped_spear(); // (gameext/player/player_combat.rs)"] fn Pl0000_IsEquippedSpear (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x2a7b35d2f033d723);
    ghidra_func ! (# [deprecated = "Pl0000_IsFlightSuitAnimDone(&mut player).get() -> player.is_flight_suit_anim_done();"] fn Pl0000_IsFlightSuitAnimDone (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x8ee9f9189ee3857d);
    ghidra_func ! (# [deprecated = "Pl0000_IsFootprintSuppressedState(&mut player).get() -> player.is_footprint_suppressed(); // (gameext/player/player_movement.rs)"] fn Pl0000_IsFootprintSuppressedState (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xe8671e10dbd081fa);
    ghidra_func ! (# [deprecated = "Pl0000_IsGoldMultiplierActive(&mut player) -> player.is_gold_buff_active();"] fn Pl0000_IsGoldMultiplierActive (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xf319204b577b93b2);
    ghidra_func ! (fn Pl0000_IsInDieMoveOrStaggerState (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x9bb3f23bdbf22351);
    ghidra_func ! (# [deprecated = "Pl0000_IsInHitOrKnockdownStateRange(&mut pl).get() -> pl.is_in_hit_or_knockdown_state_range(); // (gameext/player/player_combat.rs)"] fn Pl0000_IsInHitOrKnockdownStateRange (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xc6c66f6717747ff9);
    ghidra_func ! (# [deprecated = "Pl0000_IsInNeutralOrGroundedMoveState(&mut pl).get() -> pl.is_in_neutral_or_grounded_move_state(); // (gameext/player/playerext.rs)"] fn Pl0000_IsInNeutralOrGroundedMoveState (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x884d0e932a51ee3);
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
    ghidra_func ! (# [deprecated = "Pl0000_PausePartnerCombatAi(&mut pl) -> pl.pause_partner_combat_ai(); // (gameext/player/buddy.rs)"] fn Pl0000_PausePartnerCombatAi (self_ : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x7b5b0b508aa3a091);
    ghidra_func ! (# [deprecated = "Pl0000_ProcessForceBreakFree(&mut pl, BOOL::TRUE) -> pl.dismount(); // returns whether the player was riding; FALSE has no wrapper (gameext/world/animals.rs)"] fn Pl0000_ProcessForceBreakFree (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , applyRootMotion : BOOL) -> () = 0x11e1107dc98c254e);
    ghidra_func ! (# [deprecated = "Pl0000_RecoverAndResetPosition(&mut player, &mut pos) -> player.recover_and_reset_position(pos); // (gameext/player/player_movement.rs)"] fn Pl0000_RecoverAndResetPosition (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , pos : * mut Math :: cVec4) -> () = 0xc0fb6f36f32367ca);
    ghidra_func ! (# [deprecated = "Pl0000_ReleaseLockOn(&mut player) -> player.release_lock_on(); // (gameext/player/player_lock_on.rs)"] fn Pl0000_ReleaseLockOn (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x65f71d019638651e);
    ghidra_func ! (# [deprecated = "Pl0000_ReleasePodProgram(&mut player, pod, release_state) -> player.release_pod_program(pod, Some(release_state)); (None for !AnimationState::Neutral, the -1 no-state-change value)"] fn Pl0000_ReleasePodProgram (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , pod : * mut cModel :: Behavior :: BehaviorFunnel , release_state : app :: Enums :: AnimationState) -> () = 0xcf316a62d194ff4f);
    ghidra_func ! (# [deprecated = "Pl0000_ResetPlayerAtPosRot(&mut pl, &mut pos, &mut rot, reset_camera, freeze_duration) -> pl.reset_at_pos_rot(pos, rot, reset_camera, freeze_duration); // (gameext/player/playerext.rs)"] fn Pl0000_ResetPlayerAtPosRot (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , position : * mut Hw :: cVec3 , rotation : * mut Hw :: cVec3 , reset_camera : u32 , player_freeze_duration : f32) -> () = 0xc3d39e13ec180c2d);
    ghidra_func ! (# [deprecated = "Pl0000_RespawnPods(&mut pl) -> pl.respawn_pods(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_RespawnPods (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xfe712ef658134d84);
    ghidra_func ! (# [deprecated = "Pl0000_RestoreHP(&mut pl, amount) -> pl.restore_hp(scene, amount);"] fn Pl0000_RestoreHP (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , amount : i32) -> () = 0xe088b1674b1d9b18);
    ghidra_func ! (# [deprecated = "Pl0000_SelectAutoLockonTarget(&mut pl, mode, los) -> pl.select_auto_lockon_target(scene, mode, los.get()); // (gameext/player/player_lock_on.rs)"] fn Pl0000_SelectAutoLockonTarget (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , lockon_mode : i32) -> * mut cModel :: Behavior :: Entity = 0x35e40be4690d69da);
    ghidra_func ! (# [deprecated = "Pl0000_SetArtilleryHandleAndTimer(&mut pl, &mut handle) -> pl.set_artillery_handle(handle); // (gameext/player/player_movement.rs)"] fn Pl0000_SetArtilleryHandleAndTimer (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , handle : * mut cModel :: Entity :: EntityHandle) -> () = 0x65c22e62cc89a5d8);
    ghidra_func ! (# [deprecated = "Pl0000_SetAutoChipsBuff(&mut player, seconds) -> player.set_auto_chips_buff(seconds); (negative seconds clamp to 0)"] fn Pl0000_SetAutoChipsBuff (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0xb89829d38c7b8028);
    ghidra_func ! (# [deprecated = "Pl0000_SetCooldownReduction(&mut player, reduction, duration) -> player.set_cooldown_reduction(reduction, duration);"] fn Pl0000_SetCooldownReduction (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reduction : f32 , duration : f32) -> () = 0x471aac1417e6570c);
    ghidra_func ! (# [deprecated = "Pl0000_SetCustomLockonOverridePos(&mut pl, &mut pos) -> pl.set_custom_lockon_override_pos(pos); // (gameext/player/player_lock_on.rs)"] fn Pl0000_SetCustomLockonOverridePos (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , pos : * mut Hw :: cVec3) -> () = 0x3fbca881fb38dc5);
    ghidra_func ! (# [deprecated = "Pl0000_SetDressModuleState(&mut pl, state, skip) -> pl.set_dress_module_state(scene, state, skip == 0); // (gameext/player/player_combat.rs)"] fn Pl0000_SetDressModuleState (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , dress_state : u32 , skip_mesh_reassemble : i32) -> () = 0x7174bc52105419c0);
    ghidra_func ! (# [deprecated = "Pl0000_SetElevatorRideTarget(&mut pl, elevator, bone_id, &mut offset) -> pl.set_elevator_ride_target(elevator.as_mut(), bone_id, offset); // (gameext/player/player_movement.rs)"] fn Pl0000_SetElevatorRideTarget (self_ : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , elevator_entity : * mut cModel :: Behavior :: Entity , bone_id : i32 , offset : * mut Hw :: cVec3) -> () = 0xb710a24918b18d24);
    ghidra_func ! (# [deprecated = "Pl0000_SetFlightModeFighter(&mut player, BOOL::from(reset)) -> if reset { player.set_flight_form_now(FlightForm::Fighter) } else { player.request_flight_form(FlightForm::Fighter) }; (does nothing and returns false without a flight unit)"] fn Pl0000_SetFlightModeFighter (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reset : BOOL) -> () = 0xb52c606f47766862);
    ghidra_func ! (# [deprecated = "Pl0000_SetFlightModeRobot(&mut player, BOOL::from(reset)) -> if reset { player.set_flight_form_now(FlightForm::Robot) } else { player.request_flight_form(FlightForm::Robot) }; (does nothing and returns false without a flight unit)"] fn Pl0000_SetFlightModeRobot (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reset : BOOL) -> () = 0xefb438ac2fde2689);
    ghidra_func ! (# [deprecated = "Pl0000_SetGoldMultiplier(&mut player, multiplier, duration) -> player.set_gold_multiplier(multiplier, duration);"] fn Pl0000_SetGoldMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , multiplier : f32 , timer : f32) -> () = 0xc27e8c3f94a71bb7);
    ghidra_func ! (# [deprecated = "Pl0000_SetInteractionTimeout(&mut player, duration) -> player.set_interaction_timeout(duration);"] fn Pl0000_SetInteractionTimeout (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , timeout : f32) -> () = 0x6acf851b1a307b50);
    ghidra_func ! (# [deprecated = "Pl0000_SetLeaderPlayerHandle(&mut pl, &mut handle) -> pl.set_leader_player_handle(handle); // (gameext/player/player_movement.rs)"] fn Pl0000_SetLeaderPlayerHandle (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , handle : * mut cModel :: Entity :: EntityHandle) -> () = 0xc850fe05ce1cf8fb);
    ghidra_func ! (# [deprecated = "Pl0000_SetMeleeAttackMultiplier(&mut player, multiplier, duration) -> player.set_melee_attack_multiplier(multiplier, duration);"] fn Pl0000_SetMeleeAttackMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , atk_mul : f32 , atk_mul_timer : f32) -> () = 0xad8cfd77f3648074);
    ghidra_func ! (# [deprecated = "Pl0000_SetMeleeDefenseMultiplier(&mut player, multiplier, duration) -> player.set_melee_defense_multiplier(multiplier, duration);"] fn Pl0000_SetMeleeDefenseMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reduction : f32 , duration : f32) -> () = 0x5e68ecf65826cdca);
    ghidra_func ! (# [deprecated = "Pl0000_SetMovementSpeedMultiplier(&mut player, multiplier, duration) -> player.set_movement_speed_multiplier(multiplier, duration);"] fn Pl0000_SetMovementSpeedMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , multiplier : f32 , duration : f32) -> () = 0xa0a01506dc3b02f9);
    ghidra_func ! (# [deprecated = "Pl0000_SetPartnerCombatDisabled(&mut pl, disabled) -> pl.set_partner_combat_disabled(disabled.get()); // (gameext/player/buddy.rs)"] fn Pl0000_SetPartnerCombatDisabled (self_ : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , disabled : BOOL) -> () = 0x6fd3e02b45f8f794);
    ghidra_func ! (# [deprecated = "Pl0000_SetPassiveSkill(&mut player, index, chip, level) -> player.set_chip_slot(index, chip, level); (level clamps to 8)"] fn Pl0000_SetPassiveSkill (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , skill_index : u32 , chip_index : Hw :: SaveData :: ChipId , chip_level : i32) -> () = 0xb24cc10796806b9);
    ghidra_func ! (# [deprecated = "Pl0000_SetRangedAttackMultiplier(&mut player, multiplier, duration) -> player.set_ranged_attack_multiplier(multiplier, duration);"] fn Pl0000_SetRangedAttackMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , multiplier : f32 , timer : f32) -> () = 0x910a13d7c68cf441);
    ghidra_func ! (# [deprecated = "Pl0000_SetRangedDefenseMultiplier(&mut player, multiplier, duration) -> player.set_ranged_defense_multiplier(multiplier, duration);"] fn Pl0000_SetRangedDefenseMultiplier (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , reduction : f32 , duration : f32) -> () = 0x85ab95fff1d5e4ea);
    ghidra_func ! (# [deprecated = "Pl0000_SetStaggerImmunity(&mut player, duration) -> player.set_stagger_immunity(duration);"] fn Pl0000_SetStaggerImmunity (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , duration : f32) -> () = 0xb71f4202e65c7d5b);
    ghidra_func ! (# [deprecated = "Pl0000_SetTutorialActionDone(&mut pl, actions) -> pl.set_tutorial_actions_done(actions);"] fn Pl0000_SetTutorialActionDone (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , actionBits : u32) -> () = 0x52c83b565b326741);
    ghidra_func ! (# [deprecated = "Pl0000_ShortenPodCooldowns(&mut player) -> player.shorten_pod_cooldowns();"] fn Pl0000_ShortenPodCooldowns (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x1ac62e62d06e169f);
    ghidra_func ! (# [deprecated = "Pl0000_ShouldShowGunCursor(&mut pl).get() -> pl.should_show_gun_cursor(); // (gameext/player/player_combat.rs)"] fn Pl0000_ShouldShowGunCursor (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x52583a932ced1257);
    ghidra_func ! (# [deprecated = "Pl0000_SpawnAllWeapons(&mut pl) -> pl.respawn_weapons(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_SpawnAllWeapons (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x5b915a0e9adb2cc4);
    ghidra_func ! (# [deprecated = "Pl0000_SpawnFlightUnitBullet(&mut player, &mut aim_dir, &mut spawn_pos, &mut muzzle_dir) -> player.spawn_flight_unit_bullet(aim_dir, spawn_pos, muzzle_dir);"] fn Pl0000_SpawnFlightUnitBullet (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , aim_dir : * mut Hw :: cVec3 , spawn_pos : * mut Hw :: cVec3 , muzzle_dir : * mut Hw :: cVec3) -> () = 0xf55c36578a9e98c9);
    ghidra_func ! (# [deprecated = "Pl0000_SpawnFlightUnitBurstMissile(&mut player, pattern, index) -> player.spawn_flight_unit_burst_missile(pattern, index); (does nothing for a pattern outside 0..=3)"] fn Pl0000_SpawnFlightUnitBurstMissile (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , pattern : i32 , index : i32) -> () = 0x572af8d20acf84a6);
    ghidra_func ! (# [deprecated = "Pl0000_SpawnFlightUnitMissile(&mut player, index) -> player.spawn_flight_unit_missile(index);"] fn Pl0000_SpawnFlightUnitMissile (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , index : i32) -> () = 0xfd60d652cb14da8c);
    ghidra_func ! (# [deprecated = "Pl0000_SpawnFlightUnitOnPlayer(&mut pl) -> pl.spawn_flight_unit(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_SpawnFlightUnitOnPlayer (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xbb2caefb403c4f56);
    ghidra_func ! (# [deprecated = "Pl0000_StartEnterTransporter(&mut pl, transporter) -> pl.start_enter_transporter(transporter); // (gameext/player/player_movement.rs)"] fn Pl0000_StartEnterTransporter (self_ : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , transporter : * mut cModel :: Behavior :: Entity) -> () = 0x9b9ce61894cc2539);
    ghidra_func ! (# [deprecated = "Pl0000_StartLeaveTransporter(&mut pl, anim_name, step_count, blend_time) -> pl.start_leave_transporter(anim_name, step_count, blend_time); // (gameext/player/player_movement.rs)"] fn Pl0000_StartLeaveTransporter (self_ : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , anim_name : * mut crate :: c_str , step_count : i32 , blend_time : f32) -> () = 0xf83fd2b2a73d75b5);
    ghidra_func ! (# [deprecated = "Pl0000_StartMShield(&mut player, level, seconds) -> player.start_m_shield(level, seconds); (level clamps to 0..=2, seconds to >= 0)"] fn Pl0000_StartMShield (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , level : i32 , seconds : f32) -> () = 0x549fbac58162d5d6);
    ghidra_func ! (# [deprecated = "Pl0000_StartOverclockEffect(&mut player) -> player.start_overclock_effect();"] fn Pl0000_StartOverclockEffect (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x98f0d9b3e14522bc);
    ghidra_func ! (# [deprecated = "Pl0000_StartPShield(&mut player, level, seconds) -> player.start_p_shield(level, seconds); (level clamps to 0..=2, seconds to >= 0)"] fn Pl0000_StartPShield (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , level : i32 , seconds : f32) -> () = 0xc6435e68b08ea06b);
    ghidra_func ! (# [deprecated = "Pl0000_StartPodProgramCooldown(&mut player, program, charge_level) -> player.start_pod_program_cooldown(program, charge_level); (charge_level clamped to 0..=2)"] fn Pl0000_StartPodProgramCooldown (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , program : Hw :: SaveData :: EPodProgram , charge_level : i32) -> () = 0xeb0c55c2b6291293);
    ghidra_func ! (fn Pl0000_StartRiding (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , mount : * mut cModel :: Behavior :: Entity) -> () = 0xf1b4c4a29fa2f4e2);
    ghidra_func ! (# [deprecated = "Pl0000_SteerAirVelocity(&mut player, speed, BOOL::from(along_facing), BOOL::from(fast_blend)) -> player.steer_air_velocity(speed, along_facing, fast_blend);"] fn Pl0000_SteerAirVelocity (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , speed : f32 , along_facing : BOOL , fast_blend : BOOL) -> () = 0xb24a09c84849cc47);
    ghidra_func ! (# [deprecated = "Pl0000_StopPodAtPos(&mut player, &mut pos) -> player.stop_pod_at(pos);"] fn Pl0000_StopPodAtPos (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , pos : * mut Hw :: cVec3) -> () = 0xc32b89e43f4ff9b7);
    ghidra_func ! (# [deprecated = "Pl0000_StopPodProgramChargeEffect(&mut player) -> player.stop_pod_program_charge_effect();"] fn Pl0000_StopPodProgramChargeEffect (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x7c56621fba110686);
    ghidra_func ! (# [deprecated = "Pl0000_StopWeaponParentsFollowing(pl) -> pl.stop_weapon_parents_following(); // (gameext/animations/weapons.rs)"] fn Pl0000_StopWeaponParentsFollowing (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x9828e5705ba5160d);
    ghidra_func ! (# [deprecated = "Pl0000_SyncRidingTransformToMount(&mut pl) -> pl.sync_riding_transform_to_mount(scene);"] fn Pl0000_SyncRidingTransformToMount (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xffd32c369bfc21bd);
    ghidra_func ! (# [deprecated = "Pl0000_TickAnimWithRootMotion(pl, anim_speed, xz, y, turn) -> pl.tick_anim_with_root_motion(anim_speed, xz, y, turn);"] fn Pl0000_TickAnimWithRootMotion (pl : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , anim_speed : f32 , xz_move_scale : f32 , y_move_scale : f32 , turn_scale : f32) -> () = 0x4ee476724bf9c43);
    ghidra_func ! (# [deprecated = "Pl0000_TryCastPodProgram(&mut player).get() -> player.try_cast_pod_program();"] fn Pl0000_TryCastPodProgram (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x3d31de63f5f806a3);
    ghidra_func ! (# [deprecated = "Pl0000_TryGetOnFlightUnit(&mut player) -> player.try_get_on_flight_unit();"] fn Pl0000_TryGetOnFlightUnit (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0x19a5eff5a75ef1f0);
    ghidra_func ! (# [deprecated = "Pl0000_TryRegisterNearbyEnemyHandle(&mut pl, &mut em) -> pl.try_register_nearby_enemy(em); // (gameext/player/playerext.rs)"] fn Pl0000_TryRegisterNearbyEnemyHandle (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , enemy : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xc6d5ce17c98645cd);
    ghidra_func ! (# [deprecated = "Pl0000_UpdateChipEffects(&mut player, BOOL::FALSE) -> player.refresh_chip_effects();"] fn Pl0000_UpdateChipEffects (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , tick : BOOL) -> () = 0x6bff1a6ee7e08712);
    ghidra_func ! (# [deprecated = "Pl0000_WeaponsOperation(&mut pl).get() -> pl.has_max_level_engine_blade(); // (gameext/player/playerext.rs)"] fn Pl0000_WeaponsOperation (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> BOOL = 0xa443f068dbf4d58f);
    ghidra_func ! (fn Pl0000_addRedGirl (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x77375d86b056dd76);
    ghidra_func ! (# [deprecated = "Pl0000_calculatePlayerDamage(&mut pl, damage, damage_scale, is_melee, level_diff) -> pl.damage_taken(scene, damage, damage_scale, is_melee.get()); // level_diff is never read (gameext/player/player_damage.rs)"] fn Pl0000_calculatePlayerDamage (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , damage : i32 , damage_scale : f32 , is_melee : BOOL , level_diff : i32) -> i32 = 0x44d1d03e4179b935);
    ghidra_func ! (fn Pl0000_changePlayer (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xb0e1c05cd8ff74c9);
    ghidra_func ! (# [deprecated = "Pl0000_changePlayerFinal(&mut pl) -> pl.change_to_player_final(pl); // (gameext/player/playerext.rs)"] fn Pl0000_changePlayerFinal (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xc27258b7e10c302e);
    ghidra_func ! (# [deprecated = "Pl0000_clear2BDieFilter() -> clear_2b_die_filter(scene);"] fn Pl0000_clear2BDieFilter () -> () = 0xc2632ad27dd876b1);
    ghidra_func ! (# [deprecated = "Pl0000_clearControlHacked(&mut pl) -> pl.clear_control_hacked(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_clearControlHacked (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xb01fcf64d8ccc53b);
    ghidra_func ! (fn Pl0000_clearForceEmpNoise (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xb04f257ea32e885);
    ghidra_func ! (# [deprecated = "Pl0000_clearUINoiseFilter() -> clear_ui_noise_filter(scene);"] fn Pl0000_clearUINoiseFilter () -> () = 0xd69529c802bfda2);
    ghidra_func ! (fn Pl0000_clearUIPollutionGauge (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x3e6400ea734e1772);
    ghidra_func ! (# [deprecated = "Pl0000_clearWalkTarget(&mut pl) -> pl.clear_walk_target(); // (gameext/player/playerext.rs)"] fn Pl0000_clearWalkTarget (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xcce2d85772c0863a);
    ghidra_func ! (# [deprecated = "Pl0000_destroy_buddy(&mut pl) -> pl.destroy_buddy(); // (gameext/player/playerext.rs)"] fn Pl0000_destroy_buddy (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xa85706e02af6cabe);
    ghidra_func ! (# [deprecated = "Pl0000_dispWeaponIn(&mut pl) -> pl.show_weapons(true); // (gameext/player/playerext.rs)"] fn Pl0000_dispWeaponIn (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x9d2adbbcc9daebb5);
    ghidra_func ! (# [deprecated = "Pl0000_dispWeaponInNoEff(&mut pl) -> pl.show_weapons(false); // (gameext/player/playerext.rs)"] fn Pl0000_dispWeaponInNoEff (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x79f040d6af9f2ceb);
    ghidra_func ! (# [deprecated = "Pl0000_dispWeaponOut(&mut pl) -> pl.hide_weapons(true); // (gameext/player/playerext.rs)"] fn Pl0000_dispWeaponOut (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x79aa33cc70a6b3d6);
    ghidra_func ! (# [deprecated = "Pl0000_dispWeaponOutNoEff(&mut pl) -> pl.hide_weapons(false); // (gameext/player/playerext.rs)"] fn Pl0000_dispWeaponOutNoEff (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x733a8016d450faa6);
    ghidra_func ! (# [deprecated = "Pl0000_endA2Break(&mut pl) -> pl.end_a2_berserk(); // (gameext/player/player_combat.rs)"] fn Pl0000_endA2Break (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xedd3dfdf2ea62fa2);
    ghidra_func ! (fn Pl0000_endBehindFreeShooting (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x17b0fb91af8c0bc3);
    ghidra_func ! (# [deprecated = "Pl0000_endControlHack(&mut pl, play_eff) -> pl.end_control_hack(play_eff != 0); // (gameext/player/playerext.rs)"] fn Pl0000_endControlHack (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , shouldPlayEndEffect : i32) -> () = 0x324566560252e353);
    ghidra_func ! (# [deprecated = "Pl0000_endControlHackNoBomb(&mut pl) -> pl.end_control_hack_no_bomb(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_endControlHackNoBomb (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x19f49f0317abfff);
    ghidra_func ! (fn Pl0000_endPhaseEventFlightUnit (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xd26e32e01ec79c18);
    ghidra_func ! (fn Pl0000_endTraining (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x635fc55b433cedc1);
    ghidra_func ! (# [deprecated = "Pl0000_endVirusMode(&mut pl) -> pl.end_virus_mode(); // (gameext/player/playerext.rs)"] fn Pl0000_endVirusMode (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xc963e38059cdf051);
    ghidra_func ! (fn Pl0000_endWeakMode (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x38d4cac2ec708d21);
    ghidra_func ! (# [deprecated = "Pl0000_getBuddyIfIs2B() -> buddy_if_2b(scene);"] fn Pl0000_getBuddyIfIs2B () -> * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 = 0x9d0014e806642427);
    ghidra_func ! (# [deprecated = "Pl0000_getBuddyIfIs9S() -> buddy_if_9s(scene);"] fn Pl0000_getBuddyIfIs9S () -> * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 = 0x1a63996d7e0934a7);
    ghidra_func ! (# [deprecated = "Pl0000_get_lockon_player_fallback(&mut pl, &mut dir, dist, angle, mode, los) -> pl.find_lockon_fallback(scene, dir, dist, angle, mode, los != 0); // (gameext/player/player_lock_on.rs)"] fn Pl0000_get_lockon_player_fallback (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , cone_angle : f32 , max_distance : f32 , excluded_entities : * mut * mut cModel :: Behavior :: Entity , excluded_count : i32 , use_facing_dir : i32 , check_line_of_sight : i32) -> * mut cModel :: Behavior :: Entity = 0x381d81f6e1de647a);
    ghidra_func ! (# [deprecated = "Pl0000_get_partner() -> played_character().and_then(|pl| pl.buddy_mut()); // also None when the handle points back at the played character (gameext/player/buddy.rs)"] fn Pl0000_get_partner () -> * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 = 0xbf1c2c65d35a276a);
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
    ghidra_func ! (# [deprecated = "Pl0000_set2BBreak(&mut pl) -> pl.trigger_armor_break(scene); // (gameext/player/player_combat.rs)"] fn Pl0000_set2BBreak (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xf271af2391e661fc);
    ghidra_func ! (# [deprecated = "Pl0000_set2BDieFilterLv0() -> set_2b_die_filter(scene, DieFilterLevel::L0);"] fn Pl0000_set2BDieFilterLv0 () -> () = 0x8d99fc3c5d6912f0);
    ghidra_func ! (# [deprecated = "Pl0000_set2BDieFilterLv1() -> set_2b_die_filter(scene, DieFilterLevel::L1);"] fn Pl0000_set2BDieFilterLv1 () -> () = 0x9b1586e309c77c20);
    ghidra_func ! (# [deprecated = "Pl0000_set2BDieFilterLv2() -> set_2b_die_filter(scene, DieFilterLevel::L2);"] fn Pl0000_set2BDieFilterLv2 () -> () = 0xdec19312180461e7);
    ghidra_func ! (# [deprecated = "Pl0000_set2BDieFilterLv3() -> set_2b_die_filter(scene, DieFilterLevel::L3);"] fn Pl0000_set2BDieFilterLv3 () -> () = 0x53dcc213e83f397);
    ghidra_func ! (# [deprecated = "Pl0000_setAnimationStateAuto(&mut pl) -> pl.set_animation_state_auto(); // (gameext/player/playerext.rs)"] fn Pl0000_setAnimationStateAuto (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x2572e55c6c26b54);
    ghidra_func ! (# [deprecated = "Pl0000_setFlightUnitBlack(&mut pl) -> pl.set_flight_unit_black(); // (gameext/player/playerext.rs)"] fn Pl0000_setFlightUnitBlack (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xf26ab88222d49fe5);
    ghidra_func ! (# [deprecated = "Pl0000_setFlightUnitWhite(&mut pl) -> pl.set_flight_unit_white(); // (gameext/player/playerext.rs)"] fn Pl0000_setFlightUnitWhite (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x37f23ac02eff0dbd);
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
    ghidra_func ! (# [deprecated = "Pl0000_setVirusDamage(&mut pl) -> pl.trigger_virus_damage(scene); // (gameext/player/player_damage.rs)"] fn Pl0000_setVirusDamage (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x62f948fe83092f20);
    ghidra_func ! (# [deprecated = "Pl0000_setVirusMode(&mut pl) -> pl.set_virus_mode(); // (gameext/player/playerext.rs)"] fn Pl0000_setVirusMode (player : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x5ac33ca192976f10);
    ghidra_func ! (fn Pl0000_setWalkTarget (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , walk_target : * mut Math :: cVec4) -> () = 0x552a7a4990376fb5);
    ghidra_func ! (# [deprecated = "Pl0000_set_combat_combat_active(&mut pl, active) -> pl.set_combat_active(active.get()); // (gameext/player/player_combat.rs)"] fn Pl0000_set_combat_combat_active (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , combat_active : BOOL) -> () = 0x8cfc256a6a6a110a);
    ghidra_func ! (# [deprecated = "Pl0000_set_talk_range(pl, origin, range) -> pl.set_talk_range(origin, range); // (gameext/player/playerext.rs)"] fn Pl0000_set_talk_range (pl : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , talk_with_pos : * mut Hw :: cVec3 , talk_range : f32) -> () = 0xaccaf14857e4dd67);
    ghidra_func ! (fn Pl0000_startLaserKill (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xc217f44f8832e8e8);
    ghidra_func ! (fn Pl0000_startPhaseEventFlightUnit (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x16e26af67c71d);
    ghidra_func ! (# [deprecated = "Pl0000_startPhaseEventFlightUnitNoWep(&mut pl) -> pl.start_flight_unit(false); // (gameext/player/playerext.rs)"] fn Pl0000_startPhaseEventFlightUnitNoWep (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xd8ea9b9270fb520d);
    ghidra_func ! (fn Pl0000_startTraining (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xa44def31a0bf9fb1);
    ghidra_func ! (fn Pl0000_startVirusLv1 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0xd2e7ab5327d8cf41);
    ghidra_func ! (fn Pl0000_startVirusLv2 (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x4c745d4b8127f961);
    ghidra_func ! (fn Pl0000_startWeakMode (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x59efe7f22d866291);
    ghidra_func ! (fn Pl0000_sync_to_hack_target (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000) -> () = 0x518f06f6d37da0dc);
    ghidra_func ! (fn Pl0000_vMakeParticleTargetInfo (this : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , info : * mut cModel :: Behavior :: ParticleTargetInfo , skip_target_assignment : bool) -> () = 0xac860e03392ab046);
    ghidra_func ! (# [deprecated = "Pl0000_vSetHitStop(&mut player, frames, scale, delay) -> player.start_hit_stop(frames, scale, delay); (frames and delay clamp to >= 0)"] fn Pl0000_vSetHitStop (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , frames : i32 , scale : f32 , delay : i32) -> () = 0x31c9b97fbb650f72);
    ghidra_func ! (fn PlFaceMask_CopyBonesFromPlayer (this : * mut cModel :: Behavior :: PlFaceMask) -> () = 0x38fed9b3770a5c75);
    ghidra_func ! (# [deprecated = "PlFaceMask_UpdateVisibilityAndEffects(&mut facemask) -> facemask.update_visibility_and_effects();"] fn PlFaceMask_UpdateVisibilityAndEffects (this : * mut cModel :: Behavior :: PlFaceMask) -> () = 0x9eea3054b9b87716);
    ghidra_func ! (# [deprecated = "PlParts_HideArmorHeadAndSyncOwner(&mut parts) -> parts.hide_armor_head(); // (gameext/player/pl_parts.rs)"] fn PlParts_HideArmorHeadAndSyncOwner (this : * mut lib :: StaticArrays :: PlParts) -> () = 0x40062aeb197fd9df);
    ghidra_func ! (# [deprecated = "PlParts_ShowArmorHeadAndSyncOwner(&mut parts) -> parts.show_armor_head(); // (gameext/player/pl_parts.rs)"] fn PlParts_ShowArmorHeadAndSyncOwner (this : * mut lib :: StaticArrays :: PlParts) -> () = 0x16ade0a9249ed2a5);
    ghidra_func ! (# [deprecated = "PlParts_UpdateVisibilityFromOwner(&mut parts) -> parts.hide_and_sync_owner(); // (gameext/player/pl_parts.rs)"] fn PlParts_UpdateVisibilityFromOwner (this : * mut lib :: StaticArrays :: PlParts) -> () = 0xbfeed043ab181912);
    ghidra_func ! (# [deprecated = "PlaySound(name, flags) -> play_sound_event(name, flags);"] fn PlaySound (soundName : * mut crate :: c_str , flags : cModel :: Behavior :: SoundEventFlags) -> i32 = 0x3d0d9ae0f663aab6);
    ghidra_func ! (# [deprecated = "PlaySoundByHash(hash, flags) -> play_sound_by_hash(hash, flags);"] fn PlaySoundByHash (soundHash : u32 , flags : cModel :: Behavior :: SoundEventFlags) -> u32 = 0xab394f61d30fac13);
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
    ghidra_func ! (# [deprecated = "PlayerInventory_CountOwnedWeapons(inv) -> owned_weapon_count(); // (gameext/inventory/items.rs)"] fn PlayerInventory_CountOwnedWeapons (this_ptr : * mut * mut Hw :: SaveData :: PlayerData) -> i32 = 0xb79015e1e8cbbdfe);
    ghidra_func ! (# [deprecated = "PlayerInventory_GetUnlockedHackingStageId(&mut inv.player_data_0x0, stage_index) -> inv.unlocked_hacking_stage_id(stage_index); // (gameext/player/player_chips.rs)"] fn PlayerInventory_GetUnlockedHackingStageId (this : * mut * mut Hw :: SaveData :: PlayerData , stageIndex : u32) -> i32 = 0xb8423db6ac08b210);
    ghidra_func ! (# [deprecated = "PlayerInventory_HasMultipleChipsEquippedInSet(&mut inv, chip_id, set_idx).get() -> inv.has_multiple_chips_equipped_in_set(chip, set); // (gameext/player/player_chips.rs)"] fn PlayerInventory_HasMultipleChipsEquippedInSet (this : * mut Hw :: SaveData :: PlayerInventoryWithCounters , chip_id : i32 , set_idx : i32) -> BOOL = 0x6f17831e87575262);
    ghidra_func ! (# [deprecated = "PlayerInventory_HasWeapon(inv, weapon) -> has_max_level_weapons_without_cruel_lament(); // (gameext/inventory/items.rs)"] fn PlayerInventory_HasWeapon (player_data : * mut * mut Hw :: SaveData :: PlayerData , weapon_id : Hw :: SaveData :: EWeapon) -> BOOL = 0x58c2c52bc3893782);
    ghidra_func ! (# [deprecated = "PlayerInventory_HasWeaponAtLevel(&mut inv.player_data_0x0, level).get() -> inv.has_weapon_at_level(level); // (gameext/player/player_chips.rs)"] fn PlayerInventory_HasWeaponAtLevel (this : * mut * mut Hw :: SaveData :: PlayerData , level : u32) -> BOOL = 0xc54b1564be961d28);
    ghidra_func ! (# [deprecated = "PlayerInventory_IsArchiveSlotCategoryHeader(&mut inv.player_data_0x0, slot_index) -> inv.is_archive_slot_category_header(slot_index); // (gameext/player/player_chips.rs)"] fn PlayerInventory_IsArchiveSlotCategoryHeader (this : * mut * mut Hw :: SaveData :: PlayerData , slotIndex : u32) -> bool = 0x55c86d0a806a6678);
    ghidra_func ! (# [deprecated = "PlayerInventory_IsFastTravelAvailable(&mut inv.player_data_0x0).get() -> inv.is_fast_travel_available(); // (gameext/player/player_chips.rs)"] fn PlayerInventory_IsFastTravelAvailable (this : * mut * mut Hw :: SaveData :: PlayerData) -> BOOL = 0x38dbd5894b456554);
    ghidra_func ! (# [deprecated = "PlayerInventory_IsHackingStageStatusOne(&mut inv.player_data_0x0, stage_index).get() -> inv.is_hacking_stage_status_one(stage_index); // (gameext/player/player_chips.rs)"] fn PlayerInventory_IsHackingStageStatusOne (this : * mut * mut Hw :: SaveData :: PlayerData , stageIndex : u32) -> BOOL = 0xb2b96e963ae61dd4);
    ghidra_func ! (# [deprecated = "PlayerInventory_UnlockChipStorageExpansion(&mut holder, item).get() -> unlock_chip_storage_expansion(item); // (gameext/inventory/items.rs)"] fn PlayerInventory_UnlockChipStorageExpansion (player_data_holder : * mut * mut Hw :: SaveData :: PlayerData , item_id : cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0x9dfd77d09427fe9c);
    ghidra_func ! (# [deprecated = "PlayerItemManager_AddItem(&mut manager, item, quantity) -> item_manager().add_item(item, quantity);"] fn PlayerItemManager_AddItem (this : * mut Hw :: PlayerItemManager , item_id : cModel :: Behavior :: BAB :: EItemId , quantity : i32) -> BOOL = 0xcb4e0c5b024efca8);
    ghidra_func ! (# [deprecated = "PlayerItemManager_AddItemByName(&mut manager, name, quantity) -> item_manager().add_item_by_name(name, quantity);"] fn PlayerItemManager_AddItemByName (this : * mut Hw :: PlayerItemManager , name : * mut crate :: c_str , quantity : i32) -> BOOL = 0x1bf2a76a58a2043a);
    ghidra_func ! (# [deprecated = "PlayerItemManager_AddMoney(&mut manager, amount) -> manager.add_money(amount);"] fn PlayerItemManager_AddMoney (this : * mut Hw :: PlayerItemManager , amount : i32) -> () = 0x979b2e7a63754ac);
    ghidra_func ! (# [deprecated = "PlayerItemManager_FindItemSlot(&mut manager, item) -> manager.find_item_slot(item); (-1 is None)"] fn PlayerItemManager_FindItemSlot (this : * mut Hw :: PlayerItemManager , item_id : cModel :: Behavior :: BAB :: EItemId) -> i32 = 0x96cc3aaa0fd6841e);
    ghidra_func ! (# [deprecated = "PlayerItemManager_FindNearestFeedItem(&mut mgr, &mut animal, &mut pos, &mut out_h, &mut out_p, &mut out_d).get() -> mgr.find_nearest_feed_item(scene, animal, pos); // (gameext/inventory/items.rs)"] fn PlayerItemManager_FindNearestFeedItem (mgr : * mut Hw :: PlayerItemManager , animal_handle : * mut cModel :: Entity :: EntityHandle , animal_pos : * mut Hw :: cVec3 , out_item_handle : * mut cModel :: Entity :: EntityHandle , out_item_pos : * mut Math :: cVec4 , out_item_id : * mut cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0xbbed5c49997cfa1);
    ghidra_func ! (# [deprecated = "PlayerItemManager_GetItemCount(&mut manager, item) -> item_manager().item_count(item);"] fn PlayerItemManager_GetItemCount (this : * mut Hw :: PlayerItemManager , item_id : cModel :: Behavior :: BAB :: EItemId) -> i32 = 0x1920d282312f1d33);
    ghidra_func ! (# [deprecated = "PlayerItemManager_GetItemCountByName(&mut manager, name) -> manager.item_count_by_name(name);"] fn PlayerItemManager_GetItemCountByName (this : * mut Hw :: PlayerItemManager , name : * mut crate :: c_str) -> i32 = 0x18c1537ddaa37d5d);
    ghidra_func ! (# [deprecated = "PlayerItemManager_HasActiveSetItem(&mut mgr, &mut handle).get() -> mgr.has_active_set_item(handle); // (gameext/inventory/items.rs)"] fn PlayerItemManager_HasActiveSetItem (this : * mut Hw :: PlayerItemManager , item_handle : * mut cModel :: Entity :: EntityHandle) -> BOOL = 0x9133a26661be3466);
    ghidra_func ! (# [deprecated = "PlayerItemManager_IncrementItemGetCount(&mut manager) -> manager.count_item_pickup();"] fn PlayerItemManager_IncrementItemGetCount (this : * mut Hw :: PlayerItemManager) -> () = 0x80b18b5f5cbf0d45);
    ghidra_func ! (# [deprecated = "PositionIsInReadyHighresGrid(&mut pos).get() -> is_position_in_ready_highres_grid(scene, pos); // (gameext/world/map.rs)"] fn PositionIsInReadyHighresGrid (world_pos : * mut Hw :: cVec3) -> BOOL = 0x10bffe991b5f9437);
    ghidra_func ! (# [deprecated = "PreventLastEnemyDeath(&mut game_globals().g_AUTOLOCKON_LIST, &mut enemy, same_enabled_type_only) -> auto_lockon_list().prevent_last_enemy_death(&mut enemy, same_enabled_type_only);"] fn PreventLastEnemyDeath (lockon : * mut cModel :: cModelWork :: Camera :: AutoLockonStruct , em : * mut cModel :: Behavior :: EmBase :: EmBase , same_enabled__type_only : BOOL) -> () = 0xdb0328a773bed4a6);
    ghidra_func ! (# [deprecated = "PrimAtData_InitDefaultBox(&mut box_) -> box_.init_default_box(); // (gameext/world/gad_area.rs)"] fn PrimAtData_InitDefaultBox (self_ : * mut Managers :: Parsing :: Xml :: PrimAtData :: PrimAtHexahedronHigh) -> () = 0x7b10aefc14b1dbe4);
    ghidra_func ! (# [deprecated = "PrimAtData_IsOutside(gai.prim_at_data, &mut point) -> gai.contains_point(&mut point);"] fn PrimAtData_IsOutside (pad : * mut sys :: PrimAtData , pos : * mut Math :: cVec4) -> i32 = 0x8512fc1443600c76);
    ghidra_func ! (fn PrivateVideoCardArray_dtor (this : * mut Hw :: Graphics :: PrivateVideoCardArray) -> () = 0x2c5b36e3927cebc2);
    ghidra_func ! (# [deprecated = "ProjectPointOntoCurve(&mut action, &mut on_curve, &mut point, node_from, node_to) -> action.project_onto_curve(&mut point, node_from, node_to);"] fn ProjectPointOntoCurve (this : * mut hap :: ShootingEnemyCurveAction , outPosition : * mut Math :: cVec4 , point : * mut Math :: cVec4 , nodeFrom : i32 , nodeTo : i32) -> f32 = 0x1ac7894ef07def99);
    ghidra_func ! (# [deprecated = "PromptManager_fade(mgr, white, frames) -> mgr.fade(white, frames); // (gameext/ui/message_windows.rs)"] fn PromptManager_fade (this : * mut UI :: cUIMessageWindowManager , in_out_flag : u32 , id : u32) -> () = 0x268fb4ac1c8ef332);
    ghidra_func ! (# [deprecated = "PromptManager_kill_pod_talk(mgr) -> mgr.kill_pod_talk(); // (gameext/ui/message_windows.rs)"] fn PromptManager_kill_pod_talk (this : * mut UI :: cUIMessageWindowManager) -> () = 0xe63a189d299630d1);
    ghidra_func ! (# [deprecated = "PromptManager_set_default_talk_range(mgr) -> mgr.set_default_talk_range(); // (gameext/ui/message_windows.rs)"] fn PromptManager_set_default_talk_range (this : * mut UI :: cUIMessageWindowManager) -> () = 0xe4e1d5a03aff0aba);
    ghidra_func ! (# [deprecated = "PromptManager_set_talk_range(mgr, range) -> mgr.set_talk_range(range); // (gameext/ui/message_windows.rs)"] fn PromptManager_set_talk_range (this : * mut UI :: cUIMessageWindowManager , talk_range : f32) -> () = 0x4713bc85545e7258);
    ghidra_func ! (# [deprecated = "PuidCall(&mut target, &mut result, crc, &mut args) -> puid.call_command(command, args);"] fn PuidCall (target : * mut hap :: CommandPuid , param_result : * mut i32 , name_crc : hap :: crc , args : * mut hap :: HashedString) -> i32 = 0x544d12ac769882f8);
    ghidra_func ! (# [deprecated = "PuidRef_GetEntity(this, ..) -> this.entity_ptr_raw(..);"] fn PuidRef_GetEntity (ref_illegal : * mut hap :: PuidRef) -> * mut cModel :: Behavior :: Entity = 0x98040caf1afe1377);
    ghidra_func ! (# [deprecated = "Puid_create(&mut puid, code, id) -> let puid = Puid::of(code, id);"] fn Puid_create (out : * mut hap :: Puid , crc : u32 , id : u32) -> () = 0xa24e8197fea101c);
    ghidra_func ! (# [deprecated = "QuatSlerp(&mut out, &mut q0, &mut q1, t) -> out = q0.quat_slerp(q1, t); // (gameext/math/mathext.rs)"] fn QuatSlerp (out_quat : * mut Math :: cVec4 , q0 : * mut Math :: cVec4 , q1 : * mut Math :: cVec4 , t : f32) -> () = 0x3f42c373acfcdd29);
    ghidra_func ! (# [deprecated = "QuatToEuler_NearestTo(&mut out, &mut quat, &mut ref_euler, order) -> out = quat_to_euler_nearest(quat, ref_euler, order); // (gameext/math/mathext.rs)"] fn QuatToEuler_NearestTo (out_euler : * mut Hw :: cVec3 , quat : * mut Math :: cVec4 , ref_euler : * mut Hw :: cVec3 , order : cModel :: cModelWork :: Camera :: EulerOrder) -> () = 0xb7b45a1c4a471b49);
    ghidra_func ! (# [deprecated = "QuaternionFromVectors(&mut out, &mut from, &mut to) -> out = cVec4::quat_from_vectors(from, to); // (gameext/math/mathext.rs)"] fn QuaternionFromVectors (out_quat : * mut Math :: cVec4 , from : * mut Hw :: cVec3 , to : * mut Hw :: cVec3) -> () = 0x4b04a249fcb8dcce);
    ghidra_func ! (# [deprecated = "QueryBehaviorLayoutUserSlotBit(&mut obj, slot) -> obj.query_saved_layout_user_slot_bit(token, slot);"] fn QueryBehaviorLayoutUserSlotBit (obj : * mut cModel :: Behavior :: cObj , bit : i32) -> bool = 0x496abc68f07bfc0a);
    ghidra_func ! (# [deprecated = "QuestManager_canClear(quest_id) -> can_clear(quest_id); // (gameext/quest/api.rs)"] fn QuestManager_canClear (quest_id : u32) -> BOOL = 0xec243a45f34bee4b);
    ghidra_func ! (fn QuestManager_clearQuestItem (quest_id : u32 , state_stage : i32) -> u32 = 0x88bdb28465eb2cf5);
    ghidra_func ! (fn QuestManager_getQuestClearRatePrecice (category : app :: QuestManager :: QuestCategory) -> f32 = 0x87768829f254b3cd);
    ghidra_func ! (fn QuestManager_getQuestClearRateRounded (category : app :: QuestManager :: QuestCategory) -> i64 = 0x198fa1b631c54768);
    ghidra_func ! (fn QuestTranslateSaveState (quest_id : app :: QuestManager :: QuestID) -> app :: QuestManager :: QuestStateValue = 0x858e5f336abe608);
    ghidra_func ! (# [deprecated = "RandomRange_Init(&mut range, max, min) -> range = RandomRange::rolled(max, min);"] fn RandomRange_Init (range : * mut cModel :: Behavior :: EmBase :: RandomRange , max : f32 , min : f32) -> * mut cModel :: Behavior :: EmBase :: RandomRange = 0x14de91c6f7f9fec2);
    ghidra_func ! (# [deprecated = "RandomRange_Roll(&mut range, seed_offset) -> range.roll(seed_offset);"] fn RandomRange_Roll (range : * mut cModel :: Behavior :: EmBase :: RandomRange , seedOffset : i32) -> () = 0x40ebd7f17e5478c8);
    ghidra_func ! (# [deprecated = "Raycast(&mut out, &mut start, &mut end, &mut param) -> raycast_param(scene, start, end, param);"] fn Raycast (out_hit : * mut Fw :: Matrix4x4Ext , start_pos : * mut Hw :: cVec3 , end_pos : * mut Hw :: cVec3 , rtp : * mut Fw :: RaytraceParam) -> BOOL = 0xe70498a49b0e3fd1);
    ghidra_func ! (# [deprecated = "RefreshUnlockedTutorialList() -> game_globals().refresh_unlocked_tutorials();"] fn RefreshUnlockedTutorialList () -> BOOL = 0x75270e10eb582e48);
    ghidra_func ! (fn ReleaseBlitResources (blit : * mut Hw :: cGfxBlitResources) -> () = 0xd286df2c575d9088);
    ghidra_func ! (# [deprecated = "ReleaseMetaParamHandle(&mut handle) -> drop(edit);"] fn ReleaseMetaParamHandle (handle : * mut hap :: MetaParamHandle) -> () = 0x715e67b751179333);
    ghidra_func ! (fn RenderBloomChain (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , bloom_textures : * mut Hw :: Graphics :: cTargetTexture , texture : * mut Hw :: Graphics :: cTargetTexture) -> () = 0x2f03762a7334b541);
    ghidra_func ! (# [deprecated = "RequestCameraShake(&mut g_CameraShakeState, amplitude, period, duration, decay, priority) -> CameraShake { amplitude, period, duration, decay, priority }.request(scene); // returns false where the raw call returns null (gameext/camera/camera_shake.rs)"] fn RequestCameraShake (state : * mut cModel :: cModelWork :: Camera :: CameraShakeGlobalState , amplitude : f32 , period : f32 , duration : f32 , decay : f32 , priority : i8) -> * mut cModel :: cModelWork :: Camera :: cCameraShakeAxis = 0x1eb0ac69012689a2);
    ghidra_func ! (# [deprecated = "RequestCameraShakePulse(&mut g_CameraShakeState, &mut offset, &mut rotation, priority) -> request_camera_shake_pulse(scene, offset, rotation, priority); // returns false where the raw call returns null (gameext/camera/camera_shake.rs)"] fn RequestCameraShakePulse (state : * mut cModel :: cModelWork :: Camera :: CameraShakeGlobalState , position_offset : * mut Hw :: cVec3 , rotation : * mut Hw :: cVec3 , priority : i8) -> * mut cModel :: cModelWork :: Camera :: cCameraShakeAxis = 0xcb46fa81f7f04712);
    ghidra_func ! (# [deprecated = "RequestCursorLock(lock as i32) -> input.request_cursor_lock(lock);"] fn RequestCursorLock (lock : i32) -> () = 0x7587bea46f92f8d3);
    ghidra_func ! (# [deprecated = "RequestEventSkip() -> EventSystemMut::of(scene).request_event_skip(); // (gameext/event/mod.rs)"] fn RequestEventSkip () -> () = 0xede5a1ae3c164ae0);
    ghidra_func ! (# [deprecated = "RequestLoadSaveFromSlotIndex(slot) -> request_load_save_slot(slot); // (gameext/progress/save/files.rs)"] fn RequestLoadSaveFromSlotIndex (slot : Hw :: SaveData :: SaveSlot) -> () = 0xe05f6e7fe923da1a);
    ghidra_func ! (# [deprecated = "RequestMapGridLoad(slot, grid_id, pos) -> request_grid(scene, slot, grid_id, pos);"] fn RequestMapGridLoad (slot_index : i32 , grid_id : i32 , spawn_pos : * mut Math :: cVec4) -> BOOL = 0xb7ee2c3079274ac3);
    ghidra_func ! (# [deprecated = "RequestMenuTab(tab) -> request_menu_tab(tab); // (gameext/ui/menu_tabs.rs)"] fn RequestMenuTab (tab : UI :: MainMenuTabs :: MainMenuTab) -> () = 0xb564732464122490);
    ghidra_func ! (# [deprecated = "RequestShowCursor(show as i32) -> input.request_cursor_visible(show);"] fn RequestShowCursor (show : i32) -> () = 0xdda5c5ddbbd1d903);
    ghidra_func ! (# [deprecated = "RequestSlotRewrite() -> request_slot_rewrite();"] fn RequestSlotRewrite () -> () = 0x4a312af49fdd7ebe);
    ghidra_func ! (# [deprecated = "RequestTalkMark(&mut handle, blocked) -> handle.request_talk_mark(scene, blocked.get()); // (gameext/ui/head_icon.rs)"] fn RequestTalkMark (entity : * mut cModel :: Entity :: EntityHandle , blocked : BOOL) -> () = 0xb3c41e1683b5ee47);
    ghidra_func ! (fn ResetCamera (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0xe7dd9677444deed5);
    ghidra_func ! (# [deprecated = "ResetShootingGuns(&mut em) -> em.reset_shooting_guns();"] fn ResetShootingGuns (em : * mut cModel :: Behavior :: EmBase :: EmBase) -> () = 0xb4d871eabd52d355);
    ghidra_func ! (# [deprecated = "ResolveBoxDropReward(&mut reward, box_kind, item_table, &mut pos).get() -> roll_box_drops(scene, box_kind, item_table, pos); // Some(DropRoll { items, gold, exp }) for TRUE; the wrapper prefills the item slots (gameext/inventory/box_rewards.rs)"] fn ResolveBoxDropReward (result : * mut UI :: RewardData , obj_id : app :: Enums :: eObj , item_table : u32 , drop_pos : * mut Hw :: cVec3) -> BOOL = 0x70a20b61f45cef5f);
    ghidra_func ! (# [deprecated = "ResolveEnemyDropReward(&mut reward, &mut enemy).get() -> roll_enemy_drops(scene, &mut enemy); // Some(DropRoll { items, gold, exp }) for TRUE; the wrapper prefills the item slots and returns None while no character is played, where the raw call reads a null player (gameext/world/world_items.rs)"] fn ResolveEnemyDropReward (result : * mut UI :: RewardData , enemy : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> BOOL = 0x73e7ae2b1ce4644e);
    ghidra_func ! (# [deprecated = "RollWeaponDamage(base) -> roll_weapon_damage(scene, base); // (gameext/player/weapon.rs)"] fn RollWeaponDamage (this : * mut cModel :: Behavior :: BAB :: WeaponParamTable , weaponID : i32) -> i32 = 0x1d86c12677f27039);
    ghidra_func ! (# [deprecated = "RoomLightWork_Init(light) -> light.init(); // (gameext/light_manager/runtime_lights.rs)"] fn RoomLightWork_Init (this : * mut Hw :: Texture :: RoomLightWork) -> () = 0x61d920250d8b2349);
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
    ghidra_func ! (# [deprecated = "SeqDataWrapper_GetFlagArgs(&mut seq, out_args.as_mut_ptr(), max_args, arg_index) -> seq.flag_args_at(&mut out_args, arg_index); // (gameext/animations/attacks.rs)"] fn SeqDataWrapper_GetFlagArgs (seq_table : * mut Animation :: SeqDataWrapper , out_args : * mut i16 , max_args : i32 , arg_index : i32) -> i32 = 0x95912fb26017e063);
    ghidra_func ! (# [deprecated = "SeqDataWrapper_GetFlags(&mut seq, flag_index) -> seq.flags_at(flag_index); // (gameext/animations/attacks.rs)"] fn SeqDataWrapper_GetFlags (seq_table : * mut Animation :: SeqDataWrapper , flag_index : u32) -> u32 = 0xc876a3e34a3e8bf4);
    ghidra_func ! (# [deprecated = "SetAllUsersVibrationEnabled(enabled as i32) -> input.set_vibration_enabled(enabled);"] fn SetAllUsersVibrationEnabled (enabled : i32) -> i32 = 0xce6984fc04efaec4);
    ghidra_func ! (# [deprecated = "SetCursorClientPos(x, y) -> input.move_cursor_to(x, y);"] fn SetCursorClientPos (x : f32 , y : f32) -> () = 0x17d0e313e4e1640e);
    ghidra_func ! (# [deprecated = "SetGameDifficulity(difficulty) -> set_game_difficulty(scene, difficulty); // (gameext/progress/save.rs)"] fn SetGameDifficulity (difficulty : app :: Enums :: Difficulty) -> () = 0x92420882c97ed52b);
    ghidra_func ! (# [deprecated = "SetHapSaveStatePoint(buf) -> restore_hap_state(scene, text);"] fn SetHapSaveStatePoint (pSaveText : * mut lib :: tr :: DocumentNode :: StreamBuffer) -> () = 0x60e2db706c7835c5);
    ghidra_func ! (fn SetItemIconRefFlag (cache : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12] , item_id : u32 , flag : u32) -> () = 0xf54ecf3f962cb0aa);
    ghidra_func ! (# [deprecated = "SetManualFilterOverride(&mut gad, filter, secs) -> gad.set_manual_filter_override(scene, filter, secs);"] fn SetManualFilterOverride (this : * mut Hw :: GadManager , filter : UI :: HackingFilter , transitionTime : f32) -> () = 0x3e796e310779332);
    ghidra_func ! (# [deprecated = "SetMapFilter(&mut map_filter, cstr_name, suspend) -> map_filter.set_filter(c\"Name\", suspend);"] fn SetMapFilter (mf : * mut sys :: MapFilter , filterName : * mut crate :: c_str , suspend : BOOL) -> () = 0xb80ea1de44056c54);
    ghidra_func ! (# [deprecated = "SetMinimapZoomScale(scale) -> MinimapMut::of(scene).set_zoom_scale(scale);"] fn SetMinimapZoomScale (scale : f32) -> () = 0x213111a37f8f133);
    ghidra_func ! (# [deprecated = "SetPadVibrationRunning(running as i32) -> input.set_vibration_running(running);"] fn SetPadVibrationRunning (running : i32) -> () = 0xe8fdefc057b68654);
    ghidra_func ! (fn SetPinnedItemThumbnail (cache : * mut [cModel :: Behavior :: BAB :: ItemIconCache ; 12] , item_id : u32) -> () = 0x89d296854838ad2a);
    ghidra_func ! (# [deprecated = "SetSomeSaveFlagConditionally(null_mut(), name) -> unlock_fast_travel(scene, codename); // (gameext/hap/fast_travel.rs)"] fn SetSomeSaveFlagConditionally (this : * mut UI :: PauseMapManager , flag_name : * mut crate :: c_str) -> () = 0xad445a82f707d3bd);
    ghidra_func ! (# [deprecated = "SetSoundFloorMaterial(handle, mat) -> set_sound_floor_material(handle, mat); // (gameext/audio/sound.rs)"] fn SetSoundFloorMaterial (sound_handle : u32 , packed_floor_material : u32) -> BOOL = 0xaa0591346e870ce);
    ghidra_func ! (# [deprecated = "renamed to Sound_SetGlobalRTPC"] fn SetSoundVolume_1 (name : * mut crate :: c_str , volume : f32) -> () = 0x37c31e45eaec1e92);
    ghidra_func ! (# [deprecated = "SetUserVibration(user, motor, start, end, frames) -> start_vibration(input, user, motor, start, end, frames); // motor: VibrationMotor; needs &mut impl CanWriteInput"] fn SetUserVibration (user_index : u32 , motor : i32 , start_strength : f32 , end_strength : f32 , frames : i32) -> BOOL = 0xf9517f2fa8c1e444);
    ghidra_func ! (# [deprecated = "SetWeaponLevel(&mut game_globals().P_PLAYER_INVENTORY, weapon_id, level) -> set_weapon_level(weapon_id, level);"] fn SetWeaponLevel (player_data_ptr : * mut * mut Hw :: SaveData :: PlayerData , weaponId : i32 , level : i32) -> () = 0x2f272b262c4cc739);
    ghidra_func ! (# [deprecated = "SetZoneFilter(zone_no, name, suspend) -> set_zone_filter(scene, zone_no, name, suspend.get());"] fn SetZoneFilter (zoneNo : i32 , GAName : * mut crate :: c_str , suspend : BOOL) -> () = 0xc3671d680561894);
    ghidra_func ! (# [deprecated = "Settings_CameraPursuitSpeed() -> camera_pursuit_speed_scale(); // (gameext/camera/ccameragameext.rs)"] fn Settings_CameraPursuitSpeed () -> f32 = 0xfa71cb6677f1430a);
    ghidra_func ! (# [deprecated = "Settings_GetCamRel_7() -> camera_auto_enemy_tracking_enabled(); // (gameext/camera/ccameragameext.rs)"] fn Settings_GetCamRel_7 () -> i32 = 0x21750bb82c204d15);
    ghidra_func ! (# [deprecated = "Settings_GetCamRel_8() -> camera_vertical_auto_adjust_scale(); // (gameext/camera/ccameragameext.rs)"] fn Settings_GetCamRel_8 () -> f32 = 0xff2c6c3c14ad8b8d);
    ghidra_func ! (# [deprecated = "Settings_GetCamRel_9_Horizontal_auto_adjust() -> camera_horizontal_auto_adjust_scale(); // (gameext/camera/ccameragameext.rs)"] fn Settings_GetCamRel_9_Horizontal_auto_adjust () -> f32 = 0x874bffea23dc32ad);
    ghidra_func ! (# [deprecated = "ShaderStruct2_AssignShaderPair(&mut ss2, vs, ps) -> ss2.assign_pair(\"vs_name\", \"ps_name\"); // ss2.assign(\"name\") when both match; ss2.assign_handles(&mut vs, &mut ps) / ss2.assign_vertex_of(&mut other, &mut ps) for built shaders"] fn ShaderStruct2_AssignShaderPair (desc : * mut cModel :: cModelWork :: ShaderStruct2 , vs : * mut * mut () , ps : * mut * mut ()) -> i32 = 0x8623e93eaf8a24b9);
    ghidra_func ! (fn ShortcutPlayableUI_cItemShortcutItem_EndAnim (this : * mut UI :: cItemShortcutItem , param_2 : i32 , param_3 : i32) -> () = 0xef6bcd397cf5e2dd);
    ghidra_func ! (fn ShortcutPlayableUI_cItemShortcut_useSelectedItem (this : * mut UI :: cItemShortcut) -> () = 0x93cfd01424be628f);
    ghidra_func ! (# [deprecated = "ShowMovementTutorialUI(id) -> count_tutorial_frame(id);"] fn ShowMovementTutorialUI (id : i32) -> () = 0x7f3b454206fca650);
    ghidra_func ! (# [deprecated = "SkillParams_GetSecondValueBySkill(&mut params, skill_id) -> params.second_value_by_skill(skill_id); // (gameext/player/player_chips.rs)"] fn SkillParams_GetSecondValueBySkill (skillParams : * mut cModel :: SkillParams , skillID : i32) -> i32 = 0x87aab82d88901e25);
    ghidra_func ! (# [deprecated = "SkillParams_GetTypeFlagById(&mut params, skill_id) -> params.type_flag_by_id(skill_id); // (gameext/player/player_chips.rs)"] fn SkillParams_GetTypeFlagById (this : * mut cModel :: SkillParams , skill_id : i32) -> i32 = 0x9b14171a980d8bac);
    ghidra_func ! (# [deprecated = "SkillParams_GetValueBySkill(&mut params, skill_id) -> params.value_by_skill(skill_id); // (gameext/player/player_chips.rs)"] fn SkillParams_GetValueBySkill (skillParams : * mut cModel :: SkillParams , skillID : i32) -> i32 = 0xaa8f44ac7b823df5);
    ghidra_func ! (# [deprecated = "SkillParams_getSkillValueByLevel(&mut params, id, level) -> params.value_at_level(id, level); // (gameext/player/player_chips.rs)"] fn SkillParams_getSkillValueByLevel (skillParams : * mut cModel :: SkillParams , ID : i32 , levelIndex : i32) -> i32 = 0x3ac5dcd10ed6a227);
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
    ghidra_func ! (# [deprecated = "Sound_AcquireEventStateRef(param_id) -> unsafe { sound_param.acquire_event_state_ref() }; // (gameext/event/scene_data.rs)"] fn Sound_AcquireEventStateRef (sound_id : i32) -> BOOL = 0xc6bb8901ddc93353);
    ghidra_func ! (# [deprecated = "Sound_GetEffectVolume() -> live_volumes(&scene).sound_effects; // (gameext/audio/volume.rs)"] fn Sound_GetEffectVolume () -> f32 = 0x656abeb5223a19);
    ghidra_func ! (# [deprecated = "Sound_GetIdFromHash(hash) >= 0 -> knows_sound_hash(hash); (from a name: knows_sound_event(name))"] fn Sound_GetIdFromHash (hash : u32) -> i32 = 0xfd59b6b01a95eadf);
    ghidra_func ! (# [deprecated = "Sound_GetMusicVolume() -> live_volumes(&scene).music; // (gameext/audio/volume.rs)"] fn Sound_GetMusicVolume () -> f32 = 0x612596ad2fa7f989);
    ghidra_func ! (# [deprecated = "Sound_GetVoiceVolume() -> live_volumes(&scene).voice; // (gameext/audio/volume.rs)"] fn Sound_GetVoiceVolume () -> f32 = 0xebdf953a189c86e9);
    ghidra_func ! (# [deprecated = "Sound_InitBgmEnv() -> init_bgm_env(scene); // (gameext/audio/sound.rs)"] fn Sound_InitBgmEnv () -> () = 0x6c818f1c6229e294);
    ghidra_func ! (# [deprecated = "Sound_SetSourceWorldPosition(handle, &mut position) -> sound.set_position(scene, position); // for a sound WorldSound::play started (gameext/audio/world_sound.rs)"] fn Sound_SetSourceWorldPosition (handle : u32 , position : * mut Math :: cVec4) -> () = 0x182a076c0804452a);
    ghidra_func ! (# [deprecated = "Sound_StopEvent(handle, fade_frames) -> sound.stop(scene, fade_frames); // fade clamped to 0..=1_000_000 frames, NaN = 0 (gameext/audio/world_sound.rs)"] fn Sound_StopEvent (handle : u32 , fade_frames : f32) -> () = 0x68855bc718e0bde7);
    ghidra_func ! (# [deprecated = "SpawnDropItem(item, &mut source).get() -> spawn_drop_item(scene, item, &mut source);"] fn SpawnDropItem (item : cModel :: Behavior :: BAB :: EItemId , source : * mut cModel :: Behavior :: BAB :: BehaviorAppBase) -> BOOL = 0x30c455c270192495);
    ghidra_func ! (# [deprecated = "SpawnHitEffectOnSocket(&mut behav, socket, &mut container, est_id, &mut pos, &mut dir, flags, roll) -> behav.spawn_hit_effect_on_socket(socket, container, est_id, pos, dir, flags, roll); // (gameext/object/behaviorext.rs)"] fn SpawnHitEffectOnSocket (behav : * mut cModel :: Behavior :: Behavior , socket : * mut Effect :: ParticleSocket , pair : * mut Effect :: EffectContainerId , est_id : i32 , pos : * mut Hw :: cVec3 , dir : * mut Hw :: cVec3 , flags : u32 , roll : f32) -> () = 0xea153ea9a2d33ab4);
    ghidra_func ! (# [deprecated = "SpawnHitEffectOnSocketById(&mut behav, socket, source_id, est_id, &mut pos, &mut dir, flags, roll) -> behav.spawn_hit_effect_on_socket_by_id(socket, source_id, est_id, pos, dir, flags, roll); // (gameext/object/behaviorext.rs)"] fn SpawnHitEffectOnSocketById (behav : * mut cModel :: Behavior :: Behavior , socket : * mut Effect :: ParticleSocket , source_id : i32 , est_id : i32 , pos : * mut Hw :: cVec3 , dir : * mut Hw :: cVec3 , flags : u32 , roll : f32) -> () = 0x4dd00096f38f103e);
    ghidra_func ! (fn SpawnManager_CreateEntity (this : * mut cModel :: Entity :: SceneEntitySystem , spawn_params : * mut cModel :: Entity :: EntitySpawnParams) -> * mut cModel :: Behavior :: Entity = 0x564133f49a417d6c);
    ghidra_func ! (# [deprecated = "SpawnManager_FindEntityByObjectIdExcluding(&mut sys, id, exclude) -> sys.find_entity_by_obj_id(scene, id, exclude);"] fn SpawnManager_FindEntityByObjectIdExcluding (this : * mut cModel :: Entity :: SceneEntitySystem , objID : app :: Enums :: eObj , exclude : * mut cModel :: Behavior :: Entity) -> * mut cModel :: Behavior :: Entity = 0x99457909f8bbd2a0);
    ghidra_func ! (# [deprecated = "SpawnManager_SpawnEntityEx(&mut g_SceneEntitySystem, name, index, data) -> SceneEntitySystem::spawn_entity(c\"Name\", obj_id, &mut spawn_data) for the Entity; spawn_entity_ex(&fallback_pos, name, index, Option<SpawnData>) when you want the cObj placed at a fallback position;"] fn SpawnManager_SpawnEntityEx (this : * mut cModel :: Entity :: SceneEntitySystem , classBehaviorName : * mut crate :: c_str , classBehaviorID : app :: Enums :: eObj , spawnData : * mut cModel :: Entity :: SpawnData) -> * mut cModel :: Behavior :: Entity = 0x539a34bdef401a17);
    ghidra_func ! (# [deprecated = "SpawnShootingBullet(&mut em, &mut dir, &mut offset, speed_scale, shooter, muzzle_parts_no) -> em.spawn_shooting_bullet(&mut dir, &mut offset, speed_scale, shooter, muzzle_parts_no); (shooter: Option<&mut EmBase>)"] fn SpawnShootingBullet (em : * mut cModel :: Behavior :: EmBase :: EmBase , dir : * mut Math :: cVec4 , offset : * mut Math :: cVec4 , speedScale : f32 , shooter : * mut cModel :: Behavior :: EmBase :: EmBase , muzzlePartsNo : i32) -> () = 0x9b14e323c0ad9a02);
    ghidra_func ! (# [deprecated = "SpawnShootingBulletBurst(&mut em, &mut dir, &mut offset, BOOL::from(linked), speed_scale) -> em.spawn_shooting_bullet_burst(&mut dir, &mut offset, linked, speed_scale);"] fn SpawnShootingBulletBurst (em : * mut cModel :: Behavior :: EmBase :: EmBase , dir : * mut Math :: cVec4 , offset : * mut Math :: cVec4 , linked : BOOL , speedScale : f32) -> () = 0xbdd6569c3630ab37);
    ghidra_func ! (fn SpawnSystemDialog (param_1 : i32 , param_2 : u32 , title : * mut crate :: c_wstr , body : * mut crate :: c_wstr , dialog__type : i32) -> i32 = 0x7da9b293ec15b1cf);
    ghidra_func ! (# [deprecated = "SquaredEuclidianDistance(&mut a, &mut b) -> a.squared_distance_to(&b);"] fn SquaredEuclidianDistance (vec1 : * mut Hw :: cVec3 , vec2 : * mut Hw :: cVec3) -> f32 = 0xef1ae6dc488b55db);
    ghidra_func ! (# [deprecated = "SquaredEuclidianDistanceXZ(&mut a, &mut b) -> a.squared_distance_xz(&b); // (gameext/math/mathext.rs)"] fn SquaredEuclidianDistanceXZ (a : * mut Hw :: cVec3 , b : * mut Hw :: cVec3) -> f32 = 0xbbfce04bb447604b);
    ghidra_func ! (# [deprecated = "StateMachineNodeArray_ExitAndTickAllNodes(&mut arr, &mut ctx) -> arr.exit_and_tick_all_nodes(ctx); // (gameext/object/behaviorext.rs)"] fn StateMachineNodeArray_ExitAndTickAllNodes (this : * mut cModel :: Behavior :: StateMachine :: StateMachineNodeArray , ctx : * mut cModel :: Behavior :: StateMachine :: StateMachineContext) -> BOOL = 0xe8eca19ca669423b);
    ghidra_func ! (# [deprecated = "StateMachineNodeArray_HasState(nodes, state_id) -> nodes.has_state(state_id); // or npc.is_in_state(state) (gameext/object/behaviorext.rs, NPC.rs)"] fn StateMachineNodeArray_HasState (nodes : * mut cModel :: Behavior :: StateMachine :: StateMachineNodeArray , state_id : i32) -> BOOL = 0xe58a99ea133336a9);
    ghidra_func ! (# [deprecated = "StateMachineNode_PropagateUpdateToChildren(&mut node, &mut context) -> node.propagate_update_to_children(&mut context);"] fn StateMachineNode_PropagateUpdateToChildren (this : * mut cModel :: Behavior :: StateMachine :: StateMachineNode , context : * mut cModel :: Behavior :: StateMachine :: StateMachineContext) -> BOOL = 0x80b61118ca523fdb);
    ghidra_func ! (# [deprecated = "StopUserVibration(user) -> stop_vibration(input, user); // needs &mut impl CanWriteInput (gameext/input/vibration.rs)"] fn StopUserVibration (user_index : u32) -> i32 = 0x2998c0ac1d1bca8f);
    ghidra_func ! (fn StoreLayoutStateFloat (model : * mut cModel :: cModel , name : * mut crate :: c_str , value : * mut f32) -> bool = 0x5f874e145e95b86f);
    ghidra_func ! (# [deprecated = "Str_AnsiToUtf8Length(text, 0, 1, null) + Str_AnsiToUtf8(dest, len, text, 0, 1, &mut g_GraphicWorkHeap) -> text.ansi_to_utf8();"] fn Str_AnsiToUtf8 (dest : * mut crate :: c_str , dest_size : u64 , text : * mut crate :: c_str , text_len : u64 , null_terminate : i32 , heap : * mut Hw :: cHeapInfo) -> u64 = 0xa350a6c94c61b75d);
    ghidra_func ! (# [deprecated = "Str_AnsiToUtf8Length(text, 0, 1, null) + Str_AnsiToUtf8(dest, len, text, 0, 1, &mut g_GraphicWorkHeap) -> text.ansi_to_utf8();"] fn Str_AnsiToUtf8Length (text : * mut crate :: c_str , text_len : u64 , null_terminate : i32 , heap : * mut Hw :: cHeapInfo) -> u64 = 0xb4f28035c1827e22);
    ghidra_func ! (# [deprecated = "TestWinFocusFlags(mask) -> test_win_focus_flags(mask); // window_close_requested() for WIN_FOCUS_CLOSE_REQUESTED"] fn TestWinFocusFlags (mask : Hw :: WinFocusFlags) -> Hw :: WinFocusFlags = 0xb785da4ea3c430d9);
    ghidra_func ! (# [deprecated = "TextureResourceTree_Insert(&mut manager.m_pRoot, bank) -> manager.link(bank); (flat list + tree + dirty flag, caller holds m_Lock)"] fn TextureResourceTree_Insert (root : * mut * mut Hw :: Texture :: cTextureResource , node : * mut Hw :: Texture :: cTextureResource) -> BOOL = 0x477eb01a7a1e281a);
    ghidra_func ! (# [deprecated = "ToggleBehaviorLayoutUserSlotBit(&mut obj, slot, value) -> obj.set_saved_layout_user_slot_bit(token, slot, value);"] fn ToggleBehaviorLayoutUserSlotBit (this : * mut cModel :: Behavior :: cObj , slot : u32 , value : bool) -> bool = 0x554a693a220a2612);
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
    ghidra_func ! (# [deprecated = "UIEtcHudManager_AddTargetIcon(&mut handle) -> handle.request_target_icon(ui); // (gameext/ui/etc_hud.rs)"] fn UIEtcHudManager_AddTargetIcon (handle : * mut cModel :: Entity :: EntityHandle) -> () = 0x39d6c12e8de7d443);
    ghidra_func ! (# [deprecated = "UIEtcHudManager_CanShowFloatingNumber(mgr, &mut handle, max_dist).get() -> mgr.can_show_floating_number(handle, max_dist); // (gameext/ui/etc_hud.rs)"] fn UIEtcHudManager_CanShowFloatingNumber (mgr : * mut UI :: UIEtcHudManager , handle : * mut cModel :: Entity :: EntityHandle , max_distance : f32) -> BOOL = 0xa7632f1505dae346);
    ghidra_func ! (# [deprecated = "UIGlobalFilterData_EnableFilterByFlag(&mut ugfd, level) -> set_ui_glitch_level(level); // 0, 1 or 2 select a level, any other value clears (gameext/ui/global_filter.rs)"] fn UIGlobalFilterData_EnableFilterByFlag (this : * mut UI :: UIGlobalFilterData , flag : i32) -> () = 0xcffdacdd7b53d589);
    ghidra_func ! (# [deprecated = "UIGlobalFilterData_ResetFilter(&mut ugfd, overlay) -> set_ui_overlay(overlay); // 0 to 3 show an overlay, any other value removes it (gameext/ui/global_filter.rs)"] fn UIGlobalFilterData_ResetFilter (ugfd : * mut UI :: UIGlobalFilterData , filter__type : i32) -> () = 0xd218d5a635c498a4);
    ghidra_func ! (# [deprecated = "UIHud_SetEntityMarkerMode(&mut handle, enabled) -> handle.set_hud_marker_mode(ui, enabled.get());"] fn UIHud_SetEntityMarkerMode (handle : * mut cModel :: Entity :: EntityHandle , mode : BOOL) -> () = 0xbdee06da77640c1c);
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
    ghidra_func ! (# [deprecated = "UIPhaseEventList_ShowSubtitle(&mut list, weak) -> list.show_subtitle(weak.get()); // (gameext/ui/subtitles.rs)"] fn UIPhaseEventList_ShowSubtitle (this : * mut UI :: UIPhaseEventList , weak : BOOL) -> () = 0xdfb3887c821e03d3);
    ghidra_func ! (# [deprecated = "UIPlHudManager_QueueGoldNotice(gold) -> show_gold_notice(ui, gold); // the wrapper does nothing for gold <= 0 (gameext/ui/item_notice.rs)"] fn UIPlHudManager_QueueGoldNotice (gold : i32) -> () = 0x3b81073b8cee9a97);
    ghidra_func ! (fn UIReadRequest_Begin (platform : UI :: UIReadPlatform , locale : i32) -> i32 = 0x34dbc1838ec3c0b2);
    ghidra_func ! (fn UIReadRequest_Commit () -> () = 0xa70c2444363b3012);
    ghidra_func ! (fn UIReadRequest_IsPending () -> bool = 0xc7b34322d851ebf2);
    ghidra_func ! (# [deprecated = "UIReadRequest_RequestLoadByIndex(index, heap, vram) -> request.load(name) into the UI heaps, or request.keep(&archive) with its own heaps; request from UiArchiveReads::of(scene).begin() (commits when dropped) or .building() (the engine's own)"] fn UIReadRequest_RequestLoadByIndex (index : i64 , heap : * mut Hw :: cHeapInfo , vram : * mut Hw :: cHeapInfo) -> () = 0xed6fd46a6ff10082);
    ghidra_func ! (# [deprecated = "UIRenderShopTitelHash(g_UICoreMenuItemBg as *mut UIRootElement, text, msg_bank, enable as u32) -> bg.render_shop_title(text, msg_bank, enable);"] fn UIRenderShopTitelHash (this : * mut UI :: UIRootElement , text : hap :: crc , msg_bank : i32 , enable_children : u32) -> () = 0x16b590787dce5d79);
    ghidra_func ! (# [deprecated = "UISettingsMenuManager_ApplyOption(&mut menu, option_id) -> menu.apply_option(option_id); // (gameext/ui/options_menu.rs)"] fn UISettingsMenuManager_ApplyOption (this : * mut app :: UISettingsMenuManager , option_id : UI :: OptionId) -> () = 0x72672454c3b610c4);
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
    ghidra_func ! (# [deprecated = "Vec3_AngleBetween(&mut a, &mut b) -> a.unit_angle_between(&b); // assumes unit vectors (gameext/math/mathext.rs)"] fn Vec3_AngleBetween (a : * mut Hw :: cVec3 , b : * mut Hw :: cVec3) -> f32 = 0x7e77f2a6ec23c114);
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
    ghidra_func ! (fn _free_base (block : * mut ()) -> () = 0x1cff9ac6116b49c2);
    ghidra_func ! (fn _purecall () -> () = 0x3fadb051d8263637);
    ghidra_func ! (# [deprecated = "acquireItem(item, BOOL::from(n), BOOL::from(s), BOOL::from(d), u32::from(f)).get() -> acquire_item(item, n, s, d, f); // (gameext/inventory/items.rs)"] fn acquireItem (itemID : cModel :: Behavior :: BAB :: EItemId , showNotification : BOOL , playSound : BOOL , allowGroundDrop : BOOL , forceDropFlag : u32) -> BOOL = 0xf20f219c9bfede16);
    ghidra_func ! (fn addPlayerExp (mutex : * mut sys :: ResourceMutex , exp : i32 , isQuestReward : i32) -> () = 0xaa717ed758147302);
    ghidra_func ! (# [deprecated = "allocate(&mut chi, size, align, 0) -> chi.alloc(size, align);"] fn allocate (heap : * mut Hw :: cHeapInfo , size : u64 , align : i64 , allocMode : i32) -> * mut () = 0xae5072b90607b741);
    ghidra_func ! (fn app_EntityGet_get__type_id () -> lib :: TypeId = 0x7039156524ec72a8);
    ghidra_func ! (# [deprecated = "app_EntityLayout_GetByID(id) -> EntityLayout::from_id(id);"] fn app_EntityLayout_GetByID (ID : u32) -> * mut app :: EntityLayout = 0xdab9f187492a0353);
    ghidra_func ! (# [deprecated = "app_EntityLayout_GetState(&mut layout) -> layout.state();"] fn app_EntityLayout_GetState (this : * mut app :: EntityLayout) -> hap :: LayoutState = 0x4d470784a288c70e);
    ghidra_func ! (# [deprecated = "app_EntityLayout_QueryUserSlot(&mut layout, slot) -> layout.user_slot(slot); // (gameext/entity/layout.rs)"] fn app_EntityLayout_QueryUserSlot (this : * mut app :: EntityLayout , slot : u32) -> bool = 0x30444521517b6e51);
    ghidra_func ! (# [deprecated = "app_EntityLayout_ToggleUserSlot(&mut layout, slot, enable) -> layout.set_user_slot(slot, enable); // (gameext/entity/layout.rs)"] fn app_EntityLayout_ToggleUserSlot (this : * mut app :: EntityLayout , slot : u32 , enable : bool) -> () = 0x21bc3063aebbcde3);
    ghidra_func ! (fn app_EntityLayout_ctor (this : * mut app :: EntityLayout , owner : * mut hap :: Actions :: Mixins :: EntityLayout :: EntityLayoutsMixin) -> * mut app :: EntityLayout = 0x7985e2db7be59e81);
    ghidra_func ! (# [deprecated = "app_EntityLayout_get_by_scene_id(id) -> EntityLayout::from_scene_id(id);"] fn app_EntityLayout_get_by_scene_id (scene_id : u32) -> * mut app :: EntityLayout = 0xc9b2f546795671de);
    ghidra_func ! (# [deprecated = "app_EntityLayout_has_save_bit(&mut layout) -> layout.has_save_bit(); // (gameext/entity/layout.rs)"] fn app_EntityLayout_has_save_bit (this : * mut app :: EntityLayout) -> bool = 0x3146a112f801d1d2);
    ghidra_func ! (fn app_Puid_Read (this : * mut hap :: Puid , archive : * mut lib :: Archive) -> bool = 0x5cc88fc2b9663811);
    ghidra_func ! (fn app_Puid_Write (this : * mut hap :: Puid , archive : * mut lib :: Archive) -> bool = 0x79b703495feaa2bc);
    ghidra_func ! (# [deprecated = "app_area_BoxArea_ctor(&mut area) -> BoxArea::new();"] fn app_area_BoxArea_ctor (this : * mut app :: area :: BoxArea) -> * mut app :: area :: BoxArea = 0x95dffc8840ff3f7d);
    ghidra_func ! (# [deprecated = "app_entity_layout_MatrixGet_get_rotation(&mut loc.parent, &mut out, &mut loc.rotation) -> out = loc.world_rotation(); // (gameext/hap/mixins.rs)"] fn app_entity_layout_MatrixGet_get_rotation (this : * mut app :: MatrixPuid , rotation : * mut Math :: cVec4 , out_rot : * mut Math :: cVec4) -> * mut Math :: cVec4 = 0xe8c9b2aa7d41e343);
    ghidra_func ! (fn app_quest_Loader_LoadQuests (this : * mut app :: Loader) -> () = 0x744910bea347eed);
    ghidra_func ! (# [deprecated = "app_quest_Loader_does_quest_exist(loader, quest_id) -> loader.does_quest_exist(quest_id); // (gameext/quest/loader.rs)"] fn app_quest_Loader_does_quest_exist (this : * mut app :: Loader , id_to_check : app :: QuestId) -> bool = 0xce8acdc5a3f7bc0e);
    ghidra_func ! (# [deprecated = "app_quest_Loader_mounted(loader, quest_id) -> loader.is_mounted(quest_id); // (gameext/quest/loader.rs)"] fn app_quest_Loader_mounted (this : * mut app :: Loader , questID : app :: QuestId) -> bool = 0xe4e0aa6c56f2bc0a);
    ghidra_func ! (fn app_quest_Loader_request (loader : * mut app :: Loader , questID : i32) -> bool = 0x330e70956961a689);
    ghidra_func ! (fn app_quest_Loader_terminate (quest_loader : * mut app :: Loader , questID : i32) -> bool = 0x2dc5491d83b0e67f);
    ghidra_func ! (fn app_quest_QuestBind_Condition_EvalNegated (this : * mut app :: QuestManager :: Condition) -> bool = 0xdfb880ce38f98b81);
    ghidra_func ! (fn areQuestStageConditionsMet (quest_id : u32 , index : i32) -> BOOL = 0x64817a47d89c5f98);
    ghidra_func ! (# [deprecated = "cAtHit_GetDamageDealer(&mut hit) -> hit.resolve_damage_dealer(); // (gameext/damagesys/hit_record.rs)"] fn cAtHit_GetDamageDealer (this : * mut cModel :: cAtHit) -> * mut cModel :: Behavior :: Behavior = 0xa5ef9161fb0b74dd);
    ghidra_func ! (# [deprecated = "renamed to cAtHit_SetupAndRegister"] fn cAtHit_InsertInAtHitsInWorldMaybe (this : * mut cModel :: cAtHit , attack_source_flags : u32 , owner : * mut cModel :: Behavior :: cObj , world_pos : * mut Hw :: cVec3 , radius : f32) -> () = 0x2d457c22f273822b);
    ghidra_func ! (# [deprecated = "cAtHit_InsertInWorldExt(&mut hit, types, owner, &mut pos, rad, &mut dir) -> hit.insert_directional_sphere(types, owner, pos, rad, dir); // (gameext/damagesys/cAtHit.rs)"] fn cAtHit_InsertInWorldExt (at_hit : * mut cModel :: cAtHit , _types_34 : i32 , entity : * mut cModel :: Behavior :: cObj , world_pos : * mut Hw :: cVec3 , radius : f32 , dir : * mut Math :: cVec4) -> () = 0xbc7cdbb4d0477e66);
    ghidra_func ! (# [deprecated = "cAtHit_RegisterCapsule(&mut hit, types, owner, &mut start, &mut end, radius) -> hit.insert_capsule(types, owner, start, end, radius); // (gameext/damagesys/cAtHit.rs)"] fn cAtHit_RegisterCapsule (hit : * mut cModel :: cAtHit , _types_2 : i32 , entity : * mut cModel :: Behavior :: cObj , world_pos : * mut Math :: cVec4 , capsule_end : * mut Math :: cVec4 , radius : f32) -> () = 0xcb92b7c226a1400f);
    ghidra_func ! (# [deprecated = "cAtHit_RegisterOBB(&mut hit, types, owner, &mut transform, &mut size) -> hit.insert_obb(types, owner, &transform, size); // (gameext/damagesys/cAtHit.rs)"] fn cAtHit_RegisterOBB (hit : * mut cModel :: cAtHit , _types_2 : i32 , entity : * mut cModel :: Behavior :: cObj , transform : * mut Math :: Matrix4x4f , size : * mut Math :: cVec4) -> () = 0x601493ef0fecc86e);
    ghidra_func ! (# [deprecated = "cAtHit_RegisterOBBWithDir(&mut hit, types, owner, &mut transform, &mut size, &mut dir) -> hit.insert_obb_with_dir(types, owner, &transform, size, dir); // (gameext/damagesys/cAtHit.rs)"] fn cAtHit_RegisterOBBWithDir (hit : * mut cModel :: cAtHit , _types_2 : i32 , entity : * mut cModel :: Behavior :: cObj , transform : * mut Math :: Matrix4x4f , size : * mut Math :: cVec4 , dir : * mut Math :: cVec4) -> () = 0xde6acadfcc30094);
    ghidra_func ! (# [deprecated = "cAtHit_RemoveFromList(&mut hit) -> hit.remove_from_list(); // (gameext/damagesys/cAtHit.rs)"] fn cAtHit_RemoveFromList (this : * mut cModel :: cAtHit) -> () = 0x80aefe885e0c88e7);
    ghidra_func ! (# [deprecated = "cAtHit_SetDamageModeAndMaxHpRatio(&mut hit, mode, ratio) -> hit.set_damage_mode(mode, ratio); // (gameext/damagesys/cAtHit.rs)"] fn cAtHit_SetDamageModeAndMaxHpRatio (hit : * mut cModel :: cAtHit , damage_mode : i32 , max_health_damage_ratio : f32) -> () = 0xe93eb9890882f9f2);
    ghidra_func ! (# [deprecated = "cAtHit_SetHitEffect(&mut hit, effect_obj_id, effect_id) -> hit.set_hit_effect(effect_obj_id, effect_id); // (gameext/damagesys/cAtHit.rs)"] fn cAtHit_SetHitEffect (this : * mut cModel :: cAtHit , hit_effect_obj_id : i32 , hit_effect_id : i32) -> () = 0x62302a3e7b43d51f);
    ghidra_func ! (# [deprecated = "cAtHit_setOther2Flags(&mut hit, damage_mode, fixed_damage) -> hit.set_fixed_damage_mode(damage_mode, fixed_damage); // (gameext/damagesys/cAtHit.rs)"] fn cAtHit_setOther2Flags (hit : * mut cModel :: cAtHit , damage_mode : i32 , fixed_damage : i32) -> () = 0xd9fcd63b080889e2);
    ghidra_func ! (# [deprecated = "cAtHit_setParams(&mut hit, p1, p2, p3, p4, p5, p6) -> hit.set_params(p1, p2, p3, p4, p5, p6); // (gameext/damagesys/cAtHit.rs)"] fn cAtHit_setParams (this : * mut cModel :: cAtHit , attack_source_flags : u32 , damage__type : cModel :: DmgWkDamageType , damage : i32 , knockback_val : f32 , stun_damage : i32 , hitstop_frames : i32) -> () = 0x4879fa8ec73956b4);
    ghidra_func ! (# [deprecated = "cBoundingBox_overlapsOther(&a, &b) -> a.overlaps(&b);"] fn cBoundingBox_overlapsOther (cbb : * mut Fw :: cBoundingBox , other : * mut Fw :: cBoundingBox) -> BOOL = 0xe16a1691d5764c7b);
    ghidra_func ! (# [deprecated = "cCameraApp_ApplyUpVectorRotations(&mut app) -> app.apply_up_vector_rotations();"] fn cCameraApp_ApplyUpVectorRotations (this : * mut cModel :: cModelWork :: Camera :: cCameraApp) -> () = 0xd412baed87f5a86d);
    ghidra_func ! (# [deprecated = "cCameraApp_SyncViewangles(&mut app) -> app.sync_viewangles();"] fn cCameraApp_SyncViewangles (this : * mut cModel :: cModelWork :: Camera :: cCameraApp) -> () = 0x51764d9856ae73b3);
    ghidra_func ! (# [deprecated = "cCameraApp_SyncViewanglesAndDistance(&mut app) -> app.sync_viewangles_and_distance();"] fn cCameraApp_SyncViewanglesAndDistance (this : * mut cModel :: cModelWork :: Camera :: cCameraApp) -> () = 0x95517cf8a394a559);
    ghidra_func ! (# [deprecated = "cCameraGame_BeginTalkCamera(cam, target) -> cam.begin_talk_camera(target); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_BeginTalkCamera (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , talkTarget : * mut cModel :: Behavior :: Entity) -> () = 0x64a4704cad4d9bf3);
    ghidra_func ! (# [deprecated = "cCameraGame_CopyCamParams(&mut cam) -> cam.copy_cam_params(); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_CopyCamParams (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0xf29f9a0ea84a2672);
    ghidra_func ! (# [deprecated = "cCameraGame_Default(&mut cam) -> cam.reset_to_default();"] fn cCameraGame_Default (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0x9aaeee3b9b6c47f3);
    ghidra_func ! (# [deprecated = "cCameraGame_EndTalkCamera(cam) -> cam.end_talk_camera(); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_EndTalkCamera (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0x9cdfb35f2b4918b2);
    ghidra_func ! (# [deprecated = "cCameraGame_FreezeCamera(&mut cCameraGame, seconds) -> CameraMut::of(scene).freeze(seconds);"] fn cCameraGame_FreezeCamera (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , time : f32) -> () = 0xa29e9b9ae83fb986);
    ghidra_func ! (# [deprecated = "cCameraGame_GetSpectatedUnit(&mut cam) -> CameraRef::of(scene).followed_actor(); // (gameext/camera/camera_view.rs)"] fn cCameraGame_GetSpectatedUnit (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> * mut cModel :: Behavior :: Behavior = 0x4f3c040e58c00cab);
    ghidra_func ! (# [deprecated = "cCameraGame_IsBossCameraLimitActive(&cam) != 0 -> cam.boss_camera_limit_active();"] fn cCameraGame_IsBossCameraLimitActive (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> BOOL = 0xe29cd50d8e7560a7);
    ghidra_func ! (# [deprecated = "cCameraGame_IsShootingTopFixed(&mut cam).get() -> cam.is_shooting_top_fixed(); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_IsShootingTopFixed (this_ptr : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> BOOL = 0xafafaba001c99e11);
    ghidra_func ! (# [deprecated = "cCameraGame_IsTopDownView(&mut cam).get() -> cam.is_top_down_view(); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_IsTopDownView (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> BOOL = 0xc5cee6116bc9d3b1);
    ghidra_func ! (# [deprecated = "cCameraGame_RequestCameraReset(&mut cCameraGame, frames, yaw_offset, rate, max_pitch_step, max_yaw_step) -> CameraMut::of(scene).turn_behind(frames, yaw_offset, rate, max_pitch_step, max_yaw_step); // ignores the call and returns false for a non-finite value"] fn cCameraGame_RequestCameraReset (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , frame : f32 , offsetAngle : f32 , rate : f32 , maxX : f32 , maxY : f32) -> () = 0x2ba336334f0dcae1);
    ghidra_func ! (# [deprecated = "cCameraGame_RequestHapOffsetCamera(&mut cam, &mut pos) -> cam.request_hap_offset_camera(pos); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_RequestHapOffsetCamera (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , position : * mut Hw :: cVec3) -> () = 0xb4b73dfd6ff4dd85);
    ghidra_func ! (# [deprecated = "cCameraGame_RequestLookAt(&mut cCameraGame, &mut position, max_angle, rate, max_step) -> CameraMut::of(scene).look_at(position, max_angle, rate, max_step); // ignores the call and returns false for a non-finite value"] fn cCameraGame_RequestLookAt (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , position : * mut Hw :: cVec3 , maxAngle : f32 , interpRate : f32 , maxStep : f32) -> () = 0xaf3266c687d03348);
    ghidra_func ! (# [deprecated = "cCameraGame_ResetCameraShake(&mut cam) -> cam.reset_camera_shake(); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_ResetCameraShake (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0x509f24b8734450d3);
    ghidra_func ! (# [deprecated = "cCameraGame_ResetFollowParamsAndFov(&mut cam) -> cam.reset_follow_params_and_fov(); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_ResetFollowParamsAndFov (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0x14ae4a7480ce4196);
    ghidra_func ! (# [deprecated = "cCameraGame_ResetSlideOffsets(&mut cam) -> cam.reset_slide_offsets(); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_ResetSlideOffsets (this : * mut cModel :: cModelWork :: Camera :: cCameraGame) -> () = 0xe96e055fd7a5f2b8);
    ghidra_func ! (fn cCameraGame_SetAnimCamera (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , eye : * mut Hw :: cVec3 , target : * mut Hw :: cVec3 , up : * mut Hw :: cVec3 , roll : f32 , fov : f32 , owner : * mut cModel :: Behavior :: Behavior , bone : i32) -> () = 0xc84b6307e102113c);
    ghidra_func ! (# [deprecated = "cCameraGame_SetBaseMatrixOverride(&mut cam, &mut matrix, seconds) -> cam.set_base_matrix_override(matrix, seconds);"] fn cCameraGame_SetBaseMatrixOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , matrix : * mut Math :: Matrix4x4f , time : f32) -> () = 0x9f53e4910ba8c80c);
    ghidra_func ! (# [deprecated = "cCameraGame_SetCameraMode(&mut cam, mode) -> cam.set_camera_mode(mode);"] fn cCameraGame_SetCameraMode (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , mode : cModel :: cModelWork :: Camera :: CameraMode) -> () = 0x5a155d045ac9e933);
    ghidra_func ! (# [deprecated = "cCameraGame_SetCameraParamsForObj(&mut cam, obj) -> cam.set_params_for_obj(obj);"] fn cCameraGame_SetCameraParamsForObj (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , obj_id : app :: Enums :: eObj) -> () = 0x11518f369227015);
    ghidra_func ! (# [deprecated = "cCameraGame_SetDistanceOverride(&mut cam, distance, seconds) -> cam.set_distance_override(distance, seconds);"] fn cCameraGame_SetDistanceOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , distance : f32 , time : f32) -> () = 0x98093627d1ab282b);
    ghidra_func ! (# [deprecated = "cCameraGame_SetFovOverride(&mut cam, fov_rad, seconds) -> cam.set_fov_override(fov_rad, seconds);"] fn cCameraGame_SetFovOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , fov : f32 , time : f32) -> () = 0x436f89b817e1846);
    ghidra_func ! (# [deprecated = "cCameraGame_SetInterpSpeedOverride(&mut cam, speed, seconds, i32::from(apply_to_source)) -> cam.set_interp_speed_override(speed, seconds, apply_to_source);"] fn cCameraGame_SetInterpSpeedOverride (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , interpSpeed : f32 , time : f32 , applyToSource : i32) -> () = 0xb412f147ae402966);
    ghidra_func ! (# [deprecated = "cCameraGame_SetLockOnFollowRateScale(&mut cam, scale) -> cam.set_lockon_follow_rate_scale(scale); // (gameext/camera/ccameragameext.rs)"] fn cCameraGame_SetLockOnFollowRateScale (this : * mut cModel :: cModelWork :: Camera :: cCameraGame , rateScale : f32) -> () = 0xe721d5f49de35f9);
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
    ghidra_func ! (# [deprecated = "cCameraInstance_auto_calc_inverse_view_proj(&mut game_globals().cCameraGame, 1, 1) -> calc_inverse_view_proj(); // only for the global camera; the params are save_previous_matrix and update_sub_camera, not width/height"] fn cCameraInstance_auto_calc_inverse_view_proj (this : * mut cModel :: cModelWork :: Camera :: cCameraBase , save_previous_matrix : BOOL , update_sub_camera : BOOL) -> () = 0xddc59f3a9a137688);
    ghidra_func ! (# [deprecated = "cCollisionDataObjectImpl_GetScenePropIndex(&mut ptr) -> cdo.scene_prop_index(); // (gameext/physics/collision.rs)"] fn cCollisionDataObjectImpl_GetScenePropIndex (cdo : * mut * mut Fw :: cCollisionDataObjectImpl) -> u32 = 0x4c8950fa87a54b9e);
    ghidra_func ! (fn cCollisionDataObjectImpl_RegisterCollision (pp_cdo : * mut * mut Fw :: cCollisionDataObjectImpl) -> () = 0x9db3abcdd974074f);
    ghidra_func ! (fn cCollisionDataObjectImpl_SetCollisionEnabled (pp_cdo : * mut * mut Fw :: cCollisionDataObjectImpl , on : BOOL) -> BOOL = 0xeb16f7ef131a3e24);
    ghidra_func ! (# [deprecated = "cCollisionDataObjectImpl_SetUnload(&mut behav.collision_data_object) -> behav.release_collision(); // behav.has_collision() reads it back"] fn cCollisionDataObjectImpl_SetUnload (pp_cdo : * mut * mut Fw :: cCollisionDataObjectImpl) -> () = 0xd2cb91a62739b152);
    ghidra_func ! (# [deprecated = "cComputeBufferHandle_Recreate(&mut handle, data, heap, &mut desc) -> handle.recreate(data, heap, &mut desc); (desc: cComputeBufferSetDesc::structured_srv(stride, count))"] fn cComputeBufferHandle_Recreate (handle : * mut Hw :: Graphics :: cComputeBufferHandle , param_2 : * mut () , heap : * mut Hw :: cHeapInfo , desc : * mut Hw :: Graphics :: cComputeBufferSetDesc) -> i32 = 0x30fcda587416347d);
    ghidra_func ! (# [deprecated = "cConstantBufferSlot_FreeOwned(&mut slot) -> slot.free_owned();"] fn cConstantBufferSlot_FreeOwned (slot : * mut Hw :: Graphics :: cConstantBufferSlot) -> () = 0x10ee69e6212be7dc);
    ghidra_func ! (# [deprecated = "cConstantBufferSlot_FreeOwned_1(&mut slot) -> slot.release_handle();"] fn cConstantBufferSlot_FreeOwned_1 (slot : * mut Hw :: Graphics :: cConstantBufferSlot) -> () = 0x78ddf151c6e7dd9c);
    ghidra_func ! (fn cConstantBufferSlot_Init (unused : u64 , slot : * mut Hw :: Graphics :: cConstantBufferSlot , byteSize : u32) -> BOOL = 0x8cf0a9c6efac1dbb);
    ghidra_func ! (fn cD3DBufferWrapper_Release (wrapper : * mut Hw :: Graphics :: cD3DBufferWrapper) -> * mut Hw :: Graphics :: cD3DBufferWrapper = 0xcb49069b5646bb92);
    ghidra_func ! (# [deprecated = "cDmgHitWk_ClearAtHitHitFlag(&mut hit) -> HitMut::new(&mut hit).cancel_attack_contact();"] fn cDmgHitWk_ClearAtHitHitFlag (dmg_hit_wk : * mut cModel :: cDmgHitWk) -> () = 0x9d740cdd5bc061b2);
    ghidra_func ! (# [deprecated = "cDmgHitWk_GetAtHitIfActive(&mut hit) -> hit.active_attack_mut(scene); // or HitMut::new(&mut hit).active_attack_mut()"] fn cDmgHitWk_GetAtHitIfActive (dmg_hit_wk : * mut cModel :: cDmgHitWk) -> * mut cModel :: cAtHit = 0x888f4e4a0ba8b6b3);
    ghidra_func ! (# [deprecated = "cDmgWk_BindBone(&mut dmg, bone_idx, owner, endpoint_index).get() -> dmg.bind_bone(bone_idx, owner, endpoint_index); // (gameext/extension/ex_damage.rs)"] fn cDmgWk_BindBone (this : * mut cModel :: cDmgWk , bone_idx : i32 , owner : * mut cModel :: Behavior :: Behavior , slot_idx : u8) -> BOOL = 0xae990075ffc6cbcf);
    ghidra_func ! (# [deprecated = "cDmgWk_ClearIgnoredSourceBit(&mut dmg, bit_index) -> dmg.clear_ignored_source_bit(bit_index); // (gameext/extension/ex_damage.rs)"] fn cDmgWk_ClearIgnoredSourceBit (dmg_wk : * mut cModel :: cDmgWk , bit_index : u32) -> () = 0xb64d3476628bb469);
    ghidra_func ! (# [deprecated = "cDmgWk_InitCapsule(&mut dmg, group, owner, bone_a, &mut offset_a, radius, bone_b, &mut offset_b) -> dmg.init_capsule(group, owner, bone_a, offset_a, radius, bone_b, offset_b); // (gameext/extension/ex_damage.rs)"] fn cDmgWk_InitCapsule (this : * mut cModel :: cDmgWk , damage__type_mask : u32 , behav : * mut cModel :: Behavior :: Behavior , bone_idx_a : i32 , offset_a : * mut Math :: cVec4 , radius : f32 , bone_idx_b : i32 , offset_b : * mut Math :: cVec4) -> () = 0x570af5bc8939b82d);
    ghidra_func ! (# [deprecated = "cDmgWk_InitObbOnBone(&mut dmg, group, owner, bone_id, &mut offset, &mut obb_size) -> dmg.init_obb_on_bone(group, owner, bone_id, offset, obb_size); // (gameext/extension/ex_damage.rs)"] fn cDmgWk_InitObbOnBone (this : * mut cModel :: cDmgWk , damage_flags : u32 , owner : * mut cModel :: Behavior :: Behavior , bone_id : i32 , orientation : * mut Math :: cVec4 , obb_size : * mut Math :: cVec4) -> () = 0x34d104d6f86ca300);
    ghidra_func ! (# [deprecated = "cDmgWk_InitSphere(&mut dmg, group, owner, bone_idx, &mut offset, radius) -> dmg.init_sphere(group, owner, bone_idx, offset, radius); // (gameext/extension/ex_damage.rs)"] fn cDmgWk_InitSphere (this : * mut cModel :: cDmgWk , damage__type_mask : u32 , behav : * mut cModel :: Behavior :: Behavior , bone_idx : i32 , offset : * mut Math :: cVec4 , radius : f32) -> () = 0xde3842fac9f637cd);
    ghidra_func ! (# [deprecated = "cDmgWk_SetAllowedSourceBit(&mut dmg, bit_index) -> dmg.set_allowed_source_bit(bit_index); // (gameext/extension/ex_damage.rs)"] fn cDmgWk_SetAllowedSourceBit (cdw : * mut cModel :: cDmgWk , bit_index : u32) -> () = 0x56ee7740e5727f3d);
    ghidra_func ! (# [deprecated = "cDmgWk_SetCenterAndRadius(&mut dmg, &mut center, radius) -> dmg.set_center_and_radius(center, radius); // (gameext/extension/ex_damage.rs)"] fn cDmgWk_SetCenterAndRadius (dwk : * mut cModel :: cDmgWk , center : * mut Math :: cVec4 , radius : f32) -> () = 0xfff1a3f05f978994);
    ghidra_func ! (# [deprecated = "cDmgWk_SetIgnoredSourceBit(&mut dmg, bit_index) -> dmg.set_ignored_source_bit(bit_index); // (gameext/extension/ex_damage.rs)"] fn cDmgWk_SetIgnoredSourceBit (cdw : * mut cModel :: cDmgWk , bit_index : u32) -> () = 0xbc57fbe0e4169e6d);
    ghidra_func ! (# [deprecated = "cEsp_RaycastSegmentPos(&mut hit_pos, &mut start, &mut end).get() -> raycast_effect_segment(start, end); // (gameext/physics/raycast.rs)"] fn cEsp_RaycastSegmentPos (out_pos : * mut Math :: cVec4 , start : * mut Hw :: cVec3 , end : * mut Hw :: cVec3) -> BOOL = 0xd9a6f78c1cc27532);
    ghidra_func ! (# [deprecated = "cEsp_RaycastSegmentPosNormal(&mut hit_pos, &mut hit_normal, &mut start, &mut end).get() -> raycast_effect_segment_with_normal(start, end); // (gameext/physics/raycast.rs)"] fn cEsp_RaycastSegmentPosNormal (out_pos : * mut Math :: cVec4 , out_normal : * mut Math :: cVec4 , start : * mut Hw :: cVec3 , end : * mut Hw :: cVec3) -> BOOL = 0xbd0a306c3a994a89);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_BindCameraConstantBufferToStage(ctx, 1, camera) -> ctx.bind_camera_constant_buffer(ShaderStage::Pixel, camera);"] fn cGraphicsRenderContext_BindCameraConstantBufferToStage (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , stage : u32 , cameraIndex : i32) -> () = 0x206f26ed6081d24);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_BindConstantBuffer(ctx, 1, table, slot, &mut cb.m_pBuffer) -> ctx.bind_constant_buffer(ShaderStage::Pixel, table, slot, &mut cb);"] fn cGraphicsRenderContext_BindConstantBuffer (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , table : u32 , _type_id : u32 , slot : u32 , handle : * mut * mut cModel :: cModelWork :: cConstantBufferImpl) -> BOOL = 0x4a753ac2397a3f77);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_BindRenderTarget(ctx, &mut req, 1) -> ctx.bind_render_target(&mut req, true); // ctx.bind_single_target(&mut tex) for one colour target without depth"] fn cGraphicsRenderContext_BindRenderTarget (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , request : * mut Hw :: Graphics :: cRenderTargetRequest , setFullViewport : i32) -> BOOL = 0x6276ef88a40cc71d);
    ghidra_func ! (fn cGraphicsRenderContext_BindSingleRenderTargetWithDepth (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , target : * mut Hw :: Graphics :: cTargetTexture , depth : * mut Hw :: Graphics :: DepthSurfaceContainer , depthReadOnly : i32 , setFullViewport : i32 , constantBufferIndex : u32 , mipLevel : u32) -> () = 0xf46a55c9722f0e57);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_CaptureScreenToTexture(ctx, target, keep) -> ctx.capture_screen_to(target, keep != 0); // (gameext/camera/frame_capture.rs; screenshot into g_CapturedTexture_Full: capture_screen_to_full(ctx))"] fn cGraphicsRenderContext_CaptureScreenToTexture (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , target : * mut Hw :: Graphics :: cTargetTexture , keepPrevious : i32) -> () = 0x6e9780fe70c0d793);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_ClearTextureSrv(ctx, 1, slot) -> ctx.clear_texture_srv(ShaderStage::Pixel, slot);"] fn cGraphicsRenderContext_ClearTextureSrv (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , table : u32 , slot : u32) -> () = 0xb354dcf5121bbcd);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_CopyDepthToTexture(ctx, &mut container) -> ctx.copy_depth_to_texture(&mut container);"] fn cGraphicsRenderContext_CopyDepthToTexture (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , depthSurface : * mut Hw :: DepthSurface :: cDepthSurfaceImpl) -> i32 = 0x196f24f5bb5d4874);
    ghidra_func ! (fn cGraphicsRenderContext_DrawPrimitives (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , mode : u32) -> i32 = 0xda9a1a7294bbcb8);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetBlendState(ctx, &mut state) -> ctx.set_blend_state(Some(&mut state)); // None for a null handle"] fn cGraphicsRenderContext_SetBlendState (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , pHandle : * mut Hw :: Graphics :: cBlendStateHandle) -> BOOL = 0xd840393ba9b0880);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetDepthStencilState(ctx, &mut state) -> ctx.set_depth_stencil_state(&mut state);"] fn cGraphicsRenderContext_SetDepthStencilState (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , pHandle : * mut Hw :: Graphics :: cDepthStencilStateHandle) -> i32 = 0xf86f8bd988e0699b);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetRasterizerState(ctx, &mut state) -> ctx.set_rasterizer_state(&mut state);"] fn cGraphicsRenderContext_SetRasterizerState (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , pHandle : * mut Hw :: cRasterizerStateHandle) -> BOOL = 0x7b0c0754113b591b);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetShaderPair(ctx, &mut pair) -> ctx.set_shader_pair(&mut pair);"] fn cGraphicsRenderContext_SetShaderPair (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , shaders : * mut cModel :: cModelWork :: ShaderStruct2) -> i32 = 0xa05b70b263729cf5);
    ghidra_func ! (# [deprecated = "cGraphicsRenderContext_SetTextureSrv(ctx, 1, slot, &mut tex, &mut sampler, -1) -> ctx.set_texture_srv(ShaderStage::Pixel, slot, &mut tex, &mut sampler);"] fn cGraphicsRenderContext_SetTextureSrv (ctx : * mut Hw :: Graphics :: cGraphicsRenderContext , table : u32 , slot : u32 , texture : * mut Hw :: Graphics :: cTexture , sampler : * mut Hw :: Graphics :: cSamplerStateHandle , mipLevel : i32) -> BOOL = 0xe9f4d6c57e15533a);
    ghidra_func ! (fn cGraphics_CreateRenderTargetTex (cg : * mut cModel :: cModelWork :: cGraphics , rt : * mut Hw :: RenderTarget :: cRenderTargetImpl , tex : * mut Hw :: Graphics :: cTextureImpl , conf : * mut Hw :: Graphics :: RenderTargetTexConf) -> BOOL = 0x13e84805b95ddfa);
    ghidra_func ! (# [deprecated = "cHeapInfo_destroy(null_mut(), &mut chi) -> chi.destroy();"] fn cHeapInfo_destroy (unused_rcx : * mut () , this_ : * mut Hw :: cHeapInfo) -> () = 0x8c31a4ab970b00ac);
    ghidra_func ! (# [deprecated = "cHeapInfo_free(user_ptr) -> cHeapInfo::free(user_ptr);"] fn cHeapInfo_free (userPtr : * mut ()) -> () = 0xd0e80754dde8041b);
    ghidra_func ! (fn cHitPrim_RecalcWorldPositions (this : * mut cModel :: cHitPrim , behavior : * mut cModel :: Behavior :: Behavior) -> () = 0xa5482ebb3d7d7e9c);
    ghidra_func ! (fn cLightApplyScale_ctor (this : * mut Hw :: Texture :: cLightApplyScale) -> * mut Hw :: Texture :: cLightApplyScale = 0x2520ee4a33050c18);
    ghidra_func ! (fn cLightDataMinimum_ctor (this : * mut Hw :: Texture :: cLightDataMinimum) -> * mut Hw :: Texture :: cLightDataMinimum = 0x618c931a0472cd8);
    ghidra_func ! (fn cLightSaveWork_ctor (this : * mut Hw :: Texture :: cLightSaveWork) -> * mut Hw :: Texture :: cLightSaveWork = 0x54324d349b72e14f);
    ghidra_func ! (# [deprecated = "cMesh2Info_ModifyAllMaterialFlags(&mut info, enable) -> info.set_all_materials_cast_shadow(enable.get()); // (gameext/object/cmodelext.rs)"] fn cMesh2Info_ModifyAllMaterialFlags (this : * mut cModel :: cModelWork :: cMesh2Info , enable : BOOL) -> () = 0x2b933c44c33a030e);
    ghidra_func ! (# [deprecated = "cMesh2Info_SetAllMeshVisibility(&mut mesh2_info, vis) -> mesh2_info.set_all_visible(bool);"] fn cMesh2Info_SetAllMeshVisibility (this : * mut cModel :: cModelWork :: cMesh2Info , show : i32) -> () = 0xa214ffdc60fa1045);
    ghidra_func ! (# [deprecated = "cMesh2Info_SetMeshShow(&mut info, name, show) -> info.set_meshes_matching_visible(substr, show.get()); // substring match (gameext/object/cmodelext.rs)"] fn cMesh2Info_SetMeshShow (cu : * mut cModel :: cModelWork :: cMesh2Info , mesh_name : * mut crate :: c_str , b_show : BOOL) -> () = 0xa04874806b60605);
    ghidra_func ! (# [deprecated = "cModelBoneInfo_GetBone_nParts(&bones, id) -> bones.bone_index(id) / model_info_ext.get_bone(id) / get_bone_mut(id);"] fn cModelBoneInfo_GetBone_nParts (bone_info : * mut cModel :: cModelBoneInfo , bone_id : u16) -> i32 = 0xf9127d477991c411);
    ghidra_func ! (# [deprecated = "cModelBoneInfo_UpdateBoneWorldPositions(&mut bones, root, mat) -> bones.update_bone_world_positions(root, mat); // (gameext/object/behaviorext.rs)"] fn cModelBoneInfo_UpdateBoneWorldPositions (bone_info : * mut cModel :: cModelBoneInfo , root_bone : * mut cModel :: cModelWork :: cBoneExt , mat_col : * mut Math :: Matrix4x4f) -> () = 0x726baa0e3149435a);
    ghidra_func ! (# [deprecated = "cModelDataNode_TreeInsert(&mut list.m_pRoot, node) -> list.link_loaded(node, wmb); (loaded list + tree + loaded callback)"] fn cModelDataNode_TreeInsert (ppRoot : * mut * mut cModel :: cModelWork :: cModelDataNode , pNode : * mut cModel :: cModelWork :: cModelDataNode) -> BOOL = 0x29ce152c9ccd26e3);
    ghidra_func ! (# [deprecated = "cModelData_GetMeshIndexByName(&mut data, name) -> data.get_mesh_index_by_name(name); // (gameext/object/cmodelext.rs)"] fn cModelData_GetMeshIndexByName (this : * mut cModel :: cModelWork :: cModelData , mesh_name : * mut crate :: c_str) -> i32 = 0xcb3868ed815911a1);
    ghidra_func ! (# [deprecated = "cModelData_ctor(&mut node.m_Data) -> list.acquire_node(); (pops the free stack and constructs the data)"] fn cModelData_ctor (this : * mut cModel :: cModelWork :: cModelData) -> () = 0x58c4bcc481291537);
    ghidra_func ! (# [deprecated = "cModelData_load_from_wmb(&mut data, &mut manager, wmb, model_id) -> data.load_from_wmb(&mut manager, wmb, model_id);"] fn cModelData_load_from_wmb (model_data : * mut cModel :: cModelWork :: cModelData , mm : * mut cModel :: cModelWork :: cModelManager , wmb : * mut crate :: c_str , model_id : i32) -> BOOL = 0xa30df9b1e045ae5f);
    ghidra_func ! (# [deprecated = "cModel_FacingToPointAngleDifference(&mut model, &mut pos) -> model.angle_to(pos); // (gameext/object/cmodelext.rs)"] fn cModel_FacingToPointAngleDifference (cModel : * mut cModel :: cModel , target_pos : * mut Hw :: cVec3) -> f32 = 0xa7ba68b01130d0f0);
    ghidra_func ! (# [deprecated = "cModel_GetMainBone(model) -> model.main_bone();"] fn cModel_GetMainBone (cModel : * mut cModel :: cModel) -> * mut cModel :: cModelWork :: cBoneExt = 0x48919c4c00657c24);
    ghidra_func ! (# [deprecated = "cModel_IsBuddyInFrontHemisphere(&mut model).get() -> model.is_buddy_in_front_hemisphere(scene);"] fn cModel_IsBuddyInFrontHemisphere (model : * mut cModel :: cModel) -> BOOL = 0xa3925ee56ca50a33);
    ghidra_func ! (# [deprecated = "cModel_IsFacingHighLedge(&mut model).get() -> model.is_facing_high_ledge(scene); // (gameext/object/cmodelext.rs)"] fn cModel_IsFacingHighLedge (this : * mut cModel :: cModel) -> BOOL = 0x31cb305ad8a8dd49);
    ghidra_func ! (# [deprecated = "cModel_IsPointInFrontHemisphere(&mut model, &mut point).get() -> model.is_point_in_front_hemisphere(point); // (gameext/object/cmodelext.rs)"] fn cModel_IsPointInFrontHemisphere (cModel : * mut cModel :: cModel , vec3f : * mut Hw :: cVec3) -> BOOL = 0xcc1158f68478868e);
    ghidra_func ! (# [deprecated = "cModel_StorePositionLayoutState(&mut model) -> model.store_position_layout_state(scene); // (gameext/object/cmodelext.rs)"] fn cModel_StorePositionLayoutState (this : * mut cModel :: cModel) -> () = 0x452bac7a9d79928b);
    ghidra_func ! (fn cObjHit_DoCollision (self_ : * mut cModel :: cObjHit , other : * mut cModel :: cObjHit) -> BOOL = 0x4e104233a78215ec);
    ghidra_func ! (# [deprecated = "cObjHit_GetBehavior(&mut hit) -> hit.owner_behavior_mut(); // (gameext/physics/sap.rs)"] fn cObjHit_GetBehavior (this : * mut cModel :: cObjHit) -> * mut cModel :: Behavior :: Behavior = 0x76ae9b9af7d17ca2);
    ghidra_func ! (# [deprecated = "cObjHit_Init(&mut hit, entity, &mut position, radius, &mut direction, bone_idx, hit_group, attack_type, hit_flags).get() -> hit.init_segment(entity, position, radius, direction, bone_idx, hit_group, attack_type, hit_flags); // (gameext/physics/sap.rs)"] fn cObjHit_Init (this : * mut cModel :: cObjHit , entity : * mut cModel :: Behavior :: Entity , position : * mut Math :: cVec4 , scale : f32 , direction : * mut Hw :: cVec3 , bone_idx : i32 , hit_id : i16 , attack__type : i32 , hit_flags : u32) -> BOOL = 0xf7cb0f0957a118f);
    ghidra_func ! (# [deprecated = "cObjHit_InitCapsule(&mut hit, entity, &mut center, radius, height, -1, hit_group, attack_type, 0) -> hit.init_capsule(entity, center, radius, height, attack_type);"] fn cObjHit_InitCapsule (this : * mut cModel :: cObjHit , entity : * mut cModel :: Behavior :: Entity , center : * mut Math :: cVec4 , radius : f32 , height : f32 , bone_idx : i32 , hit_id : i16 , attack__type : i32 , hit_flags : i32) -> () = 0xecb60691741d323e);
    ghidra_func ! (# [deprecated = "cObjHit_IsCollisionActive(&mut hit).get() -> hit.is_collision_active(); // (gameext/physics/sap.rs)"] fn cObjHit_IsCollisionActive (this : * mut cModel :: cObjHit) -> BOOL = 0x3a8f2d646f156cd9);
    ghidra_func ! (# [deprecated = "cObjHit_SetCapsuleVerticalBounds(&mut hit, &mut start_pos, radius, height).get() -> hit.set_capsule_vertical_bounds(start_pos, radius, height); // (gameext/physics/sap.rs)"] fn cObjHit_SetCapsuleVerticalBounds (this : * mut cModel :: cObjHit , start_pos : * mut Math :: cVec4 , scale : f32 , length : f32) -> BOOL = 0x86bbfbb5c30d909b);
    ghidra_func ! (# [deprecated = "cObjHit_ctor(&mut hit) -> let hit = cObjHit::new();"] fn cObjHit_ctor (this : * mut cModel :: cObjHit) -> * mut cModel :: cObjHit = 0xab1fc942cbb96f36);
    ghidra_func ! (# [deprecated = "cObjHit_dtor(&mut hit) -> hit.destroy();"] fn cObjHit_dtor (this : * mut cModel :: cObjHit) -> () = 0xac3a6bfaa5c6aac8);
    ghidra_func ! (fn cObjReadManager_GetReadInfo (this : * mut app :: cObjReadManager , obj_id : app :: Enums :: eObj , set__type : i32) -> * mut cModel :: ObjReadInfo = 0xa8f40151af44330);
    ghidra_func ! (fn cObjReadManager_getData (this : * mut app :: cObjReadManager , out : * mut Hw :: cFmerge , obj_id : app :: Enums :: eObj) -> BOOL = 0x67f23433c70c204b);
    ghidra_func ! (fn cObjReadManager_isReadEnd (this : * mut app :: cObjReadManager , obj_id : app :: Enums :: eObj , set__type : i32) -> BOOL = 0x5c6af48de1aae083);
    ghidra_func ! (fn cObjReadManager_requestEnd (this : * mut app :: cObjReadManager , obj_id : app :: Enums :: eObj , set__type : i32) -> () = 0xb906e3cf8a741234);
    ghidra_func ! (fn cObjReadManager_requestStart (this : * mut app :: cObjReadManager , obj_id : app :: Enums :: eObj , set__type : i32) -> BOOL = 0xc894865eccc74d22);
    ghidra_func ! (# [deprecated = "cObjReadManager_useCountDown(this, obj_id, set_type) -> this.use_count_down(obj_id, set_type); // (gameext/file_system/obj_read_manager_ext.rs)"] fn cObjReadManager_useCountDown (this : * mut app :: cObjReadManager , obj_id : app :: Enums :: eObj , set__type : i32) -> () = 0xb9d59f8e927c25d5);
    ghidra_func ! (# [deprecated = "cObj_ApplyObjectParams(&mut cobj, bxm) -> cobj.apply_object_params(bxm);"] fn cObj_ApplyObjectParams (this : * mut cModel :: Behavior :: cObj , bxm_data : * mut u8) -> () = 0xe9acde46c568e555);
    ghidra_func ! (# [deprecated = "cObj_ClearLayoutUserSlotBits(&mut cobj) -> cobj.clear_layout_user_slot_bits();"] fn cObj_ClearLayoutUserSlotBits (this : * mut cModel :: Behavior :: cObj) -> () = 0x61a5844ca587dd8d);
    ghidra_func ! (# [deprecated = "cObj_EmitEffectSimple(&mut obj, effect_no) -> obj.emit_effect_simple(effect_no); // (gameext/object/cobjext.rs)"] fn cObj_EmitEffectSimple (self_ : * mut cModel :: Behavior :: cObj , effect_id : i32) -> () = 0xb71fe50acd8f5e1b);
    ghidra_func ! (# [deprecated = "cObj_EmitParticle(&mut obj, id, &mut info) -> obj.emit_particle(id, info); // (gameext/object/cobjext.rs)"] fn cObj_EmitParticle (this : * mut cModel :: Behavior :: cObj , effect_no : i32 , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> () = 0x6579b52673812815);
    ghidra_func ! (# [deprecated = "cObj_EmitParticleAt(&mut obj, effect_no, &mut offset, &mut info) -> obj.emit_particle_at(effect_no, offset, info); // (gameext/object/cobjext.rs)"] fn cObj_EmitParticleAt (obj : * mut cModel :: Behavior :: cObj , effect_no : i32 , offset : * mut Hw :: cVec3 , info : * mut cModel :: Behavior :: ParticleTargetInfo) -> () = 0x489c9b5cdb598ba);
    ghidra_func ! (# [deprecated = "cObj_EmitParticleAtPos(&mut obj, effect_no, &mut offset) -> obj.emit_particle_at_pos(effect_no, offset); // (gameext/object/cobjext.rs)"] fn cObj_EmitParticleAtPos (this : * mut cModel :: Behavior :: cObj , effect_no : i32 , offset : * mut Hw :: cVec3) -> () = 0xe9077b397151fa00);
    ghidra_func ! (# [deprecated = "cObj_GetEffectOwnerObjId(&mut obj) -> obj.effect_owner_obj_id(); // (gameext/object/cobjext.rs)"] fn cObj_GetEffectOwnerObjId (this : * mut cModel :: Behavior :: cObj) -> app :: Enums :: eObj = 0x4f2783534c7e9035);
    ghidra_func ! (# [deprecated = "cObj_GetRoomId(&mut obj) -> obj.room_id(scene);"] fn cObj_GetRoomId (this : * mut cModel :: Behavior :: cObj) -> i32 = 0x111cdcfd34691a42);
    ghidra_func ! (# [deprecated = "cObj_GetScaledFrametime(&mut cobj) -> cobj.get_scaled_frametime();"] fn cObj_GetScaledFrametime (cObj : * mut cModel :: Behavior :: cObj) -> f32 = 0x837740890f669e30);
    ghidra_func ! (# [deprecated = "cObj_HasEffectSst(&mut obj, sst_id).get() -> obj.has_effect_sst(sst_id); // (gameext/object/cobjext.rs)"] fn cObj_HasEffectSst (this : * mut cModel :: Behavior :: cObj , sst_id : i32) -> BOOL = 0xeafdafad9edb4657);
    ghidra_func ! (# [deprecated = "cObj_IsHeavyOrBossEnemyObj(&mut obj).get() -> obj.is_heavy_or_boss_enemy(); // (gameext/object/cobjext.rs)"] fn cObj_IsHeavyOrBossEnemyObj (this : * mut cModel :: Behavior :: cObj) -> BOOL = 0xb93424445d2797d8);
    ghidra_func ! (# [deprecated = "cObj_MarkSceneIdAsSaved(&mut obj) -> obj.mark_scene_id_as_saved(token);"] fn cObj_MarkSceneIdAsSaved (this : * mut cModel :: Behavior :: cObj) -> bool = 0x866aae88d85316b7);
    ghidra_func ! (# [deprecated = "cObj_ReadSavedSceneFloatProperty(&mut out, &mut obj, name) -> obj.read_saved_scene_float_property(scene, name); // (gameext/object/cobjext.rs)"] fn cObj_ReadSavedSceneFloatProperty (out_val : * mut f32 , obj : * mut cModel :: Behavior :: cObj , prop_name : * mut crate :: c_str) -> bool = 0x1fcb398d27a2ac5c);
    ghidra_func ! (# [deprecated = "cObj_ReadSavedSceneIntProperty(&mut out, &mut obj, path) -> obj.read_saved_scene_int_property(token, path); // Option<i32>"] fn cObj_ReadSavedSceneIntProperty (outVal : * mut i32 , obj : * mut cModel :: Behavior :: cObj , path : * mut crate :: c_str) -> bool = 0x8cdd8acd229e69b);
    ghidra_func ! (# [deprecated = "cObj_RecordLayoutSaveBit(&mut obj) -> obj.record_layout_save_bit(token);"] fn cObj_RecordLayoutSaveBit (this : * mut cModel :: Behavior :: cObj) -> bool = 0x9072a0360ae0637);
    ghidra_func ! (# [deprecated = "cObj_ReplaceSocketParticle(&mut obj, &mut sock, id) -> obj.replace_socket_particle(sock, id); // (gameext/object/cobjext.rs)"] fn cObj_ReplaceSocketParticle (self_ : * mut cModel :: Behavior :: cObj , socket : * mut Effect :: ParticleSocket , effect_no : i32) -> () = 0x4bbd1592897052c7);
    ghidra_func ! (# [deprecated = "cObj_ReplaceSocketParticleWithTag(&mut obj, &mut socket, tag) -> obj.replace_socket_particle_with_tag(socket, tag); // (gameext/object/cobjext.rs)"] fn cObj_ReplaceSocketParticleWithTag (this : * mut cModel :: Behavior :: cObj , socket : * mut Effect :: ParticleSocket , tag : i32) -> () = 0x48e3a10173096d93);
    ghidra_func ! (# [deprecated = "cObj_has_saved_id(&mut obj) -> obj.has_saved_scene_id(token);"] fn cObj_has_saved_id (this : * mut cModel :: Behavior :: cObj) -> bool = 0xe268ac1ca3c3d3b2);
    ghidra_func ! (# [deprecated = "cObj_lerp_turn_towards(&mut obj, target, rate, max) -> obj.lerp_turn_towards(target, rate, max); // (gameext/object/cobjext.rs)"] fn cObj_lerp_turn_towards (cObj : * mut cModel :: Behavior :: cObj , target_angle : f32 , time_scale_multiplicator : f32 , min_angle : f32) -> () = 0xe72de9b1541bbb95);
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
    ghidra_func ! (# [deprecated = "cUIMessageWindowManager_AbortAllWindows(&mut mgr) -> mgr.abort_all_windows(); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindowManager_AbortAllWindows (this : * mut UI :: cUIMessageWindowManager) -> () = 0x1f0afb3da66eb810);
    ghidra_func ! (# [deprecated = "cUIMessageWindowManager_CleanupPodTalkWindow(mgr) -> mgr.pod_noise_disappear(); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindowManager_CleanupPodTalkWindow (this : * mut UI :: cUIMessageWindowManager) -> () = 0x38407fc5c4007f96);
    ghidra_func ! (# [deprecated = "cUIMessageWindowManager_ClearWindow(mgr, prompt_type) -> mgr.clear_window(prompt_type); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindowManager_ClearWindow (this : * mut UI :: cUIMessageWindowManager , _type_ : hap :: PromptType) -> () = 0x497764e5b17a8f3b);
    ghidra_func ! (# [deprecated = "cUIMessageWindowManager_HasPrompt(mgr, prompt_type) -> mgr.has_prompt(prompt_type); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindowManager_HasPrompt (this : * mut UI :: cUIMessageWindowManager , _type_ : hap :: PromptType) -> BOOL = 0xbf6049fd1317223a);
    ghidra_func ! (# [deprecated = "cUIMessageWindowManager_IsBusy(mgr, prompt_type) -> mgr.is_busy(prompt_type); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindowManager_IsBusy (this : * mut UI :: cUIMessageWindowManager , _type_ : hap :: PromptType) -> BOOL = 0x87e23b11ad6ebfdb);
    ghidra_func ! (# [deprecated = "cUIMessageWindowManager_IsWindowCreated(mgr, prompt_type) -> mgr.pod_noise_disappear(); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindowManager_IsWindowCreated (this : * mut UI :: cUIMessageWindowManager , _type_ : hap :: PromptType) -> i32 = 0x11d58dc7a344549c);
    ghidra_func ! (# [deprecated = "cUIMessageWindowManager_PodNoiseAppear(mgr) -> mgr.pod_noise_appear(); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindowManager_PodNoiseAppear (this : * mut UI :: cUIMessageWindowManager) -> () = 0xa3e13216972f4552);
    ghidra_func ! (# [deprecated = "cUIMessageWindowManager_PodNoiseDisappear(mgr) -> mgr.pod_noise_disappear(); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindowManager_PodNoiseDisappear (this : * mut UI :: cUIMessageWindowManager) -> () = 0xc48850f539460132);
    ghidra_func ! (# [deprecated = "cUIMessageWindow_BeginChoiceSelect(win, count) -> mgr.begin_choice_select(prompt_type, count); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindow_BeginChoiceSelect (this : * mut UI :: cUIMessageWindow , choice_count : i32) -> BOOL = 0x85f4f021c528887d);
    ghidra_func ! (# [deprecated = "cUIMessageWindow_vIsBlockedByFade(&mut window).get() -> window.is_blocked_by_fade(); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindow_vIsBlockedByFade (this : * mut UI :: cUIMessageWindow) -> BOOL = 0x30a5c219af49c7e1);
    ghidra_func ! (# [deprecated = "cUIMessageWindow_vIsWorkActive(&mut window).get() -> window.is_work_active(); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindow_vIsWorkActive (this : * mut UI :: cUIMessageWindow) -> BOOL = 0xb3bd339958901515);
    ghidra_func ! (# [deprecated = "cUIMessageWindow_vSetWindowAlpha(&mut window, alpha) -> window.set_window_alpha(alpha); // (gameext/ui/message_windows.rs)"] fn cUIMessageWindow_vSetWindowAlpha (this : * mut UI :: cUIMessageWindow , alpha : f32) -> () = 0x544b22ddc6698404);
    ghidra_func ! (# [deprecated = "cUIMinimapManager_SetGoal(mgr, goal_id) -> mgr.set_goal(goal_id); // (gameext/ui/map.rs)"] fn cUIMinimapManager_SetGoal (this : * mut UI :: cUIMinimapManager , goal_id : i32) -> () = 0x18c01480b7c79940);
    ghidra_func ! (fn cUIParts_GetBoundingRect (this : * mut UI :: cUIParts , outRect : * mut UI :: Layer :: cUIRect) -> () = 0x7c7211612580027);
    ghidra_func ! (fn cUIParts_GetExtensionByTypeId (this : * mut UI :: cUIParts , _typeId : i32) -> * mut UI :: Extend :: cUIExtendBase = 0x3d4e8e624a844d48);
    ghidra_func ! (fn cUIParts_GetImageDisplaySize (this : * mut UI :: cUIParts , outSize : * mut Math :: cVec4) -> BOOL = 0xa9658ffe3b753dc3);
    ghidra_func ! (fn cUIParts_LoadStringByHash (cup : * mut UI :: cUIParts , hash : u32 , param_3 : u32) -> () = 0x870371d179299d70);
    ghidra_func ! (# [deprecated = "cUIParts_PropagateSortLayer(&mut part, layer) -> part.set_sort_layer_recursive(layer);"] fn cUIParts_PropagateSortLayer (this : * mut UI :: cUIParts , sortLayer : u8) -> () = 0x7884e8e8a0f8f15d);
    ghidra_func ! (fn cUIParts_RenderSTRMsgDynamic (cuip : * mut UI :: cUIParts , str : * mut crate :: c_str) -> () = 0xeaf217bf75f5dd7c);
    ghidra_func ! (# [deprecated = "cUIParts_RenderTXTMsgDynamic(&mut part, text, 0, &mut scale) -> part.set_text(text); // or part.set_text_scaled(text, &mut scale) (gameext/ui/text.rs)"] fn cUIParts_RenderTXTMsgDynamic (this : * mut UI :: cUIParts , text : * mut crate :: c_wstr , flags : u32 , scaleParam : * mut UI :: TextScaleParam) -> BOOL = 0x6c09e4e52457dedb);
    ghidra_func ! (# [deprecated = "cUIParts_SetCustomTextureUV(&mut part, &mut texture, uv_min, uv_max) -> part.set_custom_texture_uv(&mut texture, uv_min, uv_max);"] fn cUIParts_SetCustomTextureUV (this : * mut UI :: cUIParts , texture : * mut Hw :: Graphics :: cTexture , uv_min : * mut f32 , uv_max : * mut f32) -> BOOL = 0xf0dee7328299f64);
    ghidra_func ! (# [deprecated = "cUIParts_SetMSGTextByCRC(&mut part, msg_ctrl, text, slot) -> part.set_msg_text_by_crc(msg_ctrl, text, slot);"] fn cUIParts_SetMSGTextByCRC (cuip : * mut UI :: cUIParts , msgCtrl : * mut UI :: cMsgCtrl , eventHash : u32 , slotIndex : u32) -> () = 0x4a66be65c580a22f);
    ghidra_func ! (# [deprecated = "cUIRect_IsMouseInside(&mut rect) -> rect.is_mouse_inside();"] fn cUIRect_IsMouseInside (this : * mut UI :: Layer :: cUIRect) -> BOOL = 0xd29b463645f5963);
    ghidra_func ! (# [deprecated = "cUIWork_Destroy(&mut work) -> work.destroy();"] fn cUIWork_Destroy (this : * mut UI :: cUIWork) -> () = 0x82b452bc97b5d3f5);
    ghidra_func ! (# [deprecated = "cVec4_Normalize(&mut v, &mut v) -> v.normalize();"] fn cVec4_Normalize (out : * mut Math :: cVec4 , vec : * mut Math :: cVec4) -> () = 0x4a4655ca3edbb957);
    ghidra_func ! (# [deprecated = "cVec4_RotateAboutX(&mut v, &mut v, angle) -> v.rotate_about_x_inplace(angle);"] fn cVec4_RotateAboutX (out : * mut Math :: cVec4 , src : * mut Math :: cVec4 , angle : f32) -> () = 0xe009590616505dbd);
    ghidra_func ! (# [deprecated = "cVec4_RotateByDegrees(&mut v, &src, angle) -> v.rotate_by_degrees_inplace(angle);"] fn cVec4_RotateByDegrees (out_vec : * mut Math :: cVec4 , in_vec : * mut Hw :: cVec3 , angle_deg : f32) -> () = 0x2678046ddb5b924d);
    ghidra_func ! (# [deprecated = "cVec4_TransformDirection(&mut v, &src, &matrix) -> v.transform_inplace(&matrix);"] fn cVec4_TransformDirection (out : * mut Math :: cVec4 , direction : * mut Hw :: cVec3 , matrix : * mut Math :: Matrix4x4f) -> () = 0x2f73a75d3f6495d3);
    ghidra_func ! (# [deprecated = "cVec4_YawBetweenXZ(&mut target, &mut origin) -> target.yaw_between_xz(&origin); // (gameext/math/mathext.rs)"] fn cVec4_YawBetweenXZ (a : * mut Math :: cVec4 , b : * mut Math :: cVec4) -> f32 = 0x7ae18513db723351);
    ghidra_func ! (# [deprecated = "cVec4_get_controlled_player_pos(&mut out) -> controlled_player_pos(scene);"] fn cVec4_get_controlled_player_pos (out_pos : * mut Math :: cVec4) -> * mut Math :: cVec4 = 0x2776a0afa43f7638);
    ghidra_func ! (# [deprecated = "cWetObjectManager_IsInsideSoundZone(mgr, &mut pos).get() -> WetObjectsRef::of(scene).is_inside_sound_zone(pos); // (gameext/object/wetness.rs)"] fn cWetObjectManager_IsInsideSoundZone (wem : * mut cModel :: cWetObjectManager , world_pos : * mut Hw :: cVec3) -> BOOL = 0x6778ca41c6022897);
    ghidra_func ! (# [deprecated = "cWetObjectManager_QueryWaterVolume(mgr, &mut pos, &mut out) -> WetObjectsRef::of(scene).query_water_volume(pos); // (gameext/object/wetness.rs)"] fn cWetObjectManager_QueryWaterVolume (wem : * mut cModel :: cWetObjectManager , world_pos : * mut Hw :: cVec3 , out_surface_pos : * mut Hw :: cVec3) -> i32 = 0xbfd38244222588ca);
    ghidra_func ! (# [deprecated = "cWetObjectManager_RegisterWetEntity(&mut mgr, entity) -> WetObjectsMut::of(scene).register_wet_entity(entity); // (gameext/object/wetness.rs)"] fn cWetObjectManager_RegisterWetEntity (this : * mut cModel :: cWetObjectManager , entity : * mut cModel :: Behavior :: Entity) -> () = 0xbc668d19a9ba532f);
    ghidra_func ! (# [deprecated = "cWetObjectManager_RegisterWetZoneEntity(&mut mgr, entity) -> WetObjectsMut::of(scene).register_wet_zone_entity(entity); // (gameext/object/wetness.rs)"] fn cWetObjectManager_RegisterWetZoneEntity (this : * mut cModel :: cWetObjectManager , entity : * mut cModel :: Behavior :: Entity) -> () = 0x92242099fda087cc);
    ghidra_func ! (# [deprecated = "cWetObjectManager_SetWetLevel(wom, level, slot) -> WetObjectsMut::of(scene).set_wet_level(slot, level); // returns false without the call for an empty slot or a level above 8 (gameext/object/wetness.rs)"] fn cWetObjectManager_SetWetLevel (wom : * mut cModel :: cWetObjectManager , level : i8 , slot : i32) -> BOOL = 0xd1b11138940346a2);
    ghidra_func ! (# [deprecated = "cWetObjectManager_UnregisterEntity(wom, entity) -> WetObjectsMut::of(scene).unregister(entity); // (gameext/object/wetness.rs)"] fn cWetObjectManager_UnregisterEntity (this : * mut cModel :: cWetObjectManager , entity : * mut cModel :: Behavior :: Entity) -> () = 0x5ee26b0d48f3db9a);
    ghidra_func ! (# [deprecated = "call_background_music(track, flags) -> play_background_music(track, flags);"] fn call_background_music (track : * mut crate :: c_str , flags : i32) -> i32 = 0x12d55b3ce8e3e28d);
    ghidra_func ! (# [deprecated = "compute_per_slot_budget(&mut chi, num_slots) -> chi.per_slot_budget(num_slots);"] fn compute_per_slot_budget (heap : * mut Hw :: cHeapInfo , num_slots : i32) -> i64 = 0x52a1567bbc34f02b);
    ghidra_func ! (fn control_pl0000_entities_by_handle (new_player : * mut cModel :: Entity :: EntityHandle) -> () = 0xff2bc27d32e44e19);
    ghidra_func ! (# [deprecated = "copyQuestInfoById_BS(quest_id, &mut info) -> copy_info(quest_id, &mut info); // (gameext/quest/api.rs)"] fn copyQuestInfoById_BS (quest_id : app :: QuestManager :: QuestID , out_quest_info : * mut app :: QuestManager :: sQuestMsgInfo) -> BOOL = 0xf7eb2d5cf7176a7b);
    ghidra_func ! (# [deprecated = "cosf(x) -> cosf(x); (gameext/math/mathext.rs, the game's CRT cosf)"] fn cosf (_X : f32) -> f32 = 0xa57692f597bff4de);
    ghidra_func ! (fn crc32 (str : * mut crate :: c_str) -> hap :: crc = 0x7c96aacf198de997);
    ghidra_func ! (# [deprecated = "createRotationMatrixFromAxisAngle(&mut mat, &mut euler, order) -> mat = Matrix4x4f::from_euler(&euler, order); // row w = (0, 0, 0, 1) (gameext/math/mathext.rs)"] fn createRotationMatrixFromAxisAngle (mat : * mut Math :: Matrix4x4f , euler_radians : * mut Hw :: cVec3 , order : cModel :: cModelWork :: Camera :: EulerOrder) -> () = 0x200ccfbab202aeff);
    ghidra_func ! (fn criCpkTocInfo_GetNumFiles (tinf : * mut Hw :: CpkTableOfContents) -> i32 = 0xe93c24511821a324);
    ghidra_func ! (fn criFsBinder_Find (handle : * mut criware :: cri_file_system_h :: CriFsBinderHn , path : * mut crate :: c_str , finfo : * mut Hw :: CriFsBinderFileInfo , exist : * mut i32) -> criware :: cri_error_h :: CriError = 0x51a871cad862813);
    ghidra_func ! (fn criFsBinder_GetContentsFileInfoByIndexForInternal (bndrid : u32 , index : i32 , cfinf : * mut Hw :: CpkContentsFile , n : i32) -> criware :: cri_error_h :: CriError = 0x2efc4c2128fafcb9);
    ghidra_func ! (fn crifsbinder_getBinderFromBID (bid : u32) -> * mut Hw :: FsBinder = 0x723a8ca6af22cce);
    ghidra_func ! (fn define_module (mrb : * mut hap :: mruby :: value_h :: mrb_state , name : u32 , outer : * mut mruby :: mruby_h :: object_h :: RClass) -> * mut mruby :: mruby_h :: object_h :: RClass = 0x6c89445904aef999);
    ghidra_func ! (# [deprecated = "eObj_IsAlwaysShowDamageNumberEnemy(obj).get() -> obj.always_shows_damage_numbers(); // (gameext/object/cobjext.rs)"] fn eObj_IsAlwaysShowDamageNumberEnemy (obj : app :: Enums :: eObj) -> BOOL = 0xeba6ed46baee2412);
    ghidra_func ! (# [deprecated = "eObj_IsBgd(obj_id) -> obj_id.is_bgd();"] fn eObj_IsBgd (obj_id : app :: Enums :: eObj) -> BOOL = 0xe1612dc4f21a38e0);
    ghidra_func ! (# [deprecated = "euler_to_quaternion(&mut out, &mut euler, order) -> out = euler.to_quaternion(order); // (gameext/math/mathext.rs)"] fn euler_to_quaternion (out_quat : * mut Math :: cVec4 , euler : * mut Hw :: cVec3 , order : cModel :: cModelWork :: Camera :: EulerOrder) -> () = 0x474417a10a59c4f1);
    ghidra_func ! (fn format_dialog_body (dst : * mut crate :: c_wstr , dst_count : i32 , src : * mut crate :: c_wstr) -> BOOL = 0x53e9117bb9a248a);
    ghidra_func ! (fn getQuestIndexFromProgressInfo (quest_id : app :: QuestManager :: QuestID) -> i32 = 0xa308349f9ee316fd);
    ghidra_func ! (# [deprecated = "getQuestsByCategory(&mut arr, category) -> quests_by_category(&mut arr, category); // (gameext/quest/api.rs)"] fn getQuestsByCategory (this : * mut crate :: generics :: DynamicArray < app :: QuestManager :: Item >, category : app :: QuestManager :: QuestCategory) -> () = 0xe3c844a3c7f37e1);
    ghidra_func ! (# [deprecated = "get_buddy_if_he_has_flag() -> buddy_if_a2(scene);"] fn get_buddy_if_he_has_flag () -> * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 = 0x3c7fb0eb4aff37ea);
    ghidra_func ! (# [deprecated = "get_colosseum_score() -> colosseum_score(); // (gameext/runtime/game_state.rs)"] fn get_colosseum_score () -> i32 = 0xa018932b596c084f);
    ghidra_func ! (# [deprecated = "get_physics_file_from_dat(ext, 0, name, 0) -> find_physics_file(ext, name); // (gameext/physics/physics_manager_ext.rs)"] fn get_physics_file_from_dat (ext_info : * mut Hw :: cFmerge , dat_index : u32 , file_name : * mut crate :: c_str , search_start : u32) -> * mut crate :: c_str = 0x70221d66cd898aac);
    ghidra_func ! (# [deprecated = "get_weapon_rate() -> total_weapon_count(); // (gameext/inventory/items.rs)"] fn get_weapon_rate () -> u32 = 0xa5cface9c85cc4a);
    ghidra_func ! (fn hap_ActionAreaMixin_GetTypeID_ActionAreaMixin () -> lib :: TypeId = 0xfbf4bf6dd807c961);
    ghidra_func ! (# [deprecated = "hap_ActionAreaMixin_ParseArea(&mut arc, name, &mut area, is_default) -> arc.read_area_property_or(c\"name\", &mut area, is_default);"] fn hap_ActionAreaMixin_ParseArea (archive : * mut lib :: Archive , pSectionName : * mut crate :: c_str , pArea : * mut hap :: Actions :: Mixins :: ActionAreaMixin , bIsDefault : u8) -> bool = 0x38433c54feb68e3e);
    ghidra_func ! (fn hap_ActionAreaMixin_vFree (this : * mut hap :: Actions :: Mixins :: ActionAreaMixin , flags : u32) -> * mut hap :: Actions :: Mixins :: ActionAreaMixin = 0xc5b7e64906f60cf4);
    ghidra_func ! (fn hap_ActionAreas_Default (this : * mut hap :: ActionAreas) -> * mut hap :: ActionAreas = 0xba7b1dd381e004a9);
    ghidra_func ! (# [deprecated = "hap_ActionAreas_IsHit(&mut areas, &mut pos) -> areas.is_hit(pos);"] fn hap_ActionAreas_IsHit (this : * mut hap :: ActionAreas , trigger_pos : * mut Math :: cVec4) -> bool = 0x48b60161e4e9a795);
    ghidra_func ! (# [deprecated = "hap_ActionAreas_IsPlayerHit(&areas) -> areas.is_player_hit();"] fn hap_ActionAreas_IsPlayerHit (this : * mut hap :: ActionAreas) -> bool = 0xd525d732fb340770);
    ghidra_func ! (# [deprecated = "hap_ActionAreas_ParseAreas(&mut areas, &mut arc) -> arc.read_areas(&mut areas);"] fn hap_ActionAreas_ParseAreas (this : * mut hap :: ActionAreas , archive : * mut lib :: Archive) -> bool = 0x3e3fd1e814705250);
    ghidra_func ! (fn hap_ActionCreateMixin_GetTypeID () -> lib :: TypeId = 0x26dcb9a17bd9fee1);
    ghidra_func ! (# [deprecated = "hap_ActionVariablesMixin_Parse(&mut vars, &mut arc) -> arc.read_variables(&mut vars);"] fn hap_ActionVariablesMixin_Parse (this : * mut hap :: ActionVariablesMixin , archive : * mut lib :: Archive) -> bool = 0xda8f458e700cae95);
    ghidra_func ! (# [deprecated = "hap_Action_Reset(&mut action) -> action.reset();"] fn hap_Action_Reset (action : * mut hap :: Action) -> () = 0x3527f255d8075f3);
    ghidra_func ! (fn hap_Action_isEnabled (action : * mut hap :: Action) -> bool = 0xcd6c65f0a2f274b5);
    ghidra_func ! (# [deprecated = "hap_Action_set_state_by_key_value(&mut action, key, value) -> action.set_state(key, value);"] fn hap_Action_set_state_by_key_value (this : * mut hap :: Action , key : hap :: hap_action_state , value : i32) -> bool = 0x64774b6b26da8a7d);
    ghidra_func ! (# [deprecated = "hap_AliasNameMap_UpsertEntry(&mut bucket, &mut crc, &mut val) -> register_char_name(scene, key, display_name); // (gameext/progress/mail.rs)"] fn hap_AliasNameMap_UpsertEntry (bucket : * mut crate :: generics :: DynamicArray < crate :: generics :: pair < u32 , hap :: HashedString > >, key_crc : * mut u32 , value : * mut hap :: HashedString) -> * mut crate :: generics :: pair < u32 , hap :: HashedString > = 0x23425593a5f889db);
    ghidra_func ! (# [deprecated = "hap_BezierCurveMixinT_AdvanceAlongCurve(&mut curve, &mut out, dist, progress) -> curve.advance_along_curve(dist, progress); // (gameext/hap/mixins.rs)"] fn hap_BezierCurveMixinT_AdvanceAlongCurve (this : * mut hap :: BezierCurveMixinT_BezierCurveAction_MyNode , outPosition : * mut Math :: cVec4 , distance : f32 , progress : f32) -> f32 = 0x6b5c2136e9be4ddb);
    ghidra_func ! (# [deprecated = "hap_BezierCurveMixinT_IsProgressPastLastSegment(&mut curve, progress) -> curve.is_past_last_segment(progress); // (gameext/hap/mixins.rs)"] fn hap_BezierCurveMixinT_IsProgressPastLastSegment (this : * mut hap :: BezierCurveMixinT_BezierCurveAction_MyNode , progress : f32) -> bool = 0xdbf9582412342a01);
    ghidra_func ! (# [deprecated = "hap_BezierCurveMixinT_lt_hap_BezierCurveAction_MyNode_gt__Parse(&mut curve, &mut arc) -> arc.read_curve(&mut curve);"] fn hap_BezierCurveMixinT_lt_hap_BezierCurveAction_MyNode_gt__Parse (this : * mut hap :: BezierCurveMixinT_BezierCurveAction_MyNode , archive : * mut lib :: Archive) -> bool = 0xb2892e566f443e0b);
    ghidra_func ! (fn hap_BezierCurveMixin_dtor (this : * mut hap :: BezierCurveMixin) -> () = 0xb35bd23447022fb3);
    ghidra_func ! (# [deprecated = "hap_CommandsMixin_reset(&mut cmd) -> cmd.reset();"] fn hap_CommandsMixin_reset (this : * mut hap :: CommandsMixin :: CommandsMixin) -> () = 0x154d976cbc5e536);
    ghidra_func ! (# [deprecated = "hap_CommandsMixin_send(&mut cmd) -> cmd.send();"] fn hap_CommandsMixin_send (this : * mut hap :: CommandsMixin :: CommandsMixin) -> i32 = 0xad922c9491cd6fcf);
    ghidra_func ! (fn hap_ConditionMixin_dtor (this : * mut hap :: ConditionMixin) -> () = 0x392ae09870378a2d);
    ghidra_func ! (fn hap_DocumentSystem_rebuild_fully (this : * mut hap :: DocumentSystem) -> () = 0x1c7f6e1f07ad8f6);
    ghidra_func ! (# [deprecated = "hap_ElevatorAction_RequestFloor(&mut action, floor, arrive_time, is_ride) -> action.request_floor(floor, arrive_time, is_ride); // (gameext/world/elevator.rs)"] fn hap_ElevatorAction_RequestFloor (this : * mut hap :: ElevatorAction , floor : i32 , arriveTime : f32 , isRide : bool) -> () = 0x2262f7ac7ad369d);
    ghidra_func ! (# [deprecated = "hap_ElevatorAction_WarpCompanionToElevator(&mut action) -> action.warp_companion(); // (gameext/world/elevator.rs)"] fn hap_ElevatorAction_WarpCompanionToElevator (this : * mut hap :: ElevatorAction) -> () = 0xcfc3beda4f3fb132);
    ghidra_func ! (# [deprecated = "hap_EntityLayoutAction_Allocate(&mut action) -> action.construct();"] fn hap_EntityLayoutAction_Allocate (this : * mut hap :: EntityLayoutAction) -> * mut hap :: EntityLayoutAction = 0x3f3182068ef5511a);
    ghidra_func ! (fn hap_EntityLayoutsMixin_vGetTypeID () -> lib :: TypeId = 0x694d1f9b00963eee);
    ghidra_func ! (# [deprecated = "hap_FastTravel_ResolveTravelPointTransform(&mut ft, &mut pos, &mut rot, &mut key) -> travel_points(hap) / fast_travel(scene, codename);"] fn hap_FastTravel_ResolveTravelPointTransform (ft : * mut hap :: FastTravel , outPos : * mut Math :: cVec4 , outRot : * mut Math :: cVec4 , codename : * mut hap :: HashedString) -> bool = 0xbf83b9bc8d28608);
    ghidra_func ! (# [deprecated = "hap_FastTravel_transporterIsEnabled(&mut ft, &mut key) -> travel_points(hap);"] fn hap_FastTravel_transporterIsEnabled (this : * mut hap :: FastTravel , codeName : * mut hap :: HashedString) -> bool = 0x78c905c87eceeacf);
    ghidra_func ! (# [deprecated = "hap_FastTravel_transporterIsReadyToUnlock(ft, &mut name) -> transporter.is_ready_to_unlock(scene); // (gameext/world/access_points.rs)"] fn hap_FastTravel_transporterIsReadyToUnlock (this : * mut hap :: FastTravel , codeName : * mut hap :: HashedString) -> bool = 0x64924a907360020);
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
    ghidra_func ! (# [deprecated = "hap_MultiConditionMixin_is_ok(&mc) -> mc.is_ok();"] fn hap_MultiConditionMixin_is_ok (this : * mut hap :: ConditionMixins :: MultiConditionMixin) -> bool = 0x8f7eef436cead338);
    ghidra_func ! (# [deprecated = "hap_NoAnimalArea_get_by_animal_pos(&mut pos) -> find_no_animal_area(scene, pos);"] fn hap_NoAnimalArea_get_by_animal_pos (target_pos : * mut Math :: cVec4) -> * mut hap :: NoAnimalArea = 0x84b367d7ea36d477);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_ResolveDataIds(this) -> cutscene.resolve_data_ids(); // (gameext/hap/cutscene.rs)"] fn hap_PhaseEventAction_ResolveDataIds (this : * mut hap :: PhaseEventAction) -> () = 0x136c26911b270ae2);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_clearQueue() -> clear_phase_event_queue(scene); // (gameext/hap/cutscene.rs)"] fn hap_PhaseEventAction_clearQueue () -> () = 0x1bb95bb7b1d9bf45);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_load(this) -> cutscene.load(); // (gameext/hap/cutscene.rs)"] fn hap_PhaseEventAction_load (phase : * mut hap :: PhaseEventAction) -> bool = 0x4f8ae451c7838083);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_pause(this) -> cutscene.pause(); // (gameext/hap/cutscene.rs)"] fn hap_PhaseEventAction_pause (this : * mut hap :: PhaseEventAction) -> bool = 0x9b5b7f6ca8095e6a);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_play(this) -> cutscene.play(); // (gameext/hap/cutscene.rs)"] fn hap_PhaseEventAction_play (this : * mut hap :: PhaseEventAction) -> bool = 0x7cf1ce2e56ce067a);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_playImm(this) -> cutscene.play_imm(); // (gameext/hap/cutscene.rs)"] fn hap_PhaseEventAction_playImm (this : * mut hap :: PhaseEventAction) -> bool = 0x37b2b0505201feeb);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_playQueued() -> play_queued_phase_event(scene); // (gameext/hap/cutscene.rs)"] fn hap_PhaseEventAction_playQueued () -> () = 0x9ef5c1303714028e);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_releaseData(this) -> cutscene.release_data(); // (gameext/hap/cutscene.rs)"] fn hap_PhaseEventAction_releaseData (this : * mut hap :: PhaseEventAction) -> bool = 0x712b92fb8bdf8284);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_resume(this) -> cutscene.resume(); // (gameext/hap/cutscene.rs)"] fn hap_PhaseEventAction_resume (this : * mut hap :: PhaseEventAction) -> bool = 0x357a6b7155ecae51);
    ghidra_func ! (# [deprecated = "hap_PhaseEventAction_stop(cutscene) -> action.stop_cutscene();"] fn hap_PhaseEventAction_stop (this : * mut hap :: PhaseEventAction) -> bool = 0x37e3bdac591e6f17);
    ghidra_func ! (# [deprecated = "hap_PuidCondition_check(&mut condition) -> condition.check();"] fn hap_PuidCondition_check (this : * mut hap :: PuidCondition) -> bool = 0x8de32d5cef4e88ed);
    ghidra_func ! (# [deprecated = "hap_RecoveryArea_get_on_hit_by_pos(&mut pos) -> find_recovery_area(scene, pos);"] fn hap_RecoveryArea_get_on_hit_by_pos (target_pos : * mut Math :: cVec4) -> * mut hap :: RecoveryArea = 0xb17bd01091de9907);
    ghidra_func ! (# [deprecated = "hap_RecoveryState_start_fade(&mut state) -> state.start_fade(scene);"] fn hap_RecoveryState_start_fade (this : * mut hap :: RecoveryState) -> () = 0x58e9004780bd7124);
    ghidra_func ! (# [deprecated = "hap_SaveState_saveToMemory(state, flag) -> state.save_to_memory(flag); // (gameext/progress/save.rs)"] fn hap_SaveState_saveToMemory (save_state : * mut hap :: SaveState , should_save : bool) -> bool = 0x1016d524ef0fcc98);
    ghidra_func ! (# [deprecated = "hap_SaveState_saveToMemoryPoint(state, point) -> state.save_to_memory_point(point); // (gameext/progress/save.rs)"] fn hap_SaveState_saveToMemoryPoint (this : * mut hap :: SaveState , hash : * mut hap :: HashedString) -> bool = 0xafa76da5131149f7);
    ghidra_func ! (# [deprecated = "hap_SignalManager_has_signal(&mut manager, &mut signal) -> signal.is_pending();"] fn hap_SignalManager_has_signal (this : * mut hap :: SignalManager , signal : * mut hap :: Signal) -> bool = 0x354fc6e6d94cb7a5);
    ghidra_func ! (# [deprecated = "hap_SignalManager_signal(&mut manager, &mut puid, &mut state) -> manager.signal(&mut puid, &mut state);"] fn hap_SignalManager_signal (sm : * mut hap :: SignalManager , puid : * mut hap :: Puid , hap_state : * mut hap :: State) -> bool = 0xe8013d4da6524607);
    ghidra_func ! (# [deprecated = "hap_SignalManager_try_add_signal(&mut manager, &mut signal) -> manager.try_add_signal(&mut signal);"] fn hap_SignalManager_try_add_signal (this : * mut hap :: SignalManager , signal : * mut hap :: Signal) -> bool = 0xd11feff5a63c10a6);
    ghidra_func ! (# [deprecated = "hap_Signal_arr_free(&mut signals.arr) -> signal_manager.flush_pending();"] fn hap_Signal_arr_free (this : * mut crate :: generics :: Array < hap :: Signal >) -> () = 0xcd0868fcec44810a);
    ghidra_func ! (# [deprecated = "hap_State_Copy(&mut dst, &mut src) -> dst.copy_from(&src);"] fn hap_State_Copy (dst : * mut hap :: State , src : * mut hap :: State) -> () = 0x35b96db536104f33);
    ghidra_func ! (fn hap_State_init_state_by_crc (hap_state : * mut hap :: State , hashed_string : hap :: hap_action_state) -> () = 0x4a9528fb6965f476);
    ghidra_func ! (# [deprecated = "hap_System_ClearGameState(&mut g_HAP_SYSTEM) -> reset_hap_state(scene);"] fn hap_System_ClearGameState (system : * mut hap :: System) -> () = 0xc5108b6c56d8f574);
    ghidra_func ! (# [deprecated = "hap_System_IsGroupLoading(&mut game_globals().g_HAP_SYSTEM, group) ->game_globals().g_HAP_SYSTEM.is_group_loading(group); // group from HapGroupGrid.group_of(grid_id)"] fn hap_System_IsGroupLoading (this : * mut hap :: System , group : u32) -> bool = 0xd04273d7ebe68d1e);
    ghidra_func ! (# [deprecated = "hap_System_get_action_by_id(this, ..) -> this.action_by_id_ptr(..);"] fn hap_System_get_action_by_id (system : * mut hap :: System , scene_id : u32) -> * mut hap :: Action = 0xf39d62d8ec109df5);
    ghidra_func ! (fn hap_System_reset_haps (system : * mut hap :: System) -> () = 0xb5b521ff4f084887);
    ghidra_func ! (# [deprecated = "hap_TalkMan_end_talk(talk_man) -> talk_man.end_talk(); // (gameext/hap/system.rs)"] fn hap_TalkMan_end_talk (this : * mut hap :: TalkMan) -> bool = 0xe3442333ab4cc01d);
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
    ghidra_func ! (# [deprecated = "hap_scene_state_SceneStateSystem_clear(&mut g_StateObject_SceneState) -> SceneStateSystemMut::of(scene).clear_all(); // (gameext/progress/scenestate.rs)"] fn hap_scene_state_SceneStateSystem_clear (this : * mut hap :: scene_state :: SceneStateSystem) -> () = 0xe66118af63e09b66);
    ghidra_func ! (# [deprecated = "hap_scene_state_SceneStateSystem_clearGroup(&mut g_StateObject_SceneState, &mut group) -> SceneStateSystemMut::of(scene).clear_group(group); // (gameext/progress/scenestate.rs)"] fn hap_scene_state_SceneStateSystem_clearGroup (this : * mut hap :: scene_state :: SceneStateSystem , group_name : * mut hap :: HashedString) -> () = 0x5477bea54fb5d7b6);
    ghidra_func ! (# [deprecated = "hap_scene_state_SceneStateSystem_forward_scene_state(sys, name) -> sys.forward_scene_state(name); // (gameext/progress/scenestate.rs)"] fn hap_scene_state_SceneStateSystem_forward_scene_state (system : * mut hap :: scene_state :: SceneStateSystem , scene_state : * mut hap :: SceneStateName) -> bool = 0x914ef66583602004);
    ghidra_func ! (# [deprecated = "hap_scene_state_SceneStateSystem_has(sys, crc) -> has_scene_state_crc(crc); // (gameext/progress/scenestate.rs)"] fn hap_scene_state_SceneStateSystem_has (ssss : * mut hap :: scene_state :: SceneStateSystem , state_crc : hap :: crc) -> bool = 0xc90846d1d8af21a2);
    ghidra_func ! (fn hap_scene_state_SceneStateSystem_has_2 (sssssss : * mut hap :: scene_state :: SceneStateSystem , scene_state_name : * mut hap :: HashedString) -> bool = 0xe8995d32af026b51);
    ghidra_func ! (fn hap_scene_state_SceneStateSystem_rebuild (this : * mut hap :: scene_state :: SceneStateSystem , event : * mut hap :: scene_state :: DocumentModifiesEvent) -> () = 0x6d15d3629003936b);
    ghidra_func ! (# [deprecated = "hap_scene_state_SceneStateSystem_reset(this, ..) -> this.reset_state_name(..);"] fn hap_scene_state_SceneStateSystem_reset (ssss : * mut hap :: scene_state :: SceneStateSystem , scene_state_name : * mut hap :: SceneStateName) -> bool = 0xab34e5f313a3ef09);
    ghidra_func ! (# [deprecated = "hap_scene_state_SceneStateSystem_set(this, ..) -> this.set_state_hashed(..);"] fn hap_scene_state_SceneStateSystem_set (system : * mut hap :: scene_state :: SceneStateSystem , SCENE_STATE : * mut hap :: HashedString) -> bool = 0xc0bdaca797c2ac63);
    ghidra_func ! (fn hap_scene_state_SceneState_AddToActiveStates (this : * mut crate :: generics :: DynamicArray < hap :: SceneState >, new : * mut hap :: SceneState) -> () = 0x902b5e052023e694);
    ghidra_func ! (fn hap_scene_state_SceneState_GetSceneStateCombinedByCRC (array : * mut crate :: generics :: DynamicArray < hap :: SceneState >, crc : * mut hap :: crc) -> * mut hap :: SceneState = 0xa87debbac9f441d4);
    ghidra_func ! (fn hap_scene_state_SceneState_exists_check (hashed_scene_state : * mut hap :: HashedString , array : * mut crate :: generics :: DynamicArray < hap :: SceneState >) -> * mut hap :: SceneState = 0x54f599746ca8ea86);
    ghidra_func ! (# [deprecated = "hasReachedSubPhase(&mut phase, cstr_sub, true) -> phase.has_reached_subphase(c\"Sub\");"] fn hasReachedSubPhase (this : * mut sys :: GlobalPhase , subPhase : * mut crate :: c_str , inclusive : BOOL) -> BOOL = 0xdbf2828338b86849);
    ghidra_func ! (# [deprecated = "initializeFadeAnimation(fade_id, sort_layer, start_color, end_color, duration, name, param) -> FadeManager::start(fade_id, sort_layer, start_color, end_color, duration, c\"Name\", param);"] fn initializeFadeAnimation (fade_id : i32 , fadeFlag : i32 , startColor : i32 , endColor : i32 , duration : u32 , animationType : * mut crate :: c_str , additionalParam : u32) -> i32 = 0x1381f412f064a58c);
    ghidra_func ! (# [deprecated = "isCurrentSubPhase(&mut phase, cstr_sub) -> phase.is_current_subphase(c\"Sub\");"] fn isCurrentSubPhase (this : * mut sys :: GlobalPhase , subPhase : * mut crate :: c_str) -> BOOL = 0xb9c671a92f486c58);
    ghidra_func ! (# [deprecated = "isDlcQuest(quest_id) -> is_dlc_quest(quest_id); // (gameext/quest/api.rs)"] fn isDlcQuest (quest_id : i32) -> BOOL = 0x36d9908f12deffb4);
    ghidra_func ! (# [deprecated = "isHackingBgObjId(obj_id) -> enemy.is_bg_object();"] fn isHackingBgObjId (obj_id : app :: Enums :: eObj) -> bool = 0x6d0d72c1a980edc0);
    ghidra_func ! (fn isItemRequiredByActiveQuest (itemId : cModel :: Behavior :: BAB :: EItemId) -> BOOL = 0x20e993f4337b3a4d);
    ghidra_func ! (fn isQuestCompletable (quest_id : app :: QuestManager :: QuestID , quest_state : app :: QuestManager :: QuestStateValue) -> BOOL = 0x98a33ec8df006f06);
    ghidra_func ! (# [deprecated = "isSubPhaseInRange(&mut phase, cstr_start, cstr_end) -> phase.subphase_in_range(c\"Start\", c\"End\");"] fn isSubPhaseInRange (this : * mut sys :: GlobalPhase , start : * mut crate :: c_str , end : * mut crate :: c_str) -> BOOL = 0x75af40bdfb7a43c9);
    ghidra_func ! (# [deprecated = "isSubQuestActive(id).get() -> is_sub_quest_active(id); // (gameext/quest/api.rs)"] fn isSubQuestActive (id : app :: QuestManager :: QuestID) -> BOOL = 0x807502bb8bd82a79);
    ghidra_func ! (fn kh_get_iv (mrb : * mut hap :: mruby :: value_h :: mrb_state , h : * mut mruby :: mruby_h :: object_h :: iv_tbl , key : u32) -> u32 = 0xc1858bb31ac520e9);
    ghidra_func ! (fn lib_DynamicArray_lt_hap_ActionVariable_gt__Insert (this : * mut crate :: generics :: DynamicArray < hap :: Actions :: ActionVariable >, new : * mut hap :: Actions :: ActionVariable) -> bool = 0x1f693b44da1e73c9);
    ghidra_func ! (fn lib_DynamicArray_lt_hap_Action_ptr_hap_configure_Allocator_gt__ResetArray (array : * mut crate :: generics :: DynamicArray < * mut hap :: Action >) -> () = 0x90c583a83d87a459);
    ghidra_func ! (fn lib_DynamicArray_lt_hap_BezierCurveAction_MyNode_gt__dtor (this : * mut crate :: generics :: DynamicArray < hap :: MyNode >) -> () = 0xf58c9ff448a126d7);
    ghidra_func ! (# [deprecated = "lib_HashedString_AssignReference(&mut target, &mut source) -> target = HashedStr::from_handle(&source, token)?.into_handle(); // an owned HashedStr is copied with .clone() (gameext/runtime/hashed_str.rs)"] fn lib_HashedString_AssignReference (target : * mut hap :: HashedString , source : * mut hap :: HashedString) -> () = 0x40739f32fa062b1a);
    ghidra_func ! (# [deprecated = "lib_HashedString_GetActionStateStringByCrc(state) -> action_state_text(state);"] fn lib_HashedString_GetActionStateStringByCrc (crc : hap :: hap_action_state) -> * mut crate :: c_str = 0x11b7b25ecc4570d1);
    ghidra_func ! (fn lib_HashedString_InsertStringToHashMap (hash : * mut hap :: HashedString , pString : * mut crate :: c_str) -> () = 0xc3101aad82611a9a);
    ghidra_func ! (fn lib_HashedString_ReleaseHashedString (hashed_string : * mut hap :: HashedString) -> () = 0x663e3c598b8c5c4);
    ghidra_func ! (# [deprecated = "lib_HashedString_new_by_quest_id(&mut out, quest_id) -> HashedStr::from_quest_id(quest_id); // (gameext/runtime/hashed_str.rs)"] fn lib_HashedString_new_by_quest_id (buffer : * mut hap :: HashedString , quest_id : app :: QuestId) -> * mut hap :: HashedString = 0xaafebeb270bc27ab);
    ghidra_func ! (# [deprecated = "lib_detail_ReclaimableNodeHead_GetNextLive(head) -> slot.emit_event_stopped(id, stop_reason); // (gameext/runtime/message_slot.rs)"] fn lib_detail_ReclaimableNodeHead_GetNextLive (link : * mut lib :: detail :: ReclaimableNodeHead) -> * mut lib :: ReclaimablePriorityNode = 0xb58aa01aca32a36c);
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
    ghidra_func ! (# [deprecated = "lib_message_slot_Slot_ReleaseConnections(slot) -> slot.emit_event_stopped(id, stop_reason); // (gameext/runtime/message_slot.rs)"] fn lib_message_slot_Slot_ReleaseConnections (slot : * mut lib :: message_slot :: Slot) -> bool = 0x2e6b7f46abf1bd8d);
    ghidra_func ! (# [deprecated = "lib_tr_SerializeClassMixin_lt_app_area_Area_gt__SerializePtr(archive, &mut slot) -> Area::serialize(&mut slot, archive);"] fn lib_tr_SerializeClassMixin_lt_app_area_Area_gt__SerializePtr (archive : * mut lib :: Archive , area : * mut * mut app :: area :: Area) -> bool = 0x90c92ed77a738d24);
    ghidra_func ! (fn lib_tr_VariantCore_find_variant_by_crc (crc : u32) -> * mut lib :: variants :: VariantCore = 0x7388d99d0a09034a);
    ghidra_func ! (# [deprecated = "lib_tr_Variant_GetIntPtr(&mut variant) -> variant.int_mut();"] fn lib_tr_Variant_GetIntPtr (variant : * mut lib :: variants :: Variant) -> * mut i32 = 0x28714e7753caa017);
    ghidra_func ! (# [deprecated = "load_or_get_texture_resources(&mut out, wta, wtp) -> cTextureResource::load_or_get(wta, wtp); // (gameext/hw/graphics/texture.rs)"] fn load_or_get_texture_resources (out : * mut * mut Hw :: Texture :: cTextureResource , wta : * mut Hw :: Texture :: WTBHeader , wtp : * mut Hw :: Texture :: WTBHeader) -> BOOL = 0xf51f331ac49833ae);
    ghidra_func ! (# [deprecated = "load_subfile(&mut archive, name, index) -> unsafe { archive.load_subfile::<T>(\"name\", index) };"] fn load_subfile (ext_info : * mut Hw :: cFmerge , file_extension : * mut crate :: c_str , index : u32) -> * mut hap :: SubFileInfo = 0x8e2360a84ba1022);
    ghidra_func ! (# [deprecated = "matrix_to_euler(&mut out, &mut mat, order) -> mat.to_euler(order); // (gameext/math/mathext.rs)"] fn matrix_to_euler (out_euler : * mut Math :: cVec4 , matrix : * mut Math :: Matrix4x4f , euler_order : cModel :: cModelWork :: Camera :: EulerOrder) -> () = 0xb7f35c0479773b7c);
    ghidra_func ! (# [deprecated = "memfree(addr, amount) -> memfree_sized(addr, amount);"] fn memfree (addr : * mut () , amount : u64) -> () = 0x84dd196cc30a0b66);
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
    ghidra_func ! (# [deprecated = "multiply_quaternions(&mut out, &mut lhs, &mut rhs) -> out = lhs.quat_mul(rhs); // (gameext/math/mathext.rs)"] fn multiply_quaternions (out_quat : * mut Math :: cVec4 , lhs : * mut Math :: cVec4 , rhs : * mut Math :: cVec4) -> () = 0xa6588dba141ecd99);
    ghidra_func ! (# [deprecated = "notifyItemAcquired(item, not_added) -> show_item_notice(ui, item, not_added.get()); // (gameext/ui/item_notice.rs)"] fn notifyItemAcquired (item : cModel :: Behavior :: BAB :: EItemId , not_added : BOOL) -> () = 0x9463780965fb8f5a);
    ghidra_func ! (# [deprecated = "phase_jump_starting(&mut scene_mgr, pg, label) -> phase_jump(&subphase);"] fn phase_jump_starting (isSceneMainStarted : * mut cModel :: Behavior :: SceneManager , globalPhaseIdentifier : i32 , phaseLabel : * mut crate :: c_str) -> BOOL = 0x55392edfaf8c7766);
    ghidra_func ! (# [deprecated = "phase_jump_with_loadscreen(&mut scene_mgr, pg, label, &mut settings) -> phase_jump_with_settings(&subphase, &mut settings);"] fn phase_jump_with_loadscreen (scene_manger : * mut cModel :: Behavior :: SceneManager , phaseIdentifier : i32 , phaseLabel : * mut crate :: c_str , settings : * mut cModel :: PhaseJumpSettings) -> BOOL = 0x7c4cddb94bff703d);
    ghidra_func ! (# [deprecated = "phasejump_confident(pg, label) -> phase_jump_with_mode(&subphase, PhaseJumpMode::InPlace);"] fn phasejump_confident (phase_group : i32 , subphase : * mut crate :: c_str) -> () = 0xd09344fd1db381f7);
    ghidra_func ! (# [deprecated = "quaternion_to_euler(&mut out, &mut quat, order) -> out = quat.quat_to_euler(order); // (gameext/math/mathext.rs)"] fn quaternion_to_euler (out_euler : * mut Hw :: cVec3 , quat : * mut Math :: cVec4 , order : cModel :: cModelWork :: Camera :: EulerOrder) -> () = 0x4161b8fe89495893);
    ghidra_func ! (fn raycast_geometry (hit_result : * mut Fw :: RaycastHit , from : * mut Math :: cVec4 , to : * mut Math :: cVec4 , layer_mask : i32) -> BOOL = 0x573527aebc9159c1);
    ghidra_func ! (fn read_controller_state () -> () = 0x7b2bf5e8f21a8ec9);
    ghidra_func ! (# [deprecated = "remote_control_machines(player, &mut em.get_handle(), play_effect, update_save) -> em.remote_control(scene, player, play_effect != 0, update_save != 0); // (gameext/enemy/em_base.rs)"] fn remote_control_machines (pl0000 : * mut cModel :: Behavior :: BAB :: Pl0000 :: Pl0000 , entity_handle : * mut cModel :: Entity :: EntityHandle , play_control_effect : i32 , updateSaveData : i32) -> () = 0x3c9b0bfd182b00eb);
    ghidra_func ! (# [deprecated = "rotateVectorAroundAxis(&mut out, &mut v, &mut euler, order) -> out = v.rotated_by_euler(euler, order); // (gameext/math/mathext.rs)"] fn rotateVectorAroundAxis (out : * mut Math :: cVec4 , vec : * mut Math :: cVec4 , euler_radians : * mut Math :: cVec4 , order : cModel :: cModelWork :: Camera :: EulerOrder) -> () = 0x1576155b140da000);
    ghidra_func ! (fn setSceneEntity (pString : * mut crate :: c_str , entity : * mut cModel :: Behavior :: Entity) -> bool = 0xfe571a500a40c6b2);
    ghidra_func ! (# [deprecated = "sinf(x) -> crt_math::sinf(x); // (gameext/math/crt_math.rs, re-exported in mathext.rs)"] fn sinf (_X : f32) -> f32 = 0x1a6a91589e5bc741);
    ghidra_func ! (fn spawn_main_character (phase_group : i32) -> () = 0x17abe750fb7c8f38);
    ghidra_func ! (fn spawn_menu_message_dialog (text : * mut crate :: c_wstr , param_2 : i32) -> i32 = 0x4fe5485e6f69471a);
    ghidra_func ! (# [deprecated = "tbwakeup(mode) -> open_tb_wakeup(mode); // (gameext/ui/core_menu.rs)"] fn tbwakeup (number : i32) -> () = 0x249b46293ce3d9c);
    ghidra_func ! (fn theSystem_handlePendingHaps (system : * mut hap :: System) -> () = 0x9fe1c82b6d6a5ed3);
    ghidra_func ! (fn theSystem_invalidate_caches (system : * mut hap :: System) -> () = 0x7179d092c463964b);
    ghidra_func ! (# [deprecated = "ui_call(huds, idx) -> hud.trigger_damage_hud(); // (gameext/ui/hud.rs)"] fn ui_call (player_hud : * mut crate :: generics :: StaticArray < UI :: sUICtrl , 8 >, index : i32) -> () = 0xa80a9de00754c26c);
    ghidra_func ! (# [deprecated = "visible_radar_map(mgr, bit_idx, enable) -> mgr.set_radar_visible(bit_idx, enable); // (gameext/ui/map.rs)"] fn visible_radar_map (mgr : * mut UI :: PauseMapManager , bit_idx : u32 , enable : BOOL) -> () = 0x2c5424aed72ab57d);
    #[doc = r" The slot and binding ID of every binding above; `nierbindings::hooks::resolve_bindings`"]
    #[doc = r" writes the address the host knows for each ID into its slot."]
    #[allow(deprecated)]
    static BINDING_SLOTS: &[(&AtomicUsize, u64)] = &[
        (&Achievement_IsSecretTrophy.0, 0x9c2408370cd51064),
        (&Achievement_has.0, 0x7e85f60fcd322d3f),
        (&Achievement_increment.0, 0x6da9908fd3de585f),
        (&Achievement_set.0, 0x73599a211d3841df),
        (&ActEventManager_IgnoreCategories.0, 0x7f0b77f635969c4e),
        (&ActEventManager_IsCategoryIgnored.0, 0xac24ac9e279ccae4),
        (&ActEventManager_PushEvent.0, 0xcabd8f330e952979),
        (&ActEventManager_PushEventAt.0, 0xc6dd8144619c40f),
        (&AddItemOrChip.0, 0x268615a0628a388f),
        (&AllLightSources_checkFlashLightState.0, 0x23df9dde527b41cc),
        (&AllocParticleEmitterMaybe.0, 0xf91291c81a485adc),
        (&AnimalRespawnManager_ClearLists.0, 0xcf9f820e4a41b1f9),
        (&AnimalRespawnManager_CountBySource.0, 0x76b8129370b65983),
        (
            &AnimalRespawnManager_RegisterTrackedAnimal.0,
            0x96a576d0066f0d67,
        ),
        (&AnimationManagerNodes_GetSlotDuration.0, 0x582c07458672c895),
        (
            &AnimationManagerNodes_GetSlotSequenceNode.0,
            0x7fa3029cfd341aef,
        ),
        (&AnimationManagerNodes_GetSlotSpeed.0, 0x1f39821df87b7fe3),
        (&AnimationManagerNodes_GetSlotTime.0, 0xa4ad66c79acde175),
        (&AnimationManagerNodes_IsSlotFinished.0, 0xc8d56b0367ed3390),
        (&AnimationManagerNodes_ReleaseSlotSeqs.0, 0x293b40aee0ad6680),
        (&AnimationManagerNodes_SetBlendPoint.0, 0x3de029e27c7784e4),
        (&AnimationManagerNodes_SetSpeed.0, 0x546676813717eef3),
        (&AnimationManagerNodes_StopSlot.0, 0x4f90a96408e617e5),
        (&AnimationManager_AddMotionPack.0, 0xc9ec1d401579e335),
        (&AnimationManager_AttachSeqToSlot.0, 0xe3250103a4011974),
        (&AnimationManager_BindSourceArchives.0, 0x669fa3122a61cb4e),
        (
            &AnimationManager_BindSourceArchivesIfNeeded.0,
            0x47f3144ccf1fdeb8,
        ),
        (&AnimationManager_FindMotHeader.0, 0xe57dc9b5c2084665),
        (&AnimationManager_FindSeqFile.0, 0x538f699050e1c0f0),
        (&AnimationManager_HasNodeFlag.0, 0x48c01506fb5e8931),
        (
            &AnimationManager_IsSlotFinishedOrEmpty.0,
            0x64f49044a0d3f546,
        ),
        (&AnimationManager_IsSourceBound.0, 0xa21595d203f3b84c),
        (&AnimationManager_JumpSlotTo.0, 0xf7582f824896fbd3),
        (&AnimationManager_LoadSeqFile.0, 0x8b749e9758871f64),
        (&AnimationManager_PlayAnimation.0, 0xf71d7bd13d85a52b),
        (&AnimationManager_PlayMot.0, 0xd7fa08044d2277b),
        (&AnimationManager_SetSourceBoundFlag.0, 0x8391cf3602fed82c),
        (&AnimationManager_SweepSlotTo.0, 0x34103036234b85fe),
        (&AnimationManager_Tick.0, 0x304aad972b046722),
        (&Animation_Motion_Node_Destroy.0, 0xbf97babfe88ec32),
        (&ApplyNodeShootingParamsToGun.0, 0x60b77f01b6fb46df),
        (&ApplyRequestedDisplayMode.0, 0x8b8551217f1ee0cf),
        (&ArchiveItemsManager_can_sell.0, 0xc8da9a20065622eb),
        (&ArchiveItemsManager_sell.0, 0x15b011df4828ffcc),
        (&AssignMetaParamHandle.0, 0x10f37e82862ee516),
        (&Audio_GetExpressionVolume.0, 0xf673b5b073a5d8d1),
        (&AutoLockonList_ResetBonusTimer.0, 0x3bd6ba7d7b64e52),
        (&AutoLockonStruct_CanLockOnToObjId.0, 0x15725c06800dfc6f),
        (&AutoLockonStruct_CountEnemiesInRadius.0, 0x14744139b96d29c0),
        (
            &AutoLockonStruct_FindBestTargetInConeExcluding.0,
            0xfb3201599c5a8970,
        ),
        (&AutoLockonStruct_FindEntityByObjId.0, 0x36150a63b72f1de2),
        (
            &AutoLockonStruct_FindNearestEntityInLocalSpace.0,
            0x25f448f930c573ed,
        ),
        (
            &AutoLockonStruct_FindNearestEntityWithinRange.0,
            0x3fcb8b5efe319953,
        ),
        (
            &AutoLockonStruct_FindNearestFightListEnemy.0,
            0x16890e9ede8e2cc3,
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
            &AutoLockonStruct_RaiseCombatAlertTimer.0,
            0x71d8969fcf37bbda,
        ),
        (
            &AutoLockonStruct_RequestDisableInputPopup.0,
            0xcafd3b918175887e,
        ),
        (
            &AutoLockonStruct_SetLockonDisableTimer.0,
            0x4f5a7b6c6b67f3d3,
        ),
        (&AutoLockonStruct_ShowDamageNumber.0, 0xa7d2b62d3f4e05b5),
        (
            &AutoLockonStruct_ShowDamageNumberAtPosition.0,
            0x1045e48ceee9830a,
        ),
        (&BaAnimal_ApplyDamageHit.0, 0x9557de0020a04018),
        (&BaAnimal_ClearRideInteractionTarget.0, 0xcee3c97836a0f043),
        (&BaAnimal_DismountRider.0, 0x352f2e9316a44483),
        (&BaAnimal_ShouldIgnoreDamageFrom.0, 0x6a6474df9555cf53),
        (&BaAnimal_SpawnFootstepParticle.0, 0x19fd1cb50ce1f557),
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
        (&Baa010_ApplyRiddenVelocity.0, 0x4533c886f64e9672),
        (&Baa010_DismountRider.0, 0x4c8e94f377b85273),
        (&Baa010_SetMoveTargetAndIdleTimer.0, 0x2e9116fed0ff95c0),
        (&BehaviorAnim_ctor.0, 0x2b6449ded36ec386),
        (&BehaviorAppBase_AddMotionPack.0, 0x7dd251bc04f590af),
        (
            &BehaviorAppBase_BindAnimSourceArchives.0,
            0xaab26a32edd0b624,
        ),
        (&BehaviorAppBase_CheckBehaviorFlag.0, 0xf9f8cd55c59943ba),
        (&BehaviorAppBase_ClearMoveRequest.0, 0x865dd79d8c91c9bf),
        (&BehaviorAppBase_ClearPathRequest.0, 0x1df8c74c09f7dcef),
        (&BehaviorAppBase_ClearRouteRequest.0, 0xb068f260139e8072),
        (&BehaviorAppBase_ClearTurnRequest.0, 0x51910bfd864a37f9),
        (&BehaviorAppBase_HasMotion.0, 0x8694870a2c52ff0d),
        (&BehaviorAppBase_InitHealth.0, 0xc5a05f3119bd0bde),
        (
            &BehaviorAppBase_ReleaseSlotSeqsAndClearFlags.0,
            0x2868813dbcaf00aa,
        ),
        (&BehaviorAppBase_SetHealth.0, 0xfeaf866843932ee5),
        (&BehaviorAppBase_SetMaxHealth.0, 0xddd0788d8f858a75),
        (
            &BehaviorAppBase_TickAnimWithRootMotion.0,
            0x1c38b3bd35b37bf1,
        ),
        (&BehaviorAppBase_ctor.0, 0xb3a62007b4ecb8eb),
        (&BehaviorAppBase_doDrops.0, 0x77176f4d806b2877),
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
        (
            &BehaviorBullet_AttachAnchor0ToEntityBone.0,
            0xe25c6a13e821acb4,
        ),
        (
            &BehaviorBullet_AttachAnchor1ToEntityBone.0,
            0x15a9948d1cf5ef81,
        ),
        (&BehaviorBullet_SetAnchor1WorldPos.0, 0xd33f976522b628f4),
        (&BehaviorBullet_SetEffectByContainerId.0, 0x7f64a3bcb536db7c),
        (&BehaviorBullet_SetExplodeEffectIds.0, 0xfdafc572f2d30a88),
        (&BehaviorBullet_SetHitEffectIds.0, 0x6ff8b17e2a229c18),
        (&BehaviorBullet_SetHomingPosition.0, 0xe1f9403c059da4c2),
        (&BehaviorBullet_SetHomingTarget.0, 0x1847e2d4df0328f5),
        (
            &BehaviorBullet_SetHomingTargetViaPosition.0,
            0xc536c5d0b2262db8,
        ),
        (&BehaviorBullet_SetImpactSoundName.0, 0x4ba646f1246e1910),
        (
            &BehaviorBullet_SetScaleAndRootMotionScale.0,
            0xec4e575bd4f97865,
        ),
        (&BehaviorBullet_SetupBullet.0, 0x1c9bdd95183783e3),
        (&BehaviorDoor_Close.0, 0x4e92ccb270d43b3),
        (&BehaviorDoor_IsPlayedCharOutsideArea.0, 0xd3b923fd1b8a7239),
        (&BehaviorDoor_Open.0, 0xdffa240e0792c6dd),
        (&BehaviorDoor_SetClosed.0, 0x68464bb9929ce2ee),
        (&BehaviorDoor_SetOpened.0, 0xd86b498c85d0f0b7),
        (&BehaviorDoor_isOpen.0, 0x15c7026f430e89b6),
        (
            &BehaviorDrop_UpdateDropGravityAndBounce.0,
            0x4c55f3b714a04c50,
        ),
        (&BehaviorDrop_vActivateDrop.0, 0x7ea083e2e0e805e),
        (&BehaviorExtensionInfo_GetByTypeId.0, 0x5c1b80587049d9f),
        (&BehaviorExtension_Attach.0, 0x729ac688755c3285),
        (&BehaviorExtension_Detach.0, 0x2ec3f328f2b50481),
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
            &BehaviorFunnel_EmitAppearEffectAndSnapToOwner.0,
            0x9864d9319c6cd2df,
        ),
        (&BehaviorFunnel_EmitDisappearEffect.0, 0xc06893a68b79ca04),
        (&BehaviorFunnel_FirePodLaser.0, 0xa1a14cd74a3ef52d),
        (
            &BehaviorFunnel_GetBulletLaunchPosition.0,
            0xfe6ebc68f4606cd1,
        ),
        (
            &BehaviorFunnel_GetProgramChargeStepProgress.0,
            0x4e149e9022b49a3d,
        ),
        (&BehaviorFunnel_GetShotBulletCount.0, 0x67f0741d52e0aba1),
        (
            &BehaviorFunnel_IsInPodGlideOrAirActionState.0,
            0xbac073b0e9e286e2,
        ),
        (&BehaviorFunnel_RequestMotionState.0, 0x276383f476bf8200),
        (&BehaviorFunnel_ResetChargeLv1.0, 0xd4f56df1ee24fa11),
        (&BehaviorFunnel_ResetChargeLv2.0, 0x6175c5262b358e51),
        (
            &BehaviorFunnel_ResetFireCooldownOnPress.0,
            0xdd9a42cbe49687a2,
        ),
        (&BehaviorFunnel_ResetFishingState.0, 0x9fd0953f576a0e39),
        (&BehaviorFunnel_ResetProgram.0, 0x34d1ae95da35e074),
        (&BehaviorFunnel_ResetProgramCharge.0, 0x4082377e6b33bd3f),
        (&BehaviorFunnel_ScheduleProgramEnd.0, 0xb19b22b03714cb58),
        (&BehaviorFunnel_SetActive.0, 0xba94b8cedae05900),
        (&BehaviorFunnel_SetLockOnTarget.0, 0x51c47dc19a05ce12),
        (&BehaviorFunnel_SetLookAtPoint.0, 0xd59711e1b3f334f5),
        (&BehaviorFunnel_SetProgramCooldown.0, 0x803394fcf38b8647),
        (&BehaviorFunnel_StartProgram.0, 0x4a2adf80d662fcd7),
        (
            &BehaviorFunnel_StopAllProgramLoopSounds.0,
            0x27351fba1c7d0bbe,
        ),
        (&BehaviorFunnel_StopAtPos.0, 0xac5aefcdc7b8871f),
        (
            &BehaviorFunnel_StopLaserChargeEffectAndSound.0,
            0xc2f2f071e9a8d255,
        ),
        (
            &BehaviorHackingGround_EmitHazardParticle.0,
            0xbd22f0dd62f25515,
        ),
        (
            &BehaviorHacking_ApplyHackingClearedState.0,
            0xc498f6116ab10935,
        ),
        (&BehaviorHacking_SetExActionState.0, 0x40b711f8451f6669),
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
        (&BehaviorSetItem_ctor.0, 0xfefb3d4d28a14bdd),
        (&BehaviorSetItem_pick.0, 0x46fa5f678e756311),
        (&BehaviorSetItem_vOnPickup.0, 0x848a1e398da6b6c5),
        (
            &BehaviorTransporterBa_vClearActivateRequest.0,
            0x783409426724c10f,
        ),
        (
            &BehaviorTransporterBa_vRequestActivate.0,
            0xc55404e89c888d77,
        ),
        (&BehaviorWeapon_AttachToParent.0, 0x69f66446c832fa0c),
        (&BehaviorWeapon_DetachFromOwnerHands.0, 0x18eab19cd7ea31da),
        (&BehaviorWeapon_EmitDisappearEffect.0, 0x14e32c010643c823),
        (&BehaviorWeapon_EndFlyToPoint.0, 0x3103ece8e05beb71),
        (&BehaviorWeapon_EndLaunch.0, 0x570d7d263e96b05a),
        (&BehaviorWeapon_EndThrow.0, 0x73abcf462dc6bef6),
        (&BehaviorWeapon_HideWithParticle.0, 0xc25293dba3812974),
        (&BehaviorWeapon_IsHeldOrTransitioning.0, 0xf39cb91a0a476081),
        (&BehaviorWeapon_IsMaxCharged.0, 0xf60431570382d4),
        (&BehaviorWeapon_PlayIdleMotion.0, 0x392007457ac57640),
        (&BehaviorWeapon_PlayMotion.0, 0xa6e7370254dd96b1),
        (&BehaviorWeapon_ReleaseThrow.0, 0x71ddb5737e0c2fc),
        (&BehaviorWeapon_SetOwner.0, 0x9531074ad8b683c8),
        (&BehaviorWeapon_SetRootMotionXzScale.0, 0xbbd17d26043414b1),
        (&BehaviorWeapon_Sheathe.0, 0xca7b70473801e9c1),
        (&BehaviorWeapon_ShowWithParticle.0, 0x7f297660b5535259),
        (&BehaviorWeapon_StartFlyToPoint.0, 0xfb8fa50fe36dc11d),
        (&BehaviorWeapon_StartLaunch.0, 0x5faea6d0f81c5520),
        (&BehaviorWeapon_StartThrow.0, 0x8fc628cb41306b80),
        (&Behavior_DetachSoundSources.0, 0x989cbb771b1e0365),
        (&Behavior_GetScenePropIndex.0, 0x3fe5a0054c042025),
        (&Behavior_HasLayoutUserSlotBit.0, 0x44b91d96bf40e8c0),
        (&Behavior_InitModelWork.0, 0x27df9d07bd52cef4),
        (&Behavior_LoadCollision.0, 0x3b32b4c802c06f56),
        (&Behavior_RegisterAliasByCRC.0, 0xc9e3494f83c7e714),
        (&Behavior_SetCameraAlpha.0, 0x55fb4feb9cb631ed),
        (&Behavior_SetDocumentNodeInt.0, 0xe143c03e7cf51f5a),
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
        (&BoneAttachment_AttachToEntityBone.0, 0xa6f28fffd7d1386f),
        (&BoneAttachment_CopyFrom.0, 0xbd47ec449b63a93c),
        (&BoneAttachment_GetTargetEntity.0, 0xb8e0b734d5471407),
        (&BoneAttachment_RegisterOwner.0, 0x482f89b9b090fb3c),
        (&BoneAttachment_Reset.0, 0xcdff6482b359e4bb),
        (&BoneLookAtController_ClearLookAt.0, 0xd5737fe7a398f53d),
        (&BoneLookAtController_InitBones.0, 0x244facc6d7d4517c),
        (&BoneLookAtController_SetLookLimits.0, 0x5cb25dcdf1f40315),
        (
            &BoneLookAtController_SetLookLimitsAsymmetric.0,
            0x9b68b670af843b90,
        ),
        (&BuildSaveStateSnapshot.0, 0x5bdf037aa5271bef),
        (&BuildTransformationMatrix.0, 0x433a7ed92ed30957),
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
        (&ChapterSelect_JumpToPhase.0, 0xaf3e5c14f7605912),
        (&CharacterController_ClearInputBuffers.0, 0x737276dcf3b8c1f7),
        (
            &CharacterController_ClearLockOnDevicePress.0,
            0xb0acecf5aa9da902,
        ),
        (
            &CharacterController_GetGamepadCameraBasis.0,
            0xea97b40e7f039794,
        ),
        (&CharacterController_GetMoveAngle.0, 0xecf78e3df675f96c),
        (&CharacterController_GetMoveMagnitude.0, 0xb924db275ea6eadc),
        (
            &CharacterController_GetMoveMagnitudeSq.0,
            0xc2b7addde727b109,
        ),
        (&CharacterController_GetMoveYaw.0, 0xcc506f5f545f3d8c),
        (
            &CharacterController_GetSelf_DestructHeldTime.0,
            0xa16cf31b10af5be1,
        ),
        (&CharacterController_GetTurnAngle.0, 0xcf4d84c7341b1e9c),
        (&CharacterController_GetTurnInput.0, 0x8ca7938248201a8e),
        (&CharacterController_GetTurnMagnitude.0, 0x2bb8e16add7494a9),
        (
            &CharacterController_GetTurnMagnitudeSq.0,
            0x506ec1d2afd81f79,
        ),
        (&CharacterController_GetTurnYaw.0, 0xb627c5bf7eeb09cc),
        (&CharacterController_IsCameraResetHeld.0, 0x8e94a9a85c00bc20),
        (
            &CharacterController_IsCameraResetPressed.0,
            0x8a8c5095053ce601,
        ),
        (&CharacterController_IsDashBuffered.0, 0xf16480f1a177c7f1),
        (
            &CharacterController_IsHeavyAttackBuffered.0,
            0x73a8093b0681635b,
        ),
        (&CharacterController_IsHeavyAttackHeld.0, 0x6a59004ec621b967),
        (
            &CharacterController_IsHeavyAttackPressed.0,
            0x77d7cef948289dd1,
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
        (&CharacterController_IsLightAttackHeld.0, 0xdbafa5ea2eff2377),
        (
            &CharacterController_IsLightAttackPressed.0,
            0xa4dc8ff8722688aa,
        ),
        (&CharacterController_IsLockOnBuffered.0, 0xc72e18416cf55dcd),
        (
            &CharacterController_IsLockOnDeviceBuffered.0,
            0xcaffd5d67554c644,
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
        (&CharacterController_IsShootBuffered.0, 0x6579bb81bd24041a),
        (&CharacterController_IsShooting.0, 0x6c9e44be9e7203e0),
        (
            &CharacterController_IsSwitchWeaponSetPressed.0,
            0xe8474b6af8254129,
        ),
        (&CharacterController_IsUseItemPressed.0, 0xacbafca202d96f8c),
        (
            &CharacterController_SetControlledPlayer.0,
            0xdb71f1dbdba5a385,
        ),
        (
            &CharacterController_SetPressBufferFrames.0,
            0x3ec4ccb592d5d57c,
        ),
        (&CharacterController_ctor.0, 0xdc644bb937f3dfc3),
        (&CheckTriggers_FindHitDisabledArea.0, 0x72850d8740d52ea6),
        (&Collision_SweepCapsuleByChannelPreset.0, 0xe77c6828e0cd87e),
        (&ComputeGridXZ.0, 0xea042e63849d3bab),
        (&ConvertLocalizationToWchar.0, 0x1aaf51406364a173),
        (&CreateComputeShaderFromBlob.0, 0xd1ba153d12ac4dbc),
        (&CreateConstantBufferWithData.0, 0xdd7b3c2f298b5527),
        (&CreateFixedSizeDepthSurface.0, 0x72b11b233498b912),
        (&CreatePixelShaderFromBytecode.0, 0x4d4d84d6cdbbd759),
        (&CreateSceneStateNameFromString.0, 0x53a3ab5ab7317649),
        (&CreateSoundEvent.0, 0xa0f8740cd1543273),
        (&CreateSoundEventAtPosition.0, 0x7e3854121f639c26),
        (&CreateTextureResourceFromDesc.0, 0xe37e2c6e72add7f3),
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
        (
            &DropManager_ClearActiveDropsAndPickups.0,
            0x5b71076278badd73,
        ),
        (&DropManager_ClearSecondaryDrops.0, 0xb9b9ad99220964f9),
        (&DxgiFormatBytesPerPixel.0, 0x6228a370638177e1),
        (&DynamicVec3Array_Parse.0, 0x752126d79a60ab7),
        (&EffectArea_ClearAreaFlags.0, 0x39833ee70369b849),
        (&EffectArea_SetAreaActive.0, 0x9d740626612a04fe),
        (&EffectContainerId_FindEffectEntry.0, 0xf20c64b1b0554ebf),
        (&EffectContainerId_GetObjIdAsString.0, 0x80cb04106ee890ba),
        (&EffectHandle_SetParticleSocket.0, 0x18731cf94da946f9),
        (&EffectResourceEntry_Allocate.0, 0x8ff22841dde03b26),
        (&EffectResourceEntry_InsertIntoBTree.0, 0xc1da5466249c7f12),
        (&EffectResourceId_EffFileExists.0, 0x343fb5a8d097a99),
        (&EffectResourceId_Find.0, 0x6a5a76ce3272068f),
        (&EffectResourceId_HasSstRemapped.0, 0x830e2841f91f5097),
        (&EffectResourceId_RegisterSimple.0, 0x3364ec8341918f19),
        (&Effect_ControllerBase_AddEffect.0, 0xa5b4eb7a961a584c),
        (
            &Effect_ControllerBase_DestroyAllEffects.0,
            0x3292424a2030c16c,
        ),
        (&Effect_ControllerNormalImpl_disable.0, 0x94a8c6787180b381),
        (&Effect_NodeFree.0, 0x288c286fcfa6d88b),
        (&Effect_NodeTreeInsert.0, 0xf0b0f8e88762a0ed),
        (&Em0030Parts_TriggerSuicideExplosion.0, 0xcf18074572fc94b2),
        (
            &Em0030Parts_UpdateWeaponAndBulletSpawns.0,
            0x162a2c47259291a8,
        ),
        (&Em0030_CountActiveSubUnits.0, 0x7efdc2d286bd3e4),
        (&Em0090_vApplyShieldDamage.0, 0x5f450e27f26c7858),
        (&Em0090_vTryPartnerAction.0, 0x9d2311ff869f3de5),
        (&Em1080_ReleaseCorpseBody.0, 0x8730817afcff16bd),
        (&Em1080_SetCorpseVisualMode.0, 0x3e361d120874305f),
        (
            &EmBaseManagerImplement_vHasControlledEnemy.0,
            0x37f3aa88a0b8fe31,
        ),
        (&EmBaseManagerImplement_vIsHijacked.0, 0xb42396082eb7b0ba),
        (&EmBase_1406b7880.0, 0x6569c84a2be698fb),
        (&EmBase_1406faaa0.0, 0x2eaeeaf94b811b79),
        (&EmBase_ApplyCombustEffect.0, 0x2b153e73fd891dfe),
        (&EmBase_ApplyStunEffect.0, 0x637f1030db024151),
        (&EmBase_CalculateDamage.0, 0x85c6f76d08a489f0),
        (&EmBase_CanBeStunned.0, 0x6fc495fb349dc88b),
        (&EmBase_CanBeTaunted.0, 0x5b36458c1695cc05),
        (&EmBase_ClearHateTarget.0, 0xa9d19b34a4d7fb3e),
        (&EmBase_EmitViewerParticle.0, 0x504f99a30fdd1d7a),
        (&EmBase_EndVoltEffect.0, 0xda90048554738432),
        (&EmBase_FireAimedBulletFromBone.0, 0xeb4e5ae51473276),
        (&EmBase_FireBone130Bullet.0, 0x60fe0c06dde99ec),
        (&EmBase_FireControlledHeadBullet.0, 0xbced00ed65f1823),
        (&EmBase_FireControlledWeaponShot.0, 0x485f5299e6901aa),
        (&EmBase_FireHoverFlightBullet.0, 0xb70ecd5652dc0100),
        (&EmBase_FireRingSpread21Bullets.0, 0x19de8a1f5eed1ab0),
        (&EmBase_GetAttackDamageScale.0, 0xd5bddb2906b037dd),
        (&EmBase_GetCharacterController.0, 0xafd2c35ccdf7dc29),
        (&EmBase_GetExpInfoByLevel.0, 0xb4c73847acbc2607),
        (&EmBase_IsVoltEffectActive.0, 0xae4c9e8887aea0e0),
        (&EmBase_KillAfterHackOver.0, 0x4e89c814a5c0027d),
        (&EmBase_OnAccBoostHijacked.0, 0x24b74e32d0d7d13e),
        (&EmBase_OnHijacked.0, 0xe0eb45a53b9b7bb2),
        (
            &EmBase_ResetRecoveryCollisionPositions.0,
            0xb414eee0048f6271,
        ),
        (&EmBase_SetClosestAvoidEntity.0, 0x9fcc38e2dc3789e8),
        (&EmBase_SetHateTarget.0, 0x39c94c4cf355b20d),
        (&EmBase_SetMoveLockTimer.0, 0xb0a7e6da4da1e73d),
        (&EmBase_SetTargetHandle.0, 0x86d800e222f617bf),
        (&EmBase_SetupViewerPlacement.0, 0xf16995325587447c),
        (&EmBase_SpawnFootstepParticle.0, 0xf9fad9cad4e338e9),
        (&EmBase_SpawnShockwaveRingBullet.0, 0xcc2f5dbc4dd8189e),
        (&EmBase_TickAnimWithRootMotion.0, 0x965915d08ea4324c),
        (&EmBase_TryEnterStunState.0, 0xa9056df1fdb6bd2d),
        (&EmBase_TryNotice.0, 0x104149f72fac38fa),
        (&EmBase_UpdateAggroTarget.0, 0x3c9e366eb4bad9d8),
        (&EmBase_UpdateAttachedLaserBeam.0, 0x354b4fae73c0c084),
        (&EmBase_UpdateAttackHitboxes.0, 0x267be6c3b0c86374),
        (&EmBase_UpdateBuddyFootPrintFollow.0, 0xf4ce67f52b7a9a2b),
        (&EmBase_UpdateCombustEffect.0, 0x51fa0f684ae76e18),
        (&EmBase_UpdateControlledEnemyCamera.0, 0xbc11374e1d34adcd),
        (&EmBase_UpdateElectricShieldAttack.0, 0x7e8719d554c11ddd),
        (&EmBase_UpdateFlashlightTaunt.0, 0xcaf3a1975fd2d95d),
        (&EmBase_UpdateFootstepSounds.0, 0x7c6cd3052775029f),
        (&EmBase_UpdateGravityAndTriggerPush.0, 0x713979625cdf77c5),
        (
            &EmBase_UpdateGravityZoneAndGroundCollision.0,
            0x536392ee2d5ad74,
        ),
        (&EmBase_UpdateGroundAndWallCollision.0, 0xd3261f0fc180262e),
        (
            &EmBase_UpdateGroupFormationAndCooldowns.0,
            0x8391e3b6a3b56ef7,
        ),
        (&EmBase_UpdateHackedAndSubjugatedState.0, 0xd3a2b317ae267620),
        (&EmBase_UpdateHackingPropagationBeam.0, 0xeb307d56b88979a3),
        (&EmBase_UpdateHijackBoostEffect.0, 0x96e838c3c4352ddf),
        (&EmBase_UpdatePlayerControlledEnemy.0, 0xba1750f3b8291bf7),
        (&EmBase_UpdateRiddenInput.0, 0x591e9249e29291d9),
        (&EmBase_UpdateSlopePitchRoll.0, 0x135205343a0ecc06),
        (&EmBase_UpdateTargetLookAtAngles.0, 0xb6b667f5141ff581),
        (&EmBase_UpdateWeaponAutoFire.0, 0xded949aba2da9ed1),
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
        (&EmBase_vSetLevel.0, 0xd0cc899d18f1e989),
        (&EmBase_vUpdateCameraAlpha.0, 0x1ff526336b65aace),
        (&EmParts_SetOwnerEntity.0, 0xb01c9729961cb237),
        (&EmParts_SetSingleBoneAttach.0, 0x780b6307a2bb04cc),
        (&EmParts_SyncBonesAndResetModel.0, 0x7caceb44e9075a08),
        (&EmParts_SyncBonesToOwner.0, 0xc1454a1666d21b3b),
        (&EnableMapSystem.0, 0x86972298d1730d56),
        (&EntityHandleRelated_UpdateHeadLookAt.0, 0x2db048008806dada),
        (&EntityHandle_ClearHpGaugeTimer.0, 0xa1347484a561a74f),
        (&EntityHandle_Destroy.0, 0x8018dd4ebe861eb5),
        (&EntityHandle_GetBehaviorIfLoaded.0, 0x3f3d939facacec70),
        (&EntityHandle_GetExLockOn.0, 0xc1a411368480c2d7),
        (&EntityHandle_GetExLockon.0, 0x3ffe6e9bcb70e577),
        (&EntityHandle_GetExWeaponInfo.0, 0x8d14d86d9d96622e),
        (&EntityHandle_RequestHpGauge.0, 0x457dc60c61c79b74),
        (&EntityHandle_Reset.0, 0x6957470955dab5f7),
        (&EntityHandle_ShowDamageNumber.0, 0xa89e539eeeb2294e),
        (
            &EntityHandle_ShowDamageNumberAtPosition.0,
            0x21d513d67fd2aaaf,
        ),
        (&EntityHandle_ShowRecoveryNumber.0, 0x97bdf8ede16f3dae),
        (&EntityHandle_UpdateHackingGaugeHud.0, 0x8336c82173e630d5),
        (&EntityInfoPool_AssignEntityInfo.0, 0xf15abd5891315d9),
        (&EntitySpawnParams_ctor.0, 0xf9d0bbfd914ead71),
        (&Entity_GetAnimationManager.0, 0xf8fd68058e24a250),
        (&Entity_GetTimeScale.0, 0xf7fa7679f5981777),
        (&Entity_SetBaseTimeScale.0, 0xff301ed9ae16d26a),
        (&Entity_SetPosition.0, 0x598f5dbc566ec7f),
        (&Entity_SetRotation.0, 0xac08256a7617635f),
        (&Entity_SetScale.0, 0xcfdad97e9e6ceabf),
        (&Entity_SetTimeScale.0, 0xe374a0f559126447),
        (&Entity_StartHacking.0, 0xa9c4e549eeacaea5),
        (&Entity_StartHitStop.0, 0x1f867915a074467),
        (&Entity_TryGetPosition.0, 0x1be1f4848116c220),
        (&Entity_TryGetRotation.0, 0xa9c78846f04a1b00),
        (&Entity_UpdateTimeScale.0, 0x42587db968d15497),
        (&EspLight_RegisterType0.0, 0x71acac05843203ae),
        (&EspManager_KillAllSubScreenEffects.0, 0xef0b8f99f2f6ee19),
        (&Event_ActorDataHolder_FindActorIndex.0, 0x3b4ec7be08c93091),
        (&Event_ActorDataHolder_FindEventMot.0, 0xfe473a8606df7051),
        (&Event_ActorModule_Lookup.0, 0x4c19f99a8a35b379),
        (&Event_AreAllWorksIdle.0, 0xf55cd24cc6479c26),
        (&Event_CameraDataHolder_FindCameraMot.0, 0x83a76ca3eb4567dd),
        (&Event_CameraSlot_ctor.0, 0x803c7d6e25f41933),
        (&Event_CameraSlot_dtor.0, 0xf35f269e9bddb013),
        (
            &Event_CutDataHolder_Convert30FpsTo60Fps.0,
            0x7b7ff17fc0775c8f,
        ),
        (
            &Event_CutDataHolder_RebuildCumulativeFrames.0,
            0x50e12e6c4739f862,
        ),
        (&Event_DataId_GetCurrentCut.0, 0xd7549ebe34c19f24),
        (&Event_DataId_GetCurrentCutFrame.0, 0x1143c17c227310a9),
        (&Event_DataId_GetCurrentFrame.0, 0xf2bffae0217e3089),
        (&Event_DataId_GetMovieHandleId.0, 0x7d46743b68db1312),
        (&Event_DataId_GetPlayWork.0, 0x3d04090c93255b05),
        (&Event_DataId_GetTotalFrames.0, 0x61b4c7c5bc4cafe2),
        (&Event_DataId_HasPendingNextEvent.0, 0x808cac42d2752eaa),
        (&Event_DataId_Init.0, 0xd4fa5f8caa6a250b),
        (&Event_DataId_IsCompleted.0, 0xecd2a80ec0a23d6e),
        (&Event_DataId_IsFinished.0, 0x7024155b3c1ce910),
        (&Event_DataId_IsFullyReady.0, 0x4bc0d5426712d25d),
        (&Event_DataId_IsGameplayEvent.0, 0x57fc2c300eec847c),
        (&Event_DataId_IsLoadedOrRunning.0, 0xee2371ab8ca3bfaf),
        (&Event_DataId_IsLoading.0, 0x9a5350facaf3aa1f),
        (&Event_DataId_IsRunning.0, 0xa8860e226c6c21c0),
        (&Event_DataId_JumpToCut.0, 0x9b3ec2005e505e5d),
        (&Event_DataId_Load.0, 0xacc0c26ba623084c),
        (&Event_DataId_LoadSubEvent.0, 0x9d442459ef0d6431),
        (&Event_DataId_Play.0, 0x97a5c4ad70d1171),
        (&Event_DataId_Release.0, 0xc316ac249d574101),
        (&Event_Ease.0, 0x75333ae1a45cbd1d),
        (&Event_EaseInCosine.0, 0xc890b1d29d7ab612),
        (&Event_EaseOutSine.0, 0x412c19328153fdc7),
        (&Event_EffectModule_Setup.0, 0x153c346a2c32b462),
        (&Event_EvalCardinalSpline.0, 0x7231c2c1ffcb7bb7),
        (&Event_FindActorBehavior.0, 0xab83d45bd97b1da7),
        (&Event_ForceStopAllWorks.0, 0xe606848ecf03c9d6),
        (&Event_FormatDebugPath.0, 0x8a9c584d3730e7eb),
        (&Event_GetDebugModeFlags.0, 0x3a013c0067339bfb),
        (&Event_GetDefaultCutFrameRate.0, 0x5d26e501efb38bf3),
        (&Event_GetFilterMode.0, 0x32891c7b7d67623),
        (&Event_GetFrameStep.0, 0x80745fb3a4a549b9),
        (&Event_GetRunningDataIdByIndex.0, 0xf40166839d54ee54),
        (&Event_GetRunningWorkCount.0, 0xf5d217c04686f943),
        (&Event_HasActiveNonSubEvent.0, 0x6b1dd0d7a9c849dd),
        (&Event_IsAnyWorkSkipDisabled.0, 0xf3d24409c092a3d3),
        (
            &Event_ProgressModule_GetEffectiveFrameStep.0,
            0x11fc72a24241cbb2,
        ),
        (&Event_ProgressModule_IsAtEnd.0, 0xa92afe97773ab7fd),
        (&Event_ProgressModule_RequestSkip.0, 0xd5c3a74df39caca2),
        (&Event_ProgressModule_Setup.0, 0x8c3d352b63730b75),
        (&Event_RequestSkipRunningWorks.0, 0x3a30fb8292796be6),
        (&Event_SceneData_ClampLaunch.0, 0xcb3ccba5462e71f7),
        (&Event_SceneData_IsLaunchInRange.0, 0x9d0f6c2a5bf88be9),
        (&Event_SceneData_ResolveLaunches.0, 0x5adf41cdf27ff634),
        (&Event_SceneData_Unload.0, 0xebc0fbed70114f8e),
        (&Event_SceneData_UnloadEffectsAndAudio.0, 0x9a275e3ac1899283),
        (&Event_SetControlledPlayerSuspended.0, 0x9bc31a21a6768178),
        (&Event_SetDualMotorVibration.0, 0xeae89a6bb36e2496),
        (&Event_SetEntitySuspend.0, 0xec3fb7fdb84208dd),
        (&Event_SetEntityTransform.0, 0xa21fe6419aa55ceb),
        (&Event_SetNextEventId.0, 0xb0ad9d6b86fd432a),
        (&Event_SetPlayerInput.0, 0xaf0cceb2b1ceda66),
        (&Event_SetStopped.0, 0xec59beda5ff45598),
        (&Event_StopAllWorks.0, 0xd8e38fb8ff4bf7cd),
        (&Event_StopVibration.0, 0xccaa454066bc3add),
        (
            &Event_WorkRegistry_RegisterLoadedEvent.0,
            0x7da9169eb06cae72,
        ),
        (&Event_WorkRegistry_ResetLoadedEvents.0, 0x5ddfecd15b96a737),
        (
            &Event_WorkRegistry_SetLastUpdatedEvent.0,
            0xbfe69848550f204e,
        ),
        (
            &Event_WorkRegistry_SetNextEventWithFallback.0,
            0x48c8e9533e040601,
        ),
        (
            &Event_WorkRegistry_UnregisterLoadedEvent.0,
            0x3118ed4e7a1ef5b8,
        ),
        (&Event_Work_ReleaseAndReset.0, 0x67ec034036f79085),
        (&ExAnimationTable_HasAnimType.0, 0x809ef6747b25064e),
        (&ExAnimationTable_ResetActiveAnim.0, 0x17208b204f17f09e),
        (&ExAnimationTable_SelectAnim.0, 0xca6ad9505daa9c84),
        (&ExAtkCombo_Advance.0, 0x3fef32356035f085),
        (&ExAtkCombo_BranchAnyInput.0, 0xb6c1ba3b9c7d3a8b),
        (&ExAtkCombo_BranchBatting.0, 0xddb9720e301b6704),
        (&ExAtkCombo_BranchHit.0, 0xf518d86e912f74f4),
        (&ExAtkCombo_BranchLand.0, 0xeb9707d8cfd0f30a),
        (&ExAtkCombo_BranchNear.0, 0xa83351e471deb8c6),
        (&ExAtkCombo_BranchOff.0, 0xefcdc5dde2be40c9),
        (&ExAtkCombo_BranchOn.0, 0x741810b52f5d14f9),
        (&ExAtkCombo_BranchRapid.0, 0x710ed58f42268277),
        (&ExAtkCombo_BranchRapidOnce.0, 0xae2f3701ab38e2b0),
        (&ExAtkCombo_BranchScrHit.0, 0x984dfcc6914a5f11),
        (&ExAtkCombo_BranchTrig.0, 0xfbb3cca3e5ce282d),
        (&ExAtkCombo_IsLooping.0, 0xdcb49cd82b4bc61c),
        (&ExAtkCombo_NextPart.0, 0xc2f04f1a4a3fb72c),
        (&ExAtkCombo_PreviewAdvance.0, 0x8a82d22e2fdaab0e),
        (&ExAtkCombo_Reset.0, 0x6babad03af0c8292),
        (&ExAtkCombo_SetComboState.0, 0x2e4a4446b309ea5a),
        (&ExAtkCombo_SetTrigFlag.0, 0xf727da662b4b0490),
        (&ExAtkCombo_TickResetTimer.0, 0xc769fd81a5b5df2a),
        (&ExAtkCombo_TickTimeLimit.0, 0xec0ad67132cc8250),
        (&ExAtkCombo_UpdateRapidInput.0, 0x5f9f86b53b08d5ba),
        (&ExAttack_GetFirstHitEntity.0, 0xbf9523bf8b1bca06),
        (&ExAttack_GetHitByIndex.0, 0x15c6360a697afab1),
        (&ExAttack_HasHitConnected.0, 0xf553401cb215cbc6),
        (&ExAttack_Init.0, 0xd927babe3435ac05),
        (&ExAttack_ResetHits.0, 0x7e80d4057302769d),
        (&ExAttack_ctor.0, 0x819d925a9315698a),
        (&ExAttack_dtor.0, 0x67a73ca17758599f),
        (&ExBezierPath_Clear.0, 0x8746c8a7c70ee3e2),
        (&ExBezierPath_LoadEnemyWayBxm.0, 0xb64deba33981ab45),
        (&ExBezierPath_vAdvancePath.0, 0x257b58b2248daeb4),
        (&ExBezierPath_vAdvancePathGuided.0, 0x9aac52acf64c39aa),
        (&ExBezierPath_vAdvancePathWithRotation.0, 0x752cbe46db10ae30),
        (&ExCatch_ApplyLinkedTransform.0, 0x87816fa23eda8280),
        (&ExCatch_GetLinkedCatch.0, 0x3a8b5f8f3a5f327d),
        (&ExCatch_GetOwnerPosition.0, 0xcde688228dcce552),
        (&ExCatch_IsLinkedInState2.0, 0xfd5bbbb6cd6281fc),
        (&ExCatch_IsMutuallyLinked.0, 0x55c8511b8336719b),
        (&ExCatch_Link.0, 0xb5609ef3e5b90e2f),
        (&ExCatch_ResetState.0, 0x5b90c52c0abc06ca),
        (&ExCollision_ClearFlags.0, 0xa10cdf342a049611),
        (&ExCollision_CommitFramePos.0, 0x55237cf1268f50ea),
        (&ExCollision_GetOOBMax.0, 0x4298efc5baaee5ed),
        (&ExCollision_ResetHitResult.0, 0xab197cbbef646b42),
        (&ExCollision_ResetIfDisabled.0, 0x6be4549b5bc764ba),
        (
            &ExCollision_ResolvePenetrationDisplacement.0,
            0x1dd6e8311702a6ef,
        ),
        (&ExCollision_SetFlags.0, 0x73d7c805cfe031e8),
        (&ExCollision_SetLayerMasks.0, 0x925c4631c13bf9f),
        (&ExCollision_SetPositions.0, 0xdcc47533d22fbe6b),
        (&ExCollision_SetScenePropIndex.0, 0xf606251de4f8120a),
        (&ExCollision_SetupRayCheck.0, 0x3a1607bdf1e6bd8),
        (&ExCollision_SetupSphereCheck.0, 0x19aa596466caaefa),
        (&ExCollision_SyncMinFromOOBMax.0, 0x7bc4157249d73364),
        (&ExCollision_TransformPrevPos.0, 0xdb085168c884e7fc),
        (&ExCollision_UpdateCapsuleSweep.0, 0x2f63b3c9fd33aa05),
        (&ExCollision_UpdateRayCollision.0, 0x981682448bc6bb1),
        (
            &ExCollision_update_bounds_from_OOB_check.0,
            0xc3ed7e4b02e4a70,
        ),
        (&ExDamage_AppendCDmgHitWk.0, 0xb52605c3140da9a8),
        (&ExDamage_CheckForDamage.0, 0x15a0321544c7a96b),
        (&ExDamage_DmgWkCount.0, 0xe4fa078a1cdbcb51),
        (&ExDamage_GetCDmgByIndex.0, 0x16983c8441c1e640),
        (&ExDamage_GetDmgHitWkByIndex.0, 0x847ac752e905cfb2),
        (&ExDamage_Init.0, 0xfa32cfd99263fedc),
        (&ExDamage_ResetHitCount.0, 0x6c89d9f2f6b520f1),
        (&ExEmInfo_BranchHit.0, 0x24ce53face5af351),
        (&ExEmInfo_BranchLand.0, 0x784cbf1a39127e7),
        (&ExEmInfo_BranchNear.0, 0xe039d72375098296),
        (&ExEmInfo_BranchScrHit.0, 0xe1b32c1f1b1b4e4a),
        (&ExEmInfo_CalcAttackTurnScale.0, 0xebe6a7ca84e23ddd),
        (&ExEmInfo_GetCurrentEmInfo.0, 0xc402ac68d9174092),
        (&ExEmInfo_HasCurrentMoveFlag21.0, 0x43ca671e926db68c),
        (&ExEmInfo_IsActiveInfoTurnScaleEnabled.0, 0x408744ac73b95c67),
        (&ExEmInfo_NextPart.0, 0x4a37af59769a6c6c),
        (&ExEmInfo_PlayCurrentMoveAnim.0, 0xbf4d2b9c8362dcd0),
        (&ExEmInfo_SelectDirectAttack.0, 0x941c27cd0726960),
        (&ExEmInfo_TickCooldownTimer.0, 0x75c83055107d097a),
        (&ExEmInfo_TickCurrentMoveTimer.0, 0x883423d822debc6d),
        (&ExExpInfo_CalculateLevel.0, 0xccb8dde788dd4db1),
        (&ExExpInfo_GetExExpInfoByLevel.0, 0xf16ebe4f5b40d881),
        (&ExExpInfo_InitDefaultLevelTable.0, 0xc704c022085e04a6),
        (&ExIK_ApplyPelvisOffsetY.0, 0x4b70a6c96b853d95),
        (&ExIK_Init.0, 0xe31abda65188ad8e),
        (&ExIK_ResetState.0, 0xcf5fdd1e33deb106),
        (&ExIK_RestorePelvisOffsetY.0, 0x3c3ce189980c5e0a),
        (&ExIK_SetPartParams.0, 0xed9f132efadac08f),
        (&ExIK_SetPelvisBone.0, 0x669bdb42bc574a0),
        (&ExIK_UpdateFootIK.0, 0x1b5e46d97ca0ddd7),
        (&ExLayoutParent_UpdateTransform.0, 0x1168a7ab5846cca7),
        (
            &ExLayoutParent_update_orientation_matrix.0,
            0xcb9031fdd3789914,
        ),
        (
            &ExLayoutParent_update_pos_from_world_pos.0,
            0xffce02bde54f0d09,
        ),
        (&ExLockOn_AddToLockonList.0, 0x69736824b2f731f8),
        (&ExLockOn_GetLockonLocation.0, 0xafe6687a96b78cc7),
        (&ExLockOn_GetLookAtLocation.0, 0xf7fa701eabf53b72),
        (&ExLockOn_GetSecondaryWorldPosition.0, 0x3a2792af70a849cb),
        (&ExLockOn_GetWorldPosition.0, 0xe0f6414277e46081),
        (&ExLockOn_IsOnScreen.0, 0x72b6c4a229badc46),
        (&ExLockOn_SetBoneAndOffset0x38.0, 0x382e200067bf8f1a),
        (&ExLockOn_SetLockonPoint.0, 0x66fe7f6a4aae0b13),
        (&ExLockOn_SetLookAtPoint.0, 0xde792dfaaebefa40),
        (&ExLockOn_SetMode.0, 0xc862e9e92fd4c3dc),
        (&ExLockOn_SetSecondaryBoneAndOffset.0, 0x52918532c0dad53f),
        (&ExLockOn_vOnDetach.0, 0xacd47c65c08cd064),
        (&ExNpc_ClearAndSaveFlags.0, 0x7c49251c19e6ce0a),
        (&ExNpc_EnableAndSaveFlags.0, 0x548ace84d762e1ab),
        (&ExPartsRegionTable_ApplyDamageToPart.0, 0x2faca95ac17854b),
        (&ExWaypoint_CreateRouteMove.0, 0xa3cba9850092cd1b),
        (&ExWaypoint_PreUpdate.0, 0x132dcec37eb3a8d2),
        (&ExWaypoint_ResetPathState.0, 0x60ba94f2b2d48901),
        (&ExWeaponInfo_AdvanceMuzzle.0, 0x1b54b3f206880c19),
        (&ExWeaponInfo_AllocSpawnedEntityArray.0, 0x2cb1825c50aee19),
        (&ExWeaponInfo_DestroySpawnedEntities.0, 0xae17d1d853e331cd),
        (&ExWeaponInfo_DetachBullets.0, 0xc9e5d77033bb3bf5),
        (&ExWeaponInfo_EmitMuzzleEffect.0, 0xd8552505b38b7523),
        (&ExWeaponInfo_GetCurrentMuzzle.0, 0x5fd9ee635bef2c8c),
        (&ExWeaponInfo_RegisterSpawnedEntity.0, 0x7b83b7e698b038d9),
        (
            &ExWeaponInfo_ScheduleSpawnedBulletsDespawn.0,
            0x8ee964360ec45f83,
        ),
        (&ExWeaponInfo_TransformSpawnedEntities.0, 0x8a9cf49e23cd6bf7),
        (
            &ExWeaponInfo_TransformSpawnedEntitiesByMatrix.0,
            0xb020573524b2b27c,
        ),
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
        (&Fw_cCameraBase_Project3DToScreen.0, 0x947723de29519cac),
        (&Fw_cCameraBase_UsesInvProj.0, 0xd412c912df096333),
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
        (
            &Fw_cCollisionDataObjectImpl_SetSubmeshCollisionEnabled.0,
            0x85274439f3529dd4,
        ),
        (&GetActionNodeByCRC32.0, 0xd58e3795d89e5ccf),
        (&GetActionNodeByTypeId.0, 0xb1bb8381b048d56f),
        (&GetActiveFollowNpcBehavior.0, 0xb4dd7f18c5d8727d),
        (&GetAttackManager.0, 0xb80708909eb44a2c),
        (&GetCMsgCtrByIndex.0, 0x395437491100e098),
        (&GetCameraZoomSpeedSetting.0, 0x5214b23a2e42be30),
        (&GetChipDefaultCapacity.0, 0xc3756c8dc06f8be9),
        (&GetConstructionInfoFromObjId.0, 0x5c0f5ddef93b6d2a),
        (&GetControlledCharacterType.0, 0xc97ebd78d5aa28c5),
        (&GetControlledPlayer.0, 0xc0b2dac2fecdf688),
        (&GetControlledPlayerPascal.0, 0xc4a098171dc059f2),
        (&GetCurSlotId.0, 0xeddac85b46a436f3),
        (&GetCurrentPhase.0, 0x83147bdb80fe31ee),
        (&GetCurrentSubPhase.0, 0x9da25c3b6458c07a),
        (&GetCurvePositionInCreationSpace.0, 0xfa3a7803f0afdd28),
        (&GetDifficulty.0, 0xc85428d31ba05297),
        (&GetDirTypeForNode.0, 0xd267a87baf5b5314),
        (&GetEmBaseManager.0, 0x34ec7469664f02cc),
        (&GetEndAttackForNode.0, 0x8823b699ebdb9e24),
        (&GetEntityGetMixinByNode.0, 0x29a898ac130c422f),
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
        (&GetMetaParams_Dynamic.0, 0xb7fe092fdad6778),
        (&GetMetaParams_Static.0, 0xbc95b7b944e0fd20),
        (&GetMicrosoftUnixRand.0, 0x922e40ba7410ae72),
        (&GetMinimapZoomScale.0, 0xd131d3b3498f7c17),
        (&GetMiscTexturePtr.0, 0x844f872ee1b05658),
        (&GetMoveRadiusForNode.0, 0x25c52cda9da60571),
        (&GetMoveSpeedForNode.0, 0xa328b160154b15f1),
        (&GetMoveTypeForNode.0, 0x32b2154bb4cf82ec),
        (&GetNPCManager.0, 0x6ec210ac9bb6b6c5),
        (&GetNieRSavePath.0, 0xdf64995c5a5fd3d7),
        (&GetNodePositionInCreationSpace.0, 0x48b01abcbe9740af),
        (&GetNoticeAreaManager.0, 0x9e1830362b14678c),
        (&GetObjId.0, 0x5eb1816a4c7c3f0c),
        (&GetObjIdByWeaponId.0, 0xd5fd9c63cb3aae5c),
        (&GetPerformanceCounter.0, 0x69014d7e803b2e77),
        (&GetPerformanceFrequency.0, 0x9d7023d08bbd33d7),
        (&GetPhaseIDByCameraVPosition.0, 0xd0f7edd5dbdfb730),
        (&GetPhaseIndex.0, 0x8914ed0d718e6a73),
        (&GetPictureBookCollectionRate.0, 0xb8082cb1d736bb79),
        (&GetPlayedCharacter.0, 0x68d8a6e80addf185),
        (&GetPlayerLocation.0, 0x573e9ea7357636a2),
        (&GetPodProgramSlotIndex.0, 0xe11a7e0e7ce25fba),
        (&GetQuestStatistics.0, 0x929a7c095f4e9b70),
        (&GetRoomIdFromGrid.0, 0xdf227a14d2d91370),
        (&GetRotRateForNode.0, 0xb1ac482e57e8628a),
        (&GetScaledFrametime.0, 0x51a40813cf27ac81),
        (&GetScreenBrightnessFromSave.0, 0x79987e7d5816022c),
        (&GetScreenHeight.0, 0xd5be8d0da6ddd4c1),
        (&GetScreenWidth.0, 0x4c4e299e20711dd1),
        (&GetSettingCameraDistanceCombat.0, 0x60d891b7d05cedda),
        (&GetSettingCameraDistanceStrandart.0, 0x3e7ad642d2e6addd),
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
        (&GetSystemTimeWrapper.0, 0xe7a6cb77584c4559),
        (&GetTextureIconScales.0, 0x16ad44b3e8f5cf48),
        (&GetTutorialCollectionRate.0, 0x7babdcd16d641619),
        (&GetTutorialTitleCRC.0, 0x9d0af49645791419),
        (&GetTypeID_CommandsMixin.0, 0xf9957a7ca1a80e32),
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
        (&GetVerticalCamRotationSpeed.0, 0x10e9f9090542ccc0),
        (&GetWeaponLevelParams.0, 0x3c32b9bf91d46652),
        (&GetWeaponStoryCollectionRate.0, 0x43f25d3f2b6b5956),
        (&GiveQuestReward.0, 0xd631295f7a4337f4),
        (&GlobalPhase_Copy.0, 0xfdd2186fe0516623),
        (&GlobalPhase_Group.0, 0x66906707701a570b),
        (&GlobalPhase_IsInPhaseGroup.0, 0x5d962616d7ab09e2),
        (&GlobalPhase_MatchesPhaseAndSubPhase.0, 0x183926d06330c332),
        (&GraphicAdjustInfo_GetActive.0, 0x69e5e287f07944f8),
        (&GravityZoneReceiver_InZone.0, 0xd923e68db5dc95a4),
        (&GravityZoneReceiver_Register.0, 0x25b93079828c0244),
        (&GravityZoneReceiver_Unregiter.0, 0xf52d2e5de7424069),
        (&GravityZone_InitBox_Fixed_A.0, 0x57db438e49d28d24),
        (&GravityZone_InitCylinder_Pull.0, 0xd0c2fdc84e62f52e),
        (&GravityZone_InitCylinder_Push.0, 0x639a7f6797f1206e),
        (&GravityZone_InitSphere_Pull.0, 0x65f48829ebaeb389),
        (&Group_getGroupByID.0, 0xadfb2235b04a6bd7),
        (&HackingCamParams_ctor.0, 0x560d115ef932cc7c),
        (&HackingEnemy_ApplyPlayerHitstop.0, 0x59e1d008abc15f9b),
        (&HackingEnemy_FireBulletPattern.0, 0x451a508d460c145b),
        (&HackingEnemy_GetTargetPos.0, 0x2007a6f95d3c9ba9),
        (&HackingEnemy_SetTargetHandle.0, 0x7cac77f53dd80392),
        (&HackingEnemy_UpdateAimDirection.0, 0xa64e5f94c443f9dc),
        (&HackingEnemy_disableDamage.0, 0xd0b6f39d8d28b7ea),
        (&HackingEnemy_enableDamage.0, 0x901282b80d716938),
        (&HackingEnemy_setDieRtn.0, 0xdad9d19b2201fd8c),
        (&HackingEnemy_updateDeath.0, 0x7ba4ed42a9dc3165),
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
        (&HasWeaponTrait.0, 0x2c4941c9f41811a),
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
        (&Hw_cVec3_NormalizeAngles.0, 0x90c532066679a3c),
        (&Hw_cVec3_RotateZ.0, 0x19500a34108effdd),
        (&Hw_cVec4_RotateByViewangles.0, 0x6f06e5cc635d2920),
        (&Hw_cVec4_TransformCoord.0, 0x1ceada7ee615edf6),
        (
            &Hw_cVertexLayoutImpl_CacheStridesAndElements.0,
            0xaaff53394fe7ccf6,
        ),
        (&InitAudioBuffer.0, 0xe204198efb0fb8af),
        (&InsertSceneState.0, 0xabfd5af439a00b96),
        (&IsAccessoryEquipped.0, 0xafcd1326de3f5c41),
        (&IsAspectNarrowerThan5To4.0, 0x290a2c9bdefa99a0),
        (&IsBgmBeatPhaseCrossedHalf.0, 0x2fa00da39264525b),
        (&IsBgmBeatPhaseCrossedQuarter.0, 0x4367c516fbcf9bdb),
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
        (&ItemManager_GetItemInfo.0, 0xfe22e28266947d99),
        (&ItemManager_GetItemSellPrice.0, 0x1d7d4a2dff0d9358),
        (&ItemManager_IsItemUsable.0, 0xcd6a5a32f58f80e4),
        (&ItemManager_UseItem.0, 0x1ebeaf763141751e),
        (&ItemManager_UseItemByName.0, 0x77fc03fb3fb5be49),
        (&ItemManager_getReword.0, 0x331c5ec647d27a8b),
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
        (&LightAndCameraRelManager_end_commu.0, 0xc0944e2ce9887737),
        (&LightAndCameraRelManager_start_commu.0, 0xe9dc9711f618588c),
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
        (&MapLoadingGridStatus.0, 0xa32cff973969df7c),
        (&MappedControllerInputs_GetBoundButton.0, 0x903c03d8b375eff5),
        (
            &MappedControllerInputs_GetBoundButtons.0,
            0x47a455409458b9b5,
        ),
        (&Matrix4x4f_BuildPerspectiveProjection.0, 0xfad2907a9ce2a460),
        (&Matrix4x4f_BuildRotationX.0, 0xe4e3ab810121e6b2),
        (&Matrix4x4f_BuildRotationY.0, 0xbbd80077c8168052),
        (&Matrix4x4f_CalculateZAxisRollMatrix.0, 0x20f8f24934997f72),
        (&Matrix4x4f_ExtractEulerAngles.0, 0x51ef3ddf62e638ec),
        (&Matrix4x4f_FromAxisAngle.0, 0xe937de7ae5b1ac09),
        (&Matrix4x4f_FromCameraPTU.0, 0x8e7771a31d2839c4),
        (&Matrix4x4f_Inverse.0, 0x990c67949dab0d6),
        (&Matrix4x4f_LookAtRH.0, 0x568f8668246fa8ad),
        (&Matrix4x4f_RotationTowards.0, 0x5cbf27a6f97c1754),
        (&Matrix4x4f_TransformFirstRowByMatrix.0, 0x3a8b74c73cfccaa6),
        (&Matrix4x4f_Transpose.0, 0x5c63fd90c1a59dbd),
        (&MatrixGet_GetByNode.0, 0x81c79a942318dc2a),
        (&Matrix_related_scale.0, 0xeabd44b3f8879264),
        (&MaybeCheckTriggerTouched.0, 0x9a9825bee1a69bcb),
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
        (&ModelInfoExt_SetActiveBoneIndex.0, 0x4e841e95b09ddf49),
        (&ModelInfoExt_SetAlpha.0, 0x1541adb98529048),
        (&ModelInfoExt_SetTintColor.0, 0x56b01ebbe7181bcf),
        (
            &ModelInfoExt_SetWorldTransformUniformScale.0,
            0x9a685f85bbca6f2c,
        ),
        (&ModelInfo_MarkDirty.0, 0x6813e061fc3403),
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
        (&NPC_IsHackingEnabled.0, 0xdd23a73f888bf93),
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
        (&OpenShop.0, 0xd9c3a01c14d15dc5),
        (&ParticleSocket_CreateController.0, 0x18731cf94da946f9),
        (&ParticleSocket_DestroyAllEffects.0, 0xa122977dfca49892),
        (&ParticleSocket_DestroyEffects.0, 0x4442ad4b0be8bda2),
        (&ParticleSocket_DestroyEffectsByTag.0, 0xb7c8a241fa39aca7),
        (&ParticleSocket_DestroyMaybe.0, 0xed36b2cc1d706b30),
        (&ParticleSocket_FadeOut.0, 0x6f0aabd78aa284bb),
        (&ParticleSocket_FadeOutEffects.0, 0x2dec2d9c71badce6),
        (&ParticleSocket_FadeOutTagged.0, 0xae50495c13a708fc),
        (&ParticleSocket_GetEffectCount.0, 0xb1216c03e9f8d270),
        (&ParticleSocket_HasTaggedEffect.0, 0x557f27c4fec1da5f),
        (&ParticleSocket_IsActive.0, 0xb7748460e5060dff),
        (&ParticleSocket_ResetController.0, 0xc98eb1c379c215f1),
        (&ParticleSocket_SetColor.0, 0x339afffaa5a9c10a),
        (&ParticleSocket_detach_or_stop_maybe.0, 0x6f0aabd78aa284bb),
        (&ParticleSocket_dtor.0, 0xfce17083a11ae3c9),
        (&ParticleTargetInfo_AssignTarget.0, 0xab5f8a7d9043e5b5),
        (&ParticleTargetInfo_AssignTargetObj.0, 0x848e814d036f97ca),
        (&ParticleTargetInfo_ClearTargets.0, 0xcdfa421ca836ad6a),
        (&ParticleTargetInfo_Emit.0, 0xd538cb7f36a09d37),
        (&ParticleTargetInfo_EmitToTargets.0, 0xf91291c81a485adc),
        (&ParticleTargetInfo_EmitWithMatrix.0, 0x9e9aabf650e7a071),
        (&ParticleTargetInfo_SetDisplacement.0, 0x546d90244ee7834a),
        (&ParticleTargetInfo_SetEmitFlags.0, 0x93db5fdc8f3f6bfa),
        (&ParticleTargetInfo_SetEspManagerType.0, 0xbc33820ad79af48),
        (
            &ParticleTargetInfo_SetLocalSpacePartsNo.0,
            0xeb1c19420b62f368,
        ),
        (
            &ParticleTargetInfo_SetPlayerControlled.0,
            0x35e9c9884df2a32a,
        ),
        (&ParticleTargetInfo_SetScale.0, 0xcf4723bfb70f83dd),
        (&ParticleTargetInfo_SetSocket.0, 0xb25f267890344c1a),
        (&ParticleTargetInfo_SetTag.0, 0xec7e08b8a92b8d8a),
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
        (&PerformRaceTrace.0, 0xb25e754b51edb094),
        (&PhysicsManager_ResetClothBones.0, 0xcf6c916387d5ac6d),
        (&PhysicsManager_SomeMatrixOp.0, 0xeb74a1a4f2dcd127),
        (&PhysicsManager_SuspendUpdatev.0, 0x22dd495b08723c5d),
        (&PhysicsManager_Update.0, 0xce1088edc152f9e0),
        (&PhysicsManager_apply_clh.0, 0x1e5442f9f580ab3f),
        (&PhysicsManager_apply_clp.0, 0x9dabf63585fb6f9b),
        (&PhysicsManager_apply_clw.0, 0xc98e9578cb9aa065),
        (&PhysicsManager_ctor.0, 0x8fd453900177b40f),
        (&PhysicsManager_dtor.0, 0xce10746d209c6315),
        (&Pl0000_AddPlayerGauge.0, 0xaacfa2382ca93880),
        (&Pl0000_AddRandomDrugSFXDistortion.0, 0x150c8a20038a7ca0),
        (&Pl0000_AddStateAbnormality.0, 0xdec1b55c5edb32c9),
        (&Pl0000_AggregatePassiveSkillBonus.0, 0x92e258991ac71478),
        (&Pl0000_ApplyDirectHealthDamage.0, 0xb998953f20ebe357),
        (&Pl0000_ApplyEDrug.0, 0x1ba1b94316c69877),
        (&Pl0000_ApplyKnockbackFromPosition.0, 0xfa4e3910b6a382a3),
        (&Pl0000_AssembleMeshes.0, 0x4403a5079315c16a),
        (&Pl0000_CalcAttackMultiplier.0, 0x44f1b764c5db90d1),
        (&Pl0000_CalcRangedAttackMultiplier.0, 0x72fa228b232a001b),
        (&Pl0000_CanInteractWithEntity.0, 0xb18d117dafe62516),
        (&Pl0000_CanJumpOnAnimal.0, 0x131e8c5d7ac9588a),
        (&Pl0000_CanStartRiding.0, 0xd3ceb28e4ad645c6),
        (&Pl0000_CancelPodProgram.0, 0xf5b03901048543f2),
        (&Pl0000_CancelPodProgramUntilRelease.0, 0x1a95d8eb022e9ead),
        (&Pl0000_CheckIsFalling.0, 0x3754786edcb6a2a2),
        (&Pl0000_ClearAllAbnormalities.0, 0x537407c7891f9b3b),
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
        (&Pl0000_DestroyEquippedWeaponEntities.0, 0x4847dca42803bc32),
        (&Pl0000_EndOverclockEffect.0, 0xcc46555ef4477feb),
        (&Pl0000_EquipAccessory.0, 0x7be3d997257b38c0),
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
        (&Pl0000_HandleAccessorySpawning.0, 0x95b60873a0bee2f9),
        (&Pl0000_HandlePickupAnimsOnPl.0, 0xc8d9d41676656feb),
        (&Pl0000_HandleWeaponParentAttachment.0, 0xc90a298e44a4e7dd),
        (&Pl0000_HasActiveAttackHit.0, 0x7b3dd34b4bcb1e35),
        (&Pl0000_HasDoneTutorialAction.0, 0x87cb43cab7f2d93d),
        (&Pl0000_HasLimitAction.0, 0x61f3d009351fac1a),
        (&Pl0000_HasStateAbnormality.0, 0x45c2f99f82f34ccb),
        (&Pl0000_HealHPAndShowPopupWithVfx.0, 0xb6cb61a3b34ca314),
        (&Pl0000_HealHPWithPopup.0, 0x6f25f97b62a19454),
        (
            &Pl0000_HideShowEyemaskAdamGlassesEquipped.0,
            0xd9a705b173d62ff8,
        ),
        (&Pl0000_InflictRandomStateAbnormality.0, 0x8c7869f5bfd3f2aa),
        (&Pl0000_IsAutoChipsBuffActive.0, 0xca19f2f329400f82),
        (&Pl0000_IsCooldownReductionActive.0, 0x14dbfe94afa49e5f),
        (&Pl0000_IsEquippedCombatBracer.0, 0x56e969b72bf95f66),
        (&Pl0000_IsEquippedSmallSword.0, 0xdbd67e0e3ab6e283),
        (&Pl0000_IsEquippedSpear.0, 0x2a7b35d2f033d723),
        (&Pl0000_IsFlightSuitAnimDone.0, 0x8ee9f9189ee3857d),
        (&Pl0000_IsFootprintSuppressedState.0, 0xe8671e10dbd081fa),
        (&Pl0000_IsGoldMultiplierActive.0, 0xf319204b577b93b2),
        (&Pl0000_IsInDieMoveOrStaggerState.0, 0x9bb3f23bdbf22351),
        (&Pl0000_IsInHitOrKnockdownStateRange.0, 0xc6c66f6717747ff9),
        (&Pl0000_IsInNeutralOrGroundedMoveState.0, 0x884d0e932a51ee3),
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
        (&Pl0000_PausePartnerCombatAi.0, 0x7b5b0b508aa3a091),
        (&Pl0000_ProcessForceBreakFree.0, 0x11e1107dc98c254e),
        (&Pl0000_RecoverAndResetPosition.0, 0xc0fb6f36f32367ca),
        (&Pl0000_ReleaseLockOn.0, 0x65f71d019638651e),
        (&Pl0000_ReleasePodProgram.0, 0xcf316a62d194ff4f),
        (&Pl0000_ResetPlayerAtPosRot.0, 0xc3d39e13ec180c2d),
        (&Pl0000_RespawnPods.0, 0xfe712ef658134d84),
        (&Pl0000_RestoreHP.0, 0xe088b1674b1d9b18),
        (&Pl0000_SelectAutoLockonTarget.0, 0x35e40be4690d69da),
        (&Pl0000_SetArtilleryHandleAndTimer.0, 0x65c22e62cc89a5d8),
        (&Pl0000_SetAutoChipsBuff.0, 0xb89829d38c7b8028),
        (&Pl0000_SetCooldownReduction.0, 0x471aac1417e6570c),
        (&Pl0000_SetCustomLockonOverridePos.0, 0x3fbca881fb38dc5),
        (&Pl0000_SetDressModuleState.0, 0x7174bc52105419c0),
        (&Pl0000_SetElevatorRideTarget.0, 0xb710a24918b18d24),
        (&Pl0000_SetFlightModeFighter.0, 0xb52c606f47766862),
        (&Pl0000_SetFlightModeRobot.0, 0xefb438ac2fde2689),
        (&Pl0000_SetGoldMultiplier.0, 0xc27e8c3f94a71bb7),
        (&Pl0000_SetInteractionTimeout.0, 0x6acf851b1a307b50),
        (&Pl0000_SetLeaderPlayerHandle.0, 0xc850fe05ce1cf8fb),
        (&Pl0000_SetMeleeAttackMultiplier.0, 0xad8cfd77f3648074),
        (&Pl0000_SetMeleeDefenseMultiplier.0, 0x5e68ecf65826cdca),
        (&Pl0000_SetMovementSpeedMultiplier.0, 0xa0a01506dc3b02f9),
        (&Pl0000_SetPartnerCombatDisabled.0, 0x6fd3e02b45f8f794),
        (&Pl0000_SetPassiveSkill.0, 0xb24cc10796806b9),
        (&Pl0000_SetRangedAttackMultiplier.0, 0x910a13d7c68cf441),
        (&Pl0000_SetRangedDefenseMultiplier.0, 0x85ab95fff1d5e4ea),
        (&Pl0000_SetStaggerImmunity.0, 0xb71f4202e65c7d5b),
        (&Pl0000_SetTutorialActionDone.0, 0x52c83b565b326741),
        (&Pl0000_ShortenPodCooldowns.0, 0x1ac62e62d06e169f),
        (&Pl0000_ShouldShowGunCursor.0, 0x52583a932ced1257),
        (&Pl0000_SpawnAllWeapons.0, 0x5b915a0e9adb2cc4),
        (&Pl0000_SpawnFlightUnitBullet.0, 0xf55c36578a9e98c9),
        (&Pl0000_SpawnFlightUnitBurstMissile.0, 0x572af8d20acf84a6),
        (&Pl0000_SpawnFlightUnitMissile.0, 0xfd60d652cb14da8c),
        (&Pl0000_SpawnFlightUnitOnPlayer.0, 0xbb2caefb403c4f56),
        (&Pl0000_StartEnterTransporter.0, 0x9b9ce61894cc2539),
        (&Pl0000_StartLeaveTransporter.0, 0xf83fd2b2a73d75b5),
        (&Pl0000_StartMShield.0, 0x549fbac58162d5d6),
        (&Pl0000_StartOverclockEffect.0, 0x98f0d9b3e14522bc),
        (&Pl0000_StartPShield.0, 0xc6435e68b08ea06b),
        (&Pl0000_StartPodProgramCooldown.0, 0xeb0c55c2b6291293),
        (&Pl0000_StartRiding.0, 0xf1b4c4a29fa2f4e2),
        (&Pl0000_SteerAirVelocity.0, 0xb24a09c84849cc47),
        (&Pl0000_StopPodAtPos.0, 0xc32b89e43f4ff9b7),
        (&Pl0000_StopPodProgramChargeEffect.0, 0x7c56621fba110686),
        (&Pl0000_StopWeaponParentsFollowing.0, 0x9828e5705ba5160d),
        (&Pl0000_SyncRidingTransformToMount.0, 0xffd32c369bfc21bd),
        (&Pl0000_TickAnimWithRootMotion.0, 0x4ee476724bf9c43),
        (&Pl0000_TryCastPodProgram.0, 0x3d31de63f5f806a3),
        (&Pl0000_TryGetOnFlightUnit.0, 0x19a5eff5a75ef1f0),
        (&Pl0000_TryRegisterNearbyEnemyHandle.0, 0xc6d5ce17c98645cd),
        (&Pl0000_UpdateChipEffects.0, 0x6bff1a6ee7e08712),
        (&Pl0000_WeaponsOperation.0, 0xa443f068dbf4d58f),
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
        (&Pl0000_getBuddyIfIs2B.0, 0x9d0014e806642427),
        (&Pl0000_getBuddyIfIs9S.0, 0x1a63996d7e0934a7),
        (&Pl0000_get_lockon_player_fallback.0, 0x381d81f6e1de647a),
        (&Pl0000_get_partner.0, 0xbf1c2c65d35a276a),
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
        (&Pl0000_set2BBreak.0, 0xf271af2391e661fc),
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
        (&Pl0000_setVirusDamage.0, 0x62f948fe83092f20),
        (&Pl0000_setVirusMode.0, 0x5ac33ca192976f10),
        (&Pl0000_setWalkTarget.0, 0x552a7a4990376fb5),
        (&Pl0000_set_combat_combat_active.0, 0x8cfc256a6a6a110a),
        (&Pl0000_set_talk_range.0, 0xaccaf14857e4dd67),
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
        (&PlFaceMask_CopyBonesFromPlayer.0, 0x38fed9b3770a5c75),
        (&PlFaceMask_UpdateVisibilityAndEffects.0, 0x9eea3054b9b87716),
        (&PlParts_HideArmorHeadAndSyncOwner.0, 0x40062aeb197fd9df),
        (&PlParts_ShowArmorHeadAndSyncOwner.0, 0x16ade0a9249ed2a5),
        (&PlParts_UpdateVisibilityFromOwner.0, 0xbfeed043ab181912),
        (&PlaySound.0, 0x3d0d9ae0f663aab6),
        (&PlaySoundByHash.0, 0xab394f61d30fac13),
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
        (&PlayerInventory_CountOwnedWeapons.0, 0xb79015e1e8cbbdfe),
        (
            &PlayerInventory_GetUnlockedHackingStageId.0,
            0xb8423db6ac08b210,
        ),
        (
            &PlayerInventory_HasMultipleChipsEquippedInSet.0,
            0x6f17831e87575262,
        ),
        (&PlayerInventory_HasWeapon.0, 0x58c2c52bc3893782),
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
        (&PositionIsInReadyHighresGrid.0, 0x10bffe991b5f9437),
        (&PreventLastEnemyDeath.0, 0xdb0328a773bed4a6),
        (&PrimAtData_InitDefaultBox.0, 0x7b10aefc14b1dbe4),
        (&PrimAtData_IsOutside.0, 0x8512fc1443600c76),
        (&PrivateVideoCardArray_dtor.0, 0x2c5b36e3927cebc2),
        (&ProjectPointOntoCurve.0, 0x1ac7894ef07def99),
        (&PromptManager_fade.0, 0x268fb4ac1c8ef332),
        (&PromptManager_kill_pod_talk.0, 0xe63a189d299630d1),
        (&PromptManager_set_default_talk_range.0, 0xe4e1d5a03aff0aba),
        (&PromptManager_set_talk_range.0, 0x4713bc85545e7258),
        (&PuidCall.0, 0x544d12ac769882f8),
        (&PuidRef_GetEntity.0, 0x98040caf1afe1377),
        (&Puid_create.0, 0xa24e8197fea101c),
        (&QuatSlerp.0, 0x3f42c373acfcdd29),
        (&QuatToEuler_NearestTo.0, 0xb7b45a1c4a471b49),
        (&QuaternionFromVectors.0, 0x4b04a249fcb8dcce),
        (&QueryBehaviorLayoutUserSlotBit.0, 0x496abc68f07bfc0a),
        (&QuestManager_canClear.0, 0xec243a45f34bee4b),
        (&QuestManager_clearQuestItem.0, 0x88bdb28465eb2cf5),
        (&QuestManager_getQuestClearRatePrecice.0, 0x87768829f254b3cd),
        (&QuestManager_getQuestClearRateRounded.0, 0x198fa1b631c54768),
        (&QuestTranslateSaveState.0, 0x858e5f336abe608),
        (&RandomRange_Init.0, 0x14de91c6f7f9fec2),
        (&RandomRange_Roll.0, 0x40ebd7f17e5478c8),
        (&Raycast.0, 0xe70498a49b0e3fd1),
        (&RefreshUnlockedTutorialList.0, 0x75270e10eb582e48),
        (&ReleaseBlitResources.0, 0xd286df2c575d9088),
        (&ReleaseMetaParamHandle.0, 0x715e67b751179333),
        (&RenderBloomChain.0, 0x2f03762a7334b541),
        (&RequestCameraShake.0, 0x1eb0ac69012689a2),
        (&RequestCameraShakePulse.0, 0xcb46fa81f7f04712),
        (&RequestCursorLock.0, 0x7587bea46f92f8d3),
        (&RequestEventSkip.0, 0xede5a1ae3c164ae0),
        (&RequestLoadSaveFromSlotIndex.0, 0xe05f6e7fe923da1a),
        (&RequestMapGridLoad.0, 0xb7ee2c3079274ac3),
        (&RequestMenuTab.0, 0xb564732464122490),
        (&RequestShowCursor.0, 0xdda5c5ddbbd1d903),
        (&RequestSlotRewrite.0, 0x4a312af49fdd7ebe),
        (&RequestTalkMark.0, 0xb3c41e1683b5ee47),
        (&ResetCamera.0, 0xe7dd9677444deed5),
        (&ResetShootingGuns.0, 0xb4d871eabd52d355),
        (&ResolveBoxDropReward.0, 0x70a20b61f45cef5f),
        (&ResolveEnemyDropReward.0, 0x73e7ae2b1ce4644e),
        (&RollWeaponDamage.0, 0x1d86c12677f27039),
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
        (&SeqDataWrapper_GetFlagArgs.0, 0x95912fb26017e063),
        (&SeqDataWrapper_GetFlags.0, 0xc876a3e34a3e8bf4),
        (&SetAllUsersVibrationEnabled.0, 0xce6984fc04efaec4),
        (&SetCursorClientPos.0, 0x17d0e313e4e1640e),
        (&SetGameDifficulity.0, 0x92420882c97ed52b),
        (&SetHapSaveStatePoint.0, 0x60e2db706c7835c5),
        (&SetItemIconRefFlag.0, 0xf54ecf3f962cb0aa),
        (&SetManualFilterOverride.0, 0x3e796e310779332),
        (&SetMapFilter.0, 0xb80ea1de44056c54),
        (&SetMinimapZoomScale.0, 0x213111a37f8f133),
        (&SetPadVibrationRunning.0, 0xe8fdefc057b68654),
        (&SetPinnedItemThumbnail.0, 0x89d296854838ad2a),
        (&SetSomeSaveFlagConditionally.0, 0xad445a82f707d3bd),
        (&SetSoundFloorMaterial.0, 0xaa0591346e870ce),
        (&SetSoundVolume_1.0, 0x37c31e45eaec1e92),
        (&SetUserVibration.0, 0xf9517f2fa8c1e444),
        (&SetWeaponLevel.0, 0x2f272b262c4cc739),
        (&SetZoneFilter.0, 0xc3671d680561894),
        (&Settings_CameraPursuitSpeed.0, 0xfa71cb6677f1430a),
        (&Settings_GetCamRel_7.0, 0x21750bb82c204d15),
        (&Settings_GetCamRel_8.0, 0xff2c6c3c14ad8b8d),
        (
            &Settings_GetCamRel_9_Horizontal_auto_adjust.0,
            0x874bffea23dc32ad,
        ),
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
        (&SkillParams_GetSecondValueBySkill.0, 0x87aab82d88901e25),
        (&SkillParams_GetTypeFlagById.0, 0x9b14171a980d8bac),
        (&SkillParams_GetValueBySkill.0, 0xaa8f44ac7b823df5),
        (&SkillParams_getSkillValueByLevel.0, 0x3ac5dcd10ed6a227),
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
        (&Sound_AcquireEventStateRef.0, 0xc6bb8901ddc93353),
        (&Sound_GetEffectVolume.0, 0x656abeb5223a19),
        (&Sound_GetIdFromHash.0, 0xfd59b6b01a95eadf),
        (&Sound_GetMusicVolume.0, 0x612596ad2fa7f989),
        (&Sound_GetVoiceVolume.0, 0xebdf953a189c86e9),
        (&Sound_InitBgmEnv.0, 0x6c818f1c6229e294),
        (&Sound_SetSourceWorldPosition.0, 0x182a076c0804452a),
        (&Sound_StopEvent.0, 0x68855bc718e0bde7),
        (&SpawnDropItem.0, 0x30c455c270192495),
        (&SpawnHitEffectOnSocket.0, 0xea153ea9a2d33ab4),
        (&SpawnHitEffectOnSocketById.0, 0x4dd00096f38f103e),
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
        (&SquaredEuclidianDistanceXZ.0, 0xbbfce04bb447604b),
        (
            &StateMachineNodeArray_ExitAndTickAllNodes.0,
            0xe8eca19ca669423b,
        ),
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
        (&ToggleBehaviorLayoutUserSlotBit.0, 0x554a693a220a2612),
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
        (&UIEtcHudManager_AddTargetIcon.0, 0x39d6c12e8de7d443),
        (&UIEtcHudManager_CanShowFloatingNumber.0, 0xa7632f1505dae346),
        (&UIGlobalFilterData_EnableFilterByFlag.0, 0xcffdacdd7b53d589),
        (&UIGlobalFilterData_ResetFilter.0, 0xd218d5a635c498a4),
        (&UIHud_SetEntityMarkerMode.0, 0xbdee06da77640c1c),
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
        (&UIPhaseEventList_ShowSubtitle.0, 0xdfb3887c821e03d3),
        (&UIPlHudManager_QueueGoldNotice.0, 0x3b81073b8cee9a97),
        (&UIReadRequest_Begin.0, 0x34dbc1838ec3c0b2),
        (&UIReadRequest_Commit.0, 0xa70c2444363b3012),
        (&UIReadRequest_IsPending.0, 0xc7b34322d851ebf2),
        (&UIReadRequest_RequestLoadByIndex.0, 0xed6fd46a6ff10082),
        (&UIRenderShopTitelHash.0, 0x16b590787dce5d79),
        (&UISettingsMenuManager_ApplyOption.0, 0x72672454c3b610c4),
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
        (&Vec3_AngleBetween.0, 0x7e77f2a6ec23c114),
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
        (&_free_base.0, 0x1cff9ac6116b49c2),
        (&_purecall.0, 0x3fadb051d8263637),
        (&acquireItem.0, 0xf20f219c9bfede16),
        (&addPlayerExp.0, 0xaa717ed758147302),
        (&allocate.0, 0xae5072b90607b741),
        (&app_EntityGet_get__type_id.0, 0x7039156524ec72a8),
        (&app_EntityLayout_GetByID.0, 0xdab9f187492a0353),
        (&app_EntityLayout_GetState.0, 0x4d470784a288c70e),
        (&app_EntityLayout_QueryUserSlot.0, 0x30444521517b6e51),
        (&app_EntityLayout_ToggleUserSlot.0, 0x21bc3063aebbcde3),
        (&app_EntityLayout_ctor.0, 0x7985e2db7be59e81),
        (&app_EntityLayout_get_by_scene_id.0, 0xc9b2f546795671de),
        (&app_EntityLayout_has_save_bit.0, 0x3146a112f801d1d2),
        (&app_Puid_Read.0, 0x5cc88fc2b9663811),
        (&app_Puid_Write.0, 0x79b703495feaa2bc),
        (&app_area_BoxArea_ctor.0, 0x95dffc8840ff3f7d),
        (
            &app_entity_layout_MatrixGet_get_rotation.0,
            0xe8c9b2aa7d41e343,
        ),
        (&app_quest_Loader_LoadQuests.0, 0x744910bea347eed),
        (&app_quest_Loader_does_quest_exist.0, 0xce8acdc5a3f7bc0e),
        (&app_quest_Loader_mounted.0, 0xe4e0aa6c56f2bc0a),
        (&app_quest_Loader_request.0, 0x330e70956961a689),
        (&app_quest_Loader_terminate.0, 0x2dc5491d83b0e67f),
        (
            &app_quest_QuestBind_Condition_EvalNegated.0,
            0xdfb880ce38f98b81,
        ),
        (&areQuestStageConditionsMet.0, 0x64817a47d89c5f98),
        (&cAtHit_GetDamageDealer.0, 0xa5ef9161fb0b74dd),
        (&cAtHit_InsertInAtHitsInWorldMaybe.0, 0x2d457c22f273822b),
        (&cAtHit_InsertInWorldExt.0, 0xbc7cdbb4d0477e66),
        (&cAtHit_RegisterCapsule.0, 0xcb92b7c226a1400f),
        (&cAtHit_RegisterOBB.0, 0x601493ef0fecc86e),
        (&cAtHit_RegisterOBBWithDir.0, 0xde6acadfcc30094),
        (&cAtHit_RemoveFromList.0, 0x80aefe885e0c88e7),
        (&cAtHit_SetDamageModeAndMaxHpRatio.0, 0xe93eb9890882f9f2),
        (&cAtHit_SetHitEffect.0, 0x62302a3e7b43d51f),
        (&cAtHit_setOther2Flags.0, 0xd9fcd63b080889e2),
        (&cAtHit_setParams.0, 0x4879fa8ec73956b4),
        (&cBoundingBox_overlapsOther.0, 0xe16a1691d5764c7b),
        (&cCameraApp_ApplyUpVectorRotations.0, 0xd412baed87f5a86d),
        (&cCameraApp_SyncViewangles.0, 0x51764d9856ae73b3),
        (&cCameraApp_SyncViewanglesAndDistance.0, 0x95517cf8a394a559),
        (&cCameraGame_BeginTalkCamera.0, 0x64a4704cad4d9bf3),
        (&cCameraGame_CopyCamParams.0, 0xf29f9a0ea84a2672),
        (&cCameraGame_Default.0, 0x9aaeee3b9b6c47f3),
        (&cCameraGame_EndTalkCamera.0, 0x9cdfb35f2b4918b2),
        (&cCameraGame_FreezeCamera.0, 0xa29e9b9ae83fb986),
        (&cCameraGame_GetSpectatedUnit.0, 0x4f3c040e58c00cab),
        (&cCameraGame_IsBossCameraLimitActive.0, 0xe29cd50d8e7560a7),
        (&cCameraGame_IsShootingTopFixed.0, 0xafafaba001c99e11),
        (&cCameraGame_IsTopDownView.0, 0xc5cee6116bc9d3b1),
        (&cCameraGame_RequestCameraReset.0, 0x2ba336334f0dcae1),
        (&cCameraGame_RequestHapOffsetCamera.0, 0xb4b73dfd6ff4dd85),
        (&cCameraGame_RequestLookAt.0, 0xaf3266c687d03348),
        (&cCameraGame_ResetCameraShake.0, 0x509f24b8734450d3),
        (&cCameraGame_ResetFollowParamsAndFov.0, 0x14ae4a7480ce4196),
        (&cCameraGame_ResetSlideOffsets.0, 0xe96e055fd7a5f2b8),
        (&cCameraGame_SetAnimCamera.0, 0xc84b6307e102113c),
        (&cCameraGame_SetBaseMatrixOverride.0, 0x9f53e4910ba8c80c),
        (&cCameraGame_SetCameraMode.0, 0x5a155d045ac9e933),
        (&cCameraGame_SetCameraParamsForObj.0, 0x11518f369227015),
        (&cCameraGame_SetDistanceOverride.0, 0x98093627d1ab282b),
        (&cCameraGame_SetFovOverride.0, 0x436f89b817e1846),
        (&cCameraGame_SetInterpSpeedOverride.0, 0xb412f147ae402966),
        (&cCameraGame_SetLockOnFollowRateScale.0, 0xe721d5f49de35f9),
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
            &cCollisionDataObjectImpl_GetScenePropIndex.0,
            0x4c8950fa87a54b9e,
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
        (&cDmgWk_BindBone.0, 0xae990075ffc6cbcf),
        (&cDmgWk_ClearIgnoredSourceBit.0, 0xb64d3476628bb469),
        (&cDmgWk_InitCapsule.0, 0x570af5bc8939b82d),
        (&cDmgWk_InitObbOnBone.0, 0x34d104d6f86ca300),
        (&cDmgWk_InitSphere.0, 0xde3842fac9f637cd),
        (&cDmgWk_SetAllowedSourceBit.0, 0x56ee7740e5727f3d),
        (&cDmgWk_SetCenterAndRadius.0, 0xfff1a3f05f978994),
        (&cDmgWk_SetIgnoredSourceBit.0, 0xbc57fbe0e4169e6d),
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
        (&cMesh2Info_ModifyAllMaterialFlags.0, 0x2b933c44c33a030e),
        (&cMesh2Info_SetAllMeshVisibility.0, 0xa214ffdc60fa1045),
        (&cMesh2Info_SetMeshShow.0, 0xa04874806b60605),
        (&cModelBoneInfo_GetBone_nParts.0, 0xf9127d477991c411),
        (
            &cModelBoneInfo_UpdateBoneWorldPositions.0,
            0x726baa0e3149435a,
        ),
        (&cModelDataNode_TreeInsert.0, 0x29ce152c9ccd26e3),
        (&cModelData_GetMeshIndexByName.0, 0xcb3868ed815911a1),
        (&cModelData_ctor.0, 0x58c4bcc481291537),
        (&cModelData_load_from_wmb.0, 0xa30df9b1e045ae5f),
        (&cModel_FacingToPointAngleDifference.0, 0xa7ba68b01130d0f0),
        (&cModel_GetMainBone.0, 0x48919c4c00657c24),
        (&cModel_IsBuddyInFrontHemisphere.0, 0xa3925ee56ca50a33),
        (&cModel_IsFacingHighLedge.0, 0x31cb305ad8a8dd49),
        (&cModel_IsPointInFrontHemisphere.0, 0xcc1158f68478868e),
        (&cModel_StorePositionLayoutState.0, 0x452bac7a9d79928b),
        (&cObjHit_DoCollision.0, 0x4e104233a78215ec),
        (&cObjHit_GetBehavior.0, 0x76ae9b9af7d17ca2),
        (&cObjHit_Init.0, 0xf7cb0f0957a118f),
        (&cObjHit_InitCapsule.0, 0xecb60691741d323e),
        (&cObjHit_IsCollisionActive.0, 0x3a8f2d646f156cd9),
        (&cObjHit_SetCapsuleVerticalBounds.0, 0x86bbfbb5c30d909b),
        (&cObjHit_ctor.0, 0xab1fc942cbb96f36),
        (&cObjHit_dtor.0, 0xac3a6bfaa5c6aac8),
        (&cObjReadManager_GetReadInfo.0, 0xa8f40151af44330),
        (&cObjReadManager_getData.0, 0x67f23433c70c204b),
        (&cObjReadManager_isReadEnd.0, 0x5c6af48de1aae083),
        (&cObjReadManager_requestEnd.0, 0xb906e3cf8a741234),
        (&cObjReadManager_requestStart.0, 0xc894865eccc74d22),
        (&cObjReadManager_useCountDown.0, 0xb9d59f8e927c25d5),
        (&cObj_ApplyObjectParams.0, 0xe9acde46c568e555),
        (&cObj_ClearLayoutUserSlotBits.0, 0x61a5844ca587dd8d),
        (&cObj_EmitEffectSimple.0, 0xb71fe50acd8f5e1b),
        (&cObj_EmitParticle.0, 0x6579b52673812815),
        (&cObj_EmitParticleAt.0, 0x489c9b5cdb598ba),
        (&cObj_EmitParticleAtPos.0, 0xe9077b397151fa00),
        (&cObj_GetEffectOwnerObjId.0, 0x4f2783534c7e9035),
        (&cObj_GetRoomId.0, 0x111cdcfd34691a42),
        (&cObj_GetScaledFrametime.0, 0x837740890f669e30),
        (&cObj_HasEffectSst.0, 0xeafdafad9edb4657),
        (&cObj_IsHeavyOrBossEnemyObj.0, 0xb93424445d2797d8),
        (&cObj_MarkSceneIdAsSaved.0, 0x866aae88d85316b7),
        (&cObj_ReadSavedSceneFloatProperty.0, 0x1fcb398d27a2ac5c),
        (&cObj_ReadSavedSceneIntProperty.0, 0x8cdd8acd229e69b),
        (&cObj_RecordLayoutSaveBit.0, 0x9072a0360ae0637),
        (&cObj_ReplaceSocketParticle.0, 0x4bbd1592897052c7),
        (&cObj_ReplaceSocketParticleWithTag.0, 0x48e3a10173096d93),
        (&cObj_has_saved_id.0, 0xe268ac1ca3c3d3b2),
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
        (
            &cUIMessageWindowManager_AbortAllWindows.0,
            0x1f0afb3da66eb810,
        ),
        (
            &cUIMessageWindowManager_CleanupPodTalkWindow.0,
            0x38407fc5c4007f96,
        ),
        (&cUIMessageWindowManager_ClearWindow.0, 0x497764e5b17a8f3b),
        (&cUIMessageWindowManager_HasPrompt.0, 0xbf6049fd1317223a),
        (&cUIMessageWindowManager_IsBusy.0, 0x87e23b11ad6ebfdb),
        (
            &cUIMessageWindowManager_IsWindowCreated.0,
            0x11d58dc7a344549c,
        ),
        (
            &cUIMessageWindowManager_PodNoiseAppear.0,
            0xa3e13216972f4552,
        ),
        (
            &cUIMessageWindowManager_PodNoiseDisappear.0,
            0xc48850f539460132,
        ),
        (&cUIMessageWindow_BeginChoiceSelect.0, 0x85f4f021c528887d),
        (&cUIMessageWindow_vIsBlockedByFade.0, 0x30a5c219af49c7e1),
        (&cUIMessageWindow_vIsWorkActive.0, 0xb3bd339958901515),
        (&cUIMessageWindow_vSetWindowAlpha.0, 0x544b22ddc6698404),
        (&cUIMinimapManager_SetGoal.0, 0x18c01480b7c79940),
        (&cUIParts_GetBoundingRect.0, 0x7c7211612580027),
        (&cUIParts_GetExtensionByTypeId.0, 0x3d4e8e624a844d48),
        (&cUIParts_GetImageDisplaySize.0, 0xa9658ffe3b753dc3),
        (&cUIParts_LoadStringByHash.0, 0x870371d179299d70),
        (&cUIParts_PropagateSortLayer.0, 0x7884e8e8a0f8f15d),
        (&cUIParts_RenderSTRMsgDynamic.0, 0xeaf217bf75f5dd7c),
        (&cUIParts_RenderTXTMsgDynamic.0, 0x6c09e4e52457dedb),
        (&cUIParts_SetCustomTextureUV.0, 0xf0dee7328299f64),
        (&cUIParts_SetMSGTextByCRC.0, 0x4a66be65c580a22f),
        (&cUIRect_IsMouseInside.0, 0xd29b463645f5963),
        (&cUIWork_Destroy.0, 0x82b452bc97b5d3f5),
        (&cVec4_Normalize.0, 0x4a4655ca3edbb957),
        (&cVec4_RotateAboutX.0, 0xe009590616505dbd),
        (&cVec4_RotateByDegrees.0, 0x2678046ddb5b924d),
        (&cVec4_TransformDirection.0, 0x2f73a75d3f6495d3),
        (&cVec4_YawBetweenXZ.0, 0x7ae18513db723351),
        (&cVec4_get_controlled_player_pos.0, 0x2776a0afa43f7638),
        (&cWetObjectManager_IsInsideSoundZone.0, 0x6778ca41c6022897),
        (&cWetObjectManager_QueryWaterVolume.0, 0xbfd38244222588ca),
        (&cWetObjectManager_RegisterWetEntity.0, 0xbc668d19a9ba532f),
        (
            &cWetObjectManager_RegisterWetZoneEntity.0,
            0x92242099fda087cc,
        ),
        (&cWetObjectManager_SetWetLevel.0, 0xd1b11138940346a2),
        (&cWetObjectManager_UnregisterEntity.0, 0x5ee26b0d48f3db9a),
        (&call_background_music.0, 0x12d55b3ce8e3e28d),
        (&compute_per_slot_budget.0, 0x52a1567bbc34f02b),
        (&control_pl0000_entities_by_handle.0, 0xff2bc27d32e44e19),
        (&copyQuestInfoById_BS.0, 0xf7eb2d5cf7176a7b),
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
        (&eObj_IsAlwaysShowDamageNumberEnemy.0, 0xeba6ed46baee2412),
        (&eObj_IsBgd.0, 0xe1612dc4f21a38e0),
        (&euler_to_quaternion.0, 0x474417a10a59c4f1),
        (&format_dialog_body.0, 0x53e9117bb9a248a),
        (&getQuestIndexFromProgressInfo.0, 0xa308349f9ee316fd),
        (&getQuestsByCategory.0, 0xe3c844a3c7f37e1),
        (&get_buddy_if_he_has_flag.0, 0x3c7fb0eb4aff37ea),
        (&get_colosseum_score.0, 0xa018932b596c084f),
        (&get_physics_file_from_dat.0, 0x70221d66cd898aac),
        (&get_weapon_rate.0, 0xa5cface9c85cc4a),
        (
            &hap_ActionAreaMixin_GetTypeID_ActionAreaMixin.0,
            0xfbf4bf6dd807c961,
        ),
        (&hap_ActionAreaMixin_ParseArea.0, 0x38433c54feb68e3e),
        (&hap_ActionAreaMixin_vFree.0, 0xc5b7e64906f60cf4),
        (&hap_ActionAreas_Default.0, 0xba7b1dd381e004a9),
        (&hap_ActionAreas_IsHit.0, 0x48b60161e4e9a795),
        (&hap_ActionAreas_IsPlayerHit.0, 0xd525d732fb340770),
        (&hap_ActionAreas_ParseAreas.0, 0x3e3fd1e814705250),
        (&hap_ActionCreateMixin_GetTypeID.0, 0x26dcb9a17bd9fee1),
        (&hap_ActionVariablesMixin_Parse.0, 0xda8f458e700cae95),
        (&hap_Action_Reset.0, 0x3527f255d8075f3),
        (&hap_Action_isEnabled.0, 0xcd6c65f0a2f274b5),
        (&hap_Action_set_state_by_key_value.0, 0x64774b6b26da8a7d),
        (&hap_AliasNameMap_UpsertEntry.0, 0x23425593a5f889db),
        (
            &hap_BezierCurveMixinT_AdvanceAlongCurve.0,
            0x6b5c2136e9be4ddb,
        ),
        (
            &hap_BezierCurveMixinT_IsProgressPastLastSegment.0,
            0xdbf9582412342a01,
        ),
        (
            &hap_BezierCurveMixinT_lt_hap_BezierCurveAction_MyNode_gt__Parse.0,
            0xb2892e566f443e0b,
        ),
        (&hap_BezierCurveMixin_dtor.0, 0xb35bd23447022fb3),
        (&hap_CommandsMixin_reset.0, 0x154d976cbc5e536),
        (&hap_CommandsMixin_send.0, 0xad922c9491cd6fcf),
        (&hap_ConditionMixin_dtor.0, 0x392ae09870378a2d),
        (&hap_DocumentSystem_rebuild_fully.0, 0x1c7f6e1f07ad8f6),
        (&hap_ElevatorAction_RequestFloor.0, 0x2262f7ac7ad369d),
        (
            &hap_ElevatorAction_WarpCompanionToElevator.0,
            0xcfc3beda4f3fb132,
        ),
        (&hap_EntityLayoutAction_Allocate.0, 0x3f3182068ef5511a),
        (&hap_EntityLayoutsMixin_vGetTypeID.0, 0x694d1f9b00963eee),
        (
            &hap_FastTravel_ResolveTravelPointTransform.0,
            0xbf83b9bc8d28608,
        ),
        (&hap_FastTravel_transporterIsEnabled.0, 0x78c905c87eceeacf),
        (
            &hap_FastTravel_transporterIsReadyToUnlock.0,
            0x64924a907360020,
        ),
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
        (&hap_MultiConditionMixin_is_ok.0, 0x8f7eef436cead338),
        (&hap_NoAnimalArea_get_by_animal_pos.0, 0x84b367d7ea36d477),
        (&hap_PhaseEventAction_ResolveDataIds.0, 0x136c26911b270ae2),
        (&hap_PhaseEventAction_clearQueue.0, 0x1bb95bb7b1d9bf45),
        (&hap_PhaseEventAction_load.0, 0x4f8ae451c7838083),
        (&hap_PhaseEventAction_pause.0, 0x9b5b7f6ca8095e6a),
        (&hap_PhaseEventAction_play.0, 0x7cf1ce2e56ce067a),
        (&hap_PhaseEventAction_playImm.0, 0x37b2b0505201feeb),
        (&hap_PhaseEventAction_playQueued.0, 0x9ef5c1303714028e),
        (&hap_PhaseEventAction_releaseData.0, 0x712b92fb8bdf8284),
        (&hap_PhaseEventAction_resume.0, 0x357a6b7155ecae51),
        (&hap_PhaseEventAction_stop.0, 0x37e3bdac591e6f17),
        (&hap_PuidCondition_check.0, 0x8de32d5cef4e88ed),
        (&hap_RecoveryArea_get_on_hit_by_pos.0, 0xb17bd01091de9907),
        (&hap_RecoveryState_start_fade.0, 0x58e9004780bd7124),
        (&hap_SaveState_saveToMemory.0, 0x1016d524ef0fcc98),
        (&hap_SaveState_saveToMemoryPoint.0, 0xafa76da5131149f7),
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
        (&hap_TalkMan_end_talk.0, 0xe3442333ab4cc01d),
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
        (
            &hap_scene_state_SceneStateSystem_clear.0,
            0xe66118af63e09b66,
        ),
        (
            &hap_scene_state_SceneStateSystem_clearGroup.0,
            0x5477bea54fb5d7b6,
        ),
        (
            &hap_scene_state_SceneStateSystem_forward_scene_state.0,
            0x914ef66583602004,
        ),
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
        (&isDlcQuest.0, 0x36d9908f12deffb4),
        (&isHackingBgObjId.0, 0x6d0d72c1a980edc0),
        (&isItemRequiredByActiveQuest.0, 0x20e993f4337b3a4d),
        (&isQuestCompletable.0, 0x98a33ec8df006f06),
        (&isSubPhaseInRange.0, 0x75af40bdfb7a43c9),
        (&isSubQuestActive.0, 0x807502bb8bd82a79),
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
        (&lib_HashedString_new_by_quest_id.0, 0xaafebeb270bc27ab),
        (
            &lib_detail_ReclaimableNodeHead_GetNextLive.0,
            0xb58aa01aca32a36c,
        ),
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
            &lib_message_slot_Slot_ReleaseConnections.0,
            0x2e6b7f46abf1bd8d,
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
        (&matrix_to_euler.0, 0xb7f35c0479773b7c),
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
        (&multiply_quaternions.0, 0xa6588dba141ecd99),
        (&notifyItemAcquired.0, 0x9463780965fb8f5a),
        (&phase_jump_starting.0, 0x55392edfaf8c7766),
        (&phase_jump_with_loadscreen.0, 0x7c4cddb94bff703d),
        (&phasejump_confident.0, 0xd09344fd1db381f7),
        (&quaternion_to_euler.0, 0x4161b8fe89495893),
        (&raycast_geometry.0, 0x573527aebc9159c1),
        (&read_controller_state.0, 0x7b2bf5e8f21a8ec9),
        (&remote_control_machines.0, 0x3c9b0bfd182b00eb),
        (&rotateVectorAroundAxis.0, 0x1576155b140da000),
        (&setSceneEntity.0, 0xfe571a500a40c6b2),
        (&sinf.0, 0x1a6a91589e5bc741),
        (&spawn_main_character.0, 0x17abe750fb7c8f38),
        (&spawn_menu_message_dialog.0, 0x4fe5485e6f69471a),
        (&tbwakeup.0, 0x249b46293ce3d9c),
        (&theSystem_handlePendingHaps.0, 0x9fe1c82b6d6a5ed3),
        (&theSystem_invalidate_caches.0, 0x7179d092c463964b),
        (&ui_call.0, 0xa80a9de00754c26c),
        (&visible_radar_map.0, 0x2c5424aed72ab57d),
    ];
    pub fn binding_slots() -> &'static [(&'static AtomicUsize, u64)] {
        BINDING_SLOTS
    }
}
