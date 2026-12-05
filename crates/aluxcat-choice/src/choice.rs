use alux_shape::Sum2;
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{Cartesian, Category, Cocartesian, Compose, Fork, Join, Terminal};
use aluxcat_fn::Function;
use core::fmt::{self, Debug, Formatter};
use std::rc::Rc;

/// The category of functions with parameters left to choose, concat's `Choice`: a morphism is a
/// function of its input and of parameters it states but does not fix. Composition and forks hold the
/// parameters of both parts, the first part's first.
#[derive(Clone, Copy, Debug, Default)]
pub struct ChoiceCat;

/// A function from `A` to `B` of `arity` parameters, not yet chosen: the morphism of [`ChoiceCat`].
pub struct Choice<A, B> {
    arity: usize,
    run: Rc<dyn Fn(&[f64], A) -> B>,
}

impl<A, B> Choice<A, B> {
    /// States a function of `arity` parameters.
    pub fn new(arity: usize, run: impl Fn(&[f64], A) -> B + 'static) -> Self {
        Self { arity, run: Rc::new(run) }
    }

    /// `exactly f`: `f`, with no parameters to choose.
    pub fn exactly(f: Function<A, B>) -> Self
    where
        A: 'static,
        B: 'static,
    {
        Self::new(0, move |_, a| f.call(a))
    }

    /// How many parameters are left to choose.
    pub fn arity(&self) -> usize {
        self.arity
    }

    /// The function at the chosen `parameters`, of which there are [`arity`](Self::arity).
    ///
    /// # Panics
    ///
    /// When `parameters` is not as long as the arity.
    pub fn call(&self, parameters: &[f64], a: A) -> B {
        assert_eq!(parameters.len(), self.arity, "{} parameters chosen for {}", parameters.len(), self.arity);
        (self.run)(parameters, a)
    }

    /// Chooses the parameters by gradient descent: from `start`, `steps` steps at rate `gamma` against
    /// the gradient of the summed `loss` over `samples`, each found by central differences. Answers
    /// the parameters chosen.
    pub fn fit(
        &self,
        samples: &[(A, B)],
        loss: impl Fn(&B, &B) -> f64,
        start: Vec<f64>,
        gamma: f64,
        steps: usize,
    ) -> Vec<f64>
    where
        A: Clone,
    {
        let total = |p: &[f64]| samples.iter().map(|(a, want)| loss(&self.call(p, a.clone()), want)).sum::<f64>();
        let mut p = start;
        let h = 1e-6;
        for _ in 0..steps {
            let gradient: Vec<f64> = (0..p.len())
                .map(|i| {
                    let (mut up, mut down) = (p.clone(), p.clone());
                    up[i] += h;
                    down[i] -= h;
                    (total(&up) - total(&down)) / (2.0 * h)
                })
                .collect();
            for (x, g) in p.iter_mut().zip(gradient) {
                *x -= gamma * g;
            }
        }
        p
    }
}

impl<A, B> Clone for Choice<A, B> {
    fn clone(&self) -> Self {
        Self { arity: self.arity, run: self.run.clone() }
    }
}

impl<A, B> Debug for Choice<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "choice of {} parameters", self.arity)
    }
}

impl ChoiceCat {
    /// `choose`: a function of `arity` parameters, `f p a`, whose parameters are left to choose.
    pub fn choose<A, B>(&self, arity: usize, f: impl Fn(&[f64], A) -> B + 'static) -> Choice<A, B> {
        Choice::new(arity, f)
    }
}

impl Category for ChoiceCat {
    type Hom<A, B> = Choice<A, B>;
}

impl Cartesian for ChoiceCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for ChoiceCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Terminal for ChoiceCat {
    type Unit = ();
}

impl Indexed for ChoiceCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A, B, C> Compose<A, B, C> for ChoiceCat
where
    A: 'static,
    B: 'static,
    C: 'static,
{
    /// `f`'s parameters, then `g`'s.
    fn compose(&self, g: Choice<B, C>, f: Choice<A, B>) -> Choice<A, C> {
        let split = f.arity;
        Choice::new(f.arity + g.arity, move |p, a| {
            let (pf, pg) = p.split_at(split);
            (g.run)(pg, (f.run)(pf, a))
        })
    }
}

impl<A, C, D> Fork<A, C, D> for ChoiceCat
where
    A: Clone + 'static,
    C: 'static,
    D: 'static,
{
    /// `f`'s parameters, then `g`'s.
    fn fork(&self, f: Choice<A, C>, g: Choice<A, D>) -> Choice<A, (C, D)> {
        let split = f.arity;
        Choice::new(f.arity + g.arity, move |p, a: A| {
            let (pf, pg) = p.split_at(split);
            ((f.run)(pf, a.clone()), (g.run)(pg, a))
        })
    }
}

impl<A, B, C> Join<A, B, C> for ChoiceCat
where
    A: 'static,
    B: 'static,
    C: 'static,
{
    /// `f`'s parameters, then `g`'s, though only the alternative taken reads its own.
    fn join(&self, f: Choice<A, C>, g: Choice<B, C>) -> Choice<Sum2<A, B>, C> {
        let split = f.arity;
        Choice::new(f.arity + g.arity, move |p, sum| {
            let (pf, pg) = p.split_at(split);
            match sum {
                Sum2::A(a) => (f.run)(pf, a),
                Sum2::B(b) => (g.run)(pg, b),
            }
        })
    }
}

impl<A, const N: usize> Project<A, N> for ChoiceCat
where
    A: 'static,
{
    fn project(&self, index: usize) -> Choice<[A; N], A> {
        Choice::new(0, move |_, xs: [A; N]| xs.into_iter().nth(index).expect("an index below the length"))
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for ChoiceCat
where
    A: Clone + 'static,
    B: 'static,
{
    /// Each component's parameters, in order.
    fn tabulate(&self, fs: [Choice<A, B>; N]) -> Choice<A, [B; N]> {
        let arity = fs.iter().map(Choice::arity).sum();
        Choice::new(arity, move |p, a: A| {
            let mut rest = p;
            core::array::from_fn(|i| {
                let (mine, after) = rest.split_at(fs[i].arity);
                rest = after;
                (fs[i].run)(mine, a.clone())
            })
        })
    }
}
