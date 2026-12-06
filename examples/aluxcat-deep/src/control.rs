//! One-step controls at identical parameters and optimizer state. Neither branch advances training.

use crate::{Diagnostics, Optimizer, Vector, cosine, diagnose, norm};

/// The exact-gradient and norm-matched branches at the learner's current optimizer state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Control {
    /// The displacement from the exact gradient.
    pub exact_step: Vector,
    /// Its diagnostics against the exact gradient.
    pub exact: Diagnostics,
    /// The learner step's cosine to the exact-gradient control.
    pub learner_to_exact: Option<f64>,
    /// The norm-matched estimate's displacement; absent for a zero estimate.
    pub matched_step: Option<Vector>,
    /// Its diagnostics, evaluated with the exact gradient.
    pub matched: Option<Diagnostics>,
}

/// Applies exact and norm-matched sensitivities to one shared state, without committing either.
/// Norm matching is a privileged diagnostic, requiring the exact gradient norm.
pub fn control<O: Optimizer>(optimizer: &O, state: &O::State, g: &Vector, estimate: &Vector, step: &Vector) -> Control {
    let exact_step = optimizer.step(state, g).1;
    let size = norm(estimate);
    let matched = (size > 0.0).then(|| estimate.map(|x| x * (norm(g) / size)));
    let matched_step = matched.map(|v| optimizer.step(state, &v).1);
    Control {
        exact_step,
        exact: diagnose(g, g, &exact_step),
        learner_to_exact: cosine(step, &exact_step),
        matched_step,
        matched: matched.zip(matched_step).map(|(v, dp)| diagnose(g, &v, &dp)),
    }
}

/// Whether every nonzero probe component moves both endpoints within 1% of its requested offset.
/// Rejects collapsed endpoints and badly rounded offsets before treating slopes as observations.
pub fn resolved(p: &Vector, directions: &[crate::Observation], radius: f64) -> bool {
    directions.iter().all(|o| {
        p.iter().zip(o.direction).all(|(&x, u)| {
            if u == 0.0 {
                return true;
            }
            let requested = radius * u;
            let a = (x + requested) - x;
            let b = x - (x - requested);
            a.is_finite()
                && b.is_finite()
                && (a - requested).abs() <= 0.01 * requested.abs()
                && (b - requested).abs() <= 0.01 * requested.abs()
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{Adam, Observation, Sgd};

    #[test]
    fn controls_share_state_and_do_not_mutate_it() {
        let adam = Adam::new(0.1, 0.9, 0.999, 1e-8).expect("valid");
        let g = [1.0; 13];
        let estimate = [-2.0; 13];
        let state = adam.step(&adam.initial(), &[3.0; 13]).0;
        let saved = state;
        let dp = adam.step(&state, &estimate).1;
        let branches = control(&adam, &state, &g, &estimate, &dp);
        assert_eq!(state, saved);
        assert_eq!(branches.exact_step.map(f64::to_bits), adam.step(&saved, &g).1.map(f64::to_bits));
        assert_eq!(branches.matched_step, Some(adam.step(&saved, &[-1.0; 13]).1));
    }

    #[test]
    fn sgd_norm_matching_preserves_the_estimated_direction() {
        let sgd = Sgd::new(0.1).expect("valid");
        let g = [1.0; 13];
        let estimate = [2.0; 13];
        let c = control(&sgd, &(), &g, &estimate, &sgd.step(&(), &estimate).1);
        assert_eq!(c.matched_step, Some(c.exact_step));
        assert!(control(&sgd, &(), &g, &[0.0; 13], &[0.0; 13]).matched.is_none());
    }

    #[test]
    fn probe_resolution_rejects_large_parameters() {
        let seen = [Observation { direction: [1.0; 13], slope: 0.0 }];
        assert!(resolved(&[1.0; 13], &seen, 1e-4));
        assert!(!resolved(&[1e12; 13], &seen, 1e-4));
        assert!(!resolved(&[1e19; 13], &seen, 1e-4));
    }
}
