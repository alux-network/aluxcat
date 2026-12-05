use alux_shape::Sum2;
use aluxcat_array::{Indexed, Project, Tabulate};
use aluxcat_category::{
    Cartesian, Category, Cocartesian, Compose, Constant, Distl, Distr, Exl, Exr, Fork, Identity, Inl, Inr, It, Join,
    Terminal,
};
use core::fmt::{self, Display, Formatter};
use core::marker::PhantomData;

/// The input widgets for a value, concat's `In`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum In {
    /// No widget: the value is fixed.
    No,
    /// A slider from `min` to `max`, starting at `initial`.
    Slider {
        /// What the slider is labeled.
        label: String,
        /// Its least value.
        min: i64,
        /// Its greatest value.
        max: i64,
        /// Where it starts.
        initial: i64,
    },
    /// A widget for each component of a pair.
    Pair(Box<In>, Box<In>),
}

/// The output widgets for a value, concat's `Out`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Out {
    /// No widget: the value is not shown.
    No,
    /// A slider showing a value from `min` to `max`.
    Slider {
        /// What the slider is labeled.
        label: String,
        /// Its least value.
        min: i64,
        /// Its greatest value.
        max: i64,
    },
    /// A widget for each component of a pair.
    Pair(Box<Out>, Box<Out>),
    /// A function shown as the widgets for its argument and for its result, concat's `:-->`.
    Fn(Box<In>, Box<Out>),
}

impl In {
    /// `mappend`: the first that is a widget.
    #[must_use]
    pub fn or(self, other: In) -> In {
        if self == In::No { other } else { self }
    }
}

/// The category of user interfaces, concat's `Gui`: a morphism from `A` to `B` carries the widgets
/// that enter an `A` and the widgets that show a `B`. Composition takes the first's inputs and the
/// second's outputs; a fork shares the input and shows both outputs side by side. Every other
/// operation has no widgets.
#[derive(Clone, Copy, Debug, Default)]
pub struct GuiCat;

/// The widgets entering an `A` and showing a `B`: the morphism of [`GuiCat`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Gui<A, B> {
    /// The widgets entering the input.
    pub input: In,
    /// The widgets showing the output.
    pub output: Out,
    objects: PhantomData<fn(A) -> B>,
}

impl<A, B> Gui<A, B> {
    /// States the widgets.
    pub fn new(input: In, output: Out) -> Self {
        Self { input, output, objects: PhantomData }
    }

    /// `noGui`: no widgets.
    pub fn none() -> Self {
        Self::new(In::No, Out::No)
    }
}

impl<A, B> Display for Gui<A, B> {
    /// The widgets, one per line: inputs, then outputs.
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        fn input(f: &mut Formatter<'_>, widget: &In) -> fmt::Result {
            match widget {
                In::No => Ok(()),
                In::Slider { label, min, max, initial } => {
                    writeln!(f, "in  {label}: slider {min}..={max} at {initial}")
                }
                In::Pair(a, b) => {
                    input(f, a)?;
                    input(f, b)
                }
            }
        }
        fn output(f: &mut Formatter<'_>, widget: &Out) -> fmt::Result {
            match widget {
                Out::No => Ok(()),
                Out::Slider { label, min, max } => writeln!(f, "out {label}: slider {min}..={max}"),
                Out::Pair(a, b) => {
                    output(f, a)?;
                    output(f, b)
                }
                Out::Fn(a, b) => {
                    input(f, a)?;
                    output(f, b)
                }
            }
        }
        input(f, &self.input)?;
        output(f, &self.output)
    }
}

impl GuiCat {
    /// `input`: the widgets entering an `A`, passing it on.
    pub fn input<A>(&self, widgets: In) -> Gui<A, A> {
        Gui::new(widgets, Out::No)
    }

    /// `output`: the widgets showing an `A`, passing it on.
    pub fn output<A>(&self, widgets: Out) -> Gui<A, A> {
        Gui::new(In::No, widgets)
    }
}

impl Category for GuiCat {
    type Hom<A, B> = Gui<A, B>;
}

impl Cartesian for GuiCat {
    type Prod<A, B> = (A, B);
}

impl Cocartesian for GuiCat {
    type Coprod<A, B> = Sum2<A, B>;
}

impl Terminal for GuiCat {
    type Unit = ();
}

impl Indexed for GuiCat {
    type Arr<A, const N: usize> = [A; N];
}

impl<A> Identity<A> for GuiCat {
    fn id(&self) -> Gui<A, A> {
        Gui::none()
    }
}

impl<A, B, C> Compose<A, B, C> for GuiCat {
    /// `f`'s inputs, `g`'s outputs.
    fn compose(&self, g: Gui<B, C>, f: Gui<A, B>) -> Gui<A, C> {
        Gui::new(f.input, g.output)
    }
}

impl<A, C, D> Fork<A, C, D> for GuiCat {
    /// Either side's inputs, both sides' outputs.
    fn fork(&self, f: Gui<A, C>, g: Gui<A, D>) -> Gui<A, (C, D)> {
        Gui::new(f.input.or(g.input), Out::Pair(Box::new(f.output), Box::new(g.output)))
    }
}

impl<A, B, C> Join<A, B, C> for GuiCat {
    /// No widgets: which alternative is entered is not known.
    fn join(&self, _: Gui<A, C>, _: Gui<B, C>) -> Gui<Sum2<A, B>, C> {
        Gui::none()
    }
}

impl<A, B, const N: usize> Tabulate<A, B, N> for GuiCat {
    /// No widgets, as for a sum.
    fn tabulate(&self, _: [Gui<A, B>; N]) -> Gui<A, [B; N]> {
        Gui::none()
    }
}

impl<A, const N: usize> Project<A, N> for GuiCat {
    fn project(&self, _: usize) -> Gui<[A; N], A> {
        Gui::none()
    }
}

impl<A, B> Constant<A, B> for GuiCat {
    fn constant(&self, _: B) -> Gui<A, B> {
        Gui::none()
    }
}

/// States operations with no widgets.
macro_rules! none {
    ($trait:ident < $($p:ident),* > { $($op:ident : $from:ty => $to:ty),+ $(,)? }) => {
        impl<$($p),*> $trait<$($p),*> for GuiCat {
            $(fn $op(&self) -> Gui<$from, $to> { Gui::none() })+
        }
    };
}

pub(crate) use none;

none!(Exl<A, B> { exl: (A, B) => A });
none!(Exr<A, B> { exr: (A, B) => B });
none!(It<A> { it: A => () });
none!(Inl<A, B> { inl: A => Sum2<A, B> });
none!(Inr<A, B> { inr: B => Sum2<A, B> });
none!(Distl<A, U, V> { distl: (A, Sum2<U, V>) => Sum2<(A, U), (A, V)> });
none!(Distr<U, V, B> { distr: (Sum2<U, V>, B) => Sum2<(U, B), (V, B)> });
