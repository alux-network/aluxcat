//! Reads a `#[cat]` function and writes its `Ok` trait and the extension that answers its morphism.

use crate::convert::{Converter, Env, binder};
use crate::names;
use crate::object::Object;
use proc_macro2::{Group, Ident, Span, TokenStream, TokenTree};
use quote::quote;
use syn::{FnArg, GenericParam, Item, ItemEnum, ItemFn, ItemStruct, ReturnType, Visibility};

/// Expands `#[cat]` on `item`: a function, or a struct with named fields.
pub(crate) fn cat(attr: TokenStream, item: TokenStream) -> syn::Result<TokenStream> {
    if !attr.is_empty() {
        return Err(syn::Error::new_spanned(attr, "#[cat] takes no arguments"));
    }
    match syn::parse2::<Item>(item)? {
        Item::Fn(function) => function_cat(&function),
        Item::Struct(structure) => struct_cat(&structure),
        Item::Enum(enumeration) => enum_cat(&enumeration),
        other => Err(syn::Error::new_spanned(other, "#[cat] converts a function, a struct, or an enum")),
    }
}

/// A function, and the morphism it converts to.
fn function_cat(function: &ItemFn) -> syn::Result<TokenStream> {
    let mut function = function.clone();
    let state = take_state(&mut function)?;
    let sig = &function.sig;

    let mut vars = Vec::new();
    for input in &sig.inputs {
        let FnArg::Typed(typed) = input else {
            return Err(syn::Error::new_spanned(input, "#[cat]: a converted function takes no `self`"));
        };
        let (name, _) = binder(&typed.pat)?;
        vars.push((name, Object::of(&typed.ty)?));
    }
    let ReturnType::Type(_, ret) = &sig.output else {
        return Err(syn::Error::new_spanned(sig, "#[cat]: a converted function states its result type"));
    };
    let ret = Object::of(ret)?;

    let mut converter = Converter::default();
    let (src, tgt, expr) = if let Some(initial) = state {
        // A stateful function is the step of a machine: `feedback initial step`, from its other
        // parameters to the first component of its result.
        let (state_name, state_object) = vars.pop().expect("the state is the last parameter");
        if vars.is_empty() {
            return Err(syn::Error::new_spanned(sig, "#[cat]: a stateful function takes an input beside its state"));
        }
        let (Object::Prod(out, next) | Object::Rest(out, next)) = ret.clone() else {
            return Err(syn::Error::new_spanned(
                &sig.output,
                "#[cat]: a stateful function answers `(output, next state)`",
            ));
        };
        if !next.fits(&state_object) {
            return Err(syn::Error::new_spanned(&sig.output, "#[cat]: the next state is of the state's type"));
        }
        let inputs = Env::of(vars);
        let input = inputs.object();
        let env = Env::Pair(Box::new(inputs), Box::new(Env::Var(state_name, state_object.clone())));
        let step = converter.block(&env, &function.block, Some(&ret))?;
        if !step.tgt.fits(&ret) {
            return Err(syn::Error::new_spanned(
                &sig.output,
                "#[cat]: the body's result is not the stated result type",
            ));
        }
        let looped = converter.feedback(&input, &out, &state_object, &initial, step);
        (input, *out, looped.expr)
    } else {
        if vars.is_empty() {
            return Err(syn::Error::new_spanned(sig, "#[cat]: a converted function takes at least one parameter"));
        }
        let env = Env::of(vars);
        let morph = converter.block(&env, &function.block, Some(&ret))?;
        if !morph.tgt.fits(&ret) {
            return Err(syn::Error::new_spanned(
                &sig.output,
                "#[cat]: the body's result is not the stated result type",
            ));
        }
        (env.object(), ret, morph.expr)
    };

    let params: Vec<&Ident> = sig
        .generics
        .params
        .iter()
        .filter_map(|param| match param {
            GenericParam::Type(ty) => Some(&ty.ident),
            _ => None,
        })
        .collect();
    let morphism = morphism(&function.vis, &sig.ident, &params, &src, &tgt, &converter, &expr);
    Ok(quote! {
        #function

        #morphism
    })
}

/// Takes `#[state(initial)]` off the last parameter, answering `initial`; the function itself is
/// then the step, with the state as an ordinary parameter.
fn take_state(function: &mut ItemFn) -> syn::Result<Option<syn::Expr>> {
    let mut state = None;
    let count = function.sig.inputs.len();
    for (index, input) in function.sig.inputs.iter_mut().enumerate() {
        let FnArg::Typed(typed) = input else { continue };
        let Some(at) = typed.attrs.iter().position(|attr| attr.path().is_ident("state")) else { continue };
        if index + 1 != count {
            return Err(syn::Error::new_spanned(&typed.attrs[at], "#[cat]: the state is the last parameter"));
        }
        let attr = typed.attrs.remove(at);
        state = Some(attr.parse_args::<syn::Expr>()?);
    }
    Ok(state)
}

/// A struct with named fields, and the morphisms reading each field and making it from them.
fn struct_cat(structure: &ItemStruct) -> syn::Result<TokenStream> {
    let syn::Fields::Named(named) = &structure.fields else {
        return Err(syn::Error::new_spanned(&structure.fields, "#[cat] converts a struct with named fields"));
    };
    if !structure.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(&structure.generics, "#[cat] converts a struct with no parameters"));
    }
    let (vis, ty_ident) = (&structure.vis, &structure.ident);
    let ty = Object::Rust(Box::new(syn::parse_quote!(#ty_ident)));
    let fields: Vec<(Ident, Object, &syn::Type)> = named
        .named
        .iter()
        .map(|field| Ok((field.ident.clone().expect("a named field"), Object::of(&field.ty)?, &field.ty)))
        .collect::<syn::Result<_>>()?;
    let nested = Object::product(fields.iter().map(|(_, object, _)| object.clone()).collect());
    let count = fields.len();
    let mut items = Vec::new();

    let self_var = Ident::new("value", Span::call_site());
    for (index, (name, object, written)) in fields.iter().enumerate() {
        let env = Env::of(vec![(self_var.clone(), ty.clone())]);
        let mut converter = Converter::default();
        let value = converter.variable(&env, &self_var)?;
        let repr = converter.repr_fields(&ty, &nested);
        let fields_of = converter.compose(repr, value);
        let morph = converter.nested_component(fields_of, index, count);
        let getter = names::getter(ty_ident, name);
        items.push(morphism(vis, &getter, &[], &ty, object, &converter, &morph.expr));
        let alias = names::field_type(ty_ident, name);
        let doc = format!("The type of [`{ty_ident}`]'s `{name}`, for a `#[cat]` body that reads it.");
        items.push(quote!(#[doc = #doc] #vis type #alias = #written;));
    }

    let mut by_name: Vec<&(Ident, Object, &syn::Type)> = fields.iter().collect();
    by_name.sort_by_key(|(name, _, _)| name.to_string());
    let env = Env::of(by_name.iter().map(|(name, object, _)| (name.clone(), object.clone())).collect());
    let mut converter = Converter::default();
    let mut parts = Vec::new();
    for (name, _, _) in &fields {
        parts.push(converter.variable(&env, name)?);
    }
    let declared = converter.tuple(parts);
    let abst = converter.abst_fields(&ty, &nested);
    let made = converter.compose(abst, declared);
    items.push(morphism(vis, &names::constructor(ty_ident), &[], &env.object(), &ty, &converter, &made.expr));

    Ok(quote! {
        #structure

        #(#items)*
    })
}

/// An enum of variants carrying one value or none, and the morphisms making it from each variant
/// and taking it to its alternatives in alphabetical order.
fn enum_cat(enumeration: &ItemEnum) -> syn::Result<TokenStream> {
    if !enumeration.generics.params.is_empty() {
        return Err(syn::Error::new_spanned(&enumeration.generics, "#[cat] converts an enum with no parameters"));
    }
    let (vis, ty_ident) = (&enumeration.vis, &enumeration.ident);
    let ty = Object::Rust(Box::new(syn::parse_quote!(#ty_ident)));
    let mut variants = Vec::new();
    for variant in &enumeration.variants {
        let written: syn::Type = match &variant.fields {
            syn::Fields::Unit => syn::parse_quote!(()),
            syn::Fields::Unnamed(fields) if fields.unnamed.len() == 1 => fields.unnamed[0].ty.clone(),
            other => return Err(syn::Error::new_spanned(other, "#[cat] converts variants carrying one value or none")),
        };
        let payload = names::payload_type(ty_ident, &variant.ident);
        variants.push((variant.ident.clone(), Object::Rust(Box::new(syn::parse_quote!(#payload))), written));
    }
    if variants.len() < 2 {
        return Err(syn::Error::new_spanned(enumeration, "#[cat] converts an enum of two variants or more"));
    }
    let declared: Vec<Object> = variants.iter().map(|(_, object, _)| object.clone()).collect();
    let mut alphabetical: Vec<usize> = (0..variants.len()).collect();
    alphabetical.sort_by_key(|&i| variants[i].0.to_string());
    let sorted: Vec<Object> = alphabetical.iter().map(|&i| declared[i].clone()).collect();
    let nested = Object::sum(declared.clone());
    let mut items = Vec::new();

    for (index, (variant, object, written)) in variants.iter().enumerate() {
        let payload = names::payload_type(ty_ident, variant);
        let doc = format!("The payload of [`{ty_ident}::{variant}`], `()` when it carries none.");
        items.push(quote!(#[doc = #doc] #vis type #payload = #written;));

        let mut converter = Converter::default();
        let inject = converter.injection(&declared, index);
        let abst = converter.abst_alternative(&ty, &nested);
        let made = converter.compose(abst, inject);
        items.push(morphism(vis, &names::variant(ty_ident, variant), &[], object, &ty, &converter, &made.expr));
    }

    // Taking the enum to its alternatives in alphabetical order: `repr`, then each declared
    // alternative injected where it sorts.
    let mut converter = Converter::default();
    let mut branches: Vec<_> = (0..variants.len())
        .map(|index| {
            let at = alphabetical.iter().position(|&i| i == index).expect("every variant sorts somewhere");
            converter.injection(&sorted, at)
        })
        .collect();
    let last = branches.pop().expect("two variants or more");
    let reorder = branches.into_iter().rev().fold(last, |acc, branch| converter.join(branch, acc));
    let repr = converter.repr_alternative(&ty, &nested);
    let alternatives = converter.compose(reorder, repr);
    let sorted_sum = Object::sum(sorted);
    items.push(morphism(vis, &names::alternatives(ty_ident), &[], &ty, &sorted_sum, &converter, &alternatives.expr));

    Ok(quote! {
        #enumeration

        #(#items)*
    })
}

/// The `Ok` trait and the extension answering the morphism `name` from `src` to `tgt`.
fn morphism(
    vis: &Visibility,
    name: &Ident,
    params: &[&Ident],
    src: &Object,
    tgt: &Object,
    converter: &Converter,
    expr: &TokenStream,
) -> TokenStream {
    let (ok, ext) = (names::ok(name), names::ext(name));
    let classes: Vec<TokenStream> = converter.bounds(expr, &[src, tgt]);
    let supertraits: Vec<TokenStream> = classes.iter().map(|class| as_self(class.clone())).collect();
    let ok_doc = format!("The operations the morphism `{name}` uses, at the objects it uses them: concat's `Ok`.");
    let doc = format!("The morphism `{name}`, in whichever category answers [`{ok}`].");
    let ext_doc = format!("Gives every category the morphism `{name}`.");

    quote! {
        #[doc = #ok_doc]
        #vis trait #ok<#(#params),*>: ::aluxcat_category::Category #(+ #supertraits)* {}

        impl<This, #(#params),*> #ok<#(#params),*> for This
        where
            This: ::aluxcat_category::Category #(+ #classes)*,
        {
        }

        #[::alux_ext::ext(name = #ext)]
        #[doc = #ext_doc]
        #vis impl<This> This
        where
            This: ::aluxcat_category::Category,
        {
            #[doc = #doc]
            fn #name<#(#params),*>(&self) -> <This as ::aluxcat_category::Category>::Hom<#src, #tgt>
            where
                This: #ok<#(#params),*>,
            {
                #expr
            }
        }
    }
}

/// A bound written over `This`, rewritten over `Self` for a supertrait.
fn as_self(tokens: TokenStream) -> TokenStream {
    tokens
        .into_iter()
        .map(|tree| match tree {
            TokenTree::Ident(ident) if ident == "This" => TokenTree::Ident(Ident::new("Self", Span::call_site())),
            TokenTree::Group(group) => {
                let mut rewritten = Group::new(group.delimiter(), as_self(group.stream()));
                rewritten.set_span(group.span());
                TokenTree::Group(rewritten)
            }
            other => other,
        })
        .collect()
}
