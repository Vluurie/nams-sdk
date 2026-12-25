use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::Type;
use syn::spanned::Spanned;

enum CrateTarget {
    NierbindingsCrate,
    NamsSdkCrate,
    NamsSdkDep,
    NierbindingsDep,
}

impl CrateTarget {
    fn detect() -> Self {
        match std::env::var("CARGO_CRATE_NAME").as_deref() {
            Ok("nierbindings") => Self::NierbindingsCrate,
            Ok("nams_sdk") => Self::NamsSdkCrate,
            _ => {
                if manifest_depends_on_nams_sdk() {
                    Self::NamsSdkDep
                } else {
                    Self::NierbindingsDep
                }
            }
        }
    }
}

fn manifest_depends_on(name: &str) -> bool {
    let Ok(dir) = std::env::var("CARGO_MANIFEST_DIR") else {
        return false;
    };
    let Ok(text) = std::fs::read_to_string(std::path::Path::new(&dir).join("Cargo.toml")) else {
        return false;
    };
    let eq_space = format!("{name} =");
    let eq_tight = format!("{name}=");
    let dot = format!("{name}.");
    let dep_hdr = format!("[dependencies.{name}]");
    let dev_hdr = format!("[dev-dependencies.{name}]");
    text.lines().any(|line| {
        let code = line.split('#').next().unwrap_or("").trim();
        code.starts_with(&eq_space)
            || code.starts_with(&eq_tight)
            || code.starts_with(&dot)
            || code == dep_hdr
            || code == dev_hdr
    })
}

fn manifest_depends_on_nams_sdk() -> bool {
    manifest_depends_on("nams_sdk")
}


pub struct Paths {
    root: TokenStream,
    types_mod: TokenStream,
}

impl Paths {
    pub fn new() -> Self {
        let (root, types_mod) = match CrateTarget::detect() {
            CrateTarget::NierbindingsCrate => (quote!(crate), quote!(bindings)),
            CrateTarget::NamsSdkCrate => (quote!(crate), quote!(types)),
            CrateTarget::NamsSdkDep => (quote!(::nams_sdk), quote!(types)),
            CrateTarget::NierbindingsDep => (quote!(::nierbindings), quote!(bindings)),
        };
        Self { root, types_mod }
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
        let types_mod = &self.types_mod;
        quote!(#root::#types_mod::cModel::Behavior::Behavior)
    }

    pub fn action(&self) -> TokenStream {
        let root = &self.root;
        let types_mod = &self.types_mod;
        quote!(#root::#types_mod::hap::Action)
    }

    pub fn archive(&self) -> TokenStream {
        let root = &self.root;
        let types_mod = &self.types_mod;
        quote!(#root::#types_mod::lib::Archive)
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
