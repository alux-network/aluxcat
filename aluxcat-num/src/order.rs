use crate::{Boolean, Conditional};
use alux_ext::ext;
use aluxcat_category::{Cartesian, Category, Compose, Fork, Identity};

/// Equality on `A`.
pub trait Equality<A>: Boolean {
    /// `a == b`.
    fn equal(&self) -> Self::Hom<Self::Prod<A, A>, Self::Bool>;

    /// `a != b`.
    fn not_equal(&self) -> Self::Hom<Self::Prod<A, A>, Self::Bool>;
}

/// A total order on `A`.
pub trait Order<A>: Equality<A> {
    /// `a < b`.
    fn less_than(&self) -> Self::Hom<Self::Prod<A, A>, Self::Bool>;

    /// `a > b`.
    fn greater_than(&self) -> Self::Hom<Self::Prod<A, A>, Self::Bool>;

    /// `a <= b`.
    fn less_or_equal(&self) -> Self::Hom<Self::Prod<A, A>, Self::Bool>;

    /// `a >= b`.
    fn greater_or_equal(&self) -> Self::Hom<Self::Prod<A, A>, Self::Bool>;
}

/// The least and the greatest of two, as primitives: concat's `MinMaxCat`. An interpretation that
/// can say more about them than about a choice states them itself, as interval analysis does.
pub trait MinMax<A>: Cartesian {
    /// `min`.
    fn min(&self) -> Self::Hom<Self::Prod<A, A>, A>;

    /// `max`.
    fn max(&self) -> Self::Hom<Self::Prod<A, A>, A>;
}

/// The least and the greatest of two, which every ordered category with choice derives.
#[ext(name = OrderExt)]
pub impl<This> This
where
    This: Category,
{
    /// `min`: `if a <= b then a else b`.
    fn minimum<A>(&self) -> This::Hom<This::Prod<A, A>, A>
    where
        This: Order<A>
            + Conditional<A>
            + Identity<<This as Cartesian>::Prod<A, A>>
            + Fork<<This as Cartesian>::Prod<A, A>, <This as Boolean>::Bool, <This as Cartesian>::Prod<A, A>>,
        This: Compose<
                <This as Cartesian>::Prod<A, A>,
                <This as Cartesian>::Prod<<This as Boolean>::Bool, <This as Cartesian>::Prod<A, A>>,
                A,
            >,
    {
        self.choose_by(self.less_or_equal())
    }

    /// `max`: `if a >= b then a else b`.
    fn maximum<A>(&self) -> This::Hom<This::Prod<A, A>, A>
    where
        This: Order<A>
            + Conditional<A>
            + Identity<<This as Cartesian>::Prod<A, A>>
            + Fork<<This as Cartesian>::Prod<A, A>, <This as Boolean>::Bool, <This as Cartesian>::Prod<A, A>>,
        This: Compose<
                <This as Cartesian>::Prod<A, A>,
                <This as Cartesian>::Prod<<This as Boolean>::Bool, <This as Cartesian>::Prod<A, A>>,
                A,
            >,
    {
        self.choose_by(self.greater_or_equal())
    }

    /// The left of a pair where `test` holds of it, otherwise the right.
    fn choose_by<A>(&self, test: This::Hom<This::Prod<A, A>, This::Bool>) -> This::Hom<This::Prod<A, A>, A>
    where
        This: Boolean + Conditional<A> + Identity<<This as Cartesian>::Prod<A, A>>,
        This: Fork<<This as Cartesian>::Prod<A, A>, <This as Boolean>::Bool, <This as Cartesian>::Prod<A, A>>,
        This: Compose<
                <This as Cartesian>::Prod<A, A>,
                <This as Cartesian>::Prod<<This as Boolean>::Bool, <This as Cartesian>::Prod<A, A>>,
                A,
            >,
    {
        self.compose(self.if_then_else(), self.fork(test, self.id()))
    }
}
