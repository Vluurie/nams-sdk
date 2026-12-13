use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Error, Result};

use crate::input::{self, Errors, Kind, Member, Role, Start};
use crate::paths::Paths;

pub fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let paths = Paths::new();
    let ca = paths.custom_action();
    let action_ty = paths.action();
    let archive_ty = paths.archive();
    let name = &input.ident;

    let mut errors = Errors::default();
    errors.check(input::no_generics(input, "a custom action"));
    if let Some(error) = input::repr_c_error(input, "a custom action") {
        errors.push(error);
    }
    let action_name = errors.check(input::action_name(input));
    let members = errors.check(input::members(input, Kind::Action));
    errors.finish()?;
    let (Some(action_name), Some(members)) = (action_name, members) else {
        return Err(Error::new(name.span(), "the custom action could not be read"));
    };
    let (base, rest) = input::split_base(&members, name, "a custom action")?;

    let name_c = input::c_literal(&action_name)?;
    let base_ident = &base.ident;
    let base_ty = &base.ty;

    let mut inits = Vec::new();
    let mut reads = Vec::new();
    let mut drops = Vec::new();

    for Member {
        ident, ty, role, ..
    } in rest
    {
        let args = match role {
            Role::Base => continue,
            Role::Runtime(default) => {
                inits.push(input::init_in_place(ident, ty, default.as_ref()));
                drops.push(input::drop_in_place(ident));
                continue;
            }
            Role::Field(args) => args,
        };
        let field = paths.field_trait(ty);
        let label_c = &args.label_c;

        inits.push(match &args.default {
            Some(expr) => {
                let value = input::default_value(ty, expr);
                quote! {
                    const {
                        ::core::assert!(
                            !#field::LINKED,
                            "a field that links itself to the action cannot take `default = ..`",
                        )
                    };
                    ::core::ptr::write(&raw mut (*this).#ident, #value);
                }
            }
            None => quote! {
                #field::init(
                    &mut *(&raw mut (*this).#ident).cast::<::core::mem::MaybeUninit<#ty>>(),
                    &mut *action,
                    #label_c,
                );
            },
        });
        reads.push(input::read_field(&paths, ident, ty, args, Start::Init));
        drops.push(quote! {
            #field::release(&mut *(&raw mut (*this).#ident));
            ::core::ptr::drop_in_place(&raw mut (*this).#ident);
        });
    }

    let base_first = input::base_first(name, base_ident);

    Ok(quote! {
        const _: () = {
            #base_first

            #[automatically_derived]
            unsafe impl #ca::ActionLayout for #name {
                type Base = #base_ty;

                const NAME: &'static ::core::ffi::CStr = #name_c;
                const TYPE_ID: u32 = #ca::type_id_of(#name_c);

                fn slots() -> &'static #ca::CustomActionSlots {
                    static SLOTS: #ca::CustomActionSlots = #ca::CustomActionSlots::new();
                    &SLOTS
                }

                unsafe fn init_fields(this: *mut Self) {
                    unsafe {
                        #[allow(unused_variables)]
                        let action: *mut #action_ty = this.cast();
                        #(#inits)*
                    }
                }

                fn parse_fields(
                    &mut self,
                    archive: &mut #archive_ty,
                ) -> ::core::result::Result<(), #ca::ParseError> {
                    #(#reads)*
                    ::core::result::Result::Ok(())
                }

                unsafe fn drop_fields(this: *mut Self) {
                    unsafe {
                        #(#drops)*
                    }
                }
            }

            #[automatically_derived]
            impl ::core::ops::Deref for #name {
                type Target = #action_ty;

                fn deref(&self) -> &#action_ty {
                    <#base_ty as #ca::ActionBase>::action(&self.#base_ident)
                }
            }

            #[automatically_derived]
            impl ::core::ops::DerefMut for #name {
                fn deref_mut(&mut self) -> &mut #action_ty {
                    <#base_ty as #ca::ActionBase>::action_mut(&mut self.#base_ident)
                }
            }
        };
    })
}
