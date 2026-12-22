use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Ident, LitStr, Meta, Result, Token, Type};

use crate::input::{self, Errors, Kind, Member, Role};
use crate::paths::Paths;

struct Names {
    key: LitStr,
    class: LitStr,
    hooks: bool,
}

fn names(input: &DeriveInput) -> Result<Names> {
    let mut key: Option<LitStr> = None;
    let mut class: Option<LitStr> = None;
    let mut hooks = false;
    let mut seen = false;
    for attr in input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("behavior"))
    {
        seen = true;
        attr.parse_nested_meta(|meta| {
            if meta.path.is_ident("hooks") {
                if !meta.input.is_empty() && !meta.input.peek(Token![,]) {
                    return Err(meta.error("`hooks` takes no value"));
                }
                if hooks {
                    return Err(meta.error("given twice"));
                }
                hooks = true;
                return Ok(());
            }
            let slot = if meta.path.is_ident("key") {
                &mut key
            } else if meta.path.is_ident("class") {
                &mut class
            } else {
                return Err(meta.error(
                    "unknown argument; expected `key = \"..\"`, `class = \"..\"`, or `hooks`",
                ));
            };
            let value: LitStr = meta.value()?.parse()?;
            if slot.replace(value).is_some() {
                return Err(meta.error("given twice"));
            }
            Ok(())
        })?;
    }
    match (key, class) {
        (Some(key), Some(class)) => Ok(Names { key, class, hooks }),
        _ if seen => Err(Error::new(
            input.ident.span(),
            "`#[behavior(..)]` needs `key = \"..\"` and `class = \"..\"`",
        )),
        _ => Err(Error::new(
            input.ident.span(),
            "add `#[behavior(key = \"..\", class = \"..\")]` to the struct",
        )),
    }
}

/// The fields marked `#[attach]`, which the plumbing enters into the behavior's extension map
/// while the object is built.
fn attached(input: &DeriveInput, base: &Ident) -> Result<Vec<(Ident, Type)>> {
    let Data::Struct(data) = &input.data else {
        return Ok(Vec::new());
    };
    let mut errors = Errors::default();
    let mut idents = Vec::new();
    for field in &data.fields {
        let Some(attr) = field.attrs.iter().find(|attr| attr.path().is_ident("attach")) else {
            continue;
        };
        let Some(ident) = &field.ident else {
            continue;
        };
        if !matches!(attr.meta, Meta::Path(_)) {
            errors.push(Error::new(attr.meta.span(), "`#[attach]` takes no arguments"));
        } else if ident == base {
            errors.push(Error::new(attr.meta.span(), "the `#[base]` field cannot be `#[attach]`"));
        } else {
            idents.push((ident.clone(), field.ty.clone()));
        }
    }
    errors.finish()?;
    Ok(idents)
}

pub fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let paths = Paths::new();
    let root = paths.root();
    let cb = paths.custom_behavior();
    let behavior = paths.behavior();
    let name = &input.ident;

    let mut errors = Errors::default();
    errors.check(input::no_generics(input, "a custom behavior"));
    if let Some(error) = input::repr_c_error(input, "a custom behavior") {
        errors.push(error);
    }
    let names = errors.check(names(input));
    let members = errors.check(input::members(input, Kind::Behavior));
    errors.finish()?;
    let (Some(Names { key, class, hooks }), Some(members)) = (names, members) else {
        return Err(Error::new(name.span(), "the custom behavior could not be read"));
    };
    let (base, rest) = input::split_base(&members, name, "a custom behavior")?;
    let register = if hooks {
        quote! { #cb::register_with_hooks::<#name>(); }
    } else {
        quote! { #cb::register::<#name>(); }
    };

    let class_c = input::c_literal(&class)?;
    let base_ident = &base.ident;
    let base_ty = &base.ty;
    let base_first = input::base_first(name, base_ident);

    let mut inits = Vec::new();
    let mut drops = Vec::new();
    for Member {
        ident, ty, role, ..
    } in rest
    {
        if let Role::Runtime(default) = role {
            inits.push(input::init_in_place(ident, ty, default.as_ref()));
            drops.push(input::drop_in_place(ident));
        }
    }
    let attached = attached(input, base_ident)?;
    let attaches: Vec<TokenStream> = attached
        .iter()
        .map(|(ident, _)| {
            quote! {
                && #cb::AttachExtension::attach(&mut (*this).#ident, &mut (*this).#base_ident)
            }
        })
        .collect();
    let no_drop = attached.iter().map(|(_, ty)| {
        quote! {
            const _: () = ::core::assert!(
                !::core::mem::needs_drop::<#ty>(),
                "an `#[attach]` field must not need dropping: the base detaches it after the fields are dropped",
            );
        }
    });
    let attach_fields = if attaches.is_empty() {
        quote! {
            let _ = this;
            true
        }
    } else {
        quote!(unsafe { true #(#attaches)* })
    };
    let in_place = |steps: Vec<TokenStream>| {
        if steps.is_empty() {
            quote!(let _ = this;)
        } else {
            quote!(unsafe { #(#steps)* })
        }
    };
    let init_fields = in_place(inits);
    let drop_fields = in_place(drops);

    Ok(quote! {
        const _: () = {
            #base_first
            #(#no_drop)*

            #[automatically_derived]
            unsafe impl #cb::BehaviorLayout for #name {
                type Base = <#base_ty as #cb::BaseClass>::Base;

                const KEY: &'static str = #key;
                const CLASS: &'static ::core::ffi::CStr = #class_c;

                fn slots() -> &'static #cb::BehaviorVTable {
                    static SLOTS: #cb::BehaviorVTable = #cb::BehaviorVTable::new();
                    &SLOTS
                }

                unsafe fn init_fields(this: *mut Self) {
                    #init_fields
                }

                unsafe fn drop_fields(this: *mut Self) {
                    #drop_fields
                }

                unsafe fn attach_fields(this: *mut Self) -> bool {
                    #attach_fields
                }
            }

            #[automatically_derived]
            impl ::core::ops::Deref for #name {
                type Target = #behavior;

                fn deref(&self) -> &#behavior {
                    &self.#base_ident
                }
            }

            #[automatically_derived]
            impl ::core::ops::DerefMut for #name {
                fn deref_mut(&mut self) -> &mut #behavior {
                    &mut self.#base_ident
                }
            }

            extern "C" fn prepare() {
                #register
            }

            #root::inventory::submit! {
                #cb::BehaviorClass::new::<#name>(prepare)
            }
        };
    })
}
