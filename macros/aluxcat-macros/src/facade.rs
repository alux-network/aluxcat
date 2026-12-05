//! Renames the crates an expansion names to their places in the `aluxcat` facade.

use proc_macro2::{Group, Ident, Punct, Spacing, TokenStream, TokenTree};

/// The facade module a crate's root path becomes: `::aluxcat_category` is `::aluxcat::category`, and
/// `::alux_ext` is `::aluxcat::alux_ext`.
fn module(krate: &str) -> Option<&str> {
    match krate {
        "alux_ext" => Some("alux_ext"),
        _ => krate.strip_prefix("aluxcat_"),
    }
}

/// Rewrites every `::crate` path in `tokens` to `::aluxcat::module`.
pub(crate) fn through_facade(tokens: TokenStream) -> TokenStream {
    let mut out = Vec::new();
    let mut trees = tokens.into_iter().peekable();
    while let Some(tree) = trees.next() {
        match tree {
            TokenTree::Group(group) => {
                let mut rewritten = Group::new(group.delimiter(), through_facade(group.stream()));
                rewritten.set_span(group.span());
                out.push(TokenTree::Group(rewritten));
            }
            TokenTree::Punct(colon) if colon.as_char() == ':' && colon.spacing() == Spacing::Joint => {
                out.push(TokenTree::Punct(colon));
                let Some(second) = trees.next() else { break };
                let is_path_sep = matches!(&second, TokenTree::Punct(p) if p.as_char() == ':');
                out.push(second);
                // The crates' names are only ever path roots, so `::` before one is its root.
                if is_path_sep
                    && let Some(TokenTree::Ident(krate)) = trees.peek()
                    && let Some(module) = module(&krate.to_string())
                {
                    let span = krate.span();
                    let module = Ident::new(module, span);
                    trees.next();
                    out.push(TokenTree::Ident(Ident::new("aluxcat", span)));
                    out.push(TokenTree::Punct(Punct::new(':', Spacing::Joint)));
                    out.push(TokenTree::Punct(Punct::new(':', Spacing::Alone)));
                    out.push(TokenTree::Ident(module));
                }
            }
            other => out.push(other),
        }
    }
    out.into_iter().collect()
}
