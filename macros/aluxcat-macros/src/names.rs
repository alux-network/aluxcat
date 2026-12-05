//! The names a `#[cat]` function's generated items go by, so a call can find them.

use proc_macro2::Ident;
use quote::format_ident;

fn camel(function: &Ident) -> String {
    function
        .to_string()
        .split('_')
        .filter(|word| !word.is_empty())
        .map(|word| word[..1].to_uppercase() + &word[1..])
        .collect()
}

/// The extension answering the morphism: `square_plus` is `SquarePlusCat`.
pub(crate) fn ext(function: &Ident) -> Ident {
    format_ident!("{}Cat", camel(function))
}

/// The operations the morphism needs, as one trait: `square_plus` is `SquarePlusOk`.
pub(crate) fn ok(function: &Ident) -> Ident {
    format_ident!("{}Ok", camel(function))
}

pub(crate) fn snake(ty: &Ident) -> String {
    let mut snake = String::new();
    for (i, c) in ty.to_string().chars().enumerate() {
        if c.is_uppercase() {
            if i > 0 {
                snake.push('_');
            }
            snake.extend(c.to_lowercase());
        } else {
            snake.push(c);
        }
    }
    snake
}

/// The morphism reading `field` of the struct `ty`: `Point`'s `x` is `point_x`.
pub(crate) fn getter(ty: &Ident, field: &Ident) -> Ident {
    format_ident!("{}_{}", snake(ty), field)
}

/// The morphism making the struct `ty` from its fields, by name: `Point`'s is `point_new`.
pub(crate) fn constructor(ty: &Ident) -> Ident {
    format_ident!("{}_new", snake(ty))
}

/// The type of `field` of the struct `ty`, named for a caller that reads it: `PointXField`.
pub(crate) fn field_type(ty: &Ident, field: &Ident) -> Ident {
    format_ident!("{}{}Field", ty, camel(field))
}

/// The morphism making the enum `ty` from the payload of `variant`: `Signal::Level` is `signal_level`.
pub(crate) fn variant(ty: &Ident, variant: &Ident) -> Ident {
    format_ident!("{}_{}", snake(ty), snake(variant))
}

/// The morphism taking the enum `ty` to its alternatives, in alphabetical order: `signal_alternatives`.
pub(crate) fn alternatives(ty: &Ident) -> Ident {
    format_ident!("{}_alternatives", snake(ty))
}

/// The type of `variant`'s payload, `()` for a variant with none: `SignalLevelPayload`.
pub(crate) fn payload_type(ty: &Ident, variant: &Ident) -> Ident {
    format_ident!("{}{}Payload", ty, variant)
}
