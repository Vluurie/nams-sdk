//! A room's look on its way back to a `.gad` file.
//!
//! The GAD manager reads a room's looks from its `.gad` files and keeps the one in force, together
//! with the fog and grading textures the look names from the room's texture bank. The look the
//! player sees right now can be written back out in the same shape, which is how the graphic adjust
//! editor saves a look next to a `[[graphic_adjust]]` area.

use std::ptr::null_mut;
use std::slice::from_raw_parts;

use crate::VTClass;
use crate::bindings::Hw::Graphics::cTexture;
use crate::bindings::Hw::Texture::{
    FilterWork, FilterWorkEntry, WTBLinkedList, cDofWork, cDofWorkEntry, cLightDataMinimum,
    cShadowParam, cShadowParamEntry,
};
use crate::bindings::Hw::{FILTER_MODE, GadManager};
#[allow(deprecated)]
use crate::bindings::funcgen::Funcs::{Event_GetFilterMode, Hw_cTextureResource_GetTextureByKey};
use crate::bindings::Math::cVec4;
use crate::game_globals;
use crate::gameext::binary_xml::{BinaryXml, XmlNode};
use crate::gameext::light_manager::get_current_light_data;
use crate::gameext::scenestate::crc32_ci;

/// The bank key of the core bank: the active room while a script sets the look.
const CORE_BANK: i32 = -1;

impl WTBLinkedList {
    /// The GAD texture `<prefix>_r<room>_<id>` from the bank of `room`, then from any other
    /// loaded room's bank.
    pub fn room_texture(&mut self, prefix: &str, room: u32, id: u32) -> Option<&'static mut cTexture> {
        let mut banks = Vec::new();
        let mut current = self.head;
        while current != self.tail {
            let Some(entry) = (unsafe { current.as_mut() }) else {
                break;
            };
            current = entry.next;
            banks.push(entry);
        }
        banks.sort_by_key(|bank| bank.key != room as i32);
        for bank in banks {
            let name = format!("{prefix}_r{:03x}_{id:02x}", bank.key);
            let texture = unsafe {
                Hw_cTextureResource_GetTextureByKey(&mut bank.resource, crc32_ci(&name)).as_mut()
            };
            if texture.is_some() {
                return texture;
            }
        }
        None
    }

    /// The GAD texture `<prefix>_Core_<id>` from the core bank, which the looks a script sets
    /// read from.
    pub fn core_texture(&mut self, prefix: &str, id: u32) -> Option<&'static mut cTexture> {
        let key = crc32_ci(&format!("{prefix}_Core_{id:02x}"));
        let mut current = self.head;
        while current != self.tail {
            let Some(entry) = (unsafe { current.as_mut() }) else {
                break;
            };
            current = entry.next;
            if entry.key != CORE_BANK {
                continue;
            }
            let texture =
                unsafe { Hw_cTextureResource_GetTextureByKey(&mut entry.resource, key).as_mut() };
            if texture.is_some() {
                return texture;
            }
        }
        None
    }

    /// Whether one of the loaded banks still hands out `texture`. Compares addresses only, so a
    /// texture that was freed together with its bank can be checked.
    pub fn holds(&self, texture: *const cTexture) -> bool {
        if texture.is_null() {
            return false;
        }
        let mut current = self.head;
        while current != self.tail {
            let Some(bank) = (unsafe { current.as_ref() }) else {
                break;
            };
            current = bank.next;
            let Some(resource) = (unsafe { bank.resource.as_ref() }) else {
                continue;
            };
            if resource.m_pEntries.is_null() {
                continue;
            }
            let entries =
                unsafe { from_raw_parts(resource.m_pEntries, resource.m_nEntries as usize) };
            for entry in entries {
                let Some(lookup) = (unsafe { entry.m_pLookupEntry.as_ref() }) else {
                    continue;
                };
                let head = if lookup.m_pDefaultListHead.is_null() {
                    lookup.m_pFlaggedListHead
                } else {
                    lookup.m_pDefaultListHead
                };
                if unsafe { head.as_ref() }.is_some_and(|r| r.m_pTexture.cast_const() == texture) {
                    return true;
                }
            }
        }
        false
    }
}

impl GadManager {
    #[allow(deprecated)]
    pub fn filter_mode() -> FILTER_MODE {
        unsafe { Event_GetFilterMode() }
    }

    pub fn core_light_data(&self) -> &cLightDataMinimum {
        let mut current = self.lightDataMinimum_LL.head;
        while current != self.lightDataMinimum_LL.tail {
            let Some(entry) = (unsafe { current.as_ref() }) else {
                break;
            };
            if entry.data.gadFileIndex == -1 && entry.data.filterNo == 0 {
                return &entry.data;
            }
            current = entry.next;
        }
        &self.lightDataCore
    }

    /// Active color correction mode index.
    pub fn color_correction_mode(&self) -> i32 {
        self.colorCorrectionMode
    }

    /// Active color correction mode index.
    #[deprecated(note = "use color_correction_mode")]
    pub fn unknown_0x44(&self) -> i32 {
        self.colorCorrectionMode
    }

    pub fn find_filter_work(&mut self, filter_no: i32) -> Option<&'static mut FilterWork> {
        let mut current = unsafe { self.filterWork_LL.head.as_mut() };
        while let Some(entry) = current {
            if entry.data.filterNo == filter_no {
                return Some(unsafe { &mut (*(entry as *mut FilterWorkEntry)).data });
            }
            current = unsafe { entry.next.as_mut() };
        }
        None
    }

    pub fn find_shadow_param(&mut self, filter_no: i32) -> Option<&'static mut cShadowParam> {
        let mut current = unsafe { self.shadowParam_LL.head.as_mut() };
        while let Some(entry) = current {
            if entry.data.filterNo == filter_no {
                return Some(unsafe { &mut (*(entry as *mut cShadowParamEntry)).data });
            }
            current = unsafe { entry.next.as_mut() };
        }
        None
    }

    pub fn filter_work_ids(&mut self) -> Vec<i32> {
        let mut ids = Vec::new();
        let mut current = unsafe { self.filterWork_LL.head.as_mut() };
        while let Some(entry) = current {
            ids.push(entry.data.filterNo);
            current = unsafe { entry.next.as_mut() };
        }
        ids
    }

    pub fn find_dof_work(&mut self, filter_no: i32) -> Option<&'static mut cDofWork> {
        let mut current = unsafe { self.dofWork_LL.head.as_mut() };
        while let Some(entry) = current {
            if entry.data.filterNo == filter_no {
                return Some(unsafe { &mut (*(entry as *mut cDofWorkEntry)).data });
            }
            current = unsafe { entry.next.as_mut() };
        }
        None
    }

    /// Stores a copy of `work` in the DoF entry list the way `GadManager::ReadFile` stores a
    /// file's `DOF` section: takes the first free entry, gives it the `cDofWork` vtable and
    /// links it in front of the list's tail. `false` when no entry is free.
    pub fn add_dof_work(&mut self, work: &cDofWork) -> bool {
        let list = &mut self.dofWork_LL;
        let entry_ptr = list.freeHead;
        if entry_ptr == list.sentinel {
            return false;
        }
        unsafe {
            let entry = &mut *entry_ptr;
            let prev = entry.prev;
            let next = entry.next;
            if let Some(prev) = prev.as_mut() {
                prev.next = next;
            }
            if let Some(next) = next.as_mut() {
                next.prev = prev;
            }
            list.freeHead = next;
            list.activeCount = list.activeCount.wrapping_add(1);

            entry.data.base.vt = cDofWork::vtable_address() as *mut _;
            entry.data.gadFileIndex = work.gadFileIndex;
            entry.data.filterNo = work.filterNo;
            entry.data.m_FrontNearZ = work.m_FrontNearZ;
            entry.data.m_FrontFarZ = work.m_FrontFarZ;
            entry.data.m_BackNearZ = work.m_BackNearZ;
            entry.data.m_BackFarZ = work.m_BackFarZ;
            entry.data.m_StartFrame = work.m_StartFrame;
            entry.data.m_EndFrame = work.m_EndFrame;
            entry.data.m_BokeStrength = work.m_BokeStrength;
            entry.data.m_AlphaStrength = work.m_AlphaStrength;

            let tail = list.tail;
            let before_tail = if tail.is_null() { null_mut() } else { (*tail).prev };
            entry.prev = before_tail;
            entry.next = tail;
            if let Some(before_tail) = before_tail.as_mut() {
                before_tail.next = entry_ptr;
            }
            if let Some(tail) = tail.as_mut() {
                tail.prev = entry_ptr;
            }
            if list.head == list.tail {
                list.head = entry_ptr;
            }
        }
        true
    }
}

pub fn current_filter_work() -> &'static mut FilterWork {
    let no = game_globals().g_GAD_MANAGER.currentFilterNo;
    if let Some(work) = game_globals().g_GAD_MANAGER.find_filter_work(no) {
        return work;
    }
    &mut game_globals().g_FilterGlobalWork.m_WorkManager.renderOutput
}

pub fn current_shadow_param() -> &'static mut cShadowParam {
    let no = game_globals().g_GAD_MANAGER.currentFilterNo;
    if let Some(param) = game_globals().g_GAD_MANAGER.find_shadow_param(no) {
        return param;
    }
    &mut game_globals().C_SHADOW_PARAM.current
}

pub fn current_dof_work() -> &'static mut cDofWork {
    let no = game_globals().g_GAD_MANAGER.currentFilterNo;
    if let Some(work) = game_globals().g_GAD_MANAGER.find_dof_work(no) {
        return work;
    }
    &mut game_globals().g_DofManager.current
}

fn format_vec4(v: &cVec4) -> String {
    format!("{} {} {} {}", v.x, v.y, v.z, v.w)
}

fn format_flag_values(arr: &[u32; 4]) -> String {
    arr.iter()
        .map(|x| format!("\t\t\t<value>{}</value>", x))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_pnt_values(arr: &[u8; 16]) -> String {
    arr.iter()
        .map(|x| format!("\t\t\t<value>{}</value>", x))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_arr4_values(arr: &[f32; 4]) -> String {
    arr.iter()
        .map(|x| format!("\t\t\t\t<value>{}</value>", x))
        .collect::<Vec<_>>()
        .join("\n")
}

fn format_arr3_values(arr: &[f32; 3]) -> String {
    arr.iter()
        .map(|x| format!("\t\t\t\t<value>{}</value>", x))
        .collect::<Vec<_>>()
        .join("\n")
}

impl FilterWork {
    pub fn filter_xml(&self) -> String {
        format!(
            r#"		<Filter>
			<flag>
{}
			</flag>
			<pointNum>{}</pointNum>
			<pnt>
{}
			</pnt>
			<saido>{}</saido>
			<color>{}</color>
			<bgColor>{}</bgColor>
			<glareColor>{}</glareColor>
			<addColor>{}</addColor>
			<hdr_range>{}</hdr_range>
			<kido_base>{}</kido_base>
			<kido_range>{}</kido_range>
			<kido_min>{}</kido_min>
			<kido_max>{}</kido_max>
			<saido_range>{}</saido_range>
			<kido_spd>{}</kido_spd>
			<glareRange>{}</glareRange>
			<glareRangeAlphaMul>{}</glareRangeAlphaMul>
		</Filter>"#,
            format_flag_values(&self.flags),
            self.pointnum,
            format_pnt_values(&self.pnt),
            format_vec4(&self.saido),
            format_vec4(&self.color),
            format_vec4(&self.bgColor),
            format_vec4(&self.glareColor),
            format_vec4(&self.addColor),
            self.hdr_range,
            self.kido_base,
            self.kido_range,
            self.kido_min,
            self.kido_max,
            self.saido_range,
            self.kido_spd,
            self.workData.glareRange,
            self.workData.glareRangeAlphaMul,
        )
    }

    pub fn fog_xml(&self) -> String {
        let mut fog_entries = String::new();
        for fog in self.fogParams.iter() {
            fog_entries.push_str(&format!(
                r#"			<FogParam>
				<color>{}</color>
				<fogNear>{}</fogNear>
				<fogFar>{}</fogFar>
				<scrColor>{}</scrColor>
				<flag>{}</flag>
			</FogParam>
"#,
                format_vec4(&fog.color),
                fog.fogNear,
                fog.fogFar,
                format_vec4(&fog.scrColor),
                fog.flag,
            ));
        }

        format!("\t\t<Fog>\n{}\t\t</Fog>", fog_entries)
    }
}

impl cShadowParam {
    pub fn to_xml(&self) -> String {
        format!(
            r#"		<Shadow>
			<prop name="m_shadowCamOffset">{}</prop>
			<prop name="m_splitPoint">
{}
			</prop>
			<prop name="m_marginOffset">
{}
			</prop>
			<prop name="m_bokeStrength">
{}
			</prop>
			<prop name="m_nkiShadowBase">{}</prop>
		</Shadow>"#,
            self.m_shadowCamOffset,
            format_arr4_values(&self.m_splitPoint),
            format_arr4_values(&self.m_marginOffset),
            format_arr4_values(&self.m_bokeStrength),
            self.m_nkiShadowBase,
        )
    }
}

impl cDofWork {
    pub fn read_from_xml(&mut self, xml: &BinaryXml<'_>, node: XmlNode) {
        fn read_f32_array<const N: usize>(xml: &BinaryXml<'_>, prop: XmlNode, dst: &mut [f32; N]) {
            let count = xml.child_count(prop);
            if count < 2 {
                dst[0] = xml.value_f32(prop);
            } else {
                for (idx, slot) in dst.iter_mut().enumerate().take(count as usize) {
                    *slot = xml.value_f32(xml.child(prop, idx as i32));
                }
            }
        }

        for i in 0..xml.child_count(node) {
            let prop = xml.child(node, i);
            let Some(name) = xml
                .attribute(prop, c"name")
                .and_then(|attr| xml.attribute_cstr(attr))
            else {
                continue;
            };
            match name.to_bytes() {
                b"m_FrontNearZ" => read_f32_array(xml, prop, &mut self.m_FrontNearZ),
                b"m_FrontFarZ" => read_f32_array(xml, prop, &mut self.m_FrontFarZ),
                b"m_BackNearZ" => read_f32_array(xml, prop, &mut self.m_BackNearZ),
                b"m_BackFarZ" => read_f32_array(xml, prop, &mut self.m_BackFarZ),
                b"m_StartFrame" => read_f32_array(xml, prop, &mut self.m_StartFrame),
                b"m_EndFrame" => read_f32_array(xml, prop, &mut self.m_EndFrame),
                b"m_BokeStrength" => read_f32_array(xml, prop, &mut self.m_BokeStrength),
                b"m_AlphaStrength" => read_f32_array(xml, prop, &mut self.m_AlphaStrength),
                _ => {}
            }
        }
    }

    pub fn to_xml(&self) -> String {
        format!(
            r#"		<DOF>
			<prop name="m_FrontNearZ">
{}
			</prop>
			<prop name="m_FrontFarZ">
{}
			</prop>
			<prop name="m_BackNearZ">
{}
			</prop>
			<prop name="m_BackFarZ">
{}
			</prop>
			<prop name="m_StartFrame">
{}
			</prop>
			<prop name="m_EndFrame">
{}
			</prop>
			<prop name="m_BokeStrength">
{}
			</prop>
			<prop name="m_AlphaStrength">
{}
			</prop>
		</DOF>"#,
            format_arr3_values(&self.m_FrontNearZ),
            format_arr3_values(&self.m_FrontFarZ),
            format_arr3_values(&self.m_BackNearZ),
            format_arr3_values(&self.m_BackFarZ),
            format_arr3_values(&self.m_StartFrame),
            format_arr3_values(&self.m_EndFrame),
            format_arr3_values(&self.m_BokeStrength),
            format_arr3_values(&self.m_AlphaStrength),
        )
    }
}

pub fn indent_light_xml(xml: &str) -> String {
    xml.lines()
        .map(|line| {
            if line.trim().is_empty() {
                String::new()
            } else {
                format!("\t\t{}", line)
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn compose_gad_xml(no: i32, sections: &[&str]) -> String {
    let mut out = format!(
        "<?xml version=\"1.0\" encoding=\"utf-8\"?>\n<root>\n\t<Work>\n\t\t<No>{no}</No>\n"
    );
    for section in sections {
        out.push_str(section);
        out.push('\n');
    }
    out.push_str("\t</Work>\n</root>");
    out
}

pub fn rendered_filter_work() -> &'static mut FilterWork {
    &mut game_globals().g_FilterGlobalWork.m_WorkManager.renderOutput
}

pub fn current_gad_xml_with_light(no: i32, light_xml: &str) -> String {
    let filter = rendered_filter_work();
    let shadow = &game_globals().C_SHADOW_PARAM.current;
    let dof = &game_globals().g_DofManager.current;
    compose_gad_xml(
        no,
        &[
            &filter.filter_xml(),
            &filter.fog_xml(),
            &indent_light_xml(light_xml),
            &shadow.to_xml(),
            &dof.to_xml(),
        ],
    )
}

pub fn current_gad_xml(no: i32) -> String {
    let light_xml = get_current_light_data().to_xml().unwrap_or_default();
    current_gad_xml_with_light(no, &light_xml)
}
