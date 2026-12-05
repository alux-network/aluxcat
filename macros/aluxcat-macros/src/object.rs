//! The objects of a converted term, as the types the generated code names them by.

use proc_macro2::TokenStream;
use quote::{ToTokens, quote};
use syn::Type;

/// An object of the category a term is converted into.
#[derive(Clone)]
pub(crate) enum Object {
    /// A Rust type, admitted as it is.
    Rust(Box<Type>),
    /// The carrier's truth values, which Rust's `bool` stands for.
    Bool,
    /// The carrier's product.
    Prod(Box<Object>, Box<Object>),
    /// The carrier's product, as the components after the first of a tuple of three or more: a
    /// tuple's `.1` of `(a, b, c)` is `b`, while of `(a, (b, c))` it is the pair.
    Rest(Box<Object>, Box<Object>),
    /// The carrier's coproduct.
    Coprod(Box<Object>, Box<Object>),
    /// The carrier's array of a known length.
    Arr(Box<Object>, usize),
    /// The carrier's exponential.
    Exp(Box<Object>, Box<Object>),
}

impl Object {
    /// Reads a Rust type: `bool` is the carrier's truth values and a tuple is its product, nested to
    /// the right.
    pub(crate) fn of(ty: &Type) -> syn::Result<Object> {
        match ty {
            Type::Paren(inner) => Object::of(&inner.elem),
            Type::Path(path) if path.qself.is_none() && path.path.is_ident("bool") => Ok(Object::Bool),
            Type::Tuple(tuple) if tuple.elems.len() >= 2 => {
                let objects = tuple.elems.iter().map(Object::of).collect::<syn::Result<Vec<_>>>()?;
                Ok(Object::product(objects))
            }
            Type::Array(array) => {
                let syn::Expr::Lit(syn::ExprLit { lit: syn::Lit::Int(len), .. }) = &array.len else {
                    return Err(syn::Error::new_spanned(&array.len, "#[cat]: an array's length is a literal"));
                };
                Ok(Object::Arr(Box::new(Object::of(&array.elem)?), len.base10_parse()?))
            }
            Type::Tuple(_) => {
                Err(syn::Error::new_spanned(ty, "#[cat]: a tuple of fewer than two is not an object yet"))
            }
            _ => Ok(Object::Rust(Box::new(ty.clone()))),
        }
    }

    /// Whether the object is one of Rust's integer types, on which `/` truncates.
    pub(crate) fn is_integer(&self) -> bool {
        const INTEGERS: [&str; 12] =
            ["i8", "i16", "i32", "i64", "i128", "isize", "u8", "u16", "u32", "u64", "u128", "usize"];
        matches!(self, Object::Rust(ty) if matches!(&**ty, Type::Path(path)
            if path.qself.is_none() && path.path.get_ident().is_some_and(|name| INTEGERS.iter().any(|i| name == i))))
    }

    /// The right-nested product of `objects`, which holds at least one.
    pub(crate) fn product(mut objects: Vec<Object>) -> Object {
        let last = objects.pop().expect("a product of at least one object");
        let nested = objects.into_iter().rev().fold(last, |acc, object| Object::Rest(Box::new(object), Box::new(acc)));
        match nested {
            Object::Rest(a, b) => Object::Prod(a, b),
            single => single,
        }
    }

    /// The right-nested coproduct of `objects`, which holds at least one.
    pub(crate) fn sum(mut objects: Vec<Object>) -> Object {
        let last = objects.pop().expect("a coproduct of at least one object");
        objects.into_iter().rev().fold(last, |acc, object| Object::Coprod(Box::new(object), Box::new(acc)))
    }

    pub(crate) fn prod(left: Object, right: Object) -> Object {
        Object::Prod(Box::new(left), Box::new(right))
    }

    /// Whether two objects can be one: alike in structure, where two Rust types may be one type by
    /// an alias, which rustc settles.
    pub(crate) fn fits(&self, other: &Object) -> bool {
        match (self, other) {
            (Object::Rust(_), Object::Rust(_)) | (Object::Bool, Object::Bool) => true,
            (Object::Prod(a, b) | Object::Rest(a, b), Object::Prod(c, d) | Object::Rest(c, d))
            | (Object::Coprod(a, b), Object::Coprod(c, d))
            | (Object::Exp(a, b), Object::Exp(c, d)) => a.fits(c) && b.fits(d),
            (Object::Arr(a, n), Object::Arr(b, m)) => n == m && a.fits(b),
            _ => false,
        }
    }

    /// Whether two objects are named alike.
    pub(crate) fn same(&self, other: &Object) -> bool {
        self.to_token_stream().to_string() == other.to_token_stream().to_string()
    }
}

impl ToTokens for Object {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        tokens.extend(match self {
            Object::Rust(ty) => quote!(#ty),
            Object::Bool => quote!(<This as ::aluxcat_num::Boolean>::Bool),
            Object::Prod(a, b) | Object::Rest(a, b) => quote!(<This as ::aluxcat_category::Cartesian>::Prod<#a, #b>),
            Object::Coprod(a, b) => quote!(<This as ::aluxcat_category::Cocartesian>::Coprod<#a, #b>),
            Object::Arr(a, n) => {
                let n = proc_macro2::Literal::usize_unsuffixed(*n);
                quote!(<This as ::aluxcat_array::Indexed>::Arr<#a, #n>)
            }
            Object::Exp(a, b) => quote!(<This as ::aluxcat_category::Closed>::Exp<#a, #b>),
        });
    }
}
