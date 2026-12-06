//! Optimizers as pure state transitions `(S, ĝ) → (S, Δp)`, configuration fixed. Each one's state
//! equations are its meaning; a run keeps the state and applies the displacement with
//! [`displace`](crate::displace).

use crate::probe::{DIM, Vector};

/// An optimizer: an initial state and the transition from a state and a sensitivity `ĝ` to the next
/// state and the displacement `Δp` to apply.
pub trait Optimizer {
    /// The state the optimizer carries between steps.
    type State: Clone;

    /// The state before the first step.
    fn initial(&self) -> Self::State;

    /// The next state and the displacement, for sensitivity `g` in state `s`.
    fn step(&self, s: &Self::State, g: &Vector) -> (Self::State, Vector);
}

/// Plain SGD: `Δp = −η ĝ`, no state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sgd {
    rate: f64,
}

impl Sgd {
    /// SGD at learning rate `rate`, defined for `rate > 0`.
    pub fn new(rate: f64) -> Option<Self> {
        (rate > 0.0 && rate.is_finite()).then_some(Sgd { rate })
    }
}

impl Optimizer for Sgd {
    type State = ();

    fn initial(&self) {}

    fn step(&self, (): &(), g: &Vector) -> ((), Vector) {
        ((), g.map(|gi| -self.rate * gi))
    }
}

/// Momentum SGD, heavy-ball convention: `v' = μv + ĝ`, `Δp = −η v'`, from `v = 0`. No dampening, no
/// Nesterov look-ahead, no weight decay; `μ = 0` is [`Sgd`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Momentum {
    rate: f64,
    momentum: f64,
}

impl Momentum {
    /// Momentum SGD at learning rate `rate > 0` and momentum `0 ≤ momentum < 1`.
    pub fn new(rate: f64, momentum: f64) -> Option<Self> {
        (rate > 0.0 && rate.is_finite() && (0.0..1.0).contains(&momentum)).then_some(Momentum { rate, momentum })
    }
}

impl Optimizer for Momentum {
    type State = Vector;

    fn initial(&self) -> Vector {
        [0.0; DIM]
    }

    fn step(&self, v: &Vector, g: &Vector) -> (Vector, Vector) {
        let next: Vector = std::array::from_fn(|i| self.momentum.mul_add(v[i], g[i]));
        (next, next.map(|vi| -self.rate * vi))
    }
}

/// Adam's state: the first and second moment estimates and the step count.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AdamState {
    /// The first moment `m`.
    pub m: Vector,
    /// The second moment `v`.
    pub v: Vector,
    /// The number of steps taken `t`.
    pub t: i32,
}

/// Adam, componentwise, without weight decay:
///
/// ```text
/// t' = t + 1
/// m' = β₁ m + (1 − β₁) ĝ
/// v' = β₂ v + (1 − β₂) ĝ ⊙ ĝ
/// Δp = −η (m' / (1 − β₁^t')) / (sqrt(v' / (1 − β₂^t')) + ε_adam)
/// ```
///
/// `ε_adam` is Adam's stabilizer, neither machine epsilon nor the probe radius.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Adam {
    rate: f64,
    beta1: f64,
    beta2: f64,
    stabilizer: f64,
}

impl Adam {
    /// Adam at learning rate `rate > 0`, decays `0 ≤ β₁, β₂ < 1` and stabilizer `ε_adam > 0`.
    pub fn new(rate: f64, beta1: f64, beta2: f64, stabilizer: f64) -> Option<Self> {
        let decay = |b: f64| (0.0..1.0).contains(&b);
        (rate > 0.0 && rate.is_finite() && decay(beta1) && decay(beta2) && stabilizer > 0.0 && stabilizer.is_finite())
            .then_some(Adam { rate, beta1, beta2, stabilizer })
    }
}

impl Optimizer for Adam {
    type State = AdamState;

    fn initial(&self) -> AdamState {
        AdamState { m: [0.0; DIM], v: [0.0; DIM], t: 0 }
    }

    fn step(&self, s: &AdamState, g: &Vector) -> (AdamState, Vector) {
        let t = s.t + 1;
        let m: Vector = std::array::from_fn(|i| self.beta1.mul_add(s.m[i], (1.0 - self.beta1) * g[i]));
        let v: Vector = std::array::from_fn(|i| self.beta2.mul_add(s.v[i], (1.0 - self.beta2) * g[i] * g[i]));
        let (c1, c2) = (1.0 - self.beta1.powi(t), 1.0 - self.beta2.powi(t));
        let dp = std::array::from_fn(|i| -self.rate * (m[i] / c1) / ((v[i] / c2).sqrt() + self.stabilizer));
        (AdamState { m, v, t }, dp)
    }
}

#[cfg(test)]
mod tests {
    use super::{Adam, Momentum, Optimizer, Sgd};
    use crate::probe::{DIM, Vector, cosine};

    fn close(a: &Vector, b: &Vector, tolerance: f64) -> bool {
        a.iter().zip(b).all(|(x, y)| (x - y).abs() <= tolerance)
    }

    const G: [Vector; 3] = [
        [0.5, -1.0, 2.0, 0.0, 3.0, -0.25, 1.0, 1.0, -2.0, 0.1, 0.0, 4.0, -1.5],
        [1.0, 1.0, -1.0, 2.0, 0.0, 0.5, -1.0, 3.0, 0.0, -0.2, 1.0, 1.0, 0.5],
        [-0.5, 2.0, 0.5, -1.0, 1.0, 0.0, 2.0, -3.0, 1.0, 0.3, -1.0, 0.0, 2.0],
    ];

    #[test]
    fn invalid_configurations_are_refused() {
        assert!(Sgd::new(0.0).is_none() && Sgd::new(-1.0).is_none() && Sgd::new(f64::NAN).is_none());
        assert!(Momentum::new(0.1, 1.0).is_none() && Momentum::new(0.1, -0.1).is_none());
        assert!(Adam::new(0.1, 1.0, 0.9, 1e-8).is_none() && Adam::new(0.1, 0.9, 0.999, 0.0).is_none());
    }

    #[test]
    fn sgd_steps_against_the_estimate() {
        let sgd = Sgd::new(0.3).expect("a valid rate");
        let ((), dp) = sgd.step(&sgd.initial(), &G[0]);
        let against: Vector = G[0].map(|g| -g);
        assert!(cosine(&dp, &against).is_some_and(|c| (c - 1.0).abs() < 1e-12));
    }

    #[test]
    fn momentum_without_momentum_is_sgd() {
        let (sgd, heavy) = (Sgd::new(0.3).expect("a valid rate"), Momentum::new(0.3, 0.0).expect("valid"));
        let mut v = heavy.initial();
        for g in &G {
            let (next, dp) = heavy.step(&v, g);
            assert!(close(&dp, &sgd.step(&(), g).1, 0.0));
            v = next;
        }
    }

    #[test]
    fn adam_matches_a_hand_computed_run() {
        // One coordinate, ĝ = 1, −2, 0.5, η = 0.1, β₁ = 0.5, β₂ = 0.75, ε = 0.01, computed by hand:
        // t=1: m=0.5, v=0.25, m̂=1, v̂=1, Δ=−0.1/1.01
        // t=2: m=−0.75, v=1.1875, m̂=−1, v̂=19/7, Δ=0.1/(sqrt(19/7)+0.01)
        // t=3: m=−0.125, v=0.953125, m̂=−0.142857…, v̂=61/37, Δ=(1/70)/(sqrt(61/37)+0.01)
        let adam = Adam::new(0.1, 0.5, 0.75, 0.01).expect("valid");
        let mut s = adam.initial();
        let want =
            [-0.1 / 1.01, 0.1 / ((19.0_f64 / 7.0).sqrt() + 0.01), (1.0 / 70.0) / ((61.0_f64 / 37.0).sqrt() + 0.01)];
        for (g, want) in [1.0, -2.0, 0.5].into_iter().zip(want) {
            let mut gv = [0.0; DIM];
            gv[0] = g;
            let (next, dp) = adam.step(&s, &gv);
            assert!((dp[0] - want).abs() < 1e-12, "{} vs {want}", dp[0]);
            assert!(dp[1..].iter().all(|d| *d == 0.0));
            s = next;
        }
        assert_eq!(s.t, 3);
    }
}
