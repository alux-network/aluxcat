use crate::{Circuit, CircuitCat};
use aluxcat_rep::{Alternatives, Fields};

impl<A, F> Fields<A, F> for CircuitCat {
    /// A struct travels on its fields' wires, so taking it apart is no component.
    fn repr_fields(&self) -> Circuit<A, F> {
        Circuit::new(|_, input| input)
    }

    /// Making a struct from its fields' wires is no component either.
    fn abst_fields(&self) -> Circuit<F, A> {
        Circuit::new(|_, input| input)
    }
}

impl<A, S> Alternatives<A, S> for CircuitCat {
    /// An enum travels on its alternative's wires.
    fn repr_alternative(&self) -> Circuit<A, S> {
        Circuit::new(|_, input| input)
    }

    /// Making an enum from its alternative's wires is no component.
    fn abst_alternative(&self) -> Circuit<S, A> {
        Circuit::new(|_, input| input)
    }
}
