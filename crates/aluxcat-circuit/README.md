# aluxcat-circuit

`aluxcat-circuit` interprets [`aluxcat-category`](../../aluxcat-category) and [`aluxcat-num`](../../aluxcat-num) as circuits: concat's `Circuit`. A morphism wires the components that compute it, so any term or `#[cat]` function can be drawn as a graph.

```rust
use aluxcat_circuit::CircuitCat;
use aluxcat_category::cat;

#[cat]
fn square_plus(x: f64, y: f64) -> f64 {
    x * x + y
}

let graph = CircuitCat.square_plus().graph();
let labels: Vec<_> = graph.nodes().iter().map(|node| node.label.as_str()).collect();
assert_eq!(labels, ["In", "×", "+", "Out"]);

println!("{}", graph.dot()); // pipe into `dot -Tsvg`
```

A morphism `Circuit<A, B>` takes the `Bus` carrying an `A` (one port per scalar, a pair of buses per product), adds its components to a `Graph`, and answers the bus carrying the `B`:

| Morphism | Circuit |
|---|---|
| `id`, `exl`, `exr`, `it` | rewiring, no component |
| `g ∘ f` | `f`'s output bus is `g`'s input |
| `f △ g` | the input bus fans out to both |
| `const b` | a component of no inputs, drawn as `b` |
| a primitive | one component reading the whole input bus |
| `if_then_else` | a `mux` |
| `inl`, `inr` | a `false` or `true` tag, the value, and zeros for the alternative not held |
| `f ▽ g` | both branches, each on its alternative's wires, and a `mux` per output wire, chosen by the tag |
| `distl`, `distr` | rewiring |
| `at i`, `[f₀, …]` | rewiring; the input bus fans out to every component |
| `delay a₀` | a register reading the input |
| `feedback c₀ f` | a `state c₀` register beside the input, wired back from the next state `f` answers |

`Circuit::graph` wires the whole circuit between an `In` component, whose outputs are the input's wires as `Wires` states them, and an `Out` component. A component that computes what another already computes from the same ports is that component: `x * x + x * x` has one `×`, read twice. This is the common-subexpression elimination concat's circuits do.

A struct or an enum travels on its fields' or its alternative's wires, so `repr` and `abst` are no component; its `Wires` states the bus it travels on.

A coproduct travels on a `Bus::Sum`: a tag wire, true on the right, and both alternatives' buses. `Wires` for `Sum2` states that bus, and an enum's `Wires` is its alternatives' nested `Sum2`.

A closure bound by `let` and applied is inlined by `#[cat]`, so it is drawn as one copy of its body per application, as concat's circuits are.

A closure used as a value travels on a `Bus::Fn`: no wires, but the components it adds wherever it is applied. `curry f` answers that function beside the bus of its first argument, `apply` wires it onto the argument's bus, and choosing between two functions wires both where the choice is applied and muxes their results.

`Graph::scalars` reads what each wire carries, a number or a truth value, from the components that compute and read it, and `Graph::wire_name` names each wire. The code targets [`aluxcat-glsl`](../aluxcat-glsl), [`aluxcat-smt`](../aluxcat-smt), and [`aluxcat-verilog`](../aluxcat-verilog) write a circuit from both.
