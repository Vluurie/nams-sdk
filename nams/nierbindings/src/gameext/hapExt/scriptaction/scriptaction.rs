use std::mem::zeroed;

use crate::bindings::app::EntityLayout;
use crate::bindings::funcgen::Funcs::lib_DynamicArray_lt_hap_ActionVariable_gt__Insert;
use crate::bindings::hap::Actions::ActionVariable;
use crate::bindings::hap::Hap;
use crate::bindings::hap::HashedString;
use crate::bindings::hap::IsActionChildClass;
use crate::bindings::hap::ScriptAction;
use crate::bindings::hap::ScriptLibraryAction;
use crate::bindings::lib::variants::Variant;
use crate::gameext::HashedStr;
impl ScriptAction {
    /// Adds a variable that references any Action-like object.
    pub fn add_action_variable<T: IsActionChildClass>(&mut self, name: &str, action: &mut T) {
        if let Some(variant) = Variant::from_action(action) {
            let Some(hashed) = HashedStr::new(name) else {
                return;
            };
            // SAFETY: `ActionVariable` is plain C layout and `self.variables` is a live array.
            unsafe {
                let mut new_var: ActionVariable = zeroed();
                new_var.name = hashed.into_handle();
                new_var.variant = variant;

                lib_DynamicArray_lt_hap_ActionVariable_gt__Insert(
                    &mut self.variables.action_variables,
                    &mut new_var,
                );
            }
        }
    }

    /// Adds a variable that references an EntityLayout object.
    pub fn add_layout_variable(&mut self, name: &str, layout: &mut EntityLayout) {
        if let Some(variant) = Variant::from_entity_layout(layout) {
            let Some(hashed) = HashedStr::new(name) else {
                return;
            };
            // SAFETY: `ActionVariable` is plain C layout and `self.variables` is a live array.
            unsafe {
                let mut new_var: ActionVariable = zeroed();
                new_var.name = hashed.into_handle();
                new_var.variant = variant;

                lib_DynamicArray_lt_hap_ActionVariable_gt__Insert(
                    &mut self.variables.action_variables,
                    &mut new_var,
                );
            }
        }
    }

    /// Adds a variable that references a Hap object.
    pub fn add_hap_variable(&mut self, name: &str, hap: &mut Hap) {
        if let Some(variant) = Variant::from_hap(hap) {
            let Some(hashed) = HashedStr::new(name) else {
                return;
            };
            // SAFETY: `ActionVariable` is plain C layout and `self.variables` is a live array.
            unsafe {
                let mut new_var: ActionVariable = zeroed();
                new_var.name = hashed.into_handle();
                new_var.variant = variant;

                lib_DynamicArray_lt_hap_ActionVariable_gt__Insert(
                    &mut self.variables.action_variables,
                    &mut new_var,
                );
            }
        }
    }

    /// Overrides the source code for this ScriptAction and triggers a reload.
    ///
    /// # Safety
    /// `self` must be a live action accessed exclusively on the scene thread with the string pool initialized.
    pub unsafe fn override_source_code(&mut self, source_code: &'static str) {
        self.script.m_pFileSourceCode =
            HashedStr::new(source_code).map_or_else(HashedString::empty, HashedStr::into_handle);
        self.reset();
    }

    /// Overrides the source code for this ScriptAction and triggers a reload, copying `source_code` into the string pool.
    ///
    /// # Safety
    /// `self` must be a live action accessed exclusively on the scene thread with the string pool initialized.
    pub unsafe fn set_source_code(&mut self, source_code: &str) {
        self.script.m_pFileSourceCode =
            HashedStr::new(source_code).map_or_else(HashedString::empty, HashedStr::into_handle);
        self.reset();
    }
}

impl ScriptLibraryAction {
    /// Overrides the source code for this ScriptLibraryAction and triggers a reload.
    ///
    /// # Safety
    /// `self` must be a live action accessed exclusively on the scene thread with the string pool initialized.
    pub unsafe fn override_source_code(&mut self, source_code: &'static str) {
        self.script.m_pFileSourceCode =
            HashedStr::new(source_code).map_or_else(HashedString::empty, HashedStr::into_handle);
        self.reset();
    }

    /// Overrides the source code for this ScriptLibraryAction and triggers a reload, copying `source_code` into the string pool.
    ///
    /// # Safety
    /// `self` must be a live action accessed exclusively on the scene thread with the string pool initialized.
    pub unsafe fn set_source_code(&mut self, source_code: &str) {
        self.script.m_pFileSourceCode =
            HashedStr::new(source_code).map_or_else(HashedString::empty, HashedStr::into_handle);
        self.reset();
    }
}
