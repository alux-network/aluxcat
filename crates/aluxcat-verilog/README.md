# aluxcat-verilog

`aluxcat-verilog` writes a circuit from [`aluxcat-circuit`](../aluxcat-circuit) as a SystemVerilog module, after concat's Verilog output from its circuit graph. Registers from `#[state]` functions and `delay` become clocked.

```rust
use aluxcat_circuit::CircuitCat;
use aluxcat_category::cat;
use aluxcat_verilog::VerilogExt as _;

#[cat]
fn running_sum(x: i64, #[state(0)] total: i64) -> (i64, i64) {
    let sum = total + x;
    (sum, sum)
}

let verilog = CircuitCat.running_sum().graph().verilog("running_sum");
assert!(verilog.starts_with("module running_sum(input logic clk, input logic signed [63:0] i0, output logic signed [63:0] o0);"));
assert!(verilog.contains("n1 <= n2;"));
```

| Circuit | SystemVerilog |
|---|---|
| an input, an output wire | `input real i0`, `output real o0` |
| a component | a declaration and `assign n3 = n1 + n2;`, so a shared component is computed once |
| a number, an integer, a truth value | `real`, `logic signed [31:0]` for an `i32` and `logic [7:0]` for a `u8`, `logic`, as `Graph::scalars` infers them |
| `quot`, `rem`, `convert` | `/`, `%`, `$rtoi`, `$itor`, and a sized cast |
| a register | a variable starting at its initial value, `real n1 = 0.0;`, taking what is wired into it at `posedge clk` |
| `exp`, `log`, `sqrt`, `sin`, `cos` | `$exp`, `$ln`, `$sqrt`, `$sin`, `$cos` |
| `mux`, `min`, `max` | `?:` |

Integers are vectors of their type's width and wrap as Rust's wrapping arithmetic does, so integer circuits synthesize. Numbers are `real` in `verilog`, so the module simulates them exactly. `verilog_fixed` writes them in a `Fixed` point format instead, so the whole circuit synthesizes: a number is a signed vector holding it times `2^fraction`, products and quotients are computed at twice the width and shifted back, and a constant is rounded to the format. The elementary functions have no fixed-point form, which `verilog_fixed` reports as `Unsupported`.
