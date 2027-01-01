//! Minimap, world map markers, waypoints, and pause-map inspection and control.

#![deny(unsafe_op_in_unsafe_fn, clippy::undocumented_unsafe_blocks)]

use std::marker::PhantomData;
use std::ptr::{NonNull, null_mut};

use nams_sdk_derive::with_unchecked;

use crate::bindings::BOOL;
use crate::bindings::Hw::cVec3;
use crate::bindings::Math::Matrix4x4f;
use crate::bindings::UI::MainMenuTabs::UIPauseMapManager;
use crate::bindings::UI::{
    MarkerManager, PauseMapManager, UIMiniMapManager, cUIMinimapManager, sPosData,
};
use crate::bindings::cModel::Entity::EntityHandle;
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{
    GetMinimapZoomScale, Minimap_AddEntityHandle, PauseMapEffectController_SetObjectivesVisible,
    PauseMapManager_CanShowPauseMap, PauseMapManager_ClearWaypointAndEntity,
    PauseMapManager_IsMapIconCategoryHidden, PauseMapManager_IsMapIconEntryVisible,
    PauseMapManager_IsReadyToDrawMap, PauseMapManager_SetMapIconCategoryHidden,
    PauseMapManager_SetMapIconEntryHidden, PauseMapManager_SetWaypoint,
    PauseMapManager_SetWaypointAtCameraTarget, SetMinimapZoomScale,
    UIMapIcon_MarkerManager_ClearWaypoint, UIMapIcon_MarkerManager_LoadWaypointFromSaveData,
    UIMapIcon_MarkerManager_RefillMinimapBucketsFromProgress,
    UIMapIcon_MarkerManager_UpdateWorldMapTravelPoints, UIMiniMapManager_CanShow,
    cUIMinimapManager_SetGoal, visible_radar_map,
};
use crate::bindings::hap::Puid;
use crate::gameext::threads::Scene;
use crate::generics::StaticArray;
use crate::{game_globals, zeroed_unchecked};

const MARKER_FLAG_FAST_TRAVEL_UNLOCKED: u32 = 0x8000_0000;
const MINIMAP_FLAG_WANTS_VISIBLE: u16 = 1 << 0;
const MINIMAP_FLAG_FORCE_SHOW: u16 = 1 << 1;
const MINIMAP_FLAG_AREA_TRANSFORM: u16 = 1 << 4;
const MINIMAP_FLAG_BLOCKED_BY_MESSAGE: u16 = 1 << 5;

fn non_zero_handle(handle: EntityHandle) -> Option<EntityHandle> {
    (handle.handle != 0).then_some(handle)
}

/// Marker storage bucket inside the map marker manager.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MapMarkerBucket {
    /// Item shop markers.
    ItemShops,
    /// Weapon shop markers.
    WeaponShops,
    /// Maintenance shop markers.
    MaintenanceShops,
    /// Unlocked access point markers.
    AccessPoints,
    /// Event markers and undiscovered access points.
    EventMarkers,
    /// Side-quest destination markers.
    QuestDestinations,
    /// Main destination markers.
    Destinations,
    /// Named map area markers.
    AreaNames,
    /// SOS markers.
    SosMarkers,
    /// Animated minimap target icon markers.
    InAnimTargets,
}

impl MapMarkerBucket {
    /// All marker storage buckets in layout order.
    pub const ALL: [Self; 10] = [
        Self::ItemShops,
        Self::WeaponShops,
        Self::MaintenanceShops,
        Self::AccessPoints,
        Self::EventMarkers,
        Self::QuestDestinations,
        Self::Destinations,
        Self::AreaNames,
        Self::SosMarkers,
        Self::InAnimTargets,
    ];
}

/// Filterable world-map and minimap icon category.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u32)]
pub enum MapIconCategory {
    /// Named region labels.
    AreaName = 1,
    /// Item shops.
    ItemShop = 2,
    /// Emil's roaming shop.
    EmilsShop = 3,
    /// Weapon shops.
    WeaponShop = 4,
    /// Maintenance shops.
    MaintenanceShop = 5,
    /// Unlocked access points.
    AccessPoint = 6,
    /// Main story destinations.
    CurrentDestination = 7,
    /// Side-quest destinations.
    QuestDestination = 8,
    /// Event markers and locked access points.
    EventMarker = 9,
    /// Player-placed custom waypoint marker.
    CustomMarker = 10,
    /// Player corpse body marker.
    Body = 11,
}

impl MapIconCategory {
    /// All filterable map icon categories in numeric order.
    pub const ALL: [Self; 11] = [
        Self::AreaName,
        Self::ItemShop,
        Self::EmilsShop,
        Self::WeaponShop,
        Self::MaintenanceShop,
        Self::AccessPoint,
        Self::CurrentDestination,
        Self::QuestDestination,
        Self::EventMarker,
        Self::CustomMarker,
        Self::Body,
    ];

    /// Converts a raw category index (`1..=11`) to a [`MapIconCategory`].
    pub const fn from_raw(raw: u32) -> Option<Self> {
        match raw {
            1 => Some(Self::AreaName),
            2 => Some(Self::ItemShop),
            3 => Some(Self::EmilsShop),
            4 => Some(Self::WeaponShop),
            5 => Some(Self::MaintenanceShop),
            6 => Some(Self::AccessPoint),
            7 => Some(Self::CurrentDestination),
            8 => Some(Self::QuestDestination),
            9 => Some(Self::EventMarker),
            10 => Some(Self::CustomMarker),
            11 => Some(Self::Body),
            _ => None,
        }
    }

    /// Raw numeric category index.
    pub const fn raw(self) -> u32 {
        self as u32
    }
}

/// State of the 3D pause-map controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PauseMapState {
    /// No 3D map or model viewer active.
    Idle = 0,
    /// Preloading 3D map resources.
    Preloading = 1,
    /// Unloading 3D map resources.
    Unloading = 2,
    /// Interactive 3D world map active.
    Active3DMap = 4,
    /// Unit-data enemy model viewer active.
    UnitDataViewer = 5,
    /// Closing the active 3D view.
    Closing = 6,
}

impl PauseMapState {
    /// Converts a raw state value into a [`PauseMapState`].
    pub const fn from_raw(raw: i32) -> Option<Self> {
        match raw {
            0 => Some(Self::Idle),
            1 => Some(Self::Preloading),
            2 => Some(Self::Unloading),
            4 => Some(Self::Active3DMap),
            5 => Some(Self::UnitDataViewer),
            6 => Some(Self::Closing),
            _ => None,
        }
    }
}

/// Pending mode request for the 3D pause-map controller.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum PauseMapRequest {
    /// Close the active 3D view.
    Close = 0,
    /// Open the 3D world map.
    WorldMap = 1,
    /// Open the unit-data enemy model viewer.
    UnitDataViewer = 2,
}

impl PauseMapRequest {
    /// Converts a raw request value into a [`PauseMapRequest`].
    pub const fn from_raw(raw: i32) -> Option<Self> {
        match raw {
            0 => Some(Self::Close),
            1 => Some(Self::WorldMap),
            2 => Some(Self::UnitDataViewer),
            _ => None,
        }
    }
}

/// Visibility state machine step of the HUD minimap.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum MinimapVisibilityState {
    /// Minimap hidden.
    Hidden = 0,
    /// Minimap activating for display.
    Showing = 1,
    /// Minimap visible on screen.
    Visible = 2,
    /// Minimap starting hide transition.
    Hiding = 3,
    /// Minimap finishing close animation.
    Closing = 4,
}

impl MinimapVisibilityState {
    /// Converts a raw visibility state value into a [`MinimapVisibilityState`].
    pub const fn from_raw(raw: i32) -> Option<Self> {
        match raw {
            0 => Some(Self::Hidden),
            1 => Some(Self::Showing),
            2 => Some(Self::Visible),
            3 => Some(Self::Hiding),
            4 => Some(Self::Closing),
            _ => None,
        }
    }
}

/// Owned snapshot of a map marker entry.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapMarkerSnapshot {
    /// World-space position of the marker.
    pub position: cVec3,
    /// Owner identifier stored in the marker's Puid.
    pub puid_id: u32,
    /// Whether this marker is bound to a live action owner.
    pub has_owner: bool,
    /// Save-backed marker state (`0` hidden, non-zero active).
    pub mark_state: i32,
    /// Area circle radius, or `<= 0.0` for a point icon.
    pub radius: f32,
    /// Marker visibility and fast-travel flag bits.
    pub visibility_flags: i32,
    /// Whether the marker displays only while in the Bunker.
    pub bunker_only: bool,
}

impl MapMarkerSnapshot {
    /// Whether this marker renders as an area circle rather than a point icon.
    pub const fn is_area(&self) -> bool {
        self.radius > 0.0
    }

    /// Whether the fast-travel unlocked bit is set on this marker.
    pub const fn is_fast_travel_unlocked(&self) -> bool {
        (self.visibility_flags as u32 & MARKER_FLAG_FAST_TRAVEL_UNLOCKED) != 0
    }
}

/// Owned snapshot of the custom map waypoint.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MapWaypointSnapshot {
    /// World-space position of the waypoint.
    pub position: cVec3,
    /// Whether the custom waypoint is currently active.
    pub active: bool,
    /// Snapped target identifier if placed on a marker.
    pub target_puid_id: u32,
    /// Whether the waypoint is snapped to an action target.
    pub has_target: bool,
}

/// Read-only view of one map marker entry, valid while the `Scene` token is borrowed.
#[derive(Clone, Copy)]
pub struct MapMarkerRef<'t> {
    ptr: NonNull<sPosData>,
    _token: PhantomData<&'t ()>,
}

impl<'t> MapMarkerRef<'t> {
    fn entry(self) -> &'t sPosData {
        // SAFETY: `self.ptr` points to a live marker entry in the marker bucket for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// World-space position of this marker.
    pub fn position(self) -> cVec3 {
        self.entry().position
    }

    /// Owner identifier stored in this marker's Puid.
    pub fn puid_id(self) -> u32 {
        self.entry().puid.id
    }

    /// Whether this marker references an action owner mixin.
    pub fn has_owner(self) -> bool {
        !self.entry().puid.mixin.is_null()
    }

    /// Save-backed marker state (`0` hidden, non-zero active).
    pub fn mark_state(self) -> i32 {
        self.entry().mark_state
    }

    /// Whether this marker is currently active.
    pub fn is_active(self) -> bool {
        self.entry().mark_state != 0
    }

    /// Area circle radius, or `<= 0.0` for a point icon.
    pub fn radius(self) -> f32 {
        self.entry().radius
    }

    /// Whether this marker renders as an area circle.
    pub fn is_area(self) -> bool {
        self.entry().radius > 0.0
    }

    /// Visibility and fast-travel flag bits on this marker.
    pub fn visibility_flags(self) -> i32 {
        self.entry().visibility_flags
    }

    /// Whether the fast-travel unlocked bit is set on this marker.
    pub fn is_fast_travel_unlocked(self) -> bool {
        (self.entry().visibility_flags as u32 & MARKER_FLAG_FAST_TRAVEL_UNLOCKED) != 0
    }

    /// Whether this marker is restricted to the Bunker map.
    pub fn is_bunker_only(self) -> bool {
        self.entry().bunker_only.get()
    }

    /// Copies this marker entry into an owned snapshot.
    pub fn snapshot(self) -> MapMarkerSnapshot {
        MapMarkerSnapshot {
            position: self.position(),
            puid_id: self.puid_id(),
            has_owner: self.has_owner(),
            mark_state: self.mark_state(),
            radius: self.radius(),
            visibility_flags: self.visibility_flags(),
            bunker_only: self.is_bunker_only(),
        }
    }
}

/// Read-only view of the map marker manager, scoped to the scene thread.
#[derive(Clone, Copy)]
pub struct MapMarkersRef<'t> {
    ptr: NonNull<MarkerManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> MapMarkersRef<'t> {
    /// Borrows the map marker manager for read-only inspection on the scene thread.
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        let ptr = NonNull::from(&*game_globals().g_MarkerManager);
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t MarkerManager {
        // SAFETY: `&Scene` guarantees read-only access to the live marker manager for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    fn bucket_array(mgr: &'t MarkerManager, bucket: MapMarkerBucket) -> &'t StaticArray<sPosData, 150> {
        match bucket {
            MapMarkerBucket::ItemShops => &mgr.item_shops,
            MapMarkerBucket::WeaponShops => &mgr.weapon_shops,
            MapMarkerBucket::MaintenanceShops => &mgr.maintenance_shops,
            MapMarkerBucket::AccessPoints => &mgr.access_points,
            MapMarkerBucket::EventMarkers => &mgr.event_markers,
            MapMarkerBucket::QuestDestinations => &mgr.quest_destinations,
            MapMarkerBucket::Destinations => &mgr.destinations,
            MapMarkerBucket::AreaNames => &mgr.area_names,
            MapMarkerBucket::SosMarkers => &mgr.sos_markers,
            MapMarkerBucket::InAnimTargets => &mgr.in_anim_targets,
        }
    }

    /// Number of markers currently stored in `bucket`.
    pub fn bucket_len(self, bucket: MapMarkerBucket) -> usize {
        Self::bucket_array(self.mgr(), bucket).len()
    }

    /// Returns the marker at `index` in `bucket`, or `None` if out of bounds.
    pub fn marker(self, bucket: MapMarkerBucket, index: usize) -> Option<MapMarkerRef<'t>> {
        let entry = Self::bucket_array(self.mgr(), bucket).get(index)?;
        Some(MapMarkerRef {
            ptr: NonNull::from(entry),
            _token: PhantomData,
        })
    }

    /// Iterates over all markers currently stored in `bucket`.
    pub fn bucket(self, bucket: MapMarkerBucket) -> impl ExactSizeIterator<Item = MapMarkerRef<'t>> {
        Self::bucket_array(self.mgr(), bucket)
            .as_slice()
            .iter()
            .map(|entry| MapMarkerRef {
                ptr: NonNull::from(entry),
                _token: PhantomData,
            })
    }

    /// Collectible entity handles tracked by the Item Scan chip.
    pub fn item_scan_handles(self) -> &'t [EntityHandle] {
        self.mgr().item_scan_handles.as_slice()
    }

    /// Entity handle of Emil's roaming shop, if active.
    pub fn emil_handle(self) -> Option<EntityHandle> {
        non_zero_handle(self.mgr().emil_handle)
    }

    /// Active story objective index, or `None` when unset.
    pub fn active_purpose_index(self) -> Option<i32> {
        let idx = self.mgr().active_purpose_idx;
        (idx >= 0).then_some(idx)
    }

    /// Snapshot of the custom waypoint, including inactive state.
    pub fn waypoint_raw(self) -> MapWaypointSnapshot {
        let wp = &self.mgr().waypoint;
        MapWaypointSnapshot {
            position: wp.position,
            active: wp.active.get(),
            target_puid_id: wp.target_puid.id,
            has_target: !wp.target_puid.mixin.is_null(),
        }
    }

    /// Active custom waypoint snapshot, or `None` when no waypoint is placed.
    pub fn waypoint(self) -> Option<MapWaypointSnapshot> {
        let snap = self.waypoint_raw();
        snap.active.then_some(snap)
    }
}

/// Write view of the map marker manager, scoped to the scene thread.
pub struct MapMarkersMut<'t> {
    inner: MapMarkersRef<'t>,
}

impl<'t> MapMarkersMut<'t> {
    /// Borrows the map marker manager for mutation on the scene thread.
    pub fn of(scene: &'t mut Scene<'_>) -> Self {
        Self {
            inner: MapMarkersRef::of(&*scene),
        }
    }

    fn mgr_mut(&mut self) -> &mut MarkerManager {
        // SAFETY: `&mut Scene` guarantees exclusive access to the live marker manager for `'t`.
        unsafe { self.inner.ptr.as_mut() }
    }

    fn bucket_array_mut(
        mgr: &mut MarkerManager,
        bucket: MapMarkerBucket,
    ) -> &mut StaticArray<sPosData, 150> {
        match bucket {
            MapMarkerBucket::ItemShops => &mut mgr.item_shops,
            MapMarkerBucket::WeaponShops => &mut mgr.weapon_shops,
            MapMarkerBucket::MaintenanceShops => &mut mgr.maintenance_shops,
            MapMarkerBucket::AccessPoints => &mut mgr.access_points,
            MapMarkerBucket::EventMarkers => &mut mgr.event_markers,
            MapMarkerBucket::QuestDestinations => &mut mgr.quest_destinations,
            MapMarkerBucket::Destinations => &mut mgr.destinations,
            MapMarkerBucket::AreaNames => &mut mgr.area_names,
            MapMarkerBucket::SosMarkers => &mut mgr.sos_markers,
            MapMarkerBucket::InAnimTargets => &mut mgr.in_anim_targets,
        }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> MapMarkersRef<'_> {
        self.inner
    }

    /// Inserts a non-action custom marker with `id` into `bucket`; returns `false` if full or duplicate.
    pub fn add_custom_marker(
        &mut self,
        bucket: MapMarkerBucket,
        id: u32,
        position: cVec3,
        radius: f32,
        bunker_only: bool,
    ) -> bool {
        let arr = Self::bucket_array_mut(self.mgr_mut(), bucket);
        if arr
            .as_slice()
            .iter()
            .any(|m| m.puid.mixin.is_null() && m.puid.id == id)
        {
            return false;
        }
        // SAFETY: `sPosData` is plain data and every field is initialized below.
        let mut entry: sPosData = unsafe { zeroed_unchecked() };
        entry.position = position;
        entry.puid.mixin = null_mut();
        entry.puid.id = id;
        entry.puid.parent_id = 0;
        entry.mark_state = 1;
        entry.radius = radius;
        entry.visibility_flags = 1;
        entry.bunker_only = BOOL::from(bunker_only);
        arr.insert(&entry)
    }

    /// Removes the non-action custom marker matching `id` from `bucket`.
    pub fn remove_custom_marker(&mut self, bucket: MapMarkerBucket, id: u32) -> bool {
        let arr = Self::bucket_array_mut(self.mgr_mut(), bucket);
        let Some(index) = arr
            .as_slice()
            .iter()
            .position(|m| m.puid.mixin.is_null() && m.puid.id == id)
        else {
            return false;
        };
        arr.remove(index);
        true
    }

    /// Removes all markers from `bucket`.
    pub fn clear_bucket(&mut self, bucket: MapMarkerBucket) {
        Self::bucket_array_mut(self.mgr_mut(), bucket).clear();
    }

    /// Updates the world position of the marker at `index` in `bucket`.
    pub fn set_marker_position(
        &mut self,
        bucket: MapMarkerBucket,
        index: usize,
        position: cVec3,
    ) -> bool {
        let Some(entry) = Self::bucket_array_mut(self.mgr_mut(), bucket).get_mut(index) else {
            return false;
        };
        entry.position = position;
        true
    }

    /// Rebuilds marker buckets from current story progress and active actions.
    #[allow(deprecated)]
    pub fn refill_from_progress(&mut self) {
        let mgr = self.mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access to the live marker manager.
        unsafe { UIMapIcon_MarkerManager_RefillMinimapBucketsFromProgress(mgr) };
    }

    /// Refreshes access-point and event-marker travel point entries from fast-travel state.
    #[allow(deprecated)]
    pub fn refresh_travel_points(&mut self) {
        let mgr = self.mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access to the live marker manager.
        unsafe { UIMapIcon_MarkerManager_UpdateWorldMapTravelPoints(mgr) };
    }

    /// Clears the stored custom waypoint and persists the cleared state to save data.
    #[allow(deprecated)]
    pub fn clear_waypoint(&mut self) {
        let mgr = self.mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access to the live marker manager.
        unsafe { UIMapIcon_MarkerManager_ClearWaypoint(mgr) };
    }

    /// Reloads the custom waypoint from the currently loaded save data.
    #[allow(deprecated)]
    pub fn reload_waypoint_from_save(&mut self) {
        let mgr = self.mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access to the live marker manager.
        unsafe { UIMapIcon_MarkerManager_LoadWaypointFromSaveData(mgr) };
    }
}

/// Read-only view of the HUD minimap manager, scoped to the scene thread.
#[derive(Clone, Copy)]
pub struct MinimapRef<'t> {
    ptr: NonNull<UIMiniMapManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> MinimapRef<'t> {
    /// Borrows the HUD minimap manager for read-only inspection on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        let ptr = NonNull::from(&game_globals().UI_PL_HUD_MANAGER.minimap_manager);
        Self {
            ptr,
            _token: PhantomData,
        }
    }

    fn mgr(self) -> &'t UIMiniMapManager {
        // SAFETY: `&Scene` guarantees read-only access to the HUD minimap manager for `'t`.
        unsafe { self.ptr.as_ref() }
    }

    /// Current visibility state machine step, if recognized.
    pub fn visibility_state(self) -> Option<MinimapVisibilityState> {
        MinimapVisibilityState::from_raw(self.mgr().vis_state)
    }

    /// Raw visibility state machine value.
    pub fn raw_visibility_state(self) -> i32 {
        self.mgr().vis_state
    }

    /// Raw minimap control flags bitfield.
    pub fn flags(self) -> u16 {
        self.mgr().flags
    }

    /// Whether the minimap is requested to be visible.
    pub fn wants_visible(self) -> bool {
        (self.mgr().flags & MINIMAP_FLAG_WANTS_VISIBLE) != 0
    }

    /// Whether the force-show flag is set on the minimap.
    pub fn is_forced_visible(self) -> bool {
        (self.mgr().flags & MINIMAP_FLAG_FORCE_SHOW) != 0
    }

    /// Whether an area-space inverse transform is active on the minimap.
    pub fn is_area_transform_active(self) -> bool {
        (self.mgr().flags & MINIMAP_FLAG_AREA_TRANSFORM) != 0
    }

    /// Whether a message window currently suppresses the minimap.
    pub fn is_blocked_by_message_window(self) -> bool {
        (self.mgr().flags & MINIMAP_FLAG_BLOCKED_BY_MESSAGE) != 0
    }

    /// Current minimap rotation yaw in radians.
    pub fn map_yaw(self) -> f32 {
        self.mgr().map_yaw
    }

    /// Current area zoom parameter.
    pub fn area_zoom_param(self) -> f32 {
        self.mgr().area_zoom_param
    }

    /// Player position transformed into the active minimap area space.
    pub fn player_pos_in_area(self) -> cVec3 {
        self.mgr().player_pos_in_area
    }

    /// Active inverse transform matrix mapping world coordinates into minimap area space.
    pub fn area_inv_matrix(self) -> &'t Matrix4x4f {
        &self.mgr().area_inv_matrix
    }

    /// Current global minimap zoom scale factor.
    #[allow(deprecated)]
    pub fn zoom_scale(self) -> f32 {
        // SAFETY: Pure scalar read on the scene thread.
        unsafe { GetMinimapZoomScale() }
    }

    /// Current minimap area reach radius, if the minimap widget is allocated.
    pub fn area_reach(self) -> Option<f32> {
        // SAFETY: Widget pointer is either null or points to the live minimap UI for `'t`.
        unsafe { self.mgr().ui.as_ref() }.map(|ui| ui.area_reach)
    }

    /// Current minimap picture scale, if the minimap widget is allocated.
    pub fn picture_scale(self) -> Option<f32> {
        // SAFETY: Widget pointer is either null or points to the live minimap UI for `'t`.
        unsafe { self.mgr().ui.as_ref() }.map(|ui| ui.picture_scale)
    }

    /// Number of projected icons currently held by the minimap multi-icon widget.
    pub fn active_icon_count(self) -> usize {
        // SAFETY: Widget pointer is either null or points to the live multi-icon UI for `'t`.
        unsafe { self.mgr().multi_icon.as_ref() }.map_or(0, |icons| icons.infos.len())
    }

    /// Number of active SOS widget slots on the minimap.
    pub fn active_sos_count(self) -> usize {
        self.mgr()
            .sos_slots
            .iter()
            .filter(|slot| !slot.widget.is_null())
            .count()
    }

    /// Number of active in-animation target widget slots on the minimap.
    pub fn active_in_anim_count(self) -> usize {
        self.mgr()
            .in_anim_slots
            .iter()
            .filter(|slot| !slot.widget.is_null())
            .count()
    }
}

/// Write view of the HUD minimap manager, scoped to the scene thread.
pub struct MinimapMut<'t> {
    inner: MinimapRef<'t>,
}

impl<'t> MinimapMut<'t> {
    /// Borrows the HUD minimap manager for mutation on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            // SAFETY: `&mut Scene` or caller guarantees exclusive scene-thread access.
            inner: unsafe { MinimapRef::of_unchecked() },
        }
    }

    fn mgr_mut(&mut self) -> &mut UIMiniMapManager {
        // SAFETY: `&mut Scene` guarantees exclusive access to the HUD minimap manager for `'t`.
        unsafe { self.inner.ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> MinimapRef<'_> {
        self.inner
    }

    /// Evaluates whether the minimap can currently be shown and updates its message-window block bit.
    #[allow(deprecated)]
    pub fn can_show(&mut self) -> bool {
        let mgr = self.mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access while updating the manager flags.
        unsafe { UIMiniMapManager_CanShow(mgr) }.get()
    }

    /// Sets or clears the force-show flag on the minimap manager.
    pub fn set_force_show(&mut self, force: bool) {
        let mgr = self.mgr_mut();
        if force {
            mgr.flags |= MINIMAP_FLAG_FORCE_SHOW;
        } else {
            mgr.flags &= !MINIMAP_FLAG_FORCE_SHOW;
        }
    }

    /// Sets the global minimap zoom scale factor.
    #[allow(deprecated)]
    pub fn set_zoom_scale(&mut self, scale: f32) {
        // SAFETY: `&mut Scene` guarantees exclusive access on the scene thread.
        unsafe { SetMinimapZoomScale(scale) };
    }

    /// Registers `handle` in the minimap tracked entity list if not already present.
    #[allow(deprecated)]
    pub fn add_entity(&mut self, mut handle: EntityHandle) -> bool {
        // SAFETY: `&mut Scene` guarantees exclusive scene-thread access and `handle` is a local value.
        unsafe { Minimap_AddEntityHandle(&mut handle) }.get()
    }
}

/// Read-only view of the 3D pause map and map-page UI managers, scoped to the scene thread.
#[derive(Clone, Copy)]
pub struct PauseMapRef<'t> {
    pause_ptr: NonNull<PauseMapManager>,
    ui_ptr: NonNull<UIPauseMapManager>,
    _token: PhantomData<&'t ()>,
}

impl<'t> PauseMapRef<'t> {
    /// Borrows the pause-map managers for read-only inspection on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t Scene<'_>) -> Self {
        let globals = game_globals();
        Self {
            pause_ptr: NonNull::from(&*globals.g_PauseMapManager),
            ui_ptr: NonNull::from(&*globals.g_UIPauseMapManager),
            _token: PhantomData,
        }
    }

    fn pause_mgr(self) -> &'t PauseMapManager {
        // SAFETY: `&Scene` guarantees read-only access to the live pause-map manager for `'t`.
        unsafe { self.pause_ptr.as_ref() }
    }

    fn ui_mgr(self) -> &'t UIPauseMapManager {
        // SAFETY: `&Scene` guarantees read-only access to the live map-page manager for `'t`.
        unsafe { self.ui_ptr.as_ref() }
    }

    /// Current state of the 3D pause-map controller, if recognized.
    pub fn state(self) -> Option<PauseMapState> {
        PauseMapState::from_raw(self.pause_mgr().state)
    }

    /// Raw state value of the 3D pause-map controller.
    pub fn raw_state(self) -> i32 {
        self.pause_mgr().state
    }

    /// Pending next state of the 3D pause-map controller.
    pub fn next_state(self) -> i32 {
        self.pause_mgr().next_state
    }

    /// Current sub-state step of the 3D pause-map controller.
    pub fn sub_state(self) -> i32 {
        self.pause_mgr().sub_state
    }

    /// Pending mode request on the 3D pause-map controller, if recognized.
    pub fn request(self) -> Option<PauseMapRequest> {
        PauseMapRequest::from_raw(self.pause_mgr().request)
    }

    /// Whether the interactive 3D world map is currently active.
    pub fn is_3d_map_active(self) -> bool {
        self.state() == Some(PauseMapState::Active3DMap)
    }

    /// Whether the unit-data enemy model viewer is currently active.
    pub fn is_unit_data_viewer_active(self) -> bool {
        self.state() == Some(PauseMapState::UnitDataViewer)
    }

    /// Whether the 3D pause map is permitted to open in the current room and scene state.
    #[allow(deprecated)]
    pub fn can_show(self) -> bool {
        let ptr = self.pause_ptr.as_ptr();
        // SAFETY: `CanShowPauseMap` only reads scene flags, room id, and save state.
        unsafe { PauseMapManager_CanShowPauseMap(ptr) }.get()
    }

    /// Whether the 3D map is ready to draw.
    #[allow(deprecated)]
    pub fn is_ready_to_draw(self) -> bool {
        let ptr = self.pause_ptr.as_ptr();
        // SAFETY: `IsReadyToDrawMap` only reads manager and viewer state fields.
        unsafe { PauseMapManager_IsReadyToDrawMap(ptr) }.get()
    }

    /// Whether `category` is currently hidden in the map icon filter.
    #[allow(deprecated)]
    pub fn is_category_hidden(self, category: MapIconCategory) -> bool {
        let ptr = self.pause_ptr.as_ptr();
        // SAFETY: `IsMapIconCategoryHidden` only reads the filter bitmask in save data.
        unsafe { PauseMapManager_IsMapIconCategoryHidden(ptr, category.raw()) }.get()
    }

    /// Whether the specific `entry_id` within `category` is visible in the map icon filter.
    #[allow(deprecated)]
    pub fn is_entry_visible(self, category: MapIconCategory, entry_id: i32) -> bool {
        let ptr = self.pause_ptr.as_ptr();
        // SAFETY: `IsMapIconEntryVisible` only scans the per-category hidden-id list in save data.
        unsafe { PauseMapManager_IsMapIconEntryVisible(ptr, category.raw(), entry_id) }.get()
    }

    /// Entity handle of the player marker mesh on the 3D map, if spawned.
    pub fn player_marker_handle(self) -> Option<EntityHandle> {
        non_zero_handle(self.pause_mgr().player_marker_handle)
    }

    /// Entity handle of the custom waypoint marker mesh on the 3D map, if spawned.
    pub fn waypoint_marker_handle(self) -> Option<EntityHandle> {
        non_zero_handle(self.pause_mgr().waypoint_marker_handle)
    }

    /// Entity handles of the active 3D map terrain meshes.
    pub fn map_mesh_handles(self) -> &'t [EntityHandle] {
        self.pause_mgr().map_mesh_handles.as_slice()
    }

    /// Whether 3D objective effects are currently visible on the pause map.
    pub fn are_3d_objectives_visible(self) -> bool {
        self.pause_mgr().effect_controller.objectives_visible.get()
    }

    /// Current state of the pause-menu map page UI state machine.
    pub fn ui_state(self) -> u32 {
        self.ui_mgr().state
    }

    /// Whether the free-cursor map inspection mode is active.
    pub fn is_free_cursor_active(self) -> bool {
        self.ui_mgr().map_cursor_active.get()
    }

    /// Whether the map cursor is currently snapped onto an icon or waypoint.
    pub fn is_cursor_snapped(self) -> bool {
        self.ui_mgr().cursor_snapped.get()
    }

    /// Whether the map cursor is currently hovering over the custom waypoint.
    pub fn is_cursor_on_waypoint(self) -> bool {
        self.ui_mgr().cursor_on_waypoint.get()
    }

    /// Hovered icon category type when the map cursor is snapped.
    pub fn hovered_icon_type(self) -> Option<i32> {
        let ui = self.ui_mgr();
        ui.cursor_snapped.get().then_some(ui.hovered_icon_type)
    }

    /// World position of the hovered icon when the map cursor is snapped.
    pub fn hovered_world_pos(self) -> Option<cVec3> {
        let ui = self.ui_mgr();
        ui.cursor_snapped.get().then_some(ui.hovered_world_pos)
    }

    /// Currently selected iconlist category on the map page, if any.
    pub fn selected_category(self) -> Option<MapIconCategory> {
        let idx = self.ui_mgr().selected_category_idx;
        if idx < 0 {
            return None;
        }
        MapIconCategory::from_raw((idx + 1) as u32)
    }

    /// Number of projected icons currently collected by the map-page UI.
    pub fn active_ui_icon_count(self) -> usize {
        self.ui_mgr().infos.len()
    }
}

/// Write view of the 3D pause map and map-page UI managers, scoped to the scene thread.
pub struct PauseMapMut<'t> {
    inner: PauseMapRef<'t>,
}

impl<'t> PauseMapMut<'t> {
    /// Borrows the pause-map managers for mutation on the scene thread.
    #[with_unchecked]
    pub fn of(_scene: &'t mut Scene<'_>) -> Self {
        Self {
            // SAFETY: `&mut Scene` or caller guarantees exclusive scene-thread access.
            inner: unsafe { PauseMapRef::of_unchecked() },
        }
    }

    fn pause_mgr_mut(&mut self) -> &mut PauseMapManager {
        // SAFETY: `&mut Scene` guarantees exclusive access to the live pause-map manager for `'t`.
        unsafe { self.inner.pause_ptr.as_mut() }
    }

    /// A read view that cannot outlive this write view.
    pub fn as_ref(&self) -> PauseMapRef<'_> {
        self.inner
    }

    /// Writes a pending mode request to the 3D pause-map controller.
    pub fn set_request(&mut self, request: PauseMapRequest) {
        self.pause_mgr_mut().request = request as i32;
    }

    /// Shows or hides all icons in `category` in the map icon filter.
    #[allow(deprecated)]
    pub fn set_category_hidden(&mut self, category: MapIconCategory, hidden: bool) {
        let mgr = self.pause_mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access to save filter flags and manager state.
        unsafe { PauseMapManager_SetMapIconCategoryHidden(mgr, category.raw(), BOOL::from(hidden)) };
    }

    /// Shows or hides a single `entry_id` within `category` in the map icon filter.
    #[allow(deprecated)]
    pub fn set_entry_hidden(&mut self, category: MapIconCategory, entry_id: i32, hidden: bool) {
        let mgr = self.pause_mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access to save filter arrays.
        unsafe {
            PauseMapManager_SetMapIconEntryHidden(mgr, category.raw(), entry_id, BOOL::from(hidden))
        };
    }

    /// Places the custom map waypoint at `position` and persists it to save data.
    #[allow(deprecated)]
    pub fn set_waypoint(&mut self, mut position: cVec3) {
        // SAFETY: Zeroed `Puid` represents an unsnapped custom world-space waypoint.
        let mut target: Puid = unsafe { zeroed_unchecked() };
        let mgr = self.pause_mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access; `position` and `target` stay valid for the call.
        unsafe { PauseMapManager_SetWaypoint(mgr, &mut position, &mut target) };
    }

    /// Places the custom map waypoint at the current map camera target with ground raycast snap.
    #[allow(deprecated)]
    pub fn set_waypoint_at_camera_target(&mut self) {
        let mgr = self.pause_mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access on the scene thread.
        unsafe { PauseMapManager_SetWaypointAtCameraTarget(mgr) };
    }

    /// Clears the custom map waypoint, persists the clear to save data, and destroys its 3D marker entity.
    #[allow(deprecated)]
    pub fn clear_waypoint(&mut self) {
        let mgr = self.pause_mgr_mut();
        // SAFETY: `&mut Scene` guarantees exclusive access on the scene thread.
        unsafe { PauseMapManager_ClearWaypointAndEntity(mgr) };
    }

    /// Shows or hides 3D objective effects on the pause map.
    #[allow(deprecated)]
    pub fn set_3d_objectives_visible(&mut self, visible: bool) {
        let ctrl = &mut self.pause_mgr_mut().effect_controller;
        // SAFETY: `&mut Scene` guarantees exclusive access to the embedded effect controller.
        unsafe { PauseMapEffectController_SetObjectivesVisible(ctrl, BOOL::from(visible)) };
    }
}

impl cUIMinimapManager {
    /// Sets the active minimap goal identifier.
    #[allow(deprecated)]
    pub fn set_goal(&mut self, goal_id: i32) {
        // SAFETY: `self` is exclusively borrowed.
        unsafe { cUIMinimapManager_SetGoal(self, goal_id) };
    }

    /// Clears the active minimap goal marker and identifier.
    pub fn reset_goal(&mut self) {
        self.goal_active = BOOL::FALSE;
        self.goal_id = 0;
    }
}

impl PauseMapManager {
    /// Toggles radar map visibility bit `bit_idx`.
    #[allow(deprecated)]
    pub fn set_radar_visible(&mut self, bit_idx: u32, enable: bool) {
        // SAFETY: `self` is exclusively borrowed.
        unsafe { visible_radar_map(self, bit_idx, BOOL::from(enable)) };
    }
}
