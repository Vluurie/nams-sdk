use std::collections::BTreeSet;

use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::punctuated::Punctuated;
use syn::{
    Error, FnArg, GenericArgument, GenericParam, Ident, ItemFn, Pat, PathArguments, ReceiverKind,
    Result, ReturnType, Safety, Token, Type, TypeParamBound, WherePredicate,
};

const THREAD_TOKENS: &[&str] = &[
    "Window",
    "Update",
    "Scene",
    "Lane",
    "Draw",
    "Frame",
    "Audio",
    "Present",
    "Init",
    "Loader",
    "ActionTick",
    "PluginLoad",
];

const THREAD_CAPABILITY_TRAITS: &[&str] = &[
    "CanPlay",
    "CanTouchEntities",
    "CanTouchUi",
    "CanReadInput",
    "CanWriteInput",
    "CanReadHap",
    "CanRegisterActionClasses",
];

fn is_thread_token_ref(ty: &Type) -> bool {
    let Type::Reference(reference) = ty else {
        return false;
    };
    match reference.elem.as_ref() {
        Type::Path(path) => path
            .path
            .segments
            .last()
            .is_some_and(|seg| THREAD_TOKENS.iter().any(|tok| seg.ident == *tok)),
        Type::ImplTrait(impl_trait) => impl_trait.bounds.iter().any(|bound| {
            matches!(
                bound,
                TypeParamBound::Trait(tb)
                    if tb.path.segments.last().is_some_and(|seg| {
                        THREAD_CAPABILITY_TRAITS.iter().any(|tr| seg.ident == *tr)
                    })
            )
        }),
        _ => false,
    }
}

fn path_arguments_mention_self(args: &PathArguments) -> bool {
    match args {
        PathArguments::None => false,
        PathArguments::AngleBracketed(ab) => ab.args.iter().any(|arg| match arg {
            GenericArgument::Type(ty) => type_mentions_self(ty),
            GenericArgument::AssocType(assoc) => {
                type_mentions_self(&assoc.ty)
                    || assoc
                        .generics
                        .as_ref()
                        .is_some_and(|g| {
                            g.args.iter().any(|inner| {
                                matches!(inner, GenericArgument::Type(t) if type_mentions_self(t))
                            })
                        })
            }
            _ => false,
        }),
        PathArguments::Parenthesized(p) => {
            p.inputs.iter().any(|arg| type_mentions_self(&arg.ty))
                || matches!(&p.output, ReturnType::Type(_, ty) if type_mentions_self(ty))
        }
    }
}

fn type_mentions_self(ty: &Type) -> bool {
    match ty {
        Type::Path(tp) => {
            tp.qself
                .as_ref()
                .is_some_and(|q| type_mentions_self(&q.ty))
                || tp
                    .path
                    .segments
                    .first()
                    .is_some_and(|seg| seg.ident == "Self")
                || tp
                    .path
                    .segments
                    .iter()
                    .any(|seg| path_arguments_mention_self(&seg.arguments))
        }
        Type::Reference(r) => type_mentions_self(&r.elem),
        Type::Ptr(p) => type_mentions_self(&p.elem),
        Type::Slice(s) => type_mentions_self(&s.elem),
        Type::Array(a) => type_mentions_self(&a.elem),
        Type::Tuple(t) => t.elems.iter().any(type_mentions_self),
        Type::Paren(p) => type_mentions_self(&p.elem),
        Type::Group(g) => type_mentions_self(&g.elem),
        Type::ImplTrait(it) => it.bounds.iter().any(|bound| {
            matches!(
                bound,
                TypeParamBound::Trait(tb)
                    if tb
                        .path
                        .segments
                        .iter()
                        .any(|seg| path_arguments_mention_self(&seg.arguments))
            )
        }),
        Type::TraitObject(to) => to.bounds.iter().any(|bound| {
            matches!(
                bound,
                TypeParamBound::Trait(tb)
                    if tb
                        .path
                        .segments
                        .iter()
                        .any(|seg| path_arguments_mention_self(&seg.arguments))
            )
        }),
        Type::FnPtr(bf) => {
            bf.inputs.iter().any(|arg| type_mentions_self(&arg.ty))
                || matches!(&bf.output, ReturnType::Type(_, ty) if type_mentions_self(ty))
        }
        _ => false,
    }
}

fn collect_bounds_lifetimes<'a>(
    bounds: impl Iterator<Item = &'a TypeParamBound>,
    out: &mut BTreeSet<String>,
) {
    for bound in bounds {
        match bound {
            TypeParamBound::Lifetime(lt) => {
                out.insert(lt.ident.to_string());
            }
            TypeParamBound::Trait(tb) => {
                for seg in &tb.path.segments {
                    collect_path_arg_lifetimes(&seg.arguments, out);
                }
            }
            _ => {}
        }
    }
}

fn collect_path_arg_lifetimes(args: &PathArguments, out: &mut BTreeSet<String>) {
    match args {
        PathArguments::None => {}
        PathArguments::AngleBracketed(ab) => {
            for arg in &ab.args {
                match arg {
                    GenericArgument::Lifetime(lt) => {
                        out.insert(lt.ident.to_string());
                    }
                    GenericArgument::Type(ty) => collect_type_lifetimes(ty, out),
                    GenericArgument::AssocType(assoc) => collect_type_lifetimes(&assoc.ty, out),
                    _ => {}
                }
            }
        }
        PathArguments::Parenthesized(p) => {
            for arg in &p.inputs {
                collect_type_lifetimes(&arg.ty, out);
            }
            if let ReturnType::Type(_, ty) = &p.output {
                collect_type_lifetimes(ty, out);
            }
        }
    }
}

fn collect_type_lifetimes(ty: &Type, out: &mut BTreeSet<String>) {
    match ty {
        Type::Reference(r) => {
            if let Some(lt) = &r.lifetime {
                out.insert(lt.ident.to_string());
            }
            collect_type_lifetimes(&r.elem, out);
        }
        Type::Path(tp) => {
            if let Some(q) = &tp.qself {
                collect_type_lifetimes(&q.ty, out);
            }
            for seg in &tp.path.segments {
                collect_path_arg_lifetimes(&seg.arguments, out);
            }
        }
        Type::Ptr(p) => collect_type_lifetimes(&p.elem, out),
        Type::Slice(s) => collect_type_lifetimes(&s.elem, out),
        Type::Array(a) => collect_type_lifetimes(&a.elem, out),
        Type::Tuple(t) => {
            for elem in &t.elems {
                collect_type_lifetimes(elem, out);
            }
        }
        Type::Paren(p) => collect_type_lifetimes(&p.elem, out),
        Type::Group(g) => collect_type_lifetimes(&g.elem, out),
        Type::ImplTrait(it) => collect_bounds_lifetimes(it.bounds.iter(), out),
        Type::TraitObject(to) => collect_bounds_lifetimes(to.bounds.iter(), out),
        Type::FnPtr(bf) => {
            for arg in &bf.inputs {
                collect_type_lifetimes(&arg.ty, out);
            }
            if let ReturnType::Type(_, ty) = &bf.output {
                collect_type_lifetimes(ty, out);
            }
        }
        _ => {}
    }
}

fn collect_fn_arg_lifetimes(arg: &FnArg, out: &mut BTreeSet<String>) {
    match arg {
        FnArg::Receiver(r) => match &r.kind {
            ReceiverKind::Reference(_, Some(lt), _) => {
                out.insert(lt.ident.to_string());
            }
            ReceiverKind::Typed(_, ty) => collect_type_lifetimes(ty, out),
            _ => {}
        },
        FnArg::Typed(pt) => collect_type_lifetimes(&pt.ty, out),
    }
}

pub fn expand(attr: TokenStream2, input: ItemFn) -> Result<TokenStream2> {
    let mut force_assoc = false;
    if !attr.is_empty() {
        let ident: Ident = syn::parse2(attr.clone()).map_err(|_| {
            Error::new_spanned(attr.clone(), "#[with_unchecked] only accepts optional `assoc`")
        })?;
        if ident == "assoc" {
            force_assoc = true;
        } else {
            return Err(Error::new_spanned(
                ident,
                "#[with_unchecked] only accepts optional `assoc`",
            ));
        }
    }

    let mut token_idx: Option<usize> = None;
    for (idx, arg) in input.sig.inputs.iter().enumerate() {
        if let FnArg::Typed(pat_type) = arg
            && is_thread_token_ref(&pat_type.ty)
        {
            if token_idx.is_some() {
                return Err(Error::new_spanned(
                    arg,
                    "#[with_unchecked] expects a single thread token or capability reference parameter",
                ));
            }
            token_idx = Some(idx);
        }
    }
    let Some(scene_idx) = token_idx else {
        return Err(Error::new_spanned(
            &input.sig,
            "#[with_unchecked] requires a thread token or capability reference parameter",
        ));
    };

    let mut has_receiver = false;
    let mut forward_args = Vec::new();
    let mut safe_inputs = input.sig.inputs.clone();
    let mut unchecked_inputs = Punctuated::new();

    for (idx, arg) in input.sig.inputs.iter().enumerate() {
        if idx == scene_idx {
            continue;
        }
        match arg {
            FnArg::Receiver(_) => {
                has_receiver = true;
                unchecked_inputs.push(arg.clone());
            }
            FnArg::Typed(pat_type) => {
                let Pat::Ident(pat_ident) = pat_type.pat.as_ref() else {
                    return Err(Error::new_spanned(
                        &pat_type.pat,
                        "#[with_unchecked] only supports simple identifier parameters",
                    ));
                };
                forward_args.push(pat_ident.ident.clone());
                unchecked_inputs.push(arg.clone());
            }
        }
    }

    for (idx, arg) in safe_inputs.iter_mut().enumerate() {
        if idx == scene_idx {
            continue;
        }
        match arg {
            FnArg::Receiver(r) if matches!(r.kind, ReceiverKind::Value) => {
                r.mutability = None;
            }
            FnArg::Typed(pat_type) => {
                if let Pat::Ident(pat_ident) = pat_type.pat.as_mut() {
                    pat_ident.mutability = None;
                }
            }
            FnArg::Receiver(_) => {}
        }
    }

    let is_associated = force_assoc
        || input.sig.inputs.iter().any(|arg| {
            matches!(arg, FnArg::Typed(pt) if type_mentions_self(&pt.ty))
        })
        || matches!(&input.sig.output, ReturnType::Type(_, ty) if type_mentions_self(ty));

    let unchecked_ident = format_ident!("{}_unchecked", input.sig.ident);

    let mut safe_sig = input.sig.clone();
    safe_sig.inputs = safe_inputs;

    let mut unchecked_sig = input.sig.clone();
    unchecked_sig.ident = unchecked_ident.clone();
    unchecked_sig.safety = Safety::Unsafe(Token![unsafe](input.sig.fn_token.span));
    unchecked_sig.inputs = unchecked_inputs;

    // Prune function-level lifetimes that only appeared on the stripped thread-token parameter.
    let mut token_lifetimes = BTreeSet::new();
    collect_fn_arg_lifetimes(&input.sig.inputs[scene_idx], &mut token_lifetimes);
    if !token_lifetimes.is_empty() && !unchecked_sig.generics.params.is_empty() {
        let mut remaining_lifetimes = BTreeSet::new();
        for arg in &unchecked_sig.inputs {
            collect_fn_arg_lifetimes(arg, &mut remaining_lifetimes);
        }
        if let ReturnType::Type(_, ty) = &unchecked_sig.output {
            collect_type_lifetimes(ty, &mut remaining_lifetimes);
        }
        if let Some(wc) = &unchecked_sig.generics.where_clause {
            for pred in &wc.predicates {
                match pred {
                    WherePredicate::Lifetime(pl) => {
                        remaining_lifetimes.insert(pl.lifetime.ident.to_string());
                        for lt in &pl.bounds {
                            remaining_lifetimes.insert(lt.ident.to_string());
                        }
                    }
                    WherePredicate::Type(pt) => {
                        collect_type_lifetimes(&pt.bounded_ty, &mut remaining_lifetimes);
                        collect_bounds_lifetimes(pt.bounds.iter(), &mut remaining_lifetimes);
                    }
                    _ => {}
                }
            }
        }
        let filtered_params: Punctuated<GenericParam, Token![,]> = unchecked_sig
            .generics
            .params
            .into_iter()
            .filter(|param| match param {
                GenericParam::Lifetime(lt_def) => {
                    let name = lt_def.lifetime.ident.to_string();
                    !token_lifetimes.contains(&name) || remaining_lifetimes.contains(&name)
                }
                _ => true,
            })
            .collect();
        if filtered_params.is_empty() {
            unchecked_sig.generics.lt_token = None;
            unchecked_sig.generics.gt_token = None;
        }
        unchecked_sig.generics.params = filtered_params;
    }

    let safe_attrs = &input.attrs;
    let unchecked_attrs: Vec<_> = input
        .attrs
        .iter()
        .filter(|attr| !attr.path().is_ident("doc"))
        .collect();

    let vis = &input.vis;
    let block = &input.block;
    let call = if has_receiver {
        quote! { self.#unchecked_ident(#(#forward_args),*) }
    } else if is_associated {
        quote! { Self::#unchecked_ident(#(#forward_args),*) }
    } else {
        quote! { #unchecked_ident(#(#forward_args),*) }
    };

    Ok(quote! {
        #(#safe_attrs)*
        #vis #safe_sig {
            #[allow(clippy::undocumented_unsafe_blocks)]
            unsafe { #call }
        }

        #[doc(hidden)]
        #(#unchecked_attrs)*
        #vis #unchecked_sig #block
    })
}
