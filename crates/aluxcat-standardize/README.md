# aluxcat-standardize

`StdCat` interprets the categorical vocabulary as functions between standard representations, concat's `Standardize`: a morphism from `A` to `B` maps the standard form of an `A` to that of a `B`. The standard form is `aluxcat-stack`'s `Value`, so a struct is its fields and an enum its alternative, and `repr` and `abst` are the identity: user types disappear from the morphism.

`Denote` reads it as `unStd ∘ f ∘ toStd`, through `Stacked`. Each numeric primitive is the stack machine's operation on the standard form.
