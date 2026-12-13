use std::collections::HashMap;
use std::ffi::CString;

use proc_macro2::{Span, TokenStream};
use quote::quote;
use syn::parse::ParseStream;
use syn::spanned::Spanned;
use syn::{
    Attribute, Data, DeriveInput, Error, Expr, ExprRange, Fields, FieldsNamed, Ident, LitCStr,
    LitStr, Meta, RangeLimits, Result, Token, Type, parenthesized, token,
};

use crate::paths::Paths;

#[derive(Default)]
pub struct Errors(Option<Error>);

impl Errors {
    pub fn push(&mut self, error: Error) {
        match &mut self.0 {
            Some(all) => all.combine(error),
            None => self.0 = Some(error),
        }
    }

    pub fn check<T>(&mut self, result: Result<T>) -> Option<T> {
        result.map_err(|error| self.push(error)).ok()
    }

    pub fn fail(self, error: Error) -> Error {
        match self.0 {
            Some(mut all) => {
                all.combine(error);
                all
            }
            None => error,
        }
    }

    pub fn finish(self) -> Result<()> {
        self.0.map_or(Ok(()), Err)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Action,
    Record,
    Behavior,
}

impl Kind {
    fn roles(self) -> &'static str {
        match self {
            Kind::Action => "`#[base]`, `#[field(..)]` or `#[runtime]`",
            Kind::Record => "`#[field(..)]`",
            Kind::Behavior => "`#[base]` or `#[init(default = ..)]`",
        }
    }
}

pub struct FieldArgs {
    pub tag: LitStr,
    pub tag_c: LitCStr,
    pub label_c: LitCStr,
    pub default: Option<Expr>,
    pub range: Option<(Expr, Expr)>,
}

pub enum Role {
    Base,
    Field(Box<FieldArgs>),
    Runtime(Option<Expr>),
}

pub struct Member {
    pub ident: Ident,
    pub ty: Type,
    pub role: Role,
    pub role_span: Span,
}

pub fn no_generics(input: &DeriveInput, what: &str) -> Result<()> {
    if input.generics.params.is_empty() {
        return Ok(());
    }
    Err(Error::new(
        input.generics.params.span(),
        format!("{what} cannot have generic parameters"),
    ))
}

pub fn data_span(input: &DeriveInput) -> Span {
    match &input.data {
        Data::Struct(data) => data.struct_token.span,
        Data::Enum(data) => data.enum_token.span,
        Data::Union(data) => data.union_token.span,
    }
}

pub fn has_repr_c(attrs: &[Attribute]) -> bool {
    let mut found = false;
    let mut packed = false;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("repr")) {
        let _ = attr.parse_nested_meta(|meta| {
            found |= meta.path.is_ident("C");
            packed |= meta.path.is_ident("packed");
            if meta.input.peek(token::Paren) {
                let content;
                parenthesized!(content in meta.input);
                content.parse::<TokenStream>()?;
            }
            Ok(())
        });
    }
    found && !packed
}

pub fn has_abi_repr(attrs: &[Attribute], is_enum: bool) -> bool {
    let mut found = false;
    let mut packed = false;
    for attr in attrs.iter().filter(|attr| attr.path().is_ident("repr")) {
        let _ = attr.parse_nested_meta(|meta| {
            let ident = meta.path.get_ident().map(Ident::to_string);
            match ident.as_deref() {
                Some("C") => found = true,
                Some("transparent") if !is_enum => found = true,
                Some("packed") => packed = true,
                Some("u8" | "u16" | "u32" | "u64" | "usize" | "i8" | "i16" | "i32" | "i64"
                    | "isize")
                    if is_enum =>
                {
                    found = true;
                }
                _ => {}
            }
            if meta.input.peek(token::Paren) {
                let content;
                parenthesized!(content in meta.input);
                content.parse::<TokenStream>()?;
            }
            Ok(())
        });
    }
    found && !packed
}

pub fn action_name(input: &DeriveInput) -> Result<LitStr> {
    let mut name: Option<LitStr> = None;
    let mut seen = false;
    for attr in input
        .attrs
        .iter()
        .filter(|attr| attr.path().is_ident("action"))
    {
        seen = true;
        attr.parse_nested_meta(|meta| {
            if !meta.path.is_ident("name") {
                return Err(meta.error("unknown argument; expected `name = \"..\"`"));
            }
            let value: LitStr = meta.value()?.parse()?;
            if name.replace(value).is_some() {
                return Err(meta.error("`name` is given twice"));
            }
            Ok(())
        })?;
    }
    name.ok_or_else(|| {
        let message = if seen {
            "`#[action(..)]` needs `name = \"..\"`"
        } else {
            "add `#[action(name = \"..\")]` to the struct"
        };
        Error::new(input.ident.span(), message)
    })
}

pub fn c_literal(text: &LitStr) -> Result<LitCStr> {
    let value = CString::new(text.value())
        .map_err(|_| Error::new(text.span(), "a name must not contain NUL"))?;
    Ok(LitCStr::new(&value, text.span()))
}

fn set_once<T>(slot: &mut Option<T>, value: T, key: &Ident) -> Result<()> {
    if slot.replace(value).is_some() {
        return Err(Error::new(key.span(), format!("`{key}` is given twice")));
    }
    Ok(())
}

fn parse_field_args(attr: &Attribute, kind: Kind) -> Result<FieldArgs> {
    attr.parse_args_with(|input: ParseStream| {
        let tag: LitStr = input.parse().map_err(|error| {
            Error::new(
                error.span(),
                "expected the tag as a string literal: `#[field(\"tag\", ..)]`",
            )
        })?;
        if tag.value().is_empty() {
            return Err(Error::new(tag.span(), "the tag must not be empty"));
        }
        let tag_c = c_literal(&tag)?;

        let mut label: Option<LitStr> = None;
        let mut default = None;
        let mut range = None;
        while !input.is_empty() {
            input.parse::<Token![,]>()?;
            if input.is_empty() {
                break;
            }
            let key: Ident = input.parse()?;
            match key.to_string().as_str() {
                "label" if kind == Kind::Record => {
                    return Err(Error::new(
                        key.span(),
                        "`label` has no effect in a record: its fields are never registered \
                         with the engine",
                    ));
                }
                "label" => {
                    input.parse::<Token![=]>()?;
                    set_once(&mut label, input.parse()?, &key)?;
                }
                "default" => {
                    input.parse::<Token![=]>()?;
                    set_once(&mut default, input.parse::<Expr>()?, &key)?;
                }
                "range" => {
                    input.parse::<Token![=]>()?;
                    let parsed: ExprRange = input.parse()?;
                    let (Some(min), Some(max), RangeLimits::Closed(_)) =
                        (parsed.start, parsed.end, parsed.limits)
                    else {
                        return Err(Error::new(key.span(), "write the range as `min..=max`"));
                    };
                    set_once(&mut range, (*min, *max), &key)?;
                }
                _ => {
                    return Err(Error::new(
                        key.span(),
                        format!(
                            "unknown argument `{key}`; expected `label = \"..\"`, `default = ..` \
                             or `range = min..=max`"
                        ),
                    ));
                }
            }
        }

        let label_c = match &label {
            Some(label) => c_literal(label)?,
            None => tag_c.clone(),
        };
        Ok(FieldArgs {
            tag,
            tag_c,
            label_c,
            default,
            range,
        })
    })
}

fn parse_default(attr: &Attribute) -> Result<Option<Expr>> {
    match &attr.meta {
        Meta::Path(_) => Ok(None),
        Meta::List(list) => list.parse_args_with(|input: ParseStream| {
            let key: Ident = input.parse()?;
            if key != "default" {
                return Err(Error::new(key.span(), "expected `default = ..`"));
            }
            input.parse::<Token![=]>()?;
            Ok(Some(input.parse()?))
        }),
        Meta::NameValue(_) => {
            let name = attr.path().get_ident().map(Ident::to_string).unwrap_or_default();
            Err(Error::new(
                attr.meta.span(),
                format!("write `#[{name}(default = ..)]`"),
            ))
        }
    }
}

fn parse_base(attr: &Attribute) -> Result<()> {
    match &attr.meta {
        Meta::Path(_) => Ok(()),
        Meta::List(list) => Err(Error::new(
            list.delimiter.span().join(),
            "`#[base]` takes no arguments",
        )),
        Meta::NameValue(_) => Err(Error::new(
            attr.meta.span(),
            "`#[base]` takes no arguments",
        )),
    }
}

fn parse_role(attr: &Attribute, kind: Kind) -> Option<Result<Role>> {
    let path = attr.path();
    match kind {
        Kind::Action | Kind::Record if path.is_ident("field") => {
            Some(parse_field_args(attr, kind).map(|args| Role::Field(Box::new(args))))
        }
        Kind::Action | Kind::Behavior if path.is_ident("base") => {
            Some(parse_base(attr).map(|()| Role::Base))
        }
        Kind::Action if path.is_ident("runtime") => Some(parse_default(attr).map(Role::Runtime)),
        Kind::Behavior if path.is_ident("init") => Some(parse_default(attr).map(Role::Runtime)),
        _ => None,
    }
}

fn named_fields(input: &DeriveInput) -> Result<&FieldsNamed> {
    match &input.data {
        Data::Struct(data) => match &data.fields {
            Fields::Named(fields) => Ok(fields),
            Fields::Unnamed(fields) => Err(Error::new(
                fields.span(),
                "expected named fields, found a tuple struct",
            )),
            Fields::Unit => Err(Error::new(
                input.ident.span(),
                "expected named fields, found a unit struct",
            )),
        },
        Data::Enum(_) | Data::Union(_) => Err(Error::new(
            data_span(input),
            "expected a struct with named fields",
        )),
    }
}

fn check_tags(members: &[Member], errors: &mut Errors) {
    let mut seen: HashMap<String, &Ident> = HashMap::new();
    for member in members {
        let Role::Field(args) = &member.role else {
            continue;
        };
        if let Some(first) = seen.insert(args.tag.value(), &member.ident) {
            errors.push(Error::new(
                args.tag.span(),
                format!(
                    "tag `{}` is already used by field `{first}`",
                    args.tag.value()
                ),
            ));
        }
    }
}

pub fn members(input: &DeriveInput, kind: Kind) -> Result<Vec<Member>> {
    let fields = named_fields(input)?;
    let mut errors = Errors::default();
    let mut members = Vec::with_capacity(fields.named.len());
    for field in &fields.named {
        let Some(ident) = field.ident.clone() else {
            continue;
        };
        let mut roles = field
            .attrs
            .iter()
            .filter_map(|attr| parse_role(attr, kind).map(|role| (attr, role)));
        let Some((attr, role)) = roles.next() else {
            if kind == Kind::Behavior {
                members.push(Member {
                    ident,
                    ty: field.ty.clone(),
                    role: Role::Runtime(None),
                    role_span: field.ty.span(),
                });
            } else {
                errors.push(Error::new(
                    ident.span(),
                    format!("mark the field {}", kind.roles()),
                ));
            }
            continue;
        };
        for (extra, _) in roles {
            errors.push(Error::new(
                extra.meta.span(),
                format!("a field has exactly one role: {}", kind.roles()),
            ));
        }
        if let Some(role) = errors.check(role) {
            members.push(Member {
                ident,
                ty: field.ty.clone(),
                role,
                role_span: attr.meta.span(),
            });
        }
    }
    check_tags(&members, &mut errors);
    errors.finish()?;
    Ok(members)
}

pub fn split_base<'m>(
    members: &'m [Member],
    name: &Ident,
    what: &str,
) -> Result<(&'m Member, &'m [Member])> {
    let Some((base, rest)) = members.split_first() else {
        return Err(Error::new(
            name.span(),
            format!("{what} starts with a `#[base]` field"),
        ));
    };
    let Role::Base = base.role else {
        return Err(Error::new(base.role_span, "the first field must be `#[base]`"));
    };
    let mut errors = Errors::default();
    for member in rest {
        if let Role::Base = member.role {
            errors.push(Error::new(member.role_span, "only the first field is `#[base]`"));
        }
    }
    errors.finish()?;
    Ok((base, rest))
}

pub fn repr_c_error(input: &DeriveInput, what: &str) -> Option<Error> {
    (!has_repr_c(&input.attrs)).then(|| {
        Error::new(
            input.ident.span(),
            format!("{what} must be `#[repr(C)]` so its `#[base]` field is laid out first"),
        )
    })
}

pub fn base_first(name: &Ident, base: &Ident) -> TokenStream {
    quote! {
        const _: () = ::core::assert!(
            ::core::mem::offset_of!(#name, #base) == 0,
            "the `#[base]` field must be laid out at offset 0",
        );
    }
}

/// `expr` evaluated in a safe function of its own, which neither sees the half-built object nor
/// inherits the surrounding `unsafe`.
pub fn default_value(ty: &Type, expr: &Expr) -> TokenStream {
    quote! {
        {
            fn __nams_default() -> #ty {
                #expr
            }
            __nams_default()
        }
    }
}

pub fn init_in_place(ident: &Ident, ty: &Type, default: Option<&Expr>) -> TokenStream {
    let value = match default {
        Some(expr) => default_value(ty, expr),
        None => quote!(::core::default::Default::default()),
    };
    quote! {
        ::core::ptr::write(&raw mut (*this).#ident, #value);
    }
}

pub fn drop_in_place(ident: &Ident) -> TokenStream {
    quote! {
        ::core::ptr::drop_in_place(&raw mut (*this).#ident);
    }
}

pub fn out_of_range(
    paths: &Paths,
    ident: &Ident,
    ty: &Type,
    args: &FieldArgs,
) -> Option<TokenStream> {
    let (min, max) = args.range.as_ref()?;
    let field = paths.field_trait(ty);
    Some(quote! {
        !#field::in_range(&self.#ident, (#min) as f64, (#max) as f64)
    })
}

/// What a field without `default = ..` starts from.
#[derive(Clone, Copy)]
pub enum Start {
    /// What `ActionField::init` writes.
    Init,
    /// `Default::default()`.
    Default,
}

/// The `initial` a field's `read` takes: its `default = ..`, else what `start` names.
fn initial(ty: &Type, args: &FieldArgs, start: Start) -> TokenStream {
    match (&args.default, start) {
        (Some(expr), _) => {
            let value = default_value(ty, expr);
            quote!(::core::option::Option::<#ty>::Some(#value))
        }
        (None, Start::Init) => quote!(::core::option::Option::<#ty>::None),
        (None, Start::Default) => {
            quote!(::core::option::Option::<#ty>::Some(::core::default::Default::default()))
        }
    }
}

pub fn read_field(
    paths: &Paths,
    ident: &Ident,
    ty: &Type,
    args: &FieldArgs,
    start: Start,
) -> TokenStream {
    let ca = paths.custom_action();
    let field = paths.field_trait(ty);
    let tag = &args.tag;
    let tag_c = &args.tag_c;
    let initial = initial(ty, args, start);
    let read = quote! {
        {
            let initial = #initial;
            #field::read(&mut self.#ident, archive, #tag_c, initial.as_ref())?;
        }
    };
    let Some(out_of_range) = out_of_range(paths, ident, ty, args) else {
        return read;
    };
    quote! {
        let start = ::core::clone::Clone::clone(&self.#ident);
        #read
        if self.#ident != start && #out_of_range {
            return ::core::result::Result::Err(#ca::ParseError { field: #tag });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{has_abi_repr, has_repr_c};

    #[test]
    fn has_repr_c_rejects_packed() {
        let plain: syn::DeriveInput = syn::parse_quote!(#[repr(C)] struct A { x: u32 });
        assert!(has_repr_c(&plain.attrs));

        let aligned: syn::DeriveInput = syn::parse_quote!(#[repr(C, align(16))] struct B { x: u32 });
        assert!(has_repr_c(&aligned.attrs));

        let packed: syn::DeriveInput = syn::parse_quote!(#[repr(C, packed)] struct C { x: u32 });
        assert!(!has_repr_c(&packed.attrs));

        let packed_n: syn::DeriveInput = syn::parse_quote!(#[repr(C, packed(2))] struct D { x: u32 });
        assert!(!has_repr_c(&packed_n.attrs));
    }

    #[test]
    fn has_abi_repr_validates_struct_and_enum_reprs() {
        let rust_struct: syn::DeriveInput = syn::parse_quote!(struct A { x: u32 });
        assert!(!has_abi_repr(&rust_struct.attrs, false));

        let c_struct: syn::DeriveInput = syn::parse_quote!(#[repr(C)] struct B { x: u32 });
        assert!(has_abi_repr(&c_struct.attrs, false));

        let transparent_struct: syn::DeriveInput =
            syn::parse_quote!(#[repr(transparent)] struct C(u32););
        assert!(has_abi_repr(&transparent_struct.attrs, false));

        let packed_struct: syn::DeriveInput =
            syn::parse_quote!(#[repr(C, packed)] struct D { x: u32 });
        assert!(!has_abi_repr(&packed_struct.attrs, false));

        let rust_enum: syn::DeriveInput = syn::parse_quote!(enum E { A });
        assert!(!has_abi_repr(&rust_enum.attrs, true));

        let u32_enum: syn::DeriveInput = syn::parse_quote!(#[repr(u32)] enum F { A = 0 });
        assert!(has_abi_repr(&u32_enum.attrs, true));
    }
}
