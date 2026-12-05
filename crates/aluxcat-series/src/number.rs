//! Arithmetic on power series: the Cauchy product and the recurrences of the elementary functions.
//! Comparisons and choices read the constant terms.

use crate::{Series, SeriesCat, Taylor};
use aluxcat_num::{Boolean, Conditional, Equality, Floating, Fractional, Logic, MinMax, Num, Order, Truth};

/// `k` as a float.
#[allow(clippy::cast_precision_loss)]
fn float(k: usize) -> f64 {
    k as f64
}

fn unary(f: impl Fn(&[f64]) -> Vec<f64> + 'static) -> Series<f64, f64> {
    Series::new(move |x| Taylor::Number(f(x.coefficients())))
}

fn binary(f: impl Fn(&[f64], &[f64]) -> Vec<f64> + 'static) -> Series<(f64, f64), f64> {
    Series::new(move |x| {
        let (a, b) = x.numbers();
        Taylor::Number(f(&a, &b))
    })
}

fn compare(test: impl Fn(f64, f64) -> bool + 'static) -> Series<(f64, f64), bool> {
    Series::new(move |x| {
        let (a, b) = x.numbers();
        Taylor::Truth(test(a[0], b[0]))
    })
}

/// The Cauchy product, `cₖ = Σ aᵢ bₖ₋ᵢ`.
fn product(a: &[f64], b: &[f64]) -> Vec<f64> {
    (0..a.len()).map(|k| (0..=k).map(|i| a[i] * b[k - i]).sum()).collect()
}

/// `a / b`: `qₖ = (aₖ − Σᵢ₌₁ᵏ bᵢ qₖ₋ᵢ) / b₀`.
fn quotient(a: &[f64], b: &[f64]) -> Vec<f64> {
    let mut q: Vec<f64> = Vec::with_capacity(a.len());
    for k in 0..a.len() {
        let known: f64 = (1..=k).map(|i| b[i] * q[k - i]).sum();
        q.push((a[k] - known) / b[0]);
    }
    q
}

/// `exp a`: `e₀ = exp a₀`, `eₖ = (1/k) Σᵢ₌₁ᵏ i aᵢ eₖ₋ᵢ`.
fn exp(a: &[f64]) -> Vec<f64> {
    let mut e = vec![a[0].exp()];
    for k in 1..a.len() {
        let sum: f64 = (1..=k).map(|i| float(i) * a[i] * e[k - i]).sum();
        e.push(sum / float(k));
    }
    e
}

/// `log a`: `l₀ = ln a₀`, `lₖ = (aₖ − (1/k) Σᵢ₌₁ᵏ⁻¹ i lᵢ aₖ₋ᵢ) / a₀`.
fn log(a: &[f64]) -> Vec<f64> {
    let mut l = vec![a[0].ln()];
    for k in 1..a.len() {
        let sum: f64 = (1..k).map(|i| float(i) * l[i] * a[k - i]).sum();
        l.push((a[k] - sum / float(k)) / a[0]);
    }
    l
}

/// `sqrt a`: `s₀ = √a₀`, `sₖ = (aₖ − Σᵢ₌₁ᵏ⁻¹ sᵢ sₖ₋ᵢ) / 2s₀`.
fn sqrt(a: &[f64]) -> Vec<f64> {
    let mut s = vec![a[0].sqrt()];
    for k in 1..a.len() {
        let sum: f64 = (1..k).map(|i| s[i] * s[k - i]).sum();
        s.push((a[k] - sum) / (2.0 * s[0]));
    }
    s
}

/// `sin a` and `cos a` together: `sₖ = (1/k) Σ i aᵢ cₖ₋ᵢ`, `cₖ = −(1/k) Σ i aᵢ sₖ₋ᵢ`.
fn sin_cos(a: &[f64]) -> (Vec<f64>, Vec<f64>) {
    let (mut s, mut c) = (vec![a[0].sin()], vec![a[0].cos()]);
    for k in 1..a.len() {
        let ds: f64 = (1..=k).map(|i| float(i) * a[i] * c[k - i]).sum();
        let dc: f64 = (1..=k).map(|i| float(i) * a[i] * s[k - i]).sum();
        s.push(ds / float(k));
        c.push(-dc / float(k));
    }
    (s, c)
}

impl Boolean for SeriesCat {
    type Bool = bool;
}

impl Truth for SeriesCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

fn truth(x: &Taylor) -> bool {
    match x {
        Taylor::Truth(b) => *b,
        other => unreachable!("a truth value, not {other:?}"),
    }
}

fn connective(f: impl Fn(bool, bool) -> bool + 'static) -> Series<(bool, bool), bool> {
    Series::new(move |x| {
        let (a, b) = x.pair();
        Taylor::Truth(f(truth(&a), truth(&b)))
    })
}

impl Logic for SeriesCat {
    fn not(&self) -> Series<bool, bool> {
        Series::new(|x| Taylor::Truth(!truth(&x)))
    }

    fn and(&self) -> Series<(bool, bool), bool> {
        connective(|a, b| a && b)
    }

    fn or(&self) -> Series<(bool, bool), bool> {
        connective(|a, b| a || b)
    }

    fn xor(&self) -> Series<(bool, bool), bool> {
        connective(|a, b| a ^ b)
    }
}

impl<A> Conditional<A> for SeriesCat {
    /// The series of the alternative the condition chooses at `t = 0`.
    fn if_then_else(&self) -> Series<(bool, (A, A)), A> {
        Series::new(|x| {
            let (c, alternatives) = x.pair();
            let (a, b) = alternatives.pair();
            if truth(&c) { a } else { b }
        })
    }
}

// Equality of the constant terms is exact, as the numbers' own is.
#[allow(clippy::float_cmp)]
impl Equality<f64> for SeriesCat {
    fn equal(&self) -> Series<(f64, f64), bool> {
        compare(|a, b| a == b)
    }

    fn not_equal(&self) -> Series<(f64, f64), bool> {
        compare(|a, b| a != b)
    }
}

impl Order<f64> for SeriesCat {
    fn less_than(&self) -> Series<(f64, f64), bool> {
        compare(|a, b| a < b)
    }

    fn greater_than(&self) -> Series<(f64, f64), bool> {
        compare(|a, b| a > b)
    }

    fn less_or_equal(&self) -> Series<(f64, f64), bool> {
        compare(|a, b| a <= b)
    }

    fn greater_or_equal(&self) -> Series<(f64, f64), bool> {
        compare(|a, b| a >= b)
    }
}

impl MinMax<f64> for SeriesCat {
    /// The series whose constant term is least.
    fn min(&self) -> Series<(f64, f64), f64> {
        binary(|a, b| if a[0] <= b[0] { a.to_vec() } else { b.to_vec() })
    }

    fn max(&self) -> Series<(f64, f64), f64> {
        binary(|a, b| if a[0] >= b[0] { a.to_vec() } else { b.to_vec() })
    }
}

impl Num<f64> for SeriesCat {
    fn negate(&self) -> Series<f64, f64> {
        unary(|a| a.iter().map(|x| -x).collect())
    }

    fn add(&self) -> Series<(f64, f64), f64> {
        binary(|a, b| a.iter().zip(b).map(|(x, y)| x + y).collect())
    }

    fn sub(&self) -> Series<(f64, f64), f64> {
        binary(|a, b| a.iter().zip(b).map(|(x, y)| x - y).collect())
    }

    fn mul(&self) -> Series<(f64, f64), f64> {
        binary(product)
    }
}

impl Fractional<f64> for SeriesCat {
    fn recip(&self) -> Series<f64, f64> {
        let one = self.number(1.0);
        unary(move |a| quotient(&one, a))
    }

    fn divide(&self) -> Series<(f64, f64), f64> {
        binary(quotient)
    }
}

impl Floating<f64> for SeriesCat {
    fn exp(&self) -> Series<f64, f64> {
        unary(exp)
    }

    fn log(&self) -> Series<f64, f64> {
        unary(log)
    }

    fn sqrt(&self) -> Series<f64, f64> {
        unary(sqrt)
    }

    fn sin(&self) -> Series<f64, f64> {
        unary(|a| sin_cos(a).0)
    }

    fn cos(&self) -> Series<f64, f64> {
        unary(|a| sin_cos(a).1)
    }
}
