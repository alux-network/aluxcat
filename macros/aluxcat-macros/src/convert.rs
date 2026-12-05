//! Conal Elliott's conversion of a function body to a morphism, over an environment of variables.
//!
//! A body is converted against the environment its variables live in, which is a product. A
//! variable is the projection that reaches it, `let` extends the environment, an operator is its
//! primitive after the fork of its operands, a closure is `curry` of its body over the environment
//! extended with its parameter, and applying one is `apply` after the fork of it and its argument.

use crate::names;
use crate::object::Object;
use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};
use std::collections::BTreeMap;
use syn::spanned::Spanned;
use syn::{BinOp, Block, Expr, ExprLit, Ident, Lit, Pat, Stmt, Type, UnOp};

/// A morphism of the converted term, with the objects it relates.
#[derive(Clone)]
pub(crate) struct Morph {
    pub(crate) src: Object,
    pub(crate) tgt: Object,
    pub(crate) expr: TokenStream,
    /// Which structural morphism it is, for the rewrites concat's `AltCat` applies.
    kind: Kind,
}

/// The structural morphisms the converter simplifies: `id ∘ f = f ∘ id = f`, `exl △ exr = id`, and
/// `exl ∘ (f △ g) = f`, `exr ∘ (f △ g) = g`, through compositions ending in a projection.
#[derive(Clone)]
enum Kind {
    Id,
    Exl,
    Exr,
    /// `f △ g`, by its parts.
    Fork(Box<Morph>, Box<Morph>),
    /// `g ∘ f`, by its parts.
    Compose(Box<Morph>, Box<Morph>),
    Other,
}

impl Morph {
    fn new(src: Object, tgt: Object, expr: TokenStream) -> Morph {
        Morph { src, tgt, expr, kind: Kind::Other }
    }
}

/// Where a body's variables live: one variable, or the product of two environments.
#[derive(Clone)]
pub(crate) enum Env {
    Var(Ident, Object),
    Pair(Box<Env>, Box<Env>),
    /// A closure bound by `let` over `inner`, inlined where it is applied, as concat's plugin
    /// beta-reduces. It adds nothing to the environment's object; `defining` is where its free
    /// variables live, a prefix of `inner`.
    Inline {
        inner: Box<Env>,
        name: Ident,
        closure: Box<syn::ExprClosure>,
        defining: Box<Env>,
    },
}

impl Env {
    /// The environment of `vars`, nested to the right as their product is.
    pub(crate) fn of(mut vars: Vec<(Ident, Object)>) -> Env {
        let (name, object) = vars.pop().expect("an environment of at least one variable");
        vars.into_iter().rev().fold(Env::Var(name, object), |acc, (name, object)| {
            Env::Pair(Box::new(Env::Var(name, object)), Box::new(acc))
        })
    }

    pub(crate) fn object(&self) -> Object {
        match self {
            Env::Var(_, object) => object.clone(),
            Env::Pair(left, right) => Object::prod(left.object(), right.object()),
            Env::Inline { inner, .. } => inner.object(),
        }
    }

    /// How deep the environment is along the spine `let` extends.
    fn depth(&self) -> usize {
        match self {
            Env::Var(..) => 1,
            Env::Pair(left, _) => left.depth() + 1,
            Env::Inline { inner, .. } => inner.depth() + 1,
        }
    }

    fn binds(&self, name: &Ident) -> bool {
        match self {
            Env::Var(bound, _) => bound == name,
            Env::Pair(left, right) => left.binds(name) || right.binds(name),
            Env::Inline { inner, name: bound, .. } => bound == name || inner.binds(name),
        }
    }

    fn extend(self, name: Ident, object: Object) -> Env {
        Env::Pair(Box::new(self), Box::new(Env::Var(name, object)))
    }
}

/// Converts expressions, recording each operation it uses at the objects it uses it.
#[derive(Default)]
pub(crate) struct Converter {
    bounds: BTreeMap<String, TokenStream>,
    calls: BTreeMap<String, TokenStream>,
    /// The index variables of the `from_fn` closures being unrolled, each at its component.
    indices: Vec<(Ident, usize)>,
}

type Result<T> = syn::Result<T>;

fn error(spanned: &impl Spanned, message: &str) -> syn::Error {
    syn::Error::new(spanned.span(), format!("#[cat]: {message}"))
}

impl Converter {
    /// The operations `expr` uses, each as the trait `This` answers it by: those whose call is in it,
    /// so an operation whose morphism a rewrite dropped (`id ∘ f = f`) is not required, and every
    /// converted function called.
    ///
    /// The classes owning the objects named in the morphism's type or in those operations are
    /// required too, since an operation that implied one may be the one dropped.
    pub(crate) fn bounds(&self, expr: &TokenStream, objects: &[&Object]) -> Vec<TokenStream> {
        let compact = |tokens: &str| tokens.split_whitespace().collect::<String>();
        let written = compact(&expr.to_string());
        let mut kept: Vec<TokenStream> = self
            .bounds
            .iter()
            .filter(|(class, _)| written.contains(&format!("<Thisas{}>", compact(class))))
            .map(|(_, bound)| bound.clone())
            .chain(self.calls.values().cloned())
            .collect();
        let mut named = kept.iter().map(ToString::to_string).collect::<String>();
        named.extend(objects.iter().map(|object| object.to_token_stream().to_string()));
        let named = compact(&named);
        for (owner, class) in [
            ("Cartesian>::Prod", quote!(::aluxcat_category::Cartesian)),
            ("Cocartesian>::Coprod", quote!(::aluxcat_category::Cocartesian)),
            ("Closed>::Exp", quote!(::aluxcat_category::Closed)),
            ("Indexed>::Arr", quote!(::aluxcat_array::Indexed)),
            ("Boolean>::Bool", quote!(::aluxcat_num::Boolean)),
        ] {
            if named.contains(owner) {
                kept.push(class);
            }
        }
        kept
    }

    fn bound(&mut self, class: TokenStream) {
        self.bounds.insert(class.to_string(), class);
    }

    /// Uses the operation `class::method` of `This` at `args`.
    fn op(&mut self, class: &TokenStream, method: &str, args: &[TokenStream]) -> TokenStream {
        let method = Ident::new(method, Span::call_site());
        self.bound(class.clone());
        quote!(<This as #class>::#method(self #(, #args)*))
    }

    fn id(&mut self, a: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_category::Identity<#a>), "id", &[]);
        Morph { kind: Kind::Id, ..Morph::new(a.clone(), a.clone(), expr) }
    }

    /// `g ∘ f`.
    pub(crate) fn compose(&mut self, g: Morph, f: Morph) -> Morph {
        match (&g.kind, &f.kind) {
            (Kind::Id, _) => return f,
            (_, Kind::Id) => return g,
            (Kind::Exl, Kind::Fork(left, _)) => return (**left).clone(),
            (Kind::Exr, Kind::Fork(_, right)) => return (**right).clone(),
            // `(h ∘ p) ∘ (f △ g)`, `p` a projection: `h ∘ (p ∘ (f △ g))`, which `p` reduces.
            (Kind::Compose(h, p), Kind::Fork(..)) if matches!(p.kind, Kind::Exl | Kind::Exr) => {
                let (h, p) = ((**h).clone(), (**p).clone());
                let reduced = self.compose(p, f);
                return self.compose(h, reduced);
            }
            _ => {}
        }
        let (a, b, c) = (&f.src, &f.tgt, &g.tgt);
        let (ge, fe) = (&g.expr, &f.expr);
        let expr = self.op(&quote!(::aluxcat_category::Compose<#a, #b, #c>), "compose", &[quote!(#ge), quote!(#fe)]);
        let (src, tgt) = (f.src.clone(), g.tgt.clone());
        Morph { kind: Kind::Compose(Box::new(g), Box::new(f)), ..Morph::new(src, tgt, expr) }
    }

    fn exl(&mut self, a: &Object, b: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_category::Exl<#a, #b>), "exl", &[]);
        Morph { kind: Kind::Exl, ..Morph::new(Object::prod(a.clone(), b.clone()), a.clone(), expr) }
    }

    fn exr(&mut self, a: &Object, b: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_category::Exr<#a, #b>), "exr", &[]);
        Morph { kind: Kind::Exr, ..Morph::new(Object::prod(a.clone(), b.clone()), b.clone(), expr) }
    }

    /// `f △ g`.
    fn fork(&mut self, f: Morph, g: Morph) -> Morph {
        if matches!((&f.kind, &g.kind), (Kind::Exl, Kind::Exr)) && f.src.same(&g.src) {
            return self.id(&f.src);
        }
        let (a, c, d) = (f.src.clone(), f.tgt.clone(), g.tgt.clone());
        let (fe, ge) = (f.expr.clone(), g.expr.clone());
        let expr = self.op(&quote!(::aluxcat_category::Fork<#a, #c, #d>), "fork", &[fe, ge]);
        Morph { kind: Kind::Fork(Box::new(f), Box::new(g)), ..Morph::new(a, Object::prod(c, d), expr) }
    }

    fn constant(&mut self, src: &Object, tgt: &Object, value: TokenStream) -> Morph {
        let expr = self.op(&quote!(::aluxcat_category::Constant<#src, #tgt>), "constant", &[value]);
        Morph::new(src.clone(), tgt.clone(), expr)
    }

    /// A primitive at `class`, from `src` to `tgt`, after `arg`.
    fn prim(&mut self, class: &TokenStream, method: &str, src: Object, tgt: Object, arg: Morph) -> Morph {
        let expr = self.op(class, method, &[]);
        self.compose(Morph::new(src, tgt, expr), arg)
    }

    /// Converts a function body against `env`, to the morphism from the environment's object.
    pub(crate) fn block(&mut self, env: &Env, block: &Block, expected: Option<&Object>) -> Result<Morph> {
        self.stmts(env, &block.stmts, expected, block)
    }

    fn stmts(&mut self, env: &Env, stmts: &[Stmt], expected: Option<&Object>, whole: &impl Spanned) -> Result<Morph> {
        match stmts {
            [] => Err(error(whole, "a body must end with an expression")),
            [Stmt::Expr(expr, None)] => self.expr(env, expr, expected),
            [Stmt::Local(local), rest @ ..] => {
                let (name, annotated) = binder(&local.pat)?;
                let init = local.init.as_ref().ok_or_else(|| error(local, "a `let` must bind a value"))?;
                if init.diverge.is_some() {
                    return Err(error(local, "`let … else` is not converted"));
                }
                if let (Expr::Closure(closure), None) = (&*init.expr, &annotated) {
                    let inline = Env::Inline {
                        inner: Box::new(env.clone()),
                        name,
                        closure: Box::new(closure.clone()),
                        defining: Box::new(env.clone()),
                    };
                    return self.stmts(&inline, rest, expected, whole);
                }
                let annotated = annotated.map(|ty| Object::of(&ty)).transpose()?;
                let value = self.expr(env, &init.expr, annotated.as_ref())?;
                // `let x = e; body` is `body ∘ (id △ e)`, over the environment extended with `x`.
                let extended = env.clone().extend(name, value.tgt.clone());
                let body = self.stmts(&extended, rest, expected, whole)?;
                let id = self.id(&env.object());
                let with_value = self.fork(id, value);
                Ok(self.compose(body, with_value))
            }
            [other, ..] => Err(error(other, "only `let` statements and a final expression are converted")),
        }
    }

    fn expr(&mut self, env: &Env, expr: &Expr, expected: Option<&Object>) -> Result<Morph> {
        match expr {
            Expr::Paren(inner) => self.expr(env, &inner.expr, expected),
            Expr::Group(inner) => self.expr(env, &inner.expr, expected),
            Expr::Block(block) => self.block(env, &block.block, expected),
            Expr::Path(path)
                if is_constant(&path.path) && path.path.get_ident().is_none_or(|name| !env.binds(name)) =>
            {
                let tgt = expected.ok_or_else(|| {
                    error(path, "the type of this constant is not known; bind it with `let c: T = …;`")
                })?;
                Ok(self.constant(&env.object(), tgt, quote!(#path)))
            }
            Expr::Path(path) if path.qself.is_none() && path.path.get_ident().is_some() => {
                let name = path.path.get_ident().expect("checked above");
                self.var(env, name)?.ok_or_else(|| error(name, "only the function's own variables are converted"))
            }
            Expr::Lit(lit) => self.literal(env, lit, expected),
            Expr::Unary(unary) => match unary.op {
                UnOp::Neg(_) => {
                    let arg = self.expr(env, &unary.expr, expected)?;
                    let a = arg.tgt.clone();
                    Ok(self.prim(&quote!(::aluxcat_num::Num<#a>), "negate", a.clone(), a, arg))
                }
                UnOp::Not(_) => {
                    let arg = self.expr(env, &unary.expr, Some(&Object::Bool))?;
                    Ok(self.prim(&quote!(::aluxcat_num::Logic), "not", Object::Bool, Object::Bool, arg))
                }
                _ => Err(error(unary, "this unary operator is not converted")),
            },
            Expr::Binary(binary) => self.binary(env, binary, expected),
            Expr::Cast(cast) => {
                let b = Object::of(&cast.ty)?;
                let arg = self.expr(env, &cast.expr, None)?;
                let a = arg.tgt.clone();
                Ok(self.prim(&quote!(::aluxcat_num::Convert<#a, #b>), "convert", a, b, arg))
            }
            Expr::If(if_) => {
                let cond = self.expr(env, &if_.cond, Some(&Object::Bool))?;
                let then = self.block(env, &if_.then_branch, expected)?;
                let (_, otherwise) = if_.else_branch.as_ref().ok_or_else(|| error(if_, "an `if` needs an `else`"))?;
                let otherwise = self.expr(env, otherwise, Some(&then.tgt))?;
                let a = then.tgt.clone();
                let branches = self.fork(then, otherwise);
                let chosen = self.fork(cond, branches);
                let src = chosen.tgt.clone();
                Ok(self.prim(&quote!(::aluxcat_num::Conditional<#a>), "if_then_else", src, a, chosen))
            }
            Expr::Tuple(tuple) if tuple.elems.len() >= 2 => {
                let expected = expected.and_then(components);
                let mut parts = Vec::new();
                for (i, elem) in tuple.elems.iter().enumerate() {
                    parts.push(self.expr(env, elem, expected.as_ref().and_then(|e| e.get(i)))?);
                }
                let last = parts.pop().expect("a tuple of at least two");
                Ok(parts.into_iter().rev().fold(last, |acc, part| self.fork(part, acc)))
            }
            Expr::Field(field) => {
                let base = self.expr(env, &field.base, None)?;
                match &field.member {
                    syn::Member::Unnamed(index) => self.component(base, index.index as usize, field),
                    syn::Member::Named(name) => self.field(base, name, expected, field),
                }
            }
            Expr::Struct(literal) => self.literal_struct(env, literal),
            Expr::Closure(closure) => self.closure(env, closure),
            Expr::Call(call) if is_from_fn(&call.func) => self.tabulated(env, call, expected),
            Expr::Call(call) if is_variant(&call.func) => {
                let Expr::Path(path) = &*call.func else { unreachable!("checked by is_variant") };
                let args: Vec<&Expr> = call.args.iter().collect();
                let [arg] = args.as_slice() else {
                    return Err(error(call, "a variant carries one value"));
                };
                self.variant(env, &path.path, Some(arg))
            }
            Expr::Call(call) if inlined(env, &call.func).is_some() => self.inline_call(env, call, expected),
            Expr::Call(call) if is_converted_call(env, &call.func) => self.converted_call(env, call, expected),
            Expr::Path(path) if is_variant(expr) => self.variant(env, &path.path, None),
            Expr::Match(matched) => self.match_(env, matched, expected),
            Expr::Array(array) => self.array_literal(env, array, expected),
            Expr::Index(indexed) => self.index(env, indexed),
            Expr::Call(call) => {
                let fun = self.expr(env, &call.func, None)?;
                let Object::Exp(a, b) = fun.tgt.clone() else {
                    return Err(error(&call.func, "only closures bound in the body are applied"));
                };
                let args: Vec<&Expr> = call.args.iter().collect();
                let [arg] = args.as_slice() else {
                    return Err(error(call, "a closure is applied to one argument; pass a tuple for several"));
                };
                let arg = self.expr(env, arg, Some(&a))?;
                let pair = self.fork(fun, arg);
                let src = pair.tgt.clone();
                let apply = self.op(&quote!(::aluxcat_category::Apply<#a, #b>), "apply", &[]);
                Ok(self.compose(Morph::new(src, (*b).clone(), apply), pair))
            }
            Expr::MethodCall(call) => self.method(env, call, expected),
            other => Err(error(other, "this expression is not converted")),
        }
    }

    /// A call of another `#[cat]` function: its morphism after the fork of the arguments, admitted
    /// by its `Ok` trait.
    fn converted_call(&mut self, env: &Env, call: &syn::ExprCall, expected: Option<&Object>) -> Result<Morph> {
        let Expr::Path(path) = &*call.func else { unreachable!("checked by is_converted_call") };
        let tgt = expected
            .cloned()
            .ok_or_else(|| error(call, "the result type of a call is not known; bind it with `let v: T = f(…);`"))?;
        let mut segments = path.path.segments.clone();
        let last = segments.pop().expect("a path has a segment");
        let prefix = segments.iter().map(|segment| quote!(#segment ::)).collect::<TokenStream>();
        let args = match &last.arguments {
            syn::PathArguments::AngleBracketed(angle) => {
                let args = &angle.args;
                quote!(<#args>)
            }
            syn::PathArguments::None => quote!(),
            syn::PathArguments::Parenthesized(_) => return Err(error(&last, "a call names a function")),
        };
        let args_exprs: Vec<&Expr> = call.args.iter().collect();
        if args_exprs.is_empty() {
            return Err(error(call, "a converted function takes at least one argument"));
        }
        let mut parts = Vec::new();
        for arg in args_exprs {
            parts.push(self.expr(env, arg, None)?);
        }
        Ok(self.call(&prefix, &last.ident, &args, parts, tgt))
    }

    /// The morphism of the converted function `prefix::function`, after the fork of `parts`, admitted
    /// by its `Ok` trait.
    fn call(
        &mut self,
        prefix: &TokenStream,
        function: &Ident,
        args: &TokenStream,
        mut parts: Vec<Morph>,
        tgt: Object,
    ) -> Morph {
        let (ok, ext) = (names::ok(function), names::ext(function));
        let last_part = parts.pop().expect("at least one argument");
        let argument = parts.into_iter().rev().fold(last_part, |acc, part| self.fork(part, acc));
        let call = quote!(#prefix #ok #args);
        self.calls.insert(call.to_string(), call);
        let turbofish = if args.is_empty() { quote!() } else { quote!(:: #args) };
        let expr = quote!(<This as #prefix #ext<This>>::#function #turbofish (self));
        let src = argument.tgt.clone();
        self.compose(Morph::new(src, tgt, expr), argument)
    }

    /// `p.field` of a `#[cat]` struct: the field's getter after `p`.
    fn field(&mut self, base: Morph, field: &Ident, expected: Option<&Object>, at: &impl Spanned) -> Result<Morph> {
        let Some((prefix, ty)) = struct_path(&base.tgt) else {
            return Err(error(at, "a named field is read from a `#[cat]` struct, given by its type"));
        };
        let getter = names::getter(&ty, field);
        let tgt = if let Some(object) = expected {
            object.clone()
        } else {
            let alias = names::field_type(&ty, field);
            Object::of(&syn::parse_quote!(#prefix #alias))?
        };
        Ok(self.call(&prefix, &getter, &quote!(), vec![base], tgt))
    }

    /// `Ty { a: …, b: … }` of a `#[cat]` struct: its constructor after the fields, by name.
    fn literal_struct(&mut self, env: &Env, literal: &syn::ExprStruct) -> Result<Morph> {
        if literal.qself.is_some() || literal.rest.is_some() {
            return Err(error(literal, "a struct literal states every field, and nothing else"));
        }
        let mut fields = Vec::new();
        for value in &literal.fields {
            let syn::Member::Named(name) = &value.member else {
                return Err(error(value, "a converted struct names its fields"));
            };
            fields.push((name.clone(), &value.expr));
        }
        fields.sort_by_key(|(name, _)| name.to_string());
        let path = &literal.path;
        let tgt = Object::of(&syn::parse_quote!(#path))?;
        let (prefix, ty) = struct_path(&tgt).ok_or_else(|| error(path, "a struct is named by its path"))?;
        let mut parts = Vec::new();
        for (name, expr) in fields {
            let field = names::field_type(&ty, &name);
            let declared = Object::of(&syn::parse_quote!(#prefix #field))?;
            parts.push(self.expr(env, expr, Some(&declared))?);
        }
        Ok(self.call(&prefix, &names::constructor(&ty), &quote!(), parts, tgt))
    }

    pub(crate) fn inl(&mut self, a: &Object, b: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_category::Inl<#a, #b>), "inl", &[]);
        Morph::new(a.clone(), Object::Coprod(Box::new(a.clone()), Box::new(b.clone())), expr)
    }

    pub(crate) fn inr(&mut self, a: &Object, b: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_category::Inr<#a, #b>), "inr", &[]);
        Morph::new(b.clone(), Object::Coprod(Box::new(a.clone()), Box::new(b.clone())), expr)
    }

    /// `f ▽ g`.
    pub(crate) fn join(&mut self, f: Morph, g: Morph) -> Morph {
        let (Morph { src: a, tgt: c, expr: fe, .. }, Morph { src: b, expr: ge, .. }) = (f, g);
        let expr = self.op(&quote!(::aluxcat_category::Join<#a, #b, #c>), "join", &[fe, ge]);
        Morph::new(Object::Coprod(Box::new(a), Box::new(b)), c, expr)
    }

    /// `distl`: `A × (U + V)` as `(A × U) + (A × V)`.
    fn distl(&mut self, a: &Object, u: &Object, v: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_category::Distl<#a, #u, #v>), "distl", &[]);
        let src = Object::prod(a.clone(), Object::Coprod(Box::new(u.clone()), Box::new(v.clone())));
        let tgt =
            Object::Coprod(Box::new(Object::prod(a.clone(), u.clone())), Box::new(Object::prod(a.clone(), v.clone())));
        Morph::new(src, tgt, expr)
    }

    /// The injection of the `index`th of `objects` into their right-nested coproduct.
    pub(crate) fn injection(&mut self, objects: &[Object], index: usize) -> Morph {
        if objects.len() == 1 {
            return self.id(&objects[0]);
        }
        let rest = Object::sum(objects[1..].to_vec());
        if index == 0 {
            self.inl(&objects[0], &rest)
        } else {
            let inner = self.injection(&objects[1..], index - 1);
            let inr = self.inr(&objects[0], &rest);
            self.compose(inr, inner)
        }
    }

    /// `()` as a constant from `src`, the payload of a variant with none.
    pub(crate) fn unit_from(&mut self, src: &Object) -> Morph {
        let unit = Object::Rust(Box::new(syn::parse_quote!(())));
        self.constant(src, &unit, quote!(()))
    }

    /// `Ty::Variant` or `Ty::Variant(e)` of a `#[cat]` enum: the variant's constructor after the payload.
    fn variant(&mut self, env: &Env, path: &syn::Path, payload: Option<&Expr>) -> Result<Morph> {
        let (prefix, ty, variant) =
            variant_path(path).ok_or_else(|| error(path, "a variant is named as `Enum::Variant`"))?;
        let payload_type = names::payload_type(&ty, &variant);
        let payload_object = Object::of(&syn::parse_quote!(#prefix #payload_type))?;
        let part = match payload {
            Some(expr) => self.expr(env, expr, Some(&payload_object))?,
            None => self.unit_from(&env.object()),
        };
        let tgt = Object::of(&syn::parse_quote!(#prefix #ty))?;
        Ok(self.call(&prefix, &names::variant(&ty, &variant), &quote!(), vec![part], tgt))
    }

    /// `match e { Ty::A(x) => …, Ty::B => … }` over a `#[cat]` enum, naming every variant once:
    /// `(branch_a ▽ (branch_b ▽ …)) ∘ distl… ∘ (id △ alternatives ∘ e)`, as concat converts `case`.
    fn match_(&mut self, env: &Env, matched: &syn::ExprMatch, expected: Option<&Object>) -> Result<Morph> {
        let mut arms = Vec::new();
        let mut enum_path = None;
        for arm in &matched.arms {
            let (path, binder) = match &arm.pat {
                Pat::TupleStruct(tuple) => {
                    let elems: Vec<&Pat> = tuple.elems.iter().collect();
                    let [elem] = elems.as_slice() else {
                        return Err(error(tuple, "a variant carries one value"));
                    };
                    let binder = match elem {
                        Pat::Wild(_) => None,
                        other => Some(binder(other)?.0),
                    };
                    (&tuple.path, binder)
                }
                Pat::Path(path) => (&path.path, None),
                other => {
                    return Err(error(
                        other,
                        "an arm names one variant of a `#[cat]` enum, `Enum::Variant(x)`, with no guard",
                    ));
                }
            };
            let (prefix, ty, variant) =
                variant_path(path).ok_or_else(|| error(path, "a variant is named as `Enum::Variant`"))?;
            enum_path.get_or_insert((prefix, ty));
            arms.push((variant, binder, &*arm.body));
        }
        let (prefix, ty) = enum_path.ok_or_else(|| error(matched, "a converted `match` has arms"))?;
        arms.sort_by_key(|(variant, _, _)| variant.to_string());
        let payloads: Vec<Object> = arms
            .iter()
            .map(|(variant, _, _)| {
                let payload = names::payload_type(&ty, variant);
                Object::of(&syn::parse_quote!(#prefix #payload))
            })
            .collect::<Result<_>>()?;

        let scrutinee = self.expr(env, &matched.expr, None)?;
        let sum = Object::sum(payloads.clone());
        let alternatives = self.call(&prefix, &names::alternatives(&ty), &quote!(), vec![scrutinee], sum);
        let whole = self.id(&env.object());
        let paired = self.fork(whole, alternatives);
        let cases = self.cases(env, &arms, &payloads, expected)?;
        Ok(self.compose(cases, paired))
    }

    /// The case analysis of `arms` over `env × (payloads, nested)`.
    fn cases(
        &mut self,
        env: &Env,
        arms: &[(Ident, Option<Ident>, &Expr)],
        payloads: &[Object],
        expected: Option<&Object>,
    ) -> Result<Morph> {
        let (variant, binder, body) = &arms[0];
        let name =
            binder.clone().unwrap_or_else(|| Ident::new(&format!("__{}", names::snake(variant)), Span::call_site()));
        let extended = env.clone().extend(name, payloads[0].clone());
        let branch = self.expr(&extended, body, expected)?;
        if arms.len() == 1 {
            return Ok(branch);
        }
        let rest = self.cases(env, &arms[1..], &payloads[1..], Some(&branch.tgt))?;
        let joined = self.join(branch, rest);
        let distl = self.distl(&env.object(), &payloads[0], &Object::sum(payloads[1..].to_vec()));
        Ok(self.compose(joined, distl))
    }

    /// `at index`: the component of an array.
    fn project(&mut self, a: &Object, n: usize, index: usize) -> Morph {
        let (len, at) = (proc_macro2::Literal::usize_unsuffixed(n), proc_macro2::Literal::usize_unsuffixed(index));
        let expr = self.op(&quote!(::aluxcat_array::Project<#a, #len>), "project", &[quote!(#at)]);
        Morph::new(Object::Arr(Box::new(a.clone()), n), a.clone(), expr)
    }

    /// `[f₀, …]`: the array of `parts`, from one source.
    fn tabulate(&mut self, parts: Vec<Morph>) -> Morph {
        let (src, b, n) = (parts[0].src.clone(), parts[0].tgt.clone(), parts.len());
        let len = proc_macro2::Literal::usize_unsuffixed(n);
        let exprs = parts.into_iter().map(|part| part.expr);
        let expr = self.op(&quote!(::aluxcat_array::Tabulate<#src, #b, #len>), "tabulate", &[quote!([#(#exprs),*])]);
        Morph::new(src, Object::Arr(Box::new(b), n), expr)
    }

    /// The element type and length of the array `base` answers.
    fn array_of(base: &Morph, at: &impl Spanned) -> Result<(Object, usize)> {
        match &base.tgt {
            Object::Arr(a, n) => Ok(((**a).clone(), *n)),
            _ => Err(error(at, "this is read as an array, `[T; N]`")),
        }
    }

    /// `[e₀, …]`: the tabulation of the elements.
    fn array_literal(&mut self, env: &Env, array: &syn::ExprArray, expected: Option<&Object>) -> Result<Morph> {
        let mut element = match expected {
            Some(Object::Arr(a, _)) => Some((**a).clone()),
            _ => None,
        };
        let mut parts = Vec::new();
        for elem in &array.elems {
            let part = self.expr(env, elem, element.as_ref())?;
            element.get_or_insert_with(|| part.tgt.clone());
            parts.push(part);
        }
        if parts.is_empty() {
            return Err(error(array, "an array literal has elements"));
        }
        Ok(self.tabulate(parts))
    }

    /// `xs[k]`, with `k` a literal or the index of a `from_fn` being unrolled: `at k ∘ xs`.
    fn index(&mut self, env: &Env, indexed: &syn::ExprIndex) -> Result<Morph> {
        let base = self.expr(env, &indexed.expr, None)?;
        let (a, n) = Self::array_of(&base, &indexed.expr)?;
        let at = match &*indexed.index {
            Expr::Lit(ExprLit { lit: Lit::Int(int), .. }) => int.base10_parse::<usize>()?,
            Expr::Path(path) if path.path.get_ident().is_some() => {
                let name = path.path.get_ident().expect("checked");
                self.indices
                    .iter()
                    .rev()
                    .find(|(bound, _)| bound == name)
                    .map(|(_, at)| *at)
                    .ok_or_else(|| error(name, "an index is a literal or a `from_fn` closure's parameter"))?
            }
            other => return Err(error(other, "an index is a literal or a `from_fn` closure's parameter")),
        };
        if at >= n {
            return Err(error(&indexed.index, "the index is past the array's end"));
        }
        let project = self.project(&a, n, at);
        Ok(self.compose(project, base))
    }

    /// `from_fn(|i| e)` of a known length: `[e[i := 0], …]`, unrolled.
    fn tabulated(&mut self, env: &Env, call: &syn::ExprCall, expected: Option<&Object>) -> Result<Morph> {
        let Some(Object::Arr(element, n)) = expected else {
            return Err(error(call, "`from_fn` states its array type beside it: `let xs: [T; N] = from_fn(…)`"));
        };
        let args: Vec<&Expr> = call.args.iter().collect();
        let [Expr::Closure(closure)] = args.as_slice() else {
            return Err(error(call, "`from_fn` takes a closure of the index"));
        };
        let params: Vec<&Pat> = closure.inputs.iter().collect();
        let [param] = params.as_slice() else { return Err(error(closure, "the closure takes the index")) };
        let (index, _) = binder(param)?;
        let mut parts = Vec::new();
        for at in 0..*n {
            self.indices.push((index.clone(), at));
            let part = self.expr(env, &closure.body, Some(element));
            self.indices.pop();
            parts.push(part?);
        }
        Ok(self.tabulate(parts))
    }

    /// `xs.map(|x| e)`: `[e ∘ (id △ at 0 ∘ xs), …]`, each component bound to `x` as `let` binds.
    fn map(&mut self, env: &Env, call: &syn::ExprMethodCall, expected: Option<&Object>) -> Result<Morph> {
        let base = self.expr(env, &call.receiver, None)?;
        let (a, n) = Self::array_of(&base, &call.receiver)?;
        let args: Vec<&Expr> = call.args.iter().collect();
        let [Expr::Closure(closure)] = args.as_slice() else {
            return Err(error(call, "`map` takes a closure"));
        };
        let params: Vec<&Pat> = closure.inputs.iter().collect();
        let [param] = params.as_slice() else { return Err(error(closure, "the closure takes one component")) };
        let (name, _) = binder(param)?;
        let element = match expected {
            Some(Object::Arr(b, _)) => Some((**b).clone()),
            _ => None,
        };
        let extended = env.clone().extend(name, a.clone());
        let mut parts = Vec::new();
        for at in 0..n {
            let body = self.expr(&extended, &closure.body, element.as_ref())?;
            let project = self.project(&a, n, at);
            let component = self.compose(project, base.clone());
            let whole = self.id(&env.object());
            let with = self.fork(whole, component);
            parts.push(self.compose(body, with));
        }
        Ok(self.tabulate(parts))
    }

    /// `xs.into_iter().sum()`: `at 0 + at 1 + …`, unrolled.
    fn sum(&mut self, env: &Env, iterated: &Expr) -> Result<Morph> {
        let base = self.expr(env, iterated, None)?;
        let (a, n) = Self::array_of(&base, iterated)?;
        let mut total: Option<Morph> = None;
        for at in 0..n {
            let project = self.project(&a, n, at);
            let component = self.compose(project, base.clone());
            total = Some(match total {
                None => component,
                Some(sum) => {
                    let pair = self.fork(sum, component);
                    let src = pair.tgt.clone();
                    self.prim(&quote!(::aluxcat_num::Num<#a>), "add", src, a.clone(), pair)
                }
            });
        }
        total.ok_or_else(|| error(iterated, "a sum is of one component at least"))
    }

    /// `feedback initial step`: the machine whose state starts at `initial`, a value of the state's
    /// type, and each step runs `step: A × C → B × C`.
    pub(crate) fn feedback(&mut self, a: &Object, b: &Object, c: &Object, initial: &Expr, step: Morph) -> Morph {
        let step = step.expr;
        let initial = quote!({
            let initial: #c = #initial;
            initial
        });
        let expr = self.op(&quote!(::aluxcat_traced::Feedback<#a, #b, #c>), "feedback", &[initial, step]);
        Morph::new(a.clone(), b.clone(), expr)
    }

    /// `repr`: an enum as its alternative, nested.
    pub(crate) fn repr_alternative(&mut self, ty: &Object, alternatives: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_rep::Alternatives<#ty, #alternatives>), "repr_alternative", &[]);
        Morph::new(ty.clone(), alternatives.clone(), expr)
    }

    /// `abst`: an enum made from its alternative, nested.
    pub(crate) fn abst_alternative(&mut self, ty: &Object, alternatives: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_rep::Alternatives<#ty, #alternatives>), "abst_alternative", &[]);
        Morph::new(alternatives.clone(), ty.clone(), expr)
    }

    /// `repr`: a struct as its fields, nested.
    pub(crate) fn repr_fields(&mut self, ty: &Object, fields: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_rep::Fields<#ty, #fields>), "repr_fields", &[]);
        Morph::new(ty.clone(), fields.clone(), expr)
    }

    /// `abst`: a struct made from its fields, nested.
    pub(crate) fn abst_fields(&mut self, ty: &Object, fields: &Object) -> Morph {
        let expr = self.op(&quote!(::aluxcat_rep::Fields<#ty, #fields>), "abst_fields", &[]);
        Morph::new(fields.clone(), ty.clone(), expr)
    }

    /// The `index`th of `count` components of a right-nested product, after `base`.
    pub(crate) fn nested_component(&mut self, base: Morph, index: usize, count: usize) -> Morph {
        if count == 1 {
            return base;
        }
        let (Object::Prod(a, b) | Object::Rest(a, b)) = base.tgt.clone() else {
            unreachable!("a product of {count} components")
        };
        if index == 0 {
            let exl = self.exl(&a, &b);
            self.compose(exl, base)
        } else {
            let exr = self.exr(&a, &b);
            let rest = self.compose(exr, base);
            self.nested_component(rest, index - 1, count - 1)
        }
    }

    /// The projections that reach `name` in `env`, failing when it is not bound there.
    pub(crate) fn variable(&mut self, env: &Env, name: &Ident) -> Result<Morph> {
        self.var(env, name)?.ok_or_else(|| error(name, "this variable is not bound"))
    }

    /// The fork of `parts`, nested to the right.
    pub(crate) fn tuple(&mut self, mut parts: Vec<Morph>) -> Morph {
        let last = parts.pop().expect("a tuple of at least one");
        parts.into_iter().rev().fold(last, |acc, part| self.fork(part, acc))
    }

    /// The projection from `env` to `defining`, a prefix of it along the spine `let` extends.
    fn prefix(&mut self, env: &Env, defining: &Env) -> Morph {
        if env.depth() <= defining.depth() {
            return self.id(&env.object());
        }
        match env {
            Env::Pair(left, right) => {
                let exl = self.exl(&left.object(), &right.object());
                let inner = self.prefix(left, defining);
                self.compose(inner, exl)
            }
            Env::Inline { inner, .. } => self.prefix(inner, defining),
            Env::Var(..) => unreachable!("a variable is the shallowest environment"),
        }
    }

    /// `f(a)` of a closure bound by `let`, inlined: its body over where it was defined, extended
    /// with its parameter, after the projection there and `a`.
    fn inline_call(&mut self, env: &Env, call: &syn::ExprCall, expected: Option<&Object>) -> Result<Morph> {
        let (closure, defining) = inlined(env, &call.func).expect("checked by the arm");
        let params: Vec<&Pat> = closure.inputs.iter().collect();
        let [param] = params.as_slice() else {
            return Err(error(&closure, "a closure takes one parameter; take a tuple for several"));
        };
        let (name, annotated) = binder(param)?;
        let ty = annotated.ok_or_else(|| error(param, "a closure parameter needs its type"))?;
        let param_object = Object::of(&ty)?;
        let ret = match &closure.output {
            syn::ReturnType::Type(_, ty) => Some(Object::of(ty)?),
            syn::ReturnType::Default => expected.cloned(),
        };
        let args: Vec<&Expr> = call.args.iter().collect();
        let [arg] = args.as_slice() else {
            return Err(error(call, "a closure is applied to one argument; pass a tuple for several"));
        };
        let arg = self.expr(env, arg, Some(&param_object))?;
        let body_env = defining.clone().extend(name, param_object);
        let body = self.expr(&body_env, &closure.body, ret.as_ref())?;
        let to_defining = self.prefix(env, &defining);
        let at = self.fork(to_defining, arg);
        Ok(self.compose(body, at))
    }

    /// The projection that reaches `name` in `env`, the latest binding first.
    fn var(&mut self, env: &Env, name: &Ident) -> Result<Option<Morph>> {
        Ok(match env {
            Env::Var(bound, object) if bound == name => Some(self.id(object)),
            Env::Var(..) => None,
            // A closure used as a value, not applied: `curry` of it over where it was defined.
            Env::Inline { inner, name: bound, closure, defining } if bound == name => {
                let value = self.closure(defining, closure)?;
                let to_defining = self.prefix(inner, defining);
                Some(self.compose(value, to_defining))
            }
            Env::Inline { inner, .. } => self.var(inner, name)?,
            Env::Pair(left, right) => {
                let (a, b) = (left.object(), right.object());
                if let Some(inner) = self.var(right, name)? {
                    let exr = self.exr(&a, &b);
                    Some(self.compose(inner, exr))
                } else if let Some(inner) = self.var(left, name)? {
                    let exl = self.exl(&a, &b);
                    Some(self.compose(inner, exl))
                } else {
                    None
                }
            }
        })
    }

    fn literal(&mut self, env: &Env, lit: &ExprLit, expected: Option<&Object>) -> Result<Morph> {
        let src = env.object();
        let value = &lit.lit;
        match value {
            Lit::Bool(_) => {
                self.bound(quote!(::aluxcat_num::Truth));
                Ok(self.constant(&src, &Object::Bool, quote!(<This as ::aluxcat_num::Truth>::truth(self, #value))))
            }
            Lit::Int(int) if !int.suffix().is_empty() => {
                let ty: Type = syn::parse_str(int.suffix())?;
                Ok(self.constant(&src, &Object::Rust(Box::new(ty)), quote!(#value)))
            }
            Lit::Float(float) if !float.suffix().is_empty() => {
                let ty: Type = syn::parse_str(float.suffix())?;
                Ok(self.constant(&src, &Object::Rust(Box::new(ty)), quote!(#value)))
            }
            Lit::Int(_) | Lit::Float(_) => {
                let tgt =
                    expected.ok_or_else(|| error(lit, "the type of this literal is not known; give it a suffix"))?;
                Ok(self.constant(&src, tgt, quote!(#value)))
            }
            _ => Err(error(lit, "only numeric and boolean literals are converted")),
        }
    }

    fn binary(&mut self, env: &Env, binary: &syn::ExprBinary, expected: Option<&Object>) -> Result<Morph> {
        let (class, method, logic, compares): (&str, &str, bool, bool) = match binary.op {
            BinOp::Add(_) => ("Num", "add", false, false),
            BinOp::Sub(_) => ("Num", "sub", false, false),
            BinOp::Mul(_) => ("Num", "mul", false, false),
            BinOp::Div(_) => ("Fractional", "divide", false, false),
            BinOp::Rem(_) => ("Integral", "rem", false, false),
            BinOp::And(_) => ("Logic", "and", true, false),
            BinOp::Or(_) => ("Logic", "or", true, false),
            BinOp::BitXor(_) => ("Logic", "xor", true, false),
            BinOp::Eq(_) => ("Equality", "equal", false, true),
            BinOp::Ne(_) => ("Equality", "not_equal", false, true),
            BinOp::Lt(_) => ("Order", "less_than", false, true),
            BinOp::Gt(_) => ("Order", "greater_than", false, true),
            BinOp::Le(_) => ("Order", "less_or_equal", false, true),
            BinOp::Ge(_) => ("Order", "greater_or_equal", false, true),
            _ => return Err(error(binary, "this operator is not converted")),
        };
        let operand = if logic {
            Some(Object::Bool)
        } else if compares {
            None
        } else {
            expected.cloned()
        };
        let (left, right) = self.operands(env, &binary.left, &binary.right, operand.as_ref())?;
        let a = left.tgt.clone();
        let pair = self.fork(left, right);
        let src = pair.tgt.clone();
        // `/` on an integer type truncates: `quot`, not `divide`.
        let (class, method) = if method == "divide" && a.is_integer() { ("Integral", "quot") } else { (class, method) };
        let class = Ident::new(class, Span::call_site());
        Ok(if logic {
            self.prim(&quote!(::aluxcat_num::#class), method, src, Object::Bool, pair)
        } else if compares {
            self.prim(&quote!(::aluxcat_num::#class<#a>), method, src, Object::Bool, pair)
        } else {
            self.prim(&quote!(::aluxcat_num::#class<#a>), method, src, a, pair)
        })
    }

    /// Converts two operands of one type, reading it from whichever operand states it.
    fn operands(&mut self, env: &Env, left: &Expr, right: &Expr, expected: Option<&Object>) -> Result<(Morph, Morph)> {
        if let Some(object) = expected {
            return Ok((self.expr(env, left, Some(object))?, self.expr(env, right, Some(object))?));
        }
        if is_unsuffixed_literal(left) {
            let right = self.expr(env, right, None)?;
            let left = self.expr(env, left, Some(&right.tgt))?;
            return Ok((left, right));
        }
        let left = self.expr(env, left, None)?;
        let right = self.expr(env, right, Some(&left.tgt))?;
        Ok((left, right))
    }

    fn component(&mut self, base: Morph, index: usize, at: &impl Spanned) -> Result<Morph> {
        let (Object::Prod(a, b) | Object::Rest(a, b)) = base.tgt.clone() else {
            return Err(error(at, "only a tuple's components are taken"));
        };
        match index {
            0 => {
                let exl = self.exl(&a, &b);
                Ok(self.compose(exl, base))
            }
            n => {
                let exr = self.exr(&a, &b);
                let rest = self.compose(exr, base);
                if n == 1 && !matches!(*b, Object::Rest(..)) { Ok(rest) } else { self.component(rest, n - 1, at) }
            }
        }
    }

    fn closure(&mut self, env: &Env, closure: &syn::ExprClosure) -> Result<Morph> {
        let params: Vec<&Pat> = closure.inputs.iter().collect();
        let [param] = params.as_slice() else {
            return Err(error(closure, "a closure takes one parameter; take a tuple for several"));
        };
        let (name, annotated) = binder(param)?;
        let ty = annotated.ok_or_else(|| error(param, "a closure parameter needs its type"))?;
        let a = Object::of(&ty)?;
        let ret = match &closure.output {
            syn::ReturnType::Type(_, ty) => Some(Object::of(ty)?),
            syn::ReturnType::Default => None,
        };
        let extended = env.clone().extend(name, a.clone());
        let body = self.expr(&extended, &closure.body, ret.as_ref())?;
        let (x, c) = (env.object(), body.tgt.clone());
        let be = &body.expr;
        let expr = self.op(&quote!(::aluxcat_category::Curry<#x, #a, #c>), "curry", &[quote!(#be)]);
        Ok(Morph::new(x, Object::Exp(Box::new(a), Box::new(c)), expr))
    }

    fn method(&mut self, env: &Env, call: &syn::ExprMethodCall, expected: Option<&Object>) -> Result<Morph> {
        let name = call.method.to_string();
        if name == "map" {
            return self.map(env, call, expected);
        }
        if name == "sum"
            && call.args.is_empty()
            && let Expr::MethodCall(iterate) = &*call.receiver
            && matches!(iterate.method.to_string().as_str(), "into_iter" | "iter")
            && iterate.args.is_empty()
        {
            return self.sum(env, &iterate.receiver);
        }
        let receiver = self.expr(env, &call.receiver, expected)?;
        let a = receiver.tgt.clone();
        let unary = |class: &str| (class.to_owned(), name.clone());
        let (class, method) = match (name.as_str(), call.args.len()) {
            ("exp" | "sqrt" | "sin" | "cos", 0) => unary("Floating"),
            ("ln", 0) => ("Floating".to_owned(), "log".to_owned()),
            ("recip", 0) => unary("Fractional"),
            ("floor", 0) => unary("RealFrac"),
            ("ceil", 0) => ("RealFrac".to_owned(), "ceiling".to_owned()),
            ("trunc", 0) => ("RealFrac".to_owned(), "truncate".to_owned()),
            ("min" | "max", 1) => {
                let other = self.expr(env, &call.args[0], Some(&a))?;
                let pair = self.fork(receiver, other);
                let src = pair.tgt.clone();
                return Ok(self.prim(&quote!(::aluxcat_num::MinMax<#a>), &name, src, a, pair));
            }
            _ => return Err(error(&call.method, "this method is not converted")),
        };
        let class = Ident::new(&class, Span::call_site());
        Ok(self.prim(&quote!(::aluxcat_num::#class<#a>), &method, a.clone(), a, receiver))
    }
}

/// Whether `func` names a function of its own rather than a closure bound in the body.
fn is_converted_call(env: &Env, func: &Expr) -> bool {
    match func {
        Expr::Path(path) if path.qself.is_none() => match path.path.get_ident() {
            Some(name) => !env.binds(name),
            None => true,
        },
        _ => false,
    }
}

/// The components a product object names, when `object` is one, nested to the right.
fn components(object: &Object) -> Option<Vec<Object>> {
    match object {
        Object::Prod(a, b) | Object::Rest(a, b) => {
            let mut rest = match &**b {
                Object::Rest(..) => components(b).expect("the rest of a tuple"),
                _ => vec![(**b).clone()],
            };
            rest.insert(0, (**a).clone());
            Some(rest)
        }
        _ => None,
    }
}

/// The closure `func` names and where it was defined, when it names one bound for inlining.
fn inlined(env: &Env, func: &Expr) -> Option<(syn::ExprClosure, Env)> {
    let Expr::Path(path) = func else { return None };
    let name = path.path.get_ident()?;
    let mut at = env;
    loop {
        match at {
            Env::Inline { name: bound, closure, defining, .. } if bound == name => {
                return Some(((**closure).clone(), (**defining).clone()));
            }
            Env::Inline { inner, .. } => at = inner,
            // A variable bound after the closure, by the same name, shadows it.
            Env::Pair(left, right) => {
                if right.binds(name) {
                    return None;
                }
                at = left;
            }
            Env::Var(..) => return None,
        }
    }
}

/// Whether `path` names a constant: its last segment is in upper case, as `PI` or `FRAC_1_SQRT_2`.
fn is_constant(path: &syn::Path) -> bool {
    let Some(last) = path.segments.last() else { return false };
    let name = last.ident.to_string();
    name.len() > 1 && name.chars().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || c == '_')
}

/// Whether `func` is `from_fn`, by any path: `std::array::from_fn`, `core::array::from_fn`, `from_fn`.
fn is_from_fn(func: &Expr) -> bool {
    let Expr::Path(path) = func else { return false };
    path.path.segments.last().is_some_and(|segment| segment.ident == "from_fn")
}

/// Whether `expr` names a variant: a path of at least two segments ending in a capitalized one.
fn is_variant(expr: &Expr) -> bool {
    let Expr::Path(path) = expr else { return false };
    variant_path(&path.path).is_some()
}

/// The path prefix, the enum, and the variant `path` names.
fn variant_path(path: &syn::Path) -> Option<(TokenStream, Ident, Ident)> {
    let segments: Vec<&syn::PathSegment> = path.segments.iter().collect();
    let [prefix @ .., ty, variant] = segments.as_slice() else { return None };
    if !variant.ident.to_string().starts_with(char::is_uppercase) || is_constant(path) {
        return None;
    }
    let prefix = prefix.iter().map(|segment| quote!(#segment ::)).collect();
    Some((prefix, ty.ident.clone(), variant.ident.clone()))
}

/// The path prefix and the name of the struct an object is, when it is a Rust type named by a path.
fn struct_path(object: &Object) -> Option<(TokenStream, Ident)> {
    let Object::Rust(ty) = object else { return None };
    let Type::Path(path) = &**ty else { return None };
    if path.qself.is_some() {
        return None;
    }
    let mut segments = path.path.segments.clone();
    let last = segments.pop()?;
    let prefix = segments.iter().map(|segment| quote!(#segment ::)).collect();
    Some((prefix, last.ident))
}

/// Whether `expr` states no type of its own and takes the one beside it: an unsuffixed literal or a
/// call.
fn is_unsuffixed_literal(expr: &Expr) -> bool {
    match expr {
        Expr::Call(_) => true,
        Expr::Lit(lit) => match &lit.lit {
            Lit::Int(int) => int.suffix().is_empty(),
            Lit::Float(float) => float.suffix().is_empty(),
            _ => false,
        },
        Expr::Paren(inner) => is_unsuffixed_literal(&inner.expr),
        _ => false,
    }
}

/// The variable a pattern binds, and its type when it states one.
pub(crate) fn binder(pat: &Pat) -> Result<(Ident, Option<Type>)> {
    match pat {
        Pat::Ident(ident) if ident.subpat.is_none() && ident.by_ref.is_none() => Ok((ident.ident.clone(), None)),
        Pat::Type(typed) => {
            let (name, _) = binder(&typed.pat)?;
            Ok((name, Some((*typed.ty).clone())))
        }
        other => Err(error(other, "only a variable is bound; take tuple components with `.0`, `.1`")),
    }
}

impl ToTokens for Morph {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.expr.to_tokens(tokens);
    }
}
