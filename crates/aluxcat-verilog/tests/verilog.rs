//! Converted functions written as SystemVerilog modules.

// Each function is converted to be written as code; its plain Rust form is not called here.
#![allow(dead_code)]

use aluxcat_category::cat;
use aluxcat_circuit::CircuitCat;
use aluxcat_verilog::{Fixed, Unsupported, VerilogExt as _};

#[cat]
fn relu(x: f64) -> f64 {
    if x < 0.0 { 0.0 } else { x }
}

#[cat]
fn running_sum(x: i64, #[state(0)] total: i64) -> (i64, i64) {
    let sum = total + x;
    (sum, sum)
}

#[test]
fn a_function_is_a_combinational_module() {
    assert_eq!(
        CircuitCat.relu().graph().verilog("relu"),
        "module relu(input real i0, output real o0);
    real n1;
    logic n2;
    real n3;
    assign n1 = 0.0;
    assign n2 = i0 < n1;
    assign n3 = n2 ? n1 : i0;
    assign o0 = n3;
endmodule
"
    );
}

#[test]
fn a_register_is_clocked() {
    assert_eq!(
        CircuitCat.running_sum().graph().verilog("running_sum"),
        "module running_sum(input logic clk, input logic signed [63:0] i0, output logic signed [63:0] o0);
    logic signed [63:0] n1 = 64'sd0;
    logic signed [63:0] n2;
    assign n2 = n1 + i0;
    assign o0 = n2;
    always_ff @(posedge clk) begin
        n1 <= n2;
    end
endmodule
"
    );
}

// `as` is the conversion the macro reads.
#[allow(clippy::cast_lossless)]
#[cat]
fn digits(n: i32, base: i32) -> (i32, f64) {
    (n % base, (n / base) as f64)
}

#[test]
fn integers_travel_on_integer_wires() {
    assert_eq!(
        CircuitCat.digits().graph().verilog("digits"),
        "module digits(input logic signed [31:0] i0, input logic signed [31:0] i1, output logic signed [31:0] o0, output real o1);
    logic signed [31:0] n1;
    logic signed [31:0] n2;
    real n3;
    assign n1 = i0 % i1;
    assign n2 = i0 / i1;
    assign n3 = $itor(n2);
    assign o0 = n1;
    assign o1 = n3;
endmodule
"
    );
}

#[cat]
fn blend(a: f64, b: f64) -> f64 {
    0.75 * a + b / 2.0
}

#[cat]
fn wave(x: f64) -> f64 {
    x.sin()
}

#[test]
fn fixed_point_numbers_are_scaled_signed_vectors() {
    let fixed = Fixed { integer: 8, fraction: 8 };
    assert_eq!(
        CircuitCat.blend().graph().verilog_fixed("blend", fixed).unwrap(),
        "module blend(input logic signed [15:0] i0, input logic signed [15:0] i1, output logic signed [15:0] o0);
    logic signed [15:0] n1;
    logic signed [15:0] n2;
    logic signed [15:0] n3;
    logic signed [15:0] n4;
    logic signed [15:0] n5;
    assign n1 = 16'sd192;
    assign n2 = 16'((32'(n1) * 32'(i0)) >>> 8);
    assign n3 = 16'sd512;
    assign n4 = 16'((32'(i1) <<< 8) / 32'(n3));
    assign n5 = n2 + n4;
    assign o0 = n5;
endmodule
"
    );
    assert!((blend(1.0, 3.0) - 2.25).abs() < 1e-12);
}

#[test]
fn an_elementary_function_has_no_fixed_point_form() {
    let fixed = Fixed { integer: 8, fraction: 8 };
    assert_eq!(CircuitCat.wave().graph().verilog_fixed("wave", fixed), Err(Unsupported("sin".to_owned())));
}
