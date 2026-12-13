use crate::bindings::UI::Layer::{LOCLayerData, cUILayerLocator};
use crate::bindings::UI::cUICtrlImpl;
use core::mem::zeroed;

impl From<&cUILayerLocator> for LOCLayerData {
    fn from(loc: &cUILayerLocator) -> Self {
        let mut data: LOCLayerData = unsafe { zeroed() };

        for i in 0..16.min(loc.uidName.len()) {
            data.uidName[i] = loc.uidName[i];
        }

        data.partIndex = loc.partIndex;
        data.flag2 = loc.flag2;
        data.flag3 = loc.flag3;
        data.flag4 = loc.flag4;
        data.defaultAnimIndex = loc.defaultAnimIndex;

        data
    }
}

impl cUILayerLocator {
    /// Puts the values of a LOC entry of a UI file into the layer, the name cut at 16 bytes; the embedded UI is not created again.
    pub fn apply_file_data(&mut self, data: &LOCLayerData) {
        self.uidName.fill(0);
        for i in 0..16.min(data.uidName.len()) {
            self.uidName[i] = data.uidName[i];
        }

        self.partIndex = data.partIndex;
        self.flag2 = data.flag2;
        self.flag3 = data.flag3;
        self.flag4 = data.flag4;
        self.defaultAnimIndex = data.defaultAnimIndex;
    }

    /// The layer's values as a LOC entry of a UI file, the name cut at 16 bytes.
    pub fn to_file_data(&self) -> LOCLayerData {
        LOCLayerData::from(self)
    }

    /// The name of the UI archive the layer embeds a UI file from, up to its first NUL.
    pub fn get_uid_name(&self) -> &str {
        let len = self
            .uidName
            .iter()
            .position(|c| *c == 0)
            .unwrap_or(self.uidName.len());
        unsafe {
            std::str::from_utf8_unchecked(std::slice::from_raw_parts(
                self.uidName.as_ptr() as *const u8,
                len,
            ))
        }
    }

    /// Sets the name of the UI archive to embed a UI file from, cut to 31 bytes; it is read only when the UI is created.
    pub fn set_uid_name(&mut self, name: &str) {
        let bytes = name.as_bytes();
        let len = bytes.len().min(self.uidName.len() - 1);

        self.uidName.fill(0);
        for (i, &b) in bytes.iter().take(len).enumerate() {
            self.uidName[i] = b as i8;
        }
    }

    /// The low byte of the number of the UID file the layer embeds from its archive (`<archive><number as 4 hex digits>.uid`); [`Self::get_flags`] are its upper bytes.
    pub fn get_part_index(&self) -> u8 {
        self.partIndex
    }

    /// Sets the low byte of the number of the UID file to embed from the archive; it is read only when the UI is created.
    pub fn set_part_index(&mut self, index: u8) {
        self.partIndex = index;
    }

    /// The animation the embedded UI starts playing when it is created; a negative value starts none.
    pub fn get_default_anim_index(&self) -> i32 {
        self.defaultAnimIndex
    }

    /// Sets the animation the embedded UI starts playing when it is created (negative for none); it is read only then.
    pub fn set_default_anim_index(&mut self, index: i32) {
        self.defaultAnimIndex = index;
    }

    /// The second, third and fourth byte, low to high, of the number of the UID file the layer embeds; [`Self::get_part_index`] is the first.
    pub fn get_flags(&self) -> (u8, u8, u8) {
        (self.flag2, self.flag3, self.flag4)
    }

    /// Sets the second, third and fourth byte of the number of the UID file to embed; they are read only when the UI is created.
    pub fn set_flags(&mut self, flag2: u8, flag3: u8, flag4: u8) {
        self.flag2 = flag2;
        self.flag3 = flag3;
        self.flag4 = flag4;
    }

    /// Whether the embedded UI exists: `false` when its UID file was not found or did not parse.
    pub fn is_loaded(&self) -> bool {
        !self._impl.is_null()
    }

    /// The controller of the embedded UI, `None` when it does not exist.
    pub fn get_impl(&self) -> Option<&cUICtrlImpl> {
        unsafe { self._impl.as_ref() }
    }

    /// The controller of the embedded UI for changes, `None` when it does not exist.
    pub fn get_impl_mut(&mut self) -> Option<&mut cUICtrlImpl> {
        unsafe { self._impl.as_mut() }
    }
}
