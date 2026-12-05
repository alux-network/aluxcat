use crate::{Delay, Feedback, RunSeq};
use alux_ext::ext;
use alux_laws::laws;
use aluxcat_category::{Cartesian, CartesianExt as _, Category, Compose, Exl, Exr, Fork, Identity};
use anyhow::{Result, ensure};
use core::fmt::Debug;

/// States that a delay answers its initial value, then its inputs one step late.
#[ext(name = DelayLaws, defunc(via = laws))]
pub impl<This, A> This
where
    This: Delay<A> + RunSeq<A, A>,
    A: Clone + PartialEq + Debug,
{
    /// Holds that `delay a₀` over `xs` answers `a₀` and then all of `xs` but its last.
    fn a_delay_shifts_by_one_step(&self, input: &(A, Vec<A>)) -> Result<()> {
        let (initial, xs) = input;
        let got = self.run(&self.delay(initial.clone()), xs.clone());
        let want: Vec<A> = core::iter::once(initial.clone()).chain(xs.iter().cloned()).take(xs.len()).collect();
        ensure!(got == want, "delay {initial:?} over {xs:?} answers {got:?}, not {want:?}");
        Ok(())
    }
}

/// States what feedback means: state that is only passed on changes nothing, and swapping the input
/// into the state is a delay.
#[ext(name = FeedbackLaws, defunc(via = laws))]
pub impl<This, A, B, C, AC, BC> This
where
    This: Feedback<A, B, C> + Feedback<A, A, A> + Delay<A> + RunSeq<A, B> + RunSeq<A, A>,
    This: Cartesian<Prod<A, C> = AC> + Cartesian<Prod<B, C> = BC> + Identity<C>,
    This: Exl<A, C> + Exr<A, C> + Compose<AC, A, B> + Compose<AC, C, C> + Fork<AC, B, C>,
    This: Exl<A, A> + Exr<A, A> + Fork<<This as Cartesian>::Prod<A, A>, A, A>,
    <This as Category>::Hom<A, B>: Clone,
    A: Clone + PartialEq + Debug,
    B: PartialEq + Debug,
    C: Clone + Debug,
{
    /// Holds that `feedback c₀ (f × id)` runs as `f`: a state passed on unread changes nothing.
    fn unread_state_changes_nothing(&self, input: &(<This as Category>::Hom<A, B>, C, Vec<A>)) -> Result<()> {
        let (f, initial, xs) = input;
        let looped = self.feedback(initial.clone(), self.cross(f.clone(), self.id()));
        let (got, want) = (self.run(&looped, xs.clone()), self.run(f, xs.clone()));
        ensure!(got == want, "feedback with unread state answers {got:?}, the morphism alone {want:?}");
        Ok(())
    }

    /// Holds that `feedback a₀ swap` is `delay a₀`: answering the state and keeping the input is a
    /// delay.
    fn feeding_the_input_back_is_a_delay(&self, input: &(A, Vec<A>)) -> Result<()> {
        let (initial, xs) = input;
        let swapped = Feedback::<A, A, A>::feedback(self, initial.clone(), self.swap::<A, A>());
        let (got, want) = (self.run(&swapped, xs.clone()), self.run(&self.delay(initial.clone()), xs.clone()));
        ensure!(got == want, "feedback {initial:?} swap answers {got:?}, delay answers {want:?}");
        Ok(())
    }
}

/// States the category laws over whole runs: two morphisms are equal when they run alike over every
/// stream, state included.
#[ext(name = StreamCategoryLaws, defunc(via = laws))]
pub impl<This, A, P> This
where
    This: Identity<A> + Compose<A, A, A> + RunSeq<A, A> + Cartesian<Prod<A, A> = P>,
    This: Fork<A, A, A> + Exl<A, A> + Exr<A, A> + Compose<A, P, A> + RunSeq<A, P>,
    <This as Category>::Hom<A, A>: Clone,
    A: Clone + PartialEq + Debug,
{
    /// Holds that `id ∘ f` and `f ∘ id` run as `f`.
    fn identity_is_neutral_over_runs(&self, input: &(<This as Category>::Hom<A, A>, Vec<A>)) -> Result<()> {
        let (f, xs) = input;
        let want = self.run(f, xs.clone());
        let left = self.run(&self.compose(self.id(), f.clone()), xs.clone());
        let right = self.run(&self.compose(f.clone(), self.id()), xs.clone());
        ensure!(left == want && right == want, "id ∘ f runs {left:?}, f ∘ id {right:?}, f {want:?}");
        Ok(())
    }

    /// Holds that `h ∘ (g ∘ f)` and `(h ∘ g) ∘ f` run alike.
    #[allow(clippy::type_complexity)]
    fn composition_is_associative_over_runs(
        &self,
        input: &(<This as Category>::Hom<A, A>, <This as Category>::Hom<A, A>, <This as Category>::Hom<A, A>, Vec<A>),
    ) -> Result<()> {
        let (f, g, h, xs) = input;
        let right = self.compose(h.clone(), self.compose(g.clone(), f.clone()));
        let left = self.compose(self.compose(h.clone(), g.clone()), f.clone());
        let (got, want) = (self.run(&right, xs.clone()), self.run(&left, xs.clone()));
        ensure!(got == want, "h ∘ (g ∘ f) runs {got:?}, (h ∘ g) ∘ f runs {want:?}");
        Ok(())
    }

    /// Holds that `exl ∘ (f △ g)` runs as `f` and `exr ∘ (f △ g)` as `g`: each branch of a fork keeps
    /// its own state.
    fn projections_take_a_fork_apart_over_runs(
        &self,
        input: &(<This as Category>::Hom<A, A>, <This as Category>::Hom<A, A>, Vec<A>),
    ) -> Result<()> {
        let (f, g, xs) = input;
        let left = self.compose(self.exl(), self.fork(f.clone(), g.clone()));
        let right = self.compose(self.exr(), self.fork(f.clone(), g.clone()));
        ensure!(self.run(&left, xs.clone()) == self.run(f, xs.clone()), "exl ∘ (f △ g) does not run as f");
        ensure!(self.run(&right, xs.clone()) == self.run(g, xs.clone()), "exr ∘ (f △ g) does not run as g");
        Ok(())
    }
}
