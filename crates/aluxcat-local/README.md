# aluxcat-local

`LocalCat` interprets the categorical vocabulary as local functions, concat's `Local (->)`: a morphism from `A` to `B` chooses, at each point `a`, the function to apply near it. Composition is the chain rule's shape: at `a`, `f`'s choice there, then `g`'s choice at the point `f` lands on.

Every primitive chooses itself everywhere (`simpleL`). `Local::new` states a morphism by its choices, such as the tangent line of a function at each point, and composing such morphisms composes the choices, so the composite's choice at `a` is the tangent of the composite there. `Denote` applies the choice at `a` to `a`.
