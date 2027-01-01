use std::ffi::CStr;

use crate::bindings::UI::Layer::cUIRect;
use crate::bindings::UI::MainMenuTabs::UICoreMenuItemLayout;
use crate::bindings::UI::{
    ButtonHelpBar, UIAnimTriggerFlags, UIAppWorkBase, UICoreMenuItemBg, UICoreMenuItemDescription,
    UICoreMenuItemHead, UICoreMenuItemScrollBar, UICoreMenuItemScrollItem,
    UICoreMenuItemScrollMenu, UICoreMenuItemTitle, UIRootElement, VisibilityFlags, cMsgCtrl,
    cUICtrl, cUIParts,
};
use crate::bindings::funcgen::Funcs::{
    ButtonHelpBar_SetHelpId, GetCMsgCtrByIndex, tbwakeup, UICoreMenuItemBg_SetItemTitleByCrc,
    UICoreMenuItemDescription_SetTextByCrc, UICoreMenuItemDescription_SetTextByFormat,
    UICoreMenuItemHead_SetPercentage, UICoreMenuItemHead_SetSelectable,
    UICoreMenuItemLayout_DrawVirtualSelectedAnimation, UICoreMenuItemLayout_GetHeadUnderMouse,
    UICoreMenuItemLayout_IsHeadSelectable, UICoreMenuItemLayout_IsMouseClickOnLayoutElement,
    UICoreMenuItemLayout_ResetHeadsAndShow, UICoreMenuItemLayout_SetItemCount,
    UICoreMenuItemScrollBar_DragThumbBy, UICoreMenuItemScrollBar_IsMouseOverDownButton,
    UICoreMenuItemScrollBar_IsMouseOverThumb, UICoreMenuItemScrollBar_IsMouseOverUpButton,
    UICoreMenuItemScrollBar_SetDownButtonPressed, UICoreMenuItemScrollBar_SetRange,
    UICoreMenuItemScrollBar_SetThumbDragging, UICoreMenuItemScrollBar_SetUpButtonPressed,
    UICoreMenuItemScrollBar_set_scroll_distance, UICoreMenuItemScrollItem_SetBoxSprite,
    UICoreMenuItemScrollItem_SetLabelByCrc, UICoreMenuItemScrollItem_SetNewMark,
    UICoreMenuItemScrollItem_SetNewMarkImmediate, UICoreMenuItemScrollMenu_GetHoveredItemIndex,
    UICoreMenuItemScrollMenu_GetItemHoveredByMouseMove,
    UICoreMenuItemScrollMenu_IsMouseOverAnyItem,
    UICoreMenuItemScrollMenu_PlayScrollAnimFromFraction,
    UICoreMenuItemScrollMenu_PoseScrollAnimAtFraction, UICoreMenuItemScrollMenu_ResetItems,
    UICoreMenuItemScrollMenu_ResetItemsAboveBelow, UICoreMenuItemScrollMenu_SetSelectedItem,
    UICoreMenuItemScrollMenu_SetVisibleItemCount, UICoreMenuItemScrollMenu_StopScrollAnimation,
    UIDrawTextOnButton, UIPauseMenu_ResetItemTitle, UIRenderShopTitelHash,
    cUICtrl_GetLinkedCtrlImpl, cUICtrl_GetPartByIndex, cUIParts_SetMSGTextByCRC,
    cUIRect_IsMouseInside,
};
use crate::bindings::hap::crc;
use crate::bindings::{BOOL, GameGlobals};
use crate::gameext::scenestate::CrcFromText;
use crate::{c_str, game_globals};

const ROW_ANIM_FLAG_MASK: u32 = 0xfff7_ffff;
const ANIM_TOP_LEVEL_ROW: i32 = 0xb;
const ANIM_CHILD_ROW: i32 = 0xd;
const ANIM_NOT_NEW: i32 = 0xf;
const ANIM_NEW: i32 = 0x10;
const ANIM_ENABLED: i32 = 0x12;
const ANIM_DISABLED: i32 = 0x13;

impl UICoreMenuItemScrollItem {
    fn play_if_ready(&mut self, anim_index: i32, flags: UIAnimTriggerFlags) {
        let controller = &mut self.controller;
        if !controller.is_not_ready() && controller.has_animation(anim_index) {
            controller.play_animation(anim_index, flags, *game_globals().g_flConstNegOne);
        }
    }

    /// Gives the row the pose of a top-level list row, the one category headers and unnested entries use; the animation is skipped while the row is not loaded.
    pub fn play_top_level_row_anim(&mut self) {
        self.play_if_ready(ANIM_TOP_LEVEL_ROW, UIAnimTriggerFlags::NONE);
        self.flag_visibilty_related_0x58 = self.flag_visibilty_related_0x58 & ROW_ANIM_FLAG_MASK;
    }

    /// Gives the row the pose of an entry listed under an open category; the animation is skipped while the row is not loaded.
    pub fn play_child_row_anim(&mut self) {
        self.play_if_ready(ANIM_CHILD_ROW, UIAnimTriggerFlags::NONE);
        self.flag_visibilty_related_0x58 = self.flag_visibilty_related_0x58 & ROW_ANIM_FLAG_MASK;
    }

    /// Shows the row's NEW mark when `is_new`, else hides it, at once without animating, the same as [`Self::set_new_mark_immediate`]; does nothing while the row is not loaded.
    pub fn play_new_anim(&mut self, is_new: bool) {
        let anim_index = if is_new { ANIM_NEW } else { ANIM_NOT_NEW };
        self.play_if_ready(anim_index, UIAnimTriggerFlags::START_FROM_END);
    }

    /// Plays the row's enabled look, or its disabled look when `enabled` is false; does nothing while the row is not loaded.
    pub fn set_enabled(&mut self, enabled: bool) {
        let anim_index = if enabled { ANIM_ENABLED } else { ANIM_DISABLED };
        self.play_if_ready(anim_index, UIAnimTriggerFlags::NONE);
    }

    /// Shows text `label` of message table `msg_bank` as the row's label; the text stays as it was while the row or that table is not loaded.
    pub fn set_label(&mut self, label: crc, msg_bank: i32) {
        unsafe { UICoreMenuItemScrollItem_SetLabelByCrc(self, label, msg_bank) }
    }

    /// Sets the row's box icon to sprite `sprite` of the `core_main` atlas, such as `core_box_plus`, `core_box_minus` or a weapon category icon; does nothing while the row is not loaded.
    pub fn set_box_sprite(&mut self, sprite: crc) {
        unsafe { UICoreMenuItemScrollItem_SetBoxSprite(self, sprite) }
    }

    /// Animates the row's NEW mark in when `is_new`, else out; does nothing while the row is not loaded.
    pub fn set_new_mark(&mut self, is_new: bool) {
        unsafe { UICoreMenuItemScrollItem_SetNewMark(self, u32::from(is_new)) }
    }

    /// Shows the row's NEW mark when `is_new`, else hides it, at once by jumping to the end of its animation; does nothing while the row is not loaded.
    pub fn set_new_mark_immediate(&mut self, is_new: bool) {
        unsafe { UICoreMenuItemScrollItem_SetNewMarkImmediate(self, u32::from(is_new)) }
    }
}

impl UICoreMenuItemScrollMenu {
    /// Puts all nine row widgets back to their default look: top-level pose, NEW mark hidden at once, enabled.
    pub fn reset_items(&mut self) {
        unsafe { UICoreMenuItemScrollMenu_ResetItems(self) }
    }

    /// Puts the two extra rows that scroll in above and below the list back to their default look: top-level pose, NEW mark hidden at once, enabled.
    pub fn reset_items_above_below(&mut self) {
        unsafe { UICoreMenuItemScrollMenu_ResetItemsAboveBelow(self) }
    }

    /// Moves the highlight to visible row `visible_index`, playing its highlight animations, and plays the unhighlight on every other visible row.
    pub fn set_selected_item(&mut self, visible_index: i32) {
        unsafe { UICoreMenuItemScrollMenu_SetSelectedItem(self, visible_index) }
    }

    /// Sets how many of the nine row widgets the list uses and hides the ones from `count` on, clearing their selection; the rows before `count` are left as they are.
    pub fn set_visible_item_count(&mut self, count: i32) {
        unsafe { UICoreMenuItemScrollMenu_SetVisibleItemCount(self, count) }
    }

    /// Stops the list's scroll animation, resets its scroll pose and unselects the two extra rows above and below it.
    pub fn stop_scroll_animation(&mut self) {
        unsafe { UICoreMenuItemScrollMenu_StopScrollAnimation(self) }
    }

    /// Plays the list's scroll animation for the sign of the scrollbar's drag fraction, starting at the point that fraction gives.
    pub fn play_scroll_anim_from_fraction(&mut self) {
        unsafe { UICoreMenuItemScrollMenu_PlayScrollAnimFromFraction(self) }
    }

    /// Holds the list's scroll animation for the sign of the scrollbar's drag fraction paused at the point that fraction gives.
    pub fn pose_scroll_anim_at_fraction(&mut self) {
        unsafe { UICoreMenuItemScrollMenu_PoseScrollAnimAtFraction(self) }
    }

    /// The visible row the cursor is over when the mouse moved this frame without the left button going down; `None` otherwise.
    pub fn item_hovered_by_mouse_move(&mut self) -> Option<i32> {
        let mut index = -1;
        unsafe { UICoreMenuItemScrollMenu_GetItemHoveredByMouseMove(self, &mut index).get() }
            .then_some(index)
    }

    /// Whether the cursor is over any visible row; false while the mouse is not pointing.
    pub fn is_mouse_over_any_item(&mut self) -> bool {
        unsafe { UICoreMenuItemScrollMenu_IsMouseOverAnyItem(self).get() }
    }

    /// The index among the visible rows of the row under the cursor, -1 when there is none.
    pub fn hovered_item_index(&mut self) -> i32 {
        unsafe { UICoreMenuItemScrollMenu_GetHoveredItemIndex(self) }
    }

    /// Sets the selection flag of visible row `slot` and clears it on the other visible rows, without playing any animation.
    pub fn set_highlighted_slot(&mut self, slot: i32) {
        let visible = self.visible_item_count.max(0) as usize;
        for (index, item) in (0..).zip(self.scroll_items.iter_mut().take(visible)) {
            item.is_selected = u32::from(index == slot);
        }
    }
}

impl UICoreMenuItemScrollBar {
    /// Sizes the thumb to `visible_count` of `total_count` rows, at least 20 units long, and sets `total_count - visible_count + 1` scroll positions; does nothing when `total_count` is below 1.
    pub fn set_range(&mut self, visible_count: i32, total_count: i32) {
        unsafe { UICoreMenuItemScrollBar_SetRange(self, visible_count, total_count) }
    }

    /// Moves the thumb to scroll position `distance`, 0 at the top, and turns the up arrow off at the top and the down arrow off at the last position, on elsewhere; `distance` is not clamped.
    pub fn set_scroll_distance(&mut self, distance: i32) {
        unsafe { UICoreMenuItemScrollBar_set_scroll_distance(self, distance) }
    }

    /// Drags the thumb by `delta` along the track, in the units of the track's length: whole steps move the scroll position, clamped to the ends, and the rest carries over to the next drag.
    pub fn drag_thumb_by(&mut self, delta: f32) {
        unsafe { UICoreMenuItemScrollBar_DragThumbBy(self, delta) }
    }

    /// Plays the thumb's grabbed or released look; does nothing when it is in that state already.
    pub fn set_thumb_dragging(&mut self, dragging: bool) {
        unsafe { UICoreMenuItemScrollBar_SetThumbDragging(self, u32::from(dragging)) }
    }

    /// Whether the cursor is over the up arrow; false at the top position or while the mouse is not pointing.
    pub fn is_mouse_over_up_button(&mut self) -> bool {
        unsafe { UICoreMenuItemScrollBar_IsMouseOverUpButton(self).get() }
    }

    /// Whether the cursor is over the down arrow; false at the last position or while the mouse is not pointing.
    pub fn is_mouse_over_down_button(&mut self) -> bool {
        unsafe { UICoreMenuItemScrollBar_IsMouseOverDownButton(self).get() }
    }

    /// Whether the cursor is over the thumb; false when there are fewer than two scroll positions or while the mouse is not pointing.
    pub fn is_mouse_over_thumb(&mut self) -> bool {
        unsafe { UICoreMenuItemScrollBar_IsMouseOverThumb(self).get() }
    }

    /// Plays the up arrow's pressed or released look; does nothing when it is in that state already.
    pub fn set_up_button_pressed(&mut self, pressed: bool) {
        unsafe { UICoreMenuItemScrollBar_SetUpButtonPressed(self, u32::from(pressed)) }
    }

    /// Plays the down arrow's pressed or released look; does nothing when it is in that state already.
    pub fn set_down_button_pressed(&mut self, pressed: bool) {
        unsafe { UICoreMenuItemScrollBar_SetDownButtonPressed(self, u32::from(pressed)) }
    }
}

impl UICoreMenuItemHead {
    /// Marks the head selectable or not and plays the matching look.
    pub fn set_selectable(&mut self, selectable: bool) {
        unsafe { UICoreMenuItemHead_SetSelectable(self, u32::from(selectable)) }
    }

    /// Shows `rate`, 0 to 1, on the head as a whole percentage rounded to the nearest, followed by the percent symbol; outside Japanese the head's label is squeezed to fit beside it.
    pub fn set_percentage(&mut self, rate: f32) {
        unsafe { UICoreMenuItemHead_SetPercentage(self, rate) }
    }
}

impl UICoreMenuItemLayout {
    /// The head layout of the open pause menu tab, the column of up to eight menu heads; `None` when there is none.
    pub fn current() -> Option<&'static mut Self> {
        unsafe { game_globals().g_pCurrentUILayout.as_mut() }
    }

    /// Sets head `index` of the current layout to text `label` of message table `msg_bank` and icon `sprite` of the `core_main` atlas drawn at `scale`; does nothing without a current layout, and an `index` of 8 or more reaches past the eight heads.
    pub fn draw_text_on_button(index: u32, label: crc, msg_bank: i32, sprite: u32, scale: f32) {
        unsafe { UIDrawTextOnButton(index, label, msg_bank, sprite, scale) }
    }

    /// Shows the first `count` of the eight heads, hides the rest and resizes the layout's frame to fit them.
    pub fn set_item_count(&mut self, count: i32) {
        unsafe { UICoreMenuItemLayout_SetItemCount(self, count) }
    }

    /// The index, 0 to 7, of the head under the cursor; `None` when the cursor is over none or the mouse is not pointing.
    pub fn head_under_mouse(&mut self) -> Option<i32> {
        let index = unsafe { UICoreMenuItemLayout_GetHeadUnderMouse(self) };
        (index >= 0).then_some(index)
    }

    /// Whether the cursor is over any of the eight heads; no mouse button is checked.
    pub fn is_mouse_over_any_head(&mut self) -> bool {
        unsafe { UICoreMenuItemLayout_IsMouseClickOnLayoutElement(self).get() }
    }

    /// Whether the cursor is over any of the eight heads; no mouse button is checked, so this is a hover test, not a click test.
    #[deprecated(note = "no click is tested: use is_mouse_over_any_head()")]
    pub fn is_mouse_click_on_layout_element(&mut self) -> bool {
        self.is_mouse_over_any_head()
    }

    /// Whether head `head_index` of the current layout is marked selectable; false without a current layout or for an index outside 0 to 7.
    pub fn is_head_selectable(head_index: i32) -> bool {
        unsafe { UICoreMenuItemLayout_IsHeadSelectable(head_index as u32) != 0 }
    }

    /// Marks the first seven heads of the current layout selectable, sets them up for the open tab and shows the layout, and the description bar too when `show_description`, though only when the layout was hidden; does nothing without a current layout.
    pub fn reset_heads_and_show(show_description: bool) {
        unsafe { UICoreMenuItemLayout_ResetHeadsAndShow(u32::from(show_description)) }
    }

    /// Animates the head layout in when `shown`, else out; does nothing while the layout is not loaded.
    pub fn set_frame_shown(&mut self, shown: bool) {
        self.controller.play_animation_if_ready(frame_anim(shown));
    }

    pub fn draw_virtual_selected_animation(&mut self, index: i32) {
        unsafe { UICoreMenuItemLayout_DrawVirtualSelectedAnimation(self, index) }
    }
}

const ANIM_FRAME_HIDDEN: i32 = 4;
const ANIM_FRAME_SHOWN: i32 = 5;
const BG_CHILD_TITLE: u32 = 0x16;
const TITLE_TEXT_PART: u32 = 1;
const TAB_COUNT: u32 = 7;
const TAB_TITLE_SPAN: u32 = 9;

fn frame_anim(shown: bool) -> i32 {
    if shown {
        ANIM_FRAME_SHOWN
    } else {
        ANIM_FRAME_HIDDEN
    }
}

impl cUIParts {
    /// On a MSG part, switches its message file to `msg_ctrl`, loads the message of event `text` into slot `slot` and lays the text out again; does nothing on other parts.
    pub fn set_msg_text_by_crc(&mut self, msg_ctrl: &mut cMsgCtrl, text: crc, slot: u32) {
        unsafe { cUIParts_SetMSGTextByCRC(self, msg_ctrl, u32::from(text), slot) }
    }
}

/// The loaded message file of UI archive `index`; `None` while that archive is not loaded.
#[allow(deprecated)]
pub fn message_table(index: i32) -> Option<&'static mut cMsgCtrl> {
    unsafe { GetCMsgCtrByIndex(index).as_mut() }
}

impl UICoreMenuItemTitle {
    /// Shows text `text` of message table `msg_index` in the title; does nothing while the title or that table is not loaded.
    pub fn set_text_by_crc(&mut self, text: crc, msg_index: i32) {
        if self.controller.is_not_ready() {
            return;
        }
        let Some(msg_ctrl) = message_table(msg_index) else {
            return;
        };
        if let Some(part) = self.controller.part_by_index(TITLE_TEXT_PART) {
            part.set_msg_text_by_crc(msg_ctrl, text, 0);
        }
    }
}

impl UICoreMenuItemBg {
    /// Animates the pause menu background in when `shown`, else out, and records which; the animation is skipped while the background is not loaded.
    pub fn set_frame_shown(&mut self, shown: bool) {
        self.controller.play_animation_if_ready(frame_anim(shown));
        self.play_dim_anim_on_load = BOOL::from(shown);
    }

    /// For `tab` 1 to 9, switches the background's title part on and shows text `CORE_PM_MENU_<tab + 1>` (two digits) of message table 0 as the item title; does nothing for other values.
    pub fn show_tab_title(&mut self, tab: u32) {
        if tab.wrapping_sub(1) >= TAB_TITLE_SPAN {
            return;
        }
        if !self.controller.is_not_ready() {
            self.controller.set_child_enabled(BG_CHILD_TITLE, true);
        }
        let title = crc::from_numbered("CORE_PM_MENU_", tab + 1, 2);
        self.item_title.set_text_by_crc(title, 0);
    }

    /// Shows text `text` of message table `msg_bank` as the item title, revealed letter by letter; `enable_children` also switches on the parts of that title text, and the text stays as it was while the title or that table is not loaded.
    pub fn set_item_title(&mut self, text: crc, msg_bank: i32, enable_children: bool) {
        unsafe {
            UICoreMenuItemBg_SetItemTitleByCrc(self, text, msg_bank, u32::from(enable_children))
        }
    }

    /// Shows text `text` of message table `msg_bank` in the item title's other text slot, the one [`Self::set_item_title`] does not use, revealed letter by letter; `enable_children` also switches on the parts of that slot.
    pub fn render_shop_title(&mut self, text: crc, msg_bank: i32, enable_children: bool) {
        let root = self as *mut UICoreMenuItemBg as *mut UIRootElement;
        unsafe { UIRenderShopTitelHash(root, text, msg_bank, u32::from(enable_children)) }
    }
}

impl UICoreMenuItemDescription {
    /// Shows text `text` of message table `msg_bank` in the description bar, `use_part_0x19` choosing which of its two text parts holds it and `hide_child_0x10` hiding one more of its parts; the text stays as it was while the bar or that table is not loaded.
    pub fn set_text_by_crc(
        &mut self,
        text: crc,
        msg_bank: i32,
        hide_child_0x10: bool,
        use_part_0x19: bool,
        part_0x18_offset_x: f32,
    ) {
        unsafe {
            UICoreMenuItemDescription_SetTextByCrc(
                self,
                text,
                msg_bank,
                u32::from(hide_child_0x10),
                u32::from(use_part_0x19),
                part_0x18_offset_x,
            )
        }
    }

    /// Formats `value` into the printf pattern `format`, at most 31 characters, and shows the text whose key that result names, from message table `msg_bank`, in the pause menu's description bar as [`Self::set_text_by_crc`] does; does nothing without the bar.
    ///
    /// # Safety
    /// `format` must be a valid C `printf` format string matching at most one `u32` specifier
    /// (or no format specifiers at all); extra or mismatched specifiers are undefined behavior.
    pub unsafe fn set_text_by_format(
        format: &CStr,
        value: u32,
        msg_bank: i32,
        hide_child_0x10: bool,
        use_part_0x19: bool,
        part_0x18_offset_x: f32,
    ) {
        // SAFETY: caller guarantees `format` matches at most one `u32` printf specifier.
        unsafe {
            UICoreMenuItemDescription_SetTextByFormat(
                format.as_ptr().cast::<c_str>().cast_mut(),
                value,
                msg_bank,
                u32::from(hide_child_0x10),
                u32::from(use_part_0x19),
                part_0x18_offset_x,
            )
        }
    }
}

impl ButtonHelpBar {
    /// Switches the bar to the buttons of `help_id`: rebuilt and shown at once when `rebuild_now`, otherwise the current buttons hide and the new ones are created hidden; does nothing when the bar already has `help_id`.
    pub fn set_help_id(&mut self, help_id: i32, rebuild_now: bool) {
        unsafe { ButtonHelpBar_SetHelpId(self, help_id, u32::from(rebuild_now)) }
    }

    /// Shows or hides every button the bar holds.
    pub fn set_entries_visible(&mut self, visible: bool) {
        let count = self.entry_count.max(0) as usize;
        for entry in self.entries.iter_mut().take(count) {
            let Some(widget) = (unsafe { entry.widget.as_mut() }) else {
                continue;
            };
            if visible {
                widget.flag_visibilty_related_0x58 |= VisibilityFlags::VISIBLE;
            } else {
                widget.flag_visibilty_related_0x58 &= !VisibilityFlags::VISIBLE;
            }
        }
    }
}

impl cUICtrl {
    /// The part numbered `index`, 1 to 99, in the controller's layout; `None` while the controller is not loaded or when no part has that number.
    pub fn part_by_index(&mut self, index: u32) -> Option<&mut cUIParts> {
        unsafe { cUICtrl_GetPartByIndex(self, index as i32).as_mut() }
    }

    /// Links the controller of the container part at `layer_id` into `child`.
    #[allow(deprecated)]
    pub fn link_embedded_ctrl(&mut self, layer_id: u32, child: &mut cUICtrl) {
        unsafe {
            cUICtrl_GetLinkedCtrlImpl(self, layer_id as i32, child);
        }
    }

    /// Moves part `layer_id` right behind its sibling `after`, the order a stacking parent uses.
    pub fn move_part_after(&mut self, layer_id: u32, after: u32) -> bool {
        if self.is_not_ready() {
            return false;
        }
        let Some(ctrl_impl) = self.get_impl_mut() else {
            return false;
        };
        let parts = ctrl_impl.parts_mut();
        let count = parts.len();
        let base = parts.as_mut_ptr();
        let find = |id: u32| {
            (0..count)
                .map(|index| unsafe { base.add(index) })
                .find(|part| unsafe { (**part).layerId } == id)
        };
        let (Some(moved), Some(anchor)) = (find(layer_id), find(after)) else {
            return false;
        };
        if moved == anchor {
            return false;
        }
        unsafe {
            if (*anchor).nextSibling == moved {
                return true;
            }
            let siblings = |parent: *mut cUIParts| {
                let mut child = (*parent).firstChild;
                let (mut has_moved, mut has_anchor) = (false, false);
                for _ in 0..count {
                    if child.is_null() {
                        break;
                    }
                    has_moved |= child == moved;
                    has_anchor |= child == anchor;
                    child = (*child).nextSibling;
                }
                has_moved && has_anchor
            };
            let Some(parent) = (0..count)
                .map(|index| base.add(index))
                .find(|parent| siblings(*parent))
            else {
                return false;
            };
            let mut link = &raw mut (*parent).firstChild;
            for _ in 0..count {
                if (*link).is_null() || *link == moved {
                    break;
                }
                link = &raw mut (**link).nextSibling;
            }
            if *link != moved {
                return false;
            }
            *link = (*moved).nextSibling;
            (*moved).nextSibling = (*anchor).nextSibling;
            (*anchor).nextSibling = moved;
        }
        true
    }

    /// Whether the cursor lies on the bounds of part number `index`; false while the controller is not loaded, the part does not exist or the mouse is not pointing.
    pub fn is_mouse_over_part(&mut self, index: u32) -> bool {
        if self.is_not_ready() {
            return false;
        }
        self.part_by_index(index)
            .is_some_and(|part| part.get_bounding_rect_raw().is_mouse_inside())
    }
}

impl cUIRect {
    /// Whether the cursor lies inside the rect, given in screen pixels; false while the mouse is not pointing or scripted menu input replaces the devices.
    pub fn is_mouse_inside(&mut self) -> bool {
        unsafe { cUIRect_IsMouseInside(self).get() }
    }
}

impl GameGlobals {
    /// Hides every text of the pause menu's item title; does nothing without the pause menu background.
    pub fn reset_pause_item_title(&mut self) {
        unsafe { UIPauseMenu_ResetItemTitle() }
    }

    pub fn pause_item_status_mut(&mut self) -> Option<&mut UIAppWorkBase> {
        unsafe { self.g_UIPauseMenuItemStatus.as_mut() }
    }

    pub fn some_ui_mut(&mut self) -> Option<&mut UIAppWorkBase> {
        unsafe { self.some_ui_ptr.as_mut() }
    }

    /// The pause menu background, which holds the item title and the seven tab titles; `None` when there is none.
    pub fn core_menu_bg_mut(&mut self) -> Option<&mut UICoreMenuItemBg> {
        unsafe { self.g_UICoreMenuItemBg.as_mut() }
    }

    /// The pause menu's description bar; `None` when there is none.
    pub fn core_menu_description_mut(&mut self) -> Option<&mut UICoreMenuItemDescription> {
        unsafe { self.g_UICoreMenuItemDescription.as_mut() }
    }

    /// Animates the pause menu background and the current head layout in when `shown`, else out, and when showing with tab 1 to 6 open also puts that tab's title text in the item title; does nothing without the background.
    pub fn show_core_menu_frame(&mut self, shown: bool) {
        let Some(bg) = (unsafe { self.g_UICoreMenuItemBg.as_mut() }) else {
            return;
        };
        bg.set_frame_shown(shown);
        if let Some(layout) = UICoreMenuItemLayout::current() {
            layout.set_frame_shown(shown);
        }
        let current = u32::from(*self.curMainMenuTab);
        if current >= TAB_COUNT || !shown {
            return;
        }
        for tab in 0..TAB_COUNT {
            let Some(title) = bg.tabs.get_mut(tab as usize) else {
                continue;
            };
            if tab == current {
                title.is_selected = BOOL::TRUE;
                bg.show_tab_title(tab);
            } else {
                title.is_selected = BOOL::FALSE;
                if !title.is_enabled.get() {
                    title.is_enabled = BOOL::TRUE;
                }
            }
        }
    }
}

/// Opens the terminal wakeup menu for `mode`.
#[allow(deprecated)]
pub fn open_tb_wakeup(mode: i32) {
    // SAFETY: forwards the requested wakeup mode index.
    unsafe { tbwakeup(mode) };
}
