# aluxcat-fft

A radix-2 fast Fourier transform written as ordinary Rust, after concat's `FFT` example. `src/fft.rs` states a `#[cat]` `Complex` struct, complex `add`, `sub`, and `mul` as `#[cat]` functions, and `fft2`, `fft4`, and `fft8`, each from the one below it: the transforms of the even and the odd points, the odd ones turned by their twiddle factors, combined by butterflies.

| Category | What `fft8` becomes |
|---|---|
| plain Rust | the transform itself |
| `FnCat` | the same transform as a morphism, checked against the DFT by its definition |
| `CircuitCat` | its butterfly circuit: 29 adders, 29 subtracters, 18 multipliers |

The circuit counts what the graph shares, not what the formula writes. The twiddle `e^(-6πi/8) = (-c, -c)` has two equal parts, so in its product the real and the imaginary halves read the same products, and two of the twenty multipliers the formula names are one each.

```sh
cargo run -p aluxcat-fft
cargo run -p aluxcat-fft | sed -n '/^digraph/,/^}/p' | dot -Tsvg > fft8.svg
```
