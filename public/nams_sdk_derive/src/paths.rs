use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::Type;
use syn::spanned::Spanned;

pub struct Paths {
    root: TokenStream,
}

impl Paths {
    pub fn new() -> Self {
        let root = match std::env::var("CARGO_CRATE_NAME").as_deref() {
            Ok("nierbindings") => quote!(crate),
            _ => quote!(::nierbindings),
        };
        Self { root }
    }

    pub fn root(&self) -> &TokenStream {
        &self.root
    }

    pub fn custom_action(&self) -> TokenStream {
        let root = &self.root;
        quote!(#root::gameext::custom_action)
    }

    pub fn custom_behavior(&self) -> TokenStream {
        let root = &self.root;
        quote!(#root::gameext::custom_behavior)
    }

    pub fn behavior(&self) -> TokenStream {
        let root = &self.root;
        quote!(#root::bindings::cModel::Behavior::Behavior)
    }

    pub fn action(&self) -> TokenStream {
        let root = &self.root;
        quote!(#root::bindings::hap::Action)
    }

    pub fn archive(&self) -> TokenStream {
        let root = &self.root;
        quote!(#root::bindings::lib::Archive)
    }

    pub fn abi(&self) -> TokenStream {
        let root = &self.root;
        quote!(#root::abi)
    }

    pub fn field_trait(&self, ty: &Type) -> TokenStream {
        let ca = self.custom_action();
        quote_spanned!(ty.span()=> <#ty as #ca::ActionField>)
    }
}
