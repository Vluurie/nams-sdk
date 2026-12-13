use proc_macro2::TokenStream;
use quote::quote;
use syn::spanned::Spanned;
use syn::{Data, DeriveInput, Error, Fields, GenericParam, Result};

use crate::input::{self, Errors};
use crate::paths::Paths;

pub fn expand(input: &DeriveInput) -> Result<TokenStream> {
    let paths = Paths::new();
    let abi = paths.abi();
    let name = &input.ident;

    let mut errors = Errors::default();
    for param in &input.generics.params {
        if !matches!(param, GenericParam::Lifetime(_)) {
            errors.push(Error::new(
                param.span(),
                "an ABI type cannot have type or const generic parameters",
            ));
        }
    }
    let is_enum = matches!(&input.data, Data::Enum(_));
    if matches!(&input.data, Data::Struct(_) | Data::Enum(_))
        && !input::has_abi_repr(&input.attrs, is_enum)
    {
        let expected = if is_enum {
            "`#[repr(C)]` or an explicit integer `#[repr(u*/i*)]`"
        } else {
            "`#[repr(C)]` or `#[repr(transparent)]` without `packed`"
        };
        errors.push(Error::new(
            input.ident.span(),
            format!("an ABI type requires {expected}"),
        ));
    }
    let fields = match &input.data {
        Data::Struct(data) => {
            let fields = data
                .fields
                .members()
                .zip(&data.fields)
                .map(|(member, field)| {
                    let label = quote!(#member).to_string();
                    let ty = &field.ty;
                    let offset = quote!(::core::mem::offset_of!(Self, #member));
                    quote!((#label, #offset, ::core::stringify!(#ty)))
                });
            quote!(&[#(#fields),*])
        }
        Data::Enum(data) => {
            let mut variants = Vec::with_capacity(data.variants.len());
            for variant in &data.variants {
                if matches!(variant.fields, Fields::Unit) {
                    let ident = &variant.ident;
                    let label = ident.to_string();
                    variants.push(quote!((#label, Self::#ident as usize, "=")));
                } else {
                    errors.push(Error::new(
                        variant.fields.span(),
                        "an ABI enum's variants carry no data",
                    ));
                }
            }
            quote!(&[#(#variants),*])
        }
        Data::Union(_) => {
            errors.push(Error::new(
                input::data_span(input),
                "an ABI type is a struct or a fieldless enum",
            ));
            TokenStream::new()
        }
    };
    errors.finish()?;

    let (impl_generics, ty_generics, where_clause) = input.generics.split_for_impl();
    Ok(quote! {
        #[automatically_derived]
        impl #impl_generics #abi::Abi for #name #ty_generics #where_clause {
            const FIELDS: &'static [#abi::AbiField] = #fields;
        }
    })
}
