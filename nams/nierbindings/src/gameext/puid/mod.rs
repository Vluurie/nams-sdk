//! HAP object references (`Puid`) and lookup helpers.

mod ruby;

use std::iter::successors;
use std::mem::zeroed;
use std::ptr::{NonNull, null_mut};

use crate::HasVTable;
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::app::{EntityGet, MatrixPuid};
use crate::bindings::cModel::Behavior::{Behavior, Entity};
use crate::bindings::funcgen::Funcs::{
    GetActionNodeByTypeId, GetConstructionInfoFromObjId, Group_getGroupByID,
};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetEntityGetMixinByNode, GetHapCommandSend, MatrixGet_GetByNode, PuidCall, PuidRef_GetEntity,
    Puid_create, app_EntityGet_get__type_id,
};
use crate::bindings::hap::hapArea::HapActionNode;
use crate::bindings::hap::{
    CommandPuid, HashedString, Mixin_ClassClass, Puid, PuidCaller, PuidRef, crc,
};
use crate::game_globals;
use crate::gameext::HashedStr;
use crate::gameext::scenestate::crc32;

impl Clone for Puid {
    fn clone(&self) -> Self {
        unsafe { std::mem::transmute_copy(self) }
    }
}

impl PartialEq for Puid {
    fn eq(&self, other: &Puid) -> bool {
        self.mixin == other.mixin && self.id == other.id && self.parent_id == other.parent_id
    }
}

impl Eq for Puid {}

impl std::hash::Hash for Puid {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        self.mixin.hash(state);
        self.id.hash(state);
        self.parent_id.hash(state);
    }
}

impl Puid {
    /// An unset puid: no mixin, no ids.
    #[allow(clippy::declare_interior_mutable_const)]
    pub const NONE: Self = unsafe { zeroed() };

    /// Clears the puid in place.
    pub fn clear(&mut self) {
        *self = Self::NONE;
    }

    /// Whether this puid points at anything.
    pub fn is_set(&self) -> bool {
        !self.mixin.is_null() && self.id != 0
    }

    /// The layout entity with this scene id, as an XML `<puid>` with the
    /// `app::EntityLayout` code resolves it.
    pub fn layout(scene_id: u32) -> Option<Self> {
        Self::of(
            u32::from(game_globals().app_EntityLayout__Node.name_crc32),
            scene_id,
        )
    }

    /// The hap action with this id, the puid a script `Action` object answers.
    pub fn action(action_id: u32) -> Option<Self> {
        Self::of(
            u32::from(game_globals().hap_HapAction__Node.name_crc32),
            action_id,
        )
    }

    /// The hap group with this id.
    pub fn group(group_id: u32) -> Option<Self> {
        Self::of(
            u32::from(game_globals().hap_GroupImpl__Node.name_crc32),
            group_id,
        )
    }

    /// The hap list with this id.
    pub fn hap(hap_id: u32) -> Option<Self> {
        Self::of(
            u32::from(game_globals().hap_Hap__Node.name_crc32),
            hap_id,
        )
    }

    /// The global group, the target a script names as `global`.
    pub fn global_group() -> Option<Self> {
        let group =
            unsafe { Group_getGroupByID(game_globals().g_GROUP_CONSTANT.as_ptr()).as_ref() }?;
        Self::of(
            u32::from(game_globals().hap_GroupImpl__Node.name_crc32),
            group.id,
        )
    }

    /// The named scene entity with alias `alias`, such as `"player"` or `"buddy"`.
    pub fn scene_entity(alias: &str) -> Option<Self> {
        Self::of(crc32("hap::SceneEntities"), crc32(alias))
    }

    /// The singleton state object named `name`, such as `"@MISC"`, `"@SCENE"`, or `"@Quest"`.
    pub fn state_object(name: &str) -> Option<Self> {
        Self::of(
            u32::from(game_globals().hap_StateObject__Node.name_crc32),
            crc32(name),
        )
    }

    /// Whether this puid currently resolves to a live target object.
    pub fn resolves(&self) -> bool {
        let Some(mixin) = NonNull::new(self.mixin) else {
            return false;
        };
        // SAFETY: a non-null puid mixin is a static mixin whose `get_by_id` only reads.
        !unsafe { (mixin.as_ref().vt().get_by_id)(mixin.as_ptr(), self.id) }.is_null()
    }

    /// The name reported by this puid's mixin, or `None` when unset.
    pub fn name(&self) -> Option<HashedStr> {
        let mixin = NonNull::new(self.mixin)?;
        let mut raw = HashedString::empty();
        // SAFETY: a non-null puid mixin is static and `get_name` writes a refcounted handle into `raw`.
        unsafe {
            (mixin.as_ref().vt().get_name)(mixin.as_ptr(), &mut raw, self.id);
            HashedStr::from_handle_unchecked(&raw)
        }
    }

    /// Invokes a command (`Class.method`, short method name, or state label) with text `args`.
    #[allow(deprecated)]
    pub fn call_command(&self, command: &str, args: &str) -> Option<i32> {
        if !self.is_set() {
            return None;
        }
        let name_crc = if command.contains('.') {
            let direct = crc32(command);
            if !has_param_caller(direct) {
                return None;
            }
            direct
        } else {
            self.resolve_short_command(command)
                .unwrap_or_else(|| crc32(command))
        };
        let command_send = self
            .owner()
            // SAFETY: `owner` is a static class node registered for this puid's mixin.
            .map_or(null_mut(), |owner| unsafe {
                GetHapCommandSend(owner.as_ptr())
            });
        // SAFETY: `CommandPuid` is a C struct initialized before passing to `PuidCall`.
        let mut target: CommandPuid = unsafe { zeroed() };
        target.command_send = command_send;
        target.puid = self.clone();
        // SAFETY: `crc` accepts any 32-bit CRC value.
        let name_crc = unsafe { crc::new_unchecked(name_crc) };
        let mut arg_handle = if args.is_empty() {
            HashedString::empty()
        } else {
            HashedStr::new(args)?.into_handle()
        };
        let mut result: i32 = 1;
        // SAFETY: `target`, `result`, and `arg_handle` remain valid for the call.
        let ok = unsafe { PuidCall(&mut target, &mut result, name_crc, &mut arg_handle) };
        (ok != 0).then_some(result)
    }

    fn resolve_short_command(&self, command: &str) -> Option<u32> {
        if let Some(entity) = self.entity() {
            // SAFETY: `GetConstructionInfoFromObjId` returns null or a static constructor record.
            let node = unsafe {
                GetConstructionInfoFromObjId(entity.object_id)
                    .as_ref()
                    .map_or(null_mut(), |info| info.action_node)
            };
            if let Some(found) = resolve_node_command(node, command) {
                return Some(found);
            }
        }
        let mixin = NonNull::new(self.mixin)?;
        // SAFETY: a non-null puid mixin is static and `get_node` only reads.
        let node = unsafe { (mixin.as_ref().vt().get_node)(mixin.as_ptr(), self.id) };
        resolve_node_command(node, command)
    }

    /// The puid of the object with `id` among the objects of the class whose name has crc `code`
    /// (the `code` a file writes); `None` when that class owns no ids.
    #[allow(deprecated)]
    pub fn of(code: u32, id: u32) -> Option<Self> {
        let mut puid = Self::NONE;
        unsafe { Puid_create(&mut puid, code, id) };
        (!puid.mixin.is_null()).then_some(puid)
    }

    /// The `code` a file writes for this puid: the crc of the name of the class whose ids it names;
    /// 0 when it names nothing.
    pub fn code(&self) -> u32 {
        self.owner()
            .map_or(0, |node| u32::from(unsafe { node.as_ref() }.name_crc32))
    }

    /// The class node whose ids this puid's mixin owns.
    fn owner(&self) -> Option<NonNull<HapActionNode>> {
        // SAFETY: a puid's mixin is null or one of the static puid mixins, installed in the mixin
        // list of its class node; class nodes are never freed.
        let list = unsafe { self.mixin.as_ref()?.base.base.m_list.as_ref() }?;
        NonNull::new(list.owner)
    }

    /// The EntityGet mixin of the class this puid's mixin belongs to.
    pub fn entity_get(&self) -> Option<&'static mut EntityGet> {
        let node = self.owner()?;
        unsafe { GetEntityGetMixinByNode(node.as_ptr()).as_mut() }
    }

    /// The live entity: the mixin's by-id lookup, then the EntityGet of its class.
    pub fn entity(&self) -> Option<&'static mut Entity> {
        let entity_get = self.entity_get()?;
        let mixin = NonNull::new(self.mixin)?;
        unsafe {
            let found = (mixin.as_ref().vt().get_by_id)(mixin.as_ptr(), self.id);
            if found.is_null() {
                return None;
            }
            (entity_get.vt().get_entity)(entity_get, found).as_mut()
        }
    }

    /// The behavior of the live entity.
    pub fn behavior(&self) -> Option<&'static mut Behavior> {
        let entity = self.entity()?;
        entity.get_behavior_mut::<Behavior>()
    }

    /// Builds a `PuidRef` pairing this identifier with its owner class's `EntityGet` mixin.
    pub fn to_puid_ref(&self) -> PuidRef {
        // SAFETY: `PuidRef` is plain data whose fields are initialized immediately below.
        let mut out: PuidRef = unsafe { zeroed() };
        out.any_mixin = self
            .owner()
            .map_or(null_mut(), |node| unsafe { GetEntityGetMixinByNode(node.as_ptr()) }.cast());
        out.puid = self.clone();
        out
    }
}

impl PuidRef {
    /// Resolves this reference to its live `Entity` when its mixin is an `EntityGet`.
    #[allow(deprecated)]
    pub fn entity(&mut self) -> Option<&'static mut Entity> {
        // SAFETY: `any_mixin` is null or a static `Mixin_ClassClass` whose type check only reads.
        let is_entity_get = unsafe { self.any_mixin.cast::<Mixin_ClassClass>().as_ref() }
            .is_some_and(|mixin| mixin.is(unsafe { app_EntityGet_get__type_id() }));
        if !is_entity_get {
            return None;
        }
        // SAFETY: `any_mixin` is verified as an `EntityGet`, so its lookup returns `*mut Entity` or null.
        unsafe { PuidRef_GetEntity(self).as_mut() }
    }
}

fn has_param_caller(name_crc: u32) -> bool {
    let head = game_globals().ALL_PARAM_CALLER_METHODS.as_ptr();
    // SAFETY: `ALL_PARAM_CALLER_METHODS` is the static list head of registered command callers.
    let first = unsafe { head.as_ref().and_then(|head| head.as_ref()) };
    successors(first, |node: &&PuidCaller| {
        // SAFETY: each link in `ALL_PARAM_CALLER_METHODS` stays live for the process lifetime.
        unsafe { node.next.as_ref() }
    })
    .any(|node| node.name_crc == name_crc)
}

fn resolve_node_command(start: *mut HapActionNode, command: &str) -> Option<u32> {
    // SAFETY: registered class nodes form a static singly-linked parent chain.
    let first = unsafe { start.as_ref() };
    for node in successors(first, |n| {
        // SAFETY: each parent pointer is null or a static class node.
        unsafe { n.parent.as_ref() }
    }) {
        // SAFETY: `name` is null or a static NUL-terminated class name string.
        let Some(name_ref) = (unsafe { node.name.as_ref() }) else {
            continue;
        };
        let Ok(full) = name_ref.to_string() else {
            continue;
        };
        let short = full.rsplit("::").next().unwrap_or(&full);
        let candidate = crc32(&format!("{short}.{command}"));
        if has_param_caller(candidate) {
            return Some(candidate);
        }
    }
    None
}

impl MatrixPuid {
    /// Names the object `puid` names, and which of its matrices: `n_parts`, or -1 for its own. The
    /// getter becomes the MatrixGet mixin of `puid`'s class, as the game's own reader sets it.
    pub fn set(&mut self, puid: &Puid, n_parts: i32) {
        let node = puid.owner().map_or(null_mut(), |owner| unsafe {
            GetActionNodeByTypeId(owner.as_ref().type_id)
        });
        self.matrix_get = if node.is_null() {
            null_mut()
        } else {
            unsafe { MatrixGet_GetByNode(node) }
        };
        self.puid.mixin = puid.mixin;
        self.puid.id = puid.id;
        self.puid.parent_id = puid.parent_id;
        self.nParts = n_parts;
    }

    /// The world matrix of the object it names, `None` when it names nothing or the object does
    /// not resolve.
    pub fn world_matrix(&self) -> Option<Matrix4x4f> {
        let mixin = NonNull::new(self.puid.mixin)?;
        // SAFETY: a puid's mixin is null or one of the static puid mixins, and the getter the
        // static MatrixGet mixin it was read with; both slots only read.
        let object = unsafe { (mixin.as_ref().vt().get_by_id)(mixin.as_ptr(), self.puid.id) };
        if object.is_null() {
            return None;
        }
        let getter = NonNull::new(self.matrix_get)?;
        let mut out: Matrix4x4f = unsafe { zeroed() };
        let get_matrix = unsafe { getter.as_ref() }.vt().get_matrix_by_nParts;
        unsafe { get_matrix(getter.as_ptr(), &mut out, self.nParts, object) }.then_some(out)
    }
}
