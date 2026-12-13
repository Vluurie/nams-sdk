use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Fields, Result};

use crate::input::{self, Errors};
use crate::paths::Paths;

pub fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let paths = Paths::new();
    let ca = paths.custom_action();
    let action_ty = paths.action();
    let archive_ty = paths.archive();
    let name = &input.ident;

    let mut errors = Errors::default();
    errors.check(input::no_generics(input, "an action enum"));
    let Data::Enum(data) = &input.data else {
        return Err(errors.fail(Error::new(input::data_span(input), "expected an enum")));
    };
    let mut variants = Vec::with_capacity(data.variants.len());
    for variant in &data.variants {
        if matches!(variant.fields, Fields::Unit) {
            variants.push(&variant.ident);
        } else {
            errors.push(Error::new(
                variant.fields.span(),
                "an action enum's variants carry no data",
            ));
        }
    }
    errors.finish()?;
    let Some(first) = variants.first() else {
        return Err(Error::new(
            name.span(),
            "an action enum needs at least one variant: the first is the initial value",
        ));
    };
    Ok(quote! {
        const _: () = {
            fn to_raw(value: &#name) -> i32 {
                match *value {
                    #(#name::#variants => #name::#variants as i32,)*
                }
            }

            fn from_raw(raw: i32) -> ::core::option::Option<#name> {
                #(
                    if raw == #name::#variants as i32 {
                        return ::core::option::Option::Some(#name::#variants);
                    }
                )*
                ::core::option::Option::None
            }

            #[automatically_derived]
            impl #ca::ActionField for #name {
                fn init(
                    slot: &mut ::core::mem::MaybeUninit<Self>,
                    _action: &mut #action_ty,
                    _label: &'static ::core::ffi::CStr,
                ) {
                    slot.write(#name::#first);
                }

                fn read(
                    &mut self,
                    archive: &mut #archive_ty,
                    name: &'static ::core::ffi::CStr,
                    _initial: ::core::option::Option<&Self>,
                ) -> ::core::result::Result<(), #ca::ParseError> {
                    let mut raw = to_raw(self);
                    if !archive.read_int_property(name, &mut raw) {
                        return ::core::result::Result::Err(#ca::ParseError::at(name));
                    }
                    *self = from_raw(raw).ok_or(#ca::ParseError::at(name))?;
                    ::core::result::Result::Ok(())
                }
            }
        };
    })
}
