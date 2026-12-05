use crate::{Bus, Circuit, CircuitCat, Port, Wires, circuit::component, convert_label};
use aluxcat_num::{
    Boolean, Conditional, Convert, Equality, Floating, Fractional, Integral, Logic, MinMax, Num, Order, RealFrac, Truth,
};

impl Boolean for CircuitCat {
    type Bool = bool;
}

impl Truth for CircuitCat {
    fn truth(&self, value: bool) -> bool {
        value
    }
}

impl Logic for CircuitCat {
    fn not(&self) -> Circuit<bool, bool> {
        component("¬")
    }

    fn and(&self) -> Circuit<(bool, bool), bool> {
        component("∧")
    }

    fn or(&self) -> Circuit<(bool, bool), bool> {
        component("∨")
    }

    fn xor(&self) -> Circuit<(bool, bool), bool> {
        component("⊕")
    }
}

impl<A> Conditional<A> for CircuitCat {
    fn if_then_else(&self) -> Circuit<(bool, (A, A)), A> {
        component("mux")
    }
}

impl<A> Equality<A> for CircuitCat {
    fn equal(&self) -> Circuit<(A, A), bool> {
        component("==")
    }

    fn not_equal(&self) -> Circuit<(A, A), bool> {
        component("≠")
    }
}

impl<A> Order<A> for CircuitCat {
    fn less_than(&self) -> Circuit<(A, A), bool> {
        component("<")
    }

    fn greater_than(&self) -> Circuit<(A, A), bool> {
        component(">")
    }

    fn less_or_equal(&self) -> Circuit<(A, A), bool> {
        component("≤")
    }

    fn greater_or_equal(&self) -> Circuit<(A, A), bool> {
        component("≥")
    }
}

impl<A> Num<A> for CircuitCat {
    fn negate(&self) -> Circuit<A, A> {
        component("negate")
    }

    fn add(&self) -> Circuit<(A, A), A> {
        component("+")
    }

    fn sub(&self) -> Circuit<(A, A), A> {
        component("−")
    }

    fn mul(&self) -> Circuit<(A, A), A> {
        component("×")
    }
}

impl<A> Fractional<A> for CircuitCat {
    fn recip(&self) -> Circuit<A, A> {
        component("recip")
    }

    fn divide(&self) -> Circuit<(A, A), A> {
        component("÷")
    }
}

impl<A> Floating<A> for CircuitCat {
    fn exp(&self) -> Circuit<A, A> {
        component("exp")
    }

    fn log(&self) -> Circuit<A, A> {
        component("log")
    }

    fn sqrt(&self) -> Circuit<A, A> {
        component("sqrt")
    }

    fn sin(&self) -> Circuit<A, A> {
        component("sin")
    }

    fn cos(&self) -> Circuit<A, A> {
        component("cos")
    }
}

impl<A> MinMax<A> for CircuitCat {
    fn min(&self) -> Circuit<(A, A), A> {
        component("min")
    }

    fn max(&self) -> Circuit<(A, A), A> {
        component("max")
    }
}

impl<A> Integral<A> for CircuitCat {
    fn quot(&self) -> Circuit<(A, A), A> {
        component("quot")
    }

    fn rem(&self) -> Circuit<(A, A), A> {
        component("rem")
    }
}

impl<A> RealFrac<A> for CircuitCat {
    fn floor(&self) -> Circuit<A, A> {
        component("floor")
    }

    fn ceiling(&self) -> Circuit<A, A> {
        component("ceil")
    }

    fn truncate(&self) -> Circuit<A, A> {
        component("trunc")
    }
}

impl<A, B> Convert<A, B> for CircuitCat
where
    B: Wires,
{
    /// A component labeled by what it converts to, `as i32`.
    fn convert(&self) -> Circuit<A, B> {
        let mut scalars = Vec::new();
        B::scalars(&mut scalars);
        let [scalar] = scalars[..] else { unreachable!("a conversion answers one scalar, not {scalars:?}") };
        let label = convert_label(scalar);
        Circuit::new(move |graph, input| {
            let node = graph.component(label.clone(), input.ports(), 1);
            Bus::Port(Port { node, output: 0 })
        })
    }
}
