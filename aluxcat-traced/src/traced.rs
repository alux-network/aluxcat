use aluxcat_category::{Cartesian, Category};

/// A value one step late: concat's `DelayCat`.
pub trait Delay<A>: Category {
    /// `delay a₀`: answers `a₀` first, then each input one step after it arrives.
    fn delay(&self, initial: A) -> Self::Hom<A, A>;
}

/// Feedback through a delay: concat's `LoopCat`, made causal.
pub trait Feedback<A, B, C>: Cartesian {
    /// `feedback c₀ f`: each step, `f` takes the input and the state and answers the output and the
    /// next state. The state starts at `c₀`.
    fn feedback(&self, initial: C, f: Self::Hom<Self::Prod<A, C>, Self::Prod<B, C>>) -> Self::Hom<A, B>;
}

/// The meaning of a morphism of a synchronous category: the stream function it runs, step by step.
pub trait RunSeq<A, B>: Category {
    /// The outputs of running `f` from its initial state over `inputs`, one per input.
    fn run(&self, f: &Self::Hom<A, B>, inputs: Vec<A>) -> Vec<B>;
}
