use crate::Feedback;
use alux_ext::ext;
use aluxcat_category::{Cartesian, CartesianExt as _, Category, Compose, Exl, Exr, Fork, Identity};

/// Stream combinators derived from feedback, concat's `Synchronous`.
#[ext(name = SynchronousExt)]
pub impl<This> This
where
    This: Category,
{
    /// `scanl f b₀`: each step answers `f (b, a)`, `b` the previous answer and at first `b₀`.
    fn scanl<A, B, P, Q, R>(&self, initial: B, f: This::Hom<P, B>) -> This::Hom<A, B>
    where
        This: Feedback<A, B, B> + Cartesian<Prod<B, A> = P> + Cartesian<Prod<A, B> = Q> + Cartesian<Prod<B, B> = R>,
        This: Exl<A, B> + Exr<A, B> + Fork<Q, B, A> + Compose<Q, P, B> + Identity<B> + Fork<B, B, B>,
        This: Compose<Q, B, R>,
    {
        let step = Compose::<Q, P, B>::compose(self, f, self.swap::<A, B>());
        self.feedback(initial, Compose::<Q, B, R>::compose(self, self.dup(), step))
    }
}
