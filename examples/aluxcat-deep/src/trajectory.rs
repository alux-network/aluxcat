//! A training trajectory as repeated composition: observe at `pₜ`, decode `ĝₜ`, step the optimizer to
//! `Δpₜ`, and move to `pₜ + Δpₜ`, from explicit initial parameters, optimizer state and random state.
//! A watcher sees each step read-only, so diagnostics cannot steer the learner.

use crate::estimate::{Decoded, Decoding};
use crate::evaluate::displace;
use crate::net::Params;
use crate::optimize::Optimizer;
use crate::probe::{DIM, Observation, Radius, SplitMix64, Vector, flatten, observe};

/// Where a learner's sensitivity comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sensitivity {
    /// The baseline that is handed the exact gradient; not a probing learner.
    Exact,
    /// Both sides of each coordinate, `2 · DIM` value queries, decoded by least squares (an identity
    /// design, so the coordinate finite differences).
    Coordinates,
    /// `directions` fresh sign directions from the learner's random state, decoded by `decoding`.
    Signs {
        /// Directions per step, at least 1.
        directions: usize,
        /// How they are decoded.
        decoding: Decoding,
    },
}

impl Sensitivity {
    /// Random sign probing, defined for at least one direction per step.
    pub fn signs(directions: usize, decoding: Decoding) -> Option<Self> {
        (directions > 0).then_some(Sensitivity::Signs { directions, decoding })
    }

    /// Its name in the output.
    pub fn name(self) -> &'static str {
        match self {
            Sensitivity::Exact => "exact",
            Sensitivity::Coordinates => "coordinates",
            Sensitivity::Signs { decoding, .. } => decoding.name(),
        }
    }

    /// The directions probed per step; none for the exact baseline.
    pub fn directions(self) -> usize {
        match self {
            Sensitivity::Exact => 0,
            Sensitivity::Coordinates => DIM,
            Sensitivity::Signs { directions, .. } => directions,
        }
    }
}

/// Everything a learner carries from one step to the next.
#[derive(Clone, Debug, PartialEq)]
pub struct Learner<S> {
    /// The parameters `pₜ`.
    pub p: Params,
    /// The optimizer state.
    pub state: S,
    /// The random state its directions are drawn from.
    pub rng: SplitMix64,
}

/// What one step observed, decoded and applied.
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    /// The observations, empty for the exact baseline.
    pub observations: Vec<Observation>,
    /// The sensitivity `ĝₜ`.
    pub decoded: Decoded,
    /// The displacement `Δpₜ`.
    pub displacement: Vector,
}

/// A learner's fixed choices.
#[derive(Clone, Copy, Debug)]
pub struct Setup<'a, O> {
    /// Where the sensitivity comes from.
    pub sensitivity: Sensitivity,
    /// The optimizer.
    pub optimizer: &'a O,
    /// The probe radius.
    pub radius: Radius,
}

impl<O: Optimizer> Setup<'_, O> {
    /// One step from `learner`. `loss` answers value queries; `exact` is called only for the
    /// [`Sensitivity::Exact`] baseline.
    ///
    /// # Panics
    ///
    /// For `Signs` with no directions, which [`Sensitivity::signs`] refuses to build.
    pub fn step(
        &self,
        loss: &mut impl FnMut(&Vector) -> f64,
        exact: impl FnOnce(&Params) -> Vector,
        learner: &Learner<O::State>,
    ) -> (Learner<O::State>, Step) {
        let p = flatten(&learner.p);
        let mut rng = learner.rng.clone();
        let (observations, decoded) = match self.sensitivity {
            Sensitivity::Exact => (Vec::new(), Decoded { estimate: exact(&learner.p), rank: None, condition: None }),
            Sensitivity::Coordinates => {
                let units: Vec<Vector> =
                    (0..DIM).map(|i| std::array::from_fn(|j| if i == j { 1.0 } else { 0.0 })).collect();
                let seen = observe(loss, &p, self.radius, &units);
                let decoded = Decoding::LeastSquares.decode(&seen).expect("DIM observations");
                (seen, decoded)
            }
            Sensitivity::Signs { directions, decoding } => {
                let dirs: Vec<Vector> = (0..directions).map(|_| rng.signs()).collect();
                let seen = observe(loss, &p, self.radius, &dirs);
                let decoded = decoding.decode(&seen).expect("at least one observation");
                (seen, decoded)
            }
        };
        let (state, displacement) = self.optimizer.step(&learner.state, &decoded.estimate);
        let next = Learner { p: displace(&learner.p, &displacement), state, rng };
        (next, Step { observations, decoded, displacement })
    }

    /// `steps` steps from `start`, showing `watch` each `(t, before, step)`. Stops early, answering the
    /// step at which it failed, when a displacement or the next parameters are not finite.
    ///
    /// # Errors
    ///
    /// The step at which the trajectory left the finite numbers.
    pub fn run(
        &self,
        loss: &mut impl FnMut(&Vector) -> f64,
        exact: impl Fn(&Params) -> Vector,
        start: Learner<O::State>,
        steps: usize,
        mut watch: impl FnMut(usize, &Learner<O::State>, &Step),
    ) -> Result<Learner<O::State>, usize> {
        let mut learner = start;
        for t in 0..steps {
            let (next, step) = self.step(loss, &exact, &learner);
            watch(t, &learner, &step);
            if !flatten(&next.p).iter().chain(&step.displacement).all(|x| x.is_finite()) {
                return Err(t);
            }
            learner = next;
        }
        Ok(learner)
    }
}

#[cfg(test)]
mod tests {
    use super::{Learner, Sensitivity, Setup};
    use crate::estimate::Decoding;
    use crate::evaluate::diagnose;
    use crate::optimize::{Adam, Optimizer as _, Sgd};
    use crate::probe::{Radius, SplitMix64, Vector, cosine, flatten, unflatten, value_loss};
    use crate::{loss, probe_point, samples};
    use std::cell::Cell;

    #[test]
    fn diagnostics_and_shadow_decoding_do_not_steer_the_learner() {
        let samples = samples();
        let adam = Adam::new(0.01, 0.9, 0.999, 1e-8).expect("valid");
        let setup = Setup {
            sensitivity: Sensitivity::signs(4, Decoding::LeastSquares).expect("one direction"),
            optimizer: &adam,
            radius: Radius::new(1e-4).expect("positive"),
        };
        let start = Learner { p: probe_point(), state: adam.initial(), rng: SplitMix64(5) };
        let exact = |p: &_| flatten(&loss(p, &samples).1);
        let learner_calls = Cell::new(0);
        let mut oracle = |v: &Vector| {
            learner_calls.set(learner_calls.get() + 1);
            value_loss(&unflatten(v), &samples)
        };
        let quiet = setup.run(&mut oracle, exact, start.clone(), 20, |_, _, _| {});
        let quiet_calls = learner_calls.replace(0);
        let mut watched = 0;
        let loud = setup.run(&mut oracle, exact, start, 20, |_, before, step| {
            let g = exact(&before.p);
            let _ = diagnose(&g, &step.decoded.estimate, &step.displacement);
            let _ = Decoding::Average.decode(&step.observations);
            watched += 1;
        });
        assert_eq!(quiet, loud);
        assert_eq!((quiet_calls, learner_calls.get(), watched), (160, 160, 20));
    }

    #[test]
    fn exact_gradient_sgd_steps_straight_down() {
        let samples = samples();
        let sgd = Sgd::new(0.001).expect("valid");
        let setup = Setup { sensitivity: Sensitivity::Exact, optimizer: &sgd, radius: Radius::new(1e-4).expect("ok") };
        let start = Learner { p: probe_point(), state: (), rng: SplitMix64(0) };
        let mut never = |_: &Vector| -> f64 { panic!("the exact baseline asks no value queries") };
        let exact = |p: &_| flatten(&loss(p, &samples).1);
        let (_, step) = setup.step(&mut never, exact, &start);
        let down = exact(&start.p).map(|g| -g);
        assert!(cosine(&step.displacement, &down).is_some_and(|c| (c - 1.0).abs() < 1e-12));
    }

    #[test]
    fn probing_learners_never_ask_for_the_gradient() {
        let samples = samples();
        let sgd = Sgd::new(0.001).expect("valid");
        for sensitivity in [Sensitivity::Coordinates, Sensitivity::signs(3, Decoding::Average).expect("some")] {
            let setup = Setup { sensitivity, optimizer: &sgd, radius: Radius::new(1e-4).expect("ok") };
            let start = Learner { p: probe_point(), state: (), rng: SplitMix64(0) };
            let mut oracle = |v: &Vector| value_loss(&unflatten(v), &samples);
            let _ = setup.step(&mut oracle, |_| panic!("a probing learner asked for the gradient"), &start);
        }
        assert!(Sensitivity::signs(0, Decoding::Average).is_none());
    }
}
