use crate::{
    Boolean, Conditional, Equality, Floating, Fractional, Implication, ImplicationExt as _, Logic, MinMax, Num,
    NumExt as _, Order, Truth,
};
use alux_ext::ext;
use alux_laws::{Given, given, laws};
use aluxcat_category::{Cartesian, CartesianExt as _, Category, Compose, Constant, Denote, Exl, Exr, Fork, Identity};

/// The relative tolerance of an approximate law: `|lhs − rhs| ≤ TOLERANCE · (1 + |rhs|)`.
pub const TOLERANCE: f32 = 1e-6;
use anyhow::{Result, bail, ensure};
use core::fmt::Debug;

/// States the connectives' Boolean algebra.
#[ext(name = LogicLaws, defunc(via = laws))]
pub impl<This, Bl, P> This
where
    This: Logic + Boolean<Bool = Bl> + Cartesian<Prod<Bl, Bl> = P> + Exl<Bl, Bl> + Exr<Bl, Bl>,
    This: Compose<Bl, Bl, Bl> + Compose<P, Bl, Bl> + Compose<P, P, Bl> + Compose<P, P, P> + Fork<P, Bl, Bl>,
    This: Denote<Bl, Bl> + Denote<P, Bl>,
    <This as Category>::Hom<Bl, Bl>: Clone,
    Bl: Clone + PartialEq + Debug,
    P: Clone + Debug,
{
    /// Holds that `not ∘ not` is the identity.
    fn not_is_an_involution(&self, b: &Bl) -> Result<()> {
        let twice = self.compose(self.not(), self.not());
        let got = self.denote(&twice, b.clone());
        ensure!(got == *b, "not (not {b:?}) is {got:?}");
        Ok(())
    }

    /// Holds that `not ∘ and` is `or ∘ (not × not)` and `not ∘ or` is `and ∘ (not × not)`.
    fn de_morgan(&self, p: &P) -> Result<()> {
        let nand = self.compose(self.not(), self.and());
        let or_nots = self.compose(self.or(), self.cross(self.not(), self.not()));
        let (got, want) = (self.denote(&nand, p.clone()), self.denote(&or_nots, p.clone()));
        ensure!(got == want, "not (and {p:?}) is {got:?}, or of the negations is {want:?}");
        let nor = self.compose(self.not(), self.or());
        let and_nots = self.compose(self.and(), self.cross(self.not(), self.not()));
        let (got, want) = (self.denote(&nor, p.clone()), self.denote(&and_nots, p.clone()));
        ensure!(got == want, "not (or {p:?}) is {got:?}, and of the negations is {want:?}");
        Ok(())
    }

    /// Holds that `xor` is `or` without `and`.
    fn xor_is_or_without_and(&self, p: &P) -> Result<()> {
        let nand = self.compose(self.not(), self.and());
        let spelled = self.compose(self.and(), self.fork(self.or(), nand));
        let (got, want) = (self.denote(&self.xor(), p.clone()), self.denote(&spelled, p.clone()));
        ensure!(got == want, "xor {p:?} is {got:?}, or without and is {want:?}");
        Ok(())
    }
}

/// States that a choice picks one of its alternatives by its condition.
#[ext(name = ConditionalLaws, defunc(via = laws))]
pub impl<This, A, Bl, P, Q> This
where
    This: Conditional<A> + Logic + Boolean<Bool = Bl> + Cartesian<Prod<A, A> = P> + Cartesian<Prod<Bl, P> = Q>,
    This: Exl<Bl, P> + Exr<Bl, P> + Exl<A, A> + Exr<A, A> + Fork<Q, Bl, P> + Fork<P, A, A>,
    This: Compose<Q, P, A> + Compose<Q, Bl, Bl> + Compose<Q, P, P> + Compose<Q, Q, A>,
    This: Denote<Q, A>,
    Q: Clone + Debug,
    A: PartialEq + Debug,
{
    /// Holds that `if` answers one of its two alternatives.
    fn a_choice_is_one_of_its_alternatives(&self, q: &Q) -> Result<()> {
        let chosen = self.denote(&self.if_then_else(), q.clone());
        let then_branch = self.denote(&self.compose(Exl::<A, A>::exl(self), Exr::<Bl, P>::exr(self)), q.clone());
        let else_branch = self.denote(&self.compose(Exr::<A, A>::exr(self), Exr::<Bl, P>::exr(self)), q.clone());
        ensure!(chosen == then_branch || chosen == else_branch, "if {q:?} answers neither alternative: {chosen:?}");
        Ok(())
    }

    /// Holds that negating the condition and swapping the alternatives chooses the same.
    fn negating_the_condition_swaps_the_alternatives(&self, q: &Q) -> Result<()> {
        let flipped = self.compose(self.if_then_else(), self.cross(self.not(), self.swap::<A, A>()));
        let (got, want) = (self.denote(&flipped, q.clone()), self.denote(&self.if_then_else(), q.clone()));
        ensure!(got == want, "if with the condition negated answers {got:?}, if answers {want:?}");
        Ok(())
    }
}

/// States that equality tells exactly the equal pairs, symmetrically, and that `≠` is its negation.
#[ext(name = EqualityLaws, defunc(via = laws))]
pub impl<This, A, Bl, P> This
where
    This: Equality<A> + Logic + Boolean<Bool = Bl> + Cartesian<Prod<A, A> = P> + Exl<A, A> + Exr<A, A>,
    This: Identity<A> + Fork<A, A, A> + Fork<P, A, A> + Compose<A, P, Bl> + Compose<P, P, Bl> + Compose<P, Bl, Bl>,
    This: Denote<A, Bl> + Denote<P, Bl> + Denote<P, A>,
    P: Clone + Debug,
    A: PartialEq + Debug,
    Bl: PartialEq + Debug,
{
    /// Holds that a pair is equal exactly when its components are, and that `equal` is symmetric.
    fn equality_tells_equal_components(&self, p: &P) -> Result<()> {
        let (a, b) = (self.denote(&Exl::<A, A>::exl(self), p.clone()), self.denote(&Exr::<A, A>::exr(self), p.clone()));
        let truth = self.denote(&self.compose(self.equal(), self.dup()), a);
        let told = self.denote(&self.equal(), p.clone());
        let b_again = self.denote(&Exr::<A, A>::exr(self), p.clone());
        let a_again = self.denote(&Exl::<A, A>::exl(self), p.clone());
        ensure!((told == truth) == (a_again == b_again), "equal {p:?} is {told:?}, though {a_again:?} vs {b:?}");
        let swapped = self.denote(&self.compose(self.equal(), self.swap::<A, A>()), p.clone());
        ensure!(swapped == told, "equal is not symmetric on {p:?}");
        Ok(())
    }

    /// Holds that `≠` is `not ∘ ==`.
    fn not_equal_is_not_equal(&self, p: &P) -> Result<()> {
        let spelled = self.compose(self.not(), self.equal());
        let (got, want) = (self.denote(&self.not_equal(), p.clone()), self.denote(&spelled, p.clone()));
        ensure!(got == want, "not_equal {p:?} is {got:?}, not (equal) is {want:?}");
        Ok(())
    }
}

/// States that the four comparisons are one order, read four ways.
#[ext(name = OrderLaws, defunc(via = laws))]
pub impl<This, A, Bl, P, BB> This
where
    This: Order<A> + Logic + Boolean<Bool = Bl> + Cartesian<Prod<A, A> = P> + Cartesian<Prod<Bl, Bl> = BB>,
    This: Exl<A, A> + Exr<A, A> + Fork<P, A, A> + Fork<P, Bl, Bl>,
    This: Compose<P, P, Bl> + Compose<P, Bl, Bl> + Compose<P, BB, Bl>,
    This: Denote<P, Bl>,
    P: Clone + Debug,
    Bl: PartialEq + Debug,
{
    /// Holds that `<` is `not ∘ >=`, `>` is `< ∘ swap`, `<=` is `>= ∘ swap`, and `<=` is `< or ==`.
    fn the_comparisons_are_one_order(&self, p: &P) -> Result<()> {
        let at = |f: &<This as Category>::Hom<P, Bl>| self.denote(f, p.clone());
        let lt = at(&self.less_than());
        ensure!(lt == at(&self.compose(self.not(), self.greater_or_equal())), "< is not the negation of >= on {p:?}");
        ensure!(
            at(&self.greater_than()) == at(&self.compose(self.less_than(), self.swap::<A, A>())),
            "> is not swapped < on {p:?}"
        );
        ensure!(
            at(&self.less_or_equal()) == at(&self.compose(self.greater_or_equal(), self.swap::<A, A>())),
            "<= is not swapped >= on {p:?}"
        );
        let spelled = self.compose(self.or(), self.fork(self.less_than(), self.equal()));
        ensure!(at(&self.less_or_equal()) == at(&spelled), "<= is not < or == on {p:?}");
        Ok(())
    }
}

/// States the ring laws arithmetic keeps: commutativity, and subtraction as adding the negation.
#[ext(name = NumLaws, defunc(via = laws))]
pub impl<This, A, P> This
where
    This: Num<A> + Cartesian<Prod<A, A> = P> + Exl<A, A> + Exr<A, A> + Fork<P, A, A>,
    This: Compose<A, A, A> + Compose<P, P, A> + Compose<P, A, A>,
    This: Denote<A, A> + Denote<P, A> + Identity<A> + Fork<A, A, A> + Compose<A, P, A>,
    A: Clone + PartialEq + Debug,
    P: Clone + Debug,
{
    /// Holds that `negate ∘ negate` is the identity.
    fn negate_is_an_involution(&self, a: &A) -> Result<()> {
        let got = self.denote(&self.compose(self.negate(), self.negate()), a.clone());
        ensure!(got == *a, "negate (negate {a:?}) is {got:?}");
        Ok(())
    }

    /// Holds that `zero` is neutral for `+`: `add ∘ (id △ zero) = id`.
    fn zero_is_neutral_for_add(&self, a: &A) -> Result<()> {
        let with_zero = self.compose(self.add(), self.fork(self.id(), self.zero()));
        let got = self.denote(&with_zero, a.clone());
        ensure!(got == *a, "{a:?} + zero is {got:?}");
        Ok(())
    }

    /// Holds that `+` and `*` are commutative and that `a - b` is `a + negate b`.
    fn arithmetic_on_a_pair(&self, p: &P) -> Result<()> {
        let at = |f: &<This as Category>::Hom<P, A>| self.denote(f, p.clone());
        ensure!(at(&self.add()) == at(&self.compose(self.add(), self.swap::<A, A>())), "+ is not commutative on {p:?}");
        ensure!(at(&self.mul()) == at(&self.compose(self.mul(), self.swap::<A, A>())), "* is not commutative on {p:?}");
        let spelled = self.compose(self.add(), self.second::<A, A, A>(self.negate()));
        ensure!(at(&self.sub()) == at(&spelled), "- is not + negate on {p:?}");
        Ok(())
    }
}

/// States implication by its truth table.
#[ext(name = ImpliesLaws, defunc(via = laws))]
pub impl<This, Bl, BB> This
where
    This: Implication + Truth + Boolean<Bool = Bl> + Cartesian<Prod<Bl, Bl> = BB>,
    This: Constant<Bl, Bl> + Fork<Bl, Bl, Bl> + Compose<Bl, BB, Bl> + Denote<Bl, Bl>,
    Bl: PartialEq + Debug,
{
    /// Holds that `p ⇒ q` is false exactly when `p` is true and `q` false.
    fn implication_is_its_truth_table(&self, input: &(bool, bool)) -> Result<()> {
        let (p, q) = *input;
        let pair = self.fork(self.constant(self.truth(p)), self.constant(self.truth(q)));
        let got = self.denote(&self.compose(self.implies(), pair), self.truth(false));
        let want = self.truth(!p || q);
        ensure!(got == want, "{p} ⇒ {q} is {got:?}, its truth table says {want:?}");
        Ok(())
    }
}

/// States that division by what is not zero is multiplying by the reciprocal.
#[ext(name = FractionalLaws, defunc(via = laws))]
pub impl<This, A, P, Bl, BB> This
where
    This: Fractional<A> + Equality<A> + Implication + Truth + Cartesian<Prod<A, A> = P> + Boolean<Bool = Bl>,
    This: Cartesian<Prod<Bl, Bl> = BB> + Exl<A, A> + Exr<A, A> + Fork<P, A, A> + Identity<A> + Fork<A, A, A>,
    This: Compose<P, A, A> + Compose<P, P, A> + Compose<P, P, Bl> + Compose<A, P, A> + Denote<P, A> + Denote<P, Bl>,
    This: Fork<P, Bl, Bl> + Compose<P, BB, Bl>,
    A: PartialEq + Debug,
    P: Clone + Debug,
    Bl: PartialEq + Debug,
{
    /// Holds that `b ≠ 0 ⇒ a / b = a * recip b`, the precondition part of the law's term.
    ///
    /// Where `b = 0` the precondition does not hold, and the law answers `Given::Vacuous`, so a check
    /// counts the inputs that tested the equation itself.
    fn division_is_multiplying_by_the_reciprocal(&self, p: &P) -> Result<Given> {
        let spelled = || self.compose(self.mul(), self.second::<A, A, A>(self.recip()));
        let nonzero = || self.compose(self.not_equal(), self.fork(self.exr(), self.compose(self.zero(), self.exr())));
        given!(self.denote(&nonzero(), p.clone()) == self.truth(true));
        let law = self.guarded(nonzero(), self.agree(self.divide(), spelled()));
        if self.denote(&law, p.clone()) != self.truth(true) {
            let (got, want) = (self.denote(&self.divide(), p.clone()), self.denote(&spelled(), p.clone()));
            bail!("b ≠ 0 ⇒ a / b = a · recip b fails on {p:?}: divided is {got:?}, times the reciprocal is {want:?}");
        }
        Ok(Given::Holds)
    }
}

/// States that `min` and `max` each answer one of the pair, the least and the greatest.
#[ext(name = MinMaxLaws, defunc(via = laws))]
pub impl<This, A, P> This
where
    This: MinMax<A> + Cartesian<Prod<A, A> = P> + Exl<A, A> + Exr<A, A> + Denote<P, A>,
    A: PartialOrd + Debug,
    P: Clone + Debug,
{
    /// Holds that `min` and `max` answer components of the pair, ordered, and together both.
    fn min_and_max_are_the_pair_in_order(&self, p: &P) -> Result<()> {
        let (a, b) = (self.denote(&self.exl(), p.clone()), self.denote(&self.exr(), p.clone()));
        let (least, greatest) = (self.denote(&self.min(), p.clone()), self.denote(&self.max(), p.clone()));
        ensure!(least <= greatest, "min {least:?} is above max {greatest:?} on {p:?}");
        ensure!(
            (least == a && greatest == b) || (least == b && greatest == a),
            "min {least:?} and max {greatest:?} are not the pair {p:?} in order"
        );
        Ok(())
    }
}

/// States what the elementary functions keep exactly, rounding and all: `exp`, `log`, and `sqrt`
/// keep the order of positive numbers, `exp` and `sqrt` answer no negative number, `sin` is odd, and
/// `cos` is even.
#[ext(name = FloatingLaws, defunc(via = laws))]
pub impl<This, A, P, Bl, BB> This
where
    This: Floating<A> + Order<A> + Equality<A> + Implication + Truth + Boolean<Bool = Bl>,
    This: Cartesian<Prod<A, A> = P> + Cartesian<Prod<Bl, Bl> = BB> + Exl<A, A> + Exr<A, A> + Identity<A>,
    This: Fork<P, A, A> + Fork<A, A, A> + Fork<P, Bl, Bl> + Fork<A, Bl, Bl> + Fork<P, P, P>,
    This: Compose<P, A, A> + Compose<A, A, A> + Compose<A, P, A> + Compose<P, P, A> + Compose<P, P, Bl>,
    This: Compose<A, P, Bl> + Compose<P, BB, Bl> + Compose<A, BB, Bl>,
    This: Denote<P, Bl> + Denote<A, Bl> + Denote<P, P> + Denote<A, A>,
    A: Clone + Debug,
    P: Clone + Debug,
    Bl: PartialEq + Debug,
{
    /// Holds that `0 < a ≤ b ⇒ f a ≤ f b` for `f` each of `exp`, `log`, and `sqrt`.
    fn exp_log_and_sqrt_keep_the_order_of_positive_numbers(&self, p: &P) -> Result<Given> {
        let positive = || self.compose(self.less_than(), self.fork(self.compose(self.zero(), self.exl()), self.exl()));
        let ordered = || self.compose(self.and(), self.fork(positive(), self.less_or_equal()));
        given!(self.denote(&ordered(), p.clone()) == self.truth(true));
        let functions: [(&str, fn(&This) -> This::Hom<A, A>); 3] =
            [("exp", |cat| cat.exp()), ("log", |cat| cat.log()), ("sqrt", |cat| cat.sqrt())];
        for (name, f) in functions {
            let both = || self.cross(f(self), f(self));
            let law = self.guarded(ordered(), self.compose(self.less_or_equal(), both()));
            if self.denote(&law, p.clone()) != self.truth(true) {
                let applied = self.denote(&both(), p.clone());
                bail!("0 < a ≤ b ⇒ {name} a ≤ {name} b fails on {p:?}: {name} answers {applied:?}");
            }
        }
        Ok(Given::Holds)
    }

    /// Holds that `0 ≤ exp a` and `0 ≤ a ⇒ 0 ≤ sqrt a`.
    fn exp_and_sqrt_answer_no_negative_number(&self, a: &A) -> Result<()> {
        let at_least_zero = |f| self.compose(self.less_or_equal(), self.fork(self.zero(), f));
        let exp = at_least_zero(self.exp());
        ensure!(self.denote(&exp, a.clone()) == self.truth(true), "exp {a:?} is negative");
        let sqrt = self.guarded(at_least_zero(self.id()), at_least_zero(self.sqrt()));
        ensure!(self.denote(&sqrt, a.clone()) == self.truth(true), "sqrt {a:?} is negative");
        Ok(())
    }

    /// Holds that `sin (-a) = -(sin a)` and `cos (-a) = cos a`.
    fn sin_is_odd_and_cos_is_even(&self, a: &A) -> Result<()> {
        let odd = self.agree(self.compose(self.sin(), self.negate()), self.compose(self.negate(), self.sin()));
        ensure!(self.denote(&odd, a.clone()) == self.truth(true), "sin (-{a:?}) is not -(sin {a:?})");
        let even = self.agree(self.compose(self.cos(), self.negate()), self.cos());
        ensure!(self.denote(&even, a.clone()) == self.truth(true), "cos (-{a:?}) is not cos {a:?}");
        Ok(())
    }
}

/// States the elementary functions' inverse equations, up to rounding: each side within
/// [`TOLERANCE`] of the other, relative to its size, as the morphism `near(lhs, rhs)`, so every
/// interpreter reads the approximation as part of the law.
#[ext(name = FloatingInverseLaws, defunc(via = laws))]
pub impl<This, A, P, Bl, BB> This
where
    This: Floating<A> + MinMax<A> + Order<A> + Implication + Truth + Boolean<Bool = Bl> + Constant<A, A>,
    This: Cartesian<Prod<A, A> = P> + Cartesian<Prod<Bl, Bl> = BB> + Identity<A> + Fork<A, A, A> + Fork<A, Bl, Bl>,
    This: Compose<A, A, A> + Compose<A, P, A> + Compose<A, P, Bl> + Compose<A, BB, Bl>,
    This: Denote<A, Bl> + Denote<A, A>,
    <This as Category>::Hom<A, A>: Clone,
    A: Clone + Debug + From<f32>,
    Bl: PartialEq + Debug,
{
    /// Holds that `exp ∘ log ≈ id` on positive numbers.
    fn exp_undoes_log(&self, a: &A) -> Result<Given> {
        let positive = self.compose(self.less_than(), self.fork(self.zero(), self.id()));
        given!(self.denote(&positive, a.clone()) == self.truth(true));
        let law = self.guarded(positive, self.near(self.compose(self.exp(), self.log()), self.id()));
        ensure!(self.denote(&law, a.clone()) == self.truth(true), "exp (log {a:?}) is not near {a:?}");
        Ok(Given::Holds)
    }

    /// Holds that `log ∘ exp ≈ id` where `exp` neither overflows nor underflows, `|a| ≤ 700`.
    fn log_undoes_exp(&self, a: &A) -> Result<Given> {
        let bound = self.constant(A::from(700.0));
        let moderate = self.compose(self.less_or_equal(), self.fork(self.abs(self.id()), bound));
        given!(self.denote(&moderate, a.clone()) == self.truth(true));
        let law = self.guarded(moderate, self.near(self.compose(self.log(), self.exp()), self.id()));
        ensure!(self.denote(&law, a.clone()) == self.truth(true), "log (exp {a:?}) is not near {a:?}");
        Ok(Given::Holds)
    }

    /// Holds that `sqrt a · sqrt a ≈ a` where `0 ≤ a`.
    fn sqrt_squared_is_the_number(&self, a: &A) -> Result<Given> {
        let at_least_zero = self.compose(self.less_or_equal(), self.fork(self.zero(), self.id()));
        given!(self.denote(&at_least_zero, a.clone()) == self.truth(true));
        let squared = self.compose(self.square(), self.sqrt());
        let law = self.guarded(at_least_zero, self.near(squared, self.id()));
        ensure!(self.denote(&law, a.clone()) == self.truth(true), "sqrt {a:?} squared is not near {a:?}");
        Ok(Given::Holds)
    }

    /// Holds that `sin² + cos² ≈ 1`.
    fn sin_and_cos_are_on_the_unit_circle(&self, a: &A) -> Result<()> {
        let sum = self.compose(
            self.add(),
            self.fork(self.compose(self.square(), self.sin()), self.compose(self.square(), self.cos())),
        );
        let law = self.near(sum, self.constant(A::from(1.0)));
        ensure!(self.denote(&law, a.clone()) == self.truth(true), "sin² {a:?} + cos² {a:?} is not near 1");
        Ok(())
    }
}

/// The approximate equations laws state up to rounding.
#[ext(name = ApproxExt)]
pub impl<This> This
where
    This: Category,
{
    /// `near(lhs, rhs)`: `|lhs − rhs| ≤ TOLERANCE · (1 + |rhs|)`, as a morphism to truth values.
    fn near<X, A, P, Bl>(&self, lhs: This::Hom<X, A>, rhs: This::Hom<X, A>) -> This::Hom<X, Bl>
    where
        This: Num<A> + MinMax<A> + Order<A> + Constant<X, A> + Boolean<Bool = Bl> + Cartesian<Prod<A, A> = P>,
        This: Fork<X, A, A> + Compose<X, A, A> + Compose<X, P, A> + Compose<X, P, Bl>,
        This::Hom<X, A>: Clone,
        A: From<f32>,
    {
        let difference = self.abs(Compose::<X, P, A>::compose(self, self.sub(), self.fork(lhs, rhs.clone())));
        let size = Compose::<X, P, A>::compose(self, self.add(), self.fork(self.constant(A::from(1.0)), self.abs(rhs)));
        let allowed = Compose::<X, P, A>::compose(self, self.mul(), self.fork(self.constant(A::from(TOLERANCE)), size));
        Compose::<X, P, Bl>::compose(self, self.less_or_equal(), self.fork(difference, allowed))
    }
}
