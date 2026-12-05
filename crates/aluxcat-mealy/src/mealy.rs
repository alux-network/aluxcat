use alux_shape::Sum2;
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{Apply, Cartesian, Category, Closed, Cocartesian, Compose, Curry, Denote, Fork, Join, Terminal};
use aluxcat_fn::{FnCat, Function};
use aluxcat_traced::{Delay, Feedback, RunSeq};
use core::any::type_name;
use core::cell::RefCell;
use core::fmt::{self, Debug, Formatter};
use core::mem;
use std::rc::Rc;

/// The category of Mealy machines: a morphism is a machine that answers one output per input, step
/// by step, keeping state between steps.
#[derive(Clone, Copy, Debug, Default)]
pub struct MealyCat;

/// One running machine from `A` to `B`.
pub type Machine<A, B> = Box<dyn FnMut(A) -> B>;

/// A Mealy machine from `A` to `B`, as the way to start it: the morphism of [`MealyCat`].
pub struct Mealy<A, B>(Rc<dyn Fn() -> Machine<A, B>>);

impl<A, B> Mealy<A, B> {
    /// States a machine by how to start it.
    pub fn new(start: impl Fn() -> Machine<A, B> + 'static) -> Self {
        Self(Rc::new(start))
    }

    /// A machine with no state, answering `f` of each input.
    pub fn pure(f: Function<A, B>) -> Self
    where
        A: 'static,
        B: 'static,
    {
        Self::new(move || {
            let f = f.clone();
            Box::new(move |a| f.call(a))
        })
    }

    /// Starts the machine from its initial state.
    pub fn start(&self) -> Machine<A, B> {
        (self.0)()
    }
}

impl<A, B> Clone for Mealy<A, B> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<A, B> Debug for Mealy<A, B> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "mealy({}) -> {}", type_name::<A>(), type_name::<B>())
    }
}

impl Category for MealyCat {
    type Hom<A, B> = Mealy<A, B>;
}

impl Cartesian for MealyCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for MealyCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Closed for MealyCat {
    type Exp<A, B> = Function<A, B>;
}

impl Terminal for MealyCat {
    type Unit = ();
}

impl<A, B, C> Compose<A, B, C> for MealyCat
where
    A: 'static,
    B: 'static,
    C: 'static,
{
    /// Both machines run, `f` then `g`, each step.
    fn compose(&self, g: Mealy<B, C>, f: Mealy<A, B>) -> Mealy<A, C> {
        Mealy::new(move || {
            let (mut f, mut g) = (f.start(), g.start());
            Box::new(move |a| g(f(a)))
        })
    }
}

impl<A, C, D> Fork<A, C, D> for MealyCat
where
    A: Clone + 'static,
    C: 'static,
    D: 'static,
{
    /// Both machines run on the same input, each step.
    fn fork(&self, f: Mealy<A, C>, g: Mealy<A, D>) -> Mealy<A, (C, D)> {
        Mealy::new(move || {
            let (mut f, mut g) = (f.start(), g.start());
            Box::new(move |a: A| (f(a.clone()), g(a)))
        })
    }
}

impl<A, B, C> Join<A, B, C> for MealyCat
where
    A: 'static,
    B: 'static,
    C: 'static,
{
    /// The machine of the alternative held runs that step; the other keeps its state.
    fn join(&self, f: Mealy<A, C>, g: Mealy<B, C>) -> Mealy<Sum2<A, B>, C> {
        Mealy::new(move || {
            let (mut f, mut g) = (f.start(), g.start());
            Box::new(move |s| match s {
                Sum2::A(a) => f(a),
                Sum2::B(b) => g(b),
            })
        })
    }
}

impl<A> Delay<A> for MealyCat
where
    A: Clone + 'static,
{
    /// A register: answers what it held and holds the input.
    fn delay(&self, initial: A) -> Mealy<A, A> {
        Mealy::new(move || {
            let mut held = initial.clone();
            Box::new(move |a| mem::replace(&mut held, a))
        })
    }
}

impl<A, B, C> Feedback<A, B, C> for MealyCat
where
    A: 'static,
    B: 'static,
    C: Clone + 'static,
{
    /// The state, held between steps, beside each input.
    fn feedback(&self, initial: C, f: Mealy<(A, C), (B, C)>) -> Mealy<A, B> {
        Mealy::new(move || {
            let mut f = f.start();
            let mut state = initial.clone();
            Box::new(move |a| {
                let (b, next) = f((a, state.clone()));
                state = next;
                b
            })
        })
    }
}

impl<A, B> RunSeq<A, B> for MealyCat {
    fn run(&self, f: &Mealy<A, B>, inputs: Vec<A>) -> Vec<B> {
        let machine = f.start();
        inputs.into_iter().map(machine).collect()
    }
}

impl<A, B> Denote<A, B> for MealyCat {
    /// The first step of a fresh machine.
    fn denote(&self, f: &Mealy<A, B>, a: A) -> B {
        f.start()(a)
    }
}

impl Indexed for MealyCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A, const N: usize> Project<A, N> for MealyCat
where
    A: 'static,
{
    fn project(&self, index: usize) -> Mealy<[A; N], A> {
        Mealy::pure(Project::<A, N>::project(&FnCat, index))
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for MealyCat
where
    A: Clone + 'static,
    B: 'static,
{
    /// Every machine runs on the same input, each step.
    fn tabulate(&self, fs: [Mealy<A, B>; N]) -> Mealy<A, [B; N]> {
        Mealy::new(move || {
            let mut machines: Vec<Machine<A, B>> = fs.iter().map(Mealy::start).collect();
            Box::new(move |a: A| core::array::from_fn(|i| machines[i](a.clone())))
        })
    }
}

impl<A, B> Apply<A, B> for MealyCat
where
    A: 'static,
    B: 'static,
{
    fn apply(&self) -> Mealy<(Function<A, B>, A), B> {
        Mealy::pure(FnCat.apply())
    }
}

/// Currying a machine: each step answers a function of the rest of the input that steps the machine
/// once each time it is applied, so a step applying it once is a step of the machine.
impl<A, B, C> Curry<A, B, C> for MealyCat
where
    A: Clone + 'static,
    B: 'static,
    C: 'static,
{
    fn curry(&self, f: Mealy<(A, B), C>) -> Mealy<A, Function<B, C>> {
        Mealy::new(move || {
            let machine = Rc::new(RefCell::new(f.start()));
            Box::new(move |a: A| {
                let machine = machine.clone();
                Function::new(move |b| (machine.borrow_mut())((a.clone(), b)))
            })
        })
    }
}
