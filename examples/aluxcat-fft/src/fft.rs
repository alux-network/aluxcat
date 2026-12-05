//! The fast Fourier transform of 2, 4, and 8 points, radix 2, each size from the one below it.

use alux_shape::Shape;
use aluxcat_category::cat;
use aluxcat_circuit::{Bus, Scalar, Wires};
use core::f64::consts::FRAC_1_SQRT_2;

/// A complex number.
#[cat]
#[derive(Clone, Copy, Debug, Default, PartialEq, Shape)]
pub struct Complex {
    pub re: f64,
    pub im: f64,
}

/// A complex number travels on its two parts' wires when drawn.
impl Wires for Complex {
    fn bus(node: usize, next: &mut usize) -> Bus {
        <(f64, f64)>::bus(node, next)
    }

    fn scalars(out: &mut Vec<Scalar>) {
        <(f64, f64)>::scalars(out);
    }
}

#[cat]
pub fn add(a: Complex, b: Complex) -> Complex {
    Complex { re: a.re + b.re, im: a.im + b.im }
}

#[cat]
pub fn sub(a: Complex, b: Complex) -> Complex {
    Complex { re: a.re - b.re, im: a.im - b.im }
}

#[cat]
pub fn mul(a: Complex, b: Complex) -> Complex {
    Complex { re: a.re * b.re - a.im * b.im, im: a.re * b.im + a.im * b.re }
}

/// The butterfly: the sum and the difference.
#[cat]
pub fn fft2(x: [Complex; 2]) -> [Complex; 2] {
    [add(x[0], x[1]), sub(x[0], x[1])]
}

/// The even and odd points' transforms, the odd ones turned by `e^(-2πik/4)`, combined by butterflies.
#[cat]
pub fn fft4(x: [Complex; 4]) -> [Complex; 4] {
    let e: [Complex; 2] = fft2([x[0], x[2]]);
    let o: [Complex; 2] = fft2([x[1], x[3]]);
    let t1: Complex = mul(o[1], Complex { re: 0.0, im: -1.0 });
    [add(e[0], o[0]), add(e[1], t1), sub(e[0], o[0]), sub(e[1], t1)]
}

/// The even and odd points' transforms, the odd ones turned by `e^(-2πik/8)`, combined by butterflies.
#[cat]
pub fn fft8(x: [Complex; 8]) -> [Complex; 8] {
    let e: [Complex; 4] = fft4([x[0], x[2], x[4], x[6]]);
    let o: [Complex; 4] = fft4([x[1], x[3], x[5], x[7]]);
    let t1: Complex = mul(o[1], Complex { re: FRAC_1_SQRT_2, im: -FRAC_1_SQRT_2 });
    let t2: Complex = mul(o[2], Complex { re: 0.0, im: -1.0 });
    let t3: Complex = mul(o[3], Complex { re: -FRAC_1_SQRT_2, im: -FRAC_1_SQRT_2 });
    [
        add(e[0], o[0]),
        add(e[1], t1),
        add(e[2], t2),
        add(e[3], t3),
        sub(e[0], o[0]),
        sub(e[1], t1),
        sub(e[2], t2),
        sub(e[3], t3),
    ]
}

/// The discrete Fourier transform by its definition, `X_k = Σ x_n e^(-2πikn/N)`, to check against.
pub fn dft<const N: usize>(x: [Complex; N]) -> [Complex; N] {
    #[allow(clippy::cast_precision_loss)]
    let turn = |k: usize, n: usize| -2.0 * core::f64::consts::PI * (k * n) as f64 / N as f64;
    core::array::from_fn(|k| {
        x.iter().enumerate().fold(Complex::default(), |sum, (n, point)| {
            let (c, s) = (turn(k, n).cos(), turn(k, n).sin());
            Complex { re: sum.re + point.re * c - point.im * s, im: sum.im + point.re * s + point.im * c }
        })
    })
}

#[cfg(test)]
mod tests {
    use super::{Complex, Fft8Cat as _, dft, fft8};
    use aluxcat_category::Denote as _;
    use aluxcat_circuit::CircuitCat;
    use aluxcat_fn::FnCat;
    use aluxcat_verilog::VerilogExt as _;

    fn signal() -> [Complex; 8] {
        [1.0, 2.0, 0.0, -1.0, 1.5, 0.0, 0.25, -3.0].map(|re| Complex { re, im: re / 2.0 })
    }

    #[test]
    fn the_fft_is_the_dft() {
        let (got, want) = (FnCat.denote(&FnCat.fft8(), signal()), dft(signal()));
        for (g, w) in got.iter().zip(&want) {
            assert!((g.re - w.re).abs() < 1e-12 && (g.im - w.im).abs() < 1e-12, "{got:?} vs {want:?}");
        }
        assert_eq!(got, fft8(signal()));
    }

    #[test]
    fn the_circuit_shares_what_the_butterflies_share() {
        let graph = CircuitCat.fft8().graph();
        let count = |label: &str| graph.nodes().iter().filter(|node| node.label == label).count();
        // Two 4-point transforms (9 adders, 9 subtracters, 4 multipliers each), 4 complex sums and 4
        // differences, and 3 twiddle products (4 multipliers, an adder, and a subtracter each): 29, 29,
        // 20. The twiddle `(-c, -c)` has equal parts, so its product's real and imaginary halves share
        // a multiplier on the real part and one on the imaginary part: 18.
        assert_eq!((count("+"), count("−"), count("×")), (29, 29, 18));
    }

    #[test]
    fn the_netlist_is_a_combinational_module_of_sixteen_wires_each_way() {
        let module = CircuitCat.fft8().graph().verilog("fft_octet");
        assert_eq!(module.matches("input real i").count(), 16);
        assert_eq!(module.matches("output real o").count(), 16);
        assert_eq!(module.matches(" * ").count(), 18);
        assert!(!module.contains("always_ff"), "no registers: one combinational step");
    }
}
