//! A learner that may only ask for the loss: the gradient it can recover from pairs of value queries,
//! against the gradient reverse mode gives. Both learners read the one morphism `err_sqr`: the value
//! learner through `FnCat`, the reference through `Ad<Dual<FnCat>>` (see `train::loss`). Only the
//! sampling and its statistics are plain Rust over the flattened parameters.

use crate::net::{ErrSqrCat as _, Params, PreactCat as _};
use aluxcat_category::Denote as _;
use aluxcat_fn::FnCat;

/// The number of scalar parameters.
pub const DIM: usize = 13;

/// The parameters as one vector: hidden weights row by row, hidden biases, output weights, output bias.
pub type Vector = [f64; DIM];

/// [`Params`] in the order of [`Vector`].
pub fn flatten(p: &Params) -> Vector {
    let (([w0, w1, w2], b), (v, c)) = *p;
    let mut out = [0.0; DIM];
    out[..6].copy_from_slice(&[w0[0], w0[1], w1[0], w1[1], w2[0], w2[1]]);
    out[6..9].copy_from_slice(&b);
    out[9..12].copy_from_slice(&v);
    out[12] = c;
    out
}

/// The [`Params`] a [`Vector`] lists.
pub fn unflatten(v: &Vector) -> Params {
    (([[v[0], v[1]], [v[2], v[3]], [v[4], v[5]]], [v[6], v[7], v[8]]), ([v[9], v[10], v[11]], v[12]))
}

/// The summed squared error over `samples`, `err_sqr` read in `FnCat`, with no gradient: the oracle a
/// probing learner is given.
pub fn value_loss(p: &Params, samples: &[([f64; 2], f64)]) -> f64 {
    let err = FnCat.err_sqr();
    samples.iter().map(|&(x, y)| FnCat.denote(&err, (*p, (x, y)))).sum()
}

/// Every hidden preactivation over `samples`, sample by sample, unit by unit: `preact` read in `FnCat`.
pub fn preactivations(p: &Params, samples: &[([f64; 2], f64)]) -> Vec<f64> {
    let pre = FnCat.preact();
    samples.iter().flat_map(|&(x, _)| FnCat.denote(&pre, (p.0, x))).collect()
}

/// How many hidden units, over `samples`, are on the other side of the `ReLU` kink at `q` than at `p`.
pub fn crossings(p: &Params, q: &Params, samples: &[([f64; 2], f64)]) -> usize {
    let (at, near) = (preactivations(p, samples), preactivations(q, samples));
    at.iter().zip(&near).filter(|(a, b)| (**a < 0.0) != (**b < 0.0)).count()
}

/// `SplitMix64` (Steele, Lea, Flood 2014): a seeded, portable source of directions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SplitMix64(pub u64);

impl SplitMix64 {
    /// The next 64 bits.
    pub fn next_u64(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }

    /// A direction of independent signs, each +1 or −1 from the top bit of one draw, so `E[uuᵀ] = I`.
    pub fn signs(&mut self) -> Vector {
        std::array::from_fn(|_| if self.next_u64() >> 63 == 0 { 1.0 } else { -1.0 })
    }
}

/// A probe radius `h`, positive and finite.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Radius(f64);

impl Radius {
    /// The radius `h`, defined for `0 < h < ∞`.
    pub fn new(h: f64) -> Option<Self> {
        (h > 0.0 && h.is_finite()).then_some(Radius(h))
    }

    /// Its value.
    pub fn get(self) -> f64 {
        self.0
    }
}

/// The slope of `loss` at `p` along `u`, from the two queries `loss(p + hu)` and `loss(p − hu)`.
pub fn slope(loss: &mut impl FnMut(&Vector) -> f64, p: &Vector, h: Radius, u: &Vector) -> f64 {
    let h = h.get();
    let plus: Vector = std::array::from_fn(|i| p[i] + h * u[i]);
    let minus: Vector = std::array::from_fn(|i| p[i] - h * u[i]);
    (loss(&plus) - loss(&minus)) / (2.0 * h)
}

/// One directional measurement: a direction and the slope two loss queries measured along it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Observation {
    /// The direction `u`.
    pub direction: Vector,
    /// `(L(p + hu) − L(p − hu)) / 2h`.
    pub slope: f64,
}

/// Measures the slope along each of `directions`, two queries each, once; every estimator reads these.
pub fn observe(
    loss: &mut impl FnMut(&Vector) -> f64,
    p: &Vector,
    h: Radius,
    directions: &[Vector],
) -> Vec<Observation> {
    directions.iter().map(|u| Observation { direction: *u, slope: slope(loss, p, h, u) }).collect()
}

/// The coordinate control: the slope along each coordinate in turn, `2 · DIM` queries.
pub fn coordinate(loss: &mut impl FnMut(&Vector) -> f64, p: &Vector, h: Radius) -> Vector {
    std::array::from_fn(|i| {
        let mut e = [0.0; DIM];
        e[i] = 1.0;
        slope(loss, p, h, &e)
    })
}

/// The cosine of the angle between `a` and `b`, undefined when either is zero.
pub fn cosine(a: &Vector, b: &Vector) -> Option<f64> {
    let (na, nb) = (norm(a), norm(b));
    (na > 0.0 && nb > 0.0).then(|| dot(a, b) / (na * nb))
}

/// `‖a − g‖ / ‖g‖`: how far `a` misses `g`, in direction and magnitude, relative to `g`.
pub fn relative_error(a: &Vector, g: &Vector) -> f64 {
    let diff: Vector = std::array::from_fn(|i| a[i] - g[i]);
    norm(&diff) / norm(g)
}

/// The inner product `⟨a, b⟩`.
pub fn dot(a: &Vector, b: &Vector) -> f64 {
    a.iter().zip(b).map(|(x, y)| x * y).sum()
}

/// The Euclidean norm `‖a‖`.
pub fn norm(a: &Vector) -> f64 {
    dot(a, a).sqrt()
}

#[cfg(test)]
mod tests {
    use super::{DIM, Radius, SplitMix64, Vector, coordinate, cosine, flatten, observe, unflatten, value_loss};
    use crate::{START, loss, probe_point, samples};

    const G: Vector = [3.0, -1.0, 0.5, 2.0, -4.0, 0.25, 1.0, -2.0, 0.0, 6.0, -0.5, 1.5, -3.0];

    fn linear(p: &Vector) -> f64 {
        G.iter().zip(p).map(|(g, x)| g * x).sum()
    }

    #[test]
    fn flatten_round_trips() {
        assert_eq!(unflatten(&flatten(&START)), START);
    }

    #[test]
    fn coordinates_recover_a_linear_gradient() {
        let mut calls = 0;
        let got = coordinate(
            &mut |p: &Vector| {
                calls += 1;
                linear(p)
            },
            &[0.7; DIM],
            Radius::new(1e-3).expect("positive"),
        );
        assert_eq!(calls, 2 * DIM);
        assert!(got.iter().zip(&G).all(|(a, b)| (a - b).abs() < 1e-9), "{got:?}");
    }

    #[test]
    fn each_observation_measures_its_projection_on_a_linear_loss() {
        let mut rng = SplitMix64(7);
        let dirs: Vec<Vector> = (0..4).map(|_| rng.signs()).collect();
        let mut calls = 0;
        let mut oracle = |p: &Vector| {
            calls += 1;
            linear(p)
        };
        let seen = observe(&mut oracle, &[0.0; DIM], Radius::new(1e-4).expect("positive"), &dirs);
        assert_eq!(calls, 2 * dirs.len());
        for o in seen {
            let want: f64 = o.direction.iter().zip(&G).map(|(a, b)| a * b).sum();
            assert!((o.slope - want).abs() < 1e-6, "{o:?}");
        }
    }

    #[test]
    fn a_seed_repeats_its_stream() {
        let (mut a, mut b) = (SplitMix64(11), SplitMix64(11));
        assert!((0..64).all(|_| a.next_u64() == b.next_u64()));
    }

    #[test]
    fn values_agree_with_reverse_mode_at_the_probe_point() {
        let (samples, p) = (samples(), probe_point());
        let (ad_loss, gradient) = loss(&p, &samples);
        assert!((ad_loss - value_loss(&p, &samples)).abs() < 1e-12);
        let g = flatten(&gradient);
        let mut oracle = |v: &Vector| value_loss(&unflatten(v), &samples);
        let fd = coordinate(&mut oracle, &flatten(&p), Radius::new(1e-4).expect("positive"));
        assert!(cosine(&fd, &g).is_some_and(|c| c > 1.0 - 1e-9), "{fd:?} vs {g:?}");
    }
}
