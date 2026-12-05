//! Compiling Rust functions to categories: [`macro@cat`] converts a function to its morphism over the aluxcat
//! algebras, as concat's plugin converts a Haskell function for `toCcc`.

mod convert;
mod expand;
mod facade;
mod names;
mod object;

use proc_macro::TokenStream;

/// Converts a function to its morphism in every category, beside the function itself.
///
/// `#[cat] fn square_plus(x: f64, y: f64) -> f64 { x * x + y }` keeps `square_plus` as it is and
/// adds the extension `SquarePlusCat` with the method `square_plus(&self)`, answering the morphism
/// from the parameters' product to the result. Its `where` clause states exactly the operations the
/// body uses, at the objects it uses them.
#[proc_macro_attribute]
pub fn cat(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand::cat(attr.into(), item.into()).unwrap_or_else(syn::Error::into_compile_error).into()
}

/// `cat` as the `aluxcat` facade re-exports it: the same conversion, naming every crate it uses
/// through `::aluxcat`, so a caller depends on the facade alone.
#[doc(hidden)]
#[proc_macro_attribute]
pub fn cat_via_facade(attr: TokenStream, item: TokenStream) -> TokenStream {
    expand::cat(attr.into(), item.into()).map_or_else(syn::Error::into_compile_error, facade::through_facade).into()
}
