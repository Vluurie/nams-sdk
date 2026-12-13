use proc_macro2::TokenStream;
use quote::quote;
use syn::{DeriveInput, Result};

use crate::input::{self, Errors, Kind, Member, Role, Start};
use crate::paths::Paths;

pub fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let paths = Paths::new();
    let ca = paths.custom_action();
    let action_ty = paths.action();
    let archive_ty = paths.archive();
    let name = &input.ident;

    let mut errors = Errors::default();
    errors.check(input::no_generics(input, "a record"));
    let members = errors.check(input::members(input, Kind::Record));
    errors.finish()?;
    let members = members.unwrap_or_default();

    let mut news = Vec::new();
    let mut reads = Vec::new();
    for Member {
        ident, ty, role, ..
    } in &members
    {
        let Role::Field(args) = role else {
            continue;
        };
        news.push(match &args.default {
            Some(expr) => quote! { #ident: #expr, },
            None => quote! { #ident: ::core::default::Default::default(), },
        });
        reads.push(input::read_field(&paths, ident, ty, args, Start::Default));
    }

    Ok(quote! {
        #[automatically_derived]
        impl #ca::ActionRecord for #name {
            fn new() -> Self {
                Self { #(#news)* }
            }

            fn read_fields(
                &mut self,
                archive: &mut #archive_ty,
            ) -> ::core::result::Result<(), #ca::ParseError> {
                #(#reads)*
                ::core::result::Result::Ok(())
            }
        }

        #[automatically_derived]
        impl #ca::ActionField for #name {
            fn init(
                slot: &mut ::core::mem::MaybeUninit<Self>,
                _action: &mut #action_ty,
                _label: &'static ::core::ffi::CStr,
            ) {
                slot.write(<Self as #ca::ActionRecord>::new());
            }

            fn read(
                &mut self,
                archive: &mut #archive_ty,
                name: &'static ::core::ffi::CStr,
                _initial: ::core::option::Option<&Self>,
            ) -> ::core::result::Result<(), #ca::ParseError> {
                #ca::read_record(self, archive, name)
            }
        }
    })
}
