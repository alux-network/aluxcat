# aluxcat-series

`SeriesCat` interprets the categorical vocabulary as maps of truncated power series, the meaning concat's unfinished `Polynomial` sketches: a morphism maps the power series of its input, each number `c₀ + c₁t + c₂t² + …` to `order` coefficients, to that of its output. Composition composes series, so feeding the variable `a + t` answers the Taylor coefficients of a function at `a`, `f⁽ᵏ⁾(a) / k!`, every order at once.

| Primitive | Coefficients |
|---|---|
| `add`, `sub`, `negate` | term by term |
| `mul` | the Cauchy product `Σ aᵢ bₖ₋ᵢ` |
| `divide`, `recip` | `qₖ = (aₖ − Σ bᵢ qₖ₋ᵢ) / b₀` |
| `exp`, `log`, `sqrt`, `sin`, `cos` | their recurrences in the coefficients of the argument |
| comparisons, `if`, `min`, `max` | read at `t = 0` |

```rust ignore
SeriesCat { order: 4 }.taylor(&SeriesCat { order: 4 }.wave(), 0.0);   // sin(x²): [0, 0, 1, 0]
```
