#![forbid(unsafe_code)]

mod abi;
mod action_enum;
mod action_record;
mod custom_action;
mod custom_behavior;
mod input;
mod paths;

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use syn::{DeriveInput, parse_macro_input};

#[proc_macro_derive(CustomAction, attributes(action, base, field, runtime))]
pub fn derive_custom_action(input: TokenStream) -> TokenStream {
    expand(input, custom_action::expand)
}

#[proc_macro_derive(CustomBehavior, attributes(behavior, base, init, attach))]
pub fn derive_custom_behavior(input: TokenStream) -> TokenStream {
    expand(input, custom_behavior::expand)
}

#[proc_macro_derive(ActionRecord, attributes(field))]
pub fn derive_action_record(input: TokenStream) -> TokenStream {
    expand(input, action_record::expand)
}

#[proc_macro_derive(ActionEnum)]
pub fn derive_action_enum(input: TokenStream) -> TokenStream {
    expand(input, action_enum::expand)
}

#[proc_macro_derive(Abi)]
pub fn derive_abi(input: TokenStream) -> TokenStream {
    expand(input, abi::expand)
}

fn expand(
    input: TokenStream,
    expander: fn(&DeriveInput) -> syn::Result<TokenStream2>,
) -> TokenStream {
    let input = parse_macro_input!(input as DeriveInput);
    expander(&input)
        .unwrap_or_else(syn::Error::into_compile_error)
        .into()
}
