# Denotational Design

## What this means

AluxCat's **Design by Meaning** is a Rust adaptation of **Denotational Design**, a methodology developed and named by [Conal Elliott](http://conal.net/). Types and operations get precise, simple, implementation-independent meanings, and those meanings design the interface.

Compiling to categories applies the method to programs themselves. A function's meaning is a morphism in a category; an interpreter is another category; the conversion is a homomorphism, so every interpreter agrees with the function wherever its meaning is defined.

```text
representation first                          meaning first
--------------------                          -------------
write an evaluator, a printer, a deriver      state the category algebra once
duplicate the program per backend             convert the program to a morphism once
check each backend by hand                    state laws, read them through each interpreter
```

## How AluxCat adapts it

| Denotational role | AluxCat encoding |
| --- | --- |
| Primitive morphisms | Capability traits with objects as trait parameters |
| Derived morphisms | `#[ext]` terms over `This` with explicit bounds |
| Objects | Associated types on the carrier: `Hom`, `Prod`, `Coprod`, `Exp` |
| The meaning of a morphism | `Denote` into `FnCat`, `RunSeq` for streams |
| Alternative interpretations | Interpreter crates: circuits, AD, intervals, terms, and others |
| Structure-preservation obligations | Laws under the `laws` feature and agreement tests |
| `convert` | `#[cat]` at macro expansion |

The Rust technique is justified only when it preserves meaning:

- A capability trait is useful only when it is a coherent primitive morphism.
- A term is useful only when its bounds and result state a real composition.
- An interpreter is useful only when it is a homomorphism: it answers what the function answers, in its own representation.
- A test is finite executable evidence, not universal proof.

## Choose the semantic carrier

A carrier is the world of morphisms an interpreter admits. For `FnCat` it is Rust functions; for `CircuitCat`, graphs of components; for `Ad<C>`, functions with their derivatives in `C`. Each forgets what its meaning does not need: a circuit has no closures to run, an interval has no point values.

Do not hide distinct meanings in a universal value type. An interpreter that cannot admit an object leaves the impl out, and the conversion of a function using it fails to type-check there.

## Derive, do not duplicate

A derived term is written once, over the primitives it needs, and every interpreter that has them gets it. An interpreter overrides a term only to share structure, never to change its meaning.

## Put bounds at use sites

Trait definitions carry no bounds, neither on parameters, methods, nor associated types. A term's `where` clause says exactly what it needs; an impl's bounds say what an interpreter admits.

## State laws once

A law is an equation between two morphisms, stated once in a specification and checked for every interpreter that implements it. A law that needs a precondition states it as a morphism, so every interpreter reads the same precondition.

## Review checklist

- Does the change name the meaning first?
- Is the new primitive necessary, or is it a term over existing ones?
- Do the trait definitions carry no bounds?
- Does every interpreter that implements it agree with `FnCat`?
- Is there a law or agreement test?

## Lineage and further reading

- Conal Elliott, [Compiling to categories](http://conal.net/papers/compiling-to-categories/), ICFP 2017.
- Conal Elliott, [The simple essence of automatic differentiation](http://conal.net/papers/essence-of-ad/), ICFP 2018.
- Conal Elliott, [Denotational design with type class morphisms](http://conal.net/papers/type-class-morphisms/), 2009.
- The [ALUX programming guidelines](https://alux-network.github.io/alux-programming/).
