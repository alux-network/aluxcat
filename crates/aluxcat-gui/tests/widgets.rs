//! Interfaces composed around converted functions.

use aluxcat_category::{Compose as _, Fork as _, cat};
use aluxcat_gui::{GuiCat, In, Out};

#[cat]
fn sum(x: i64, y: i64) -> i64 {
    x + y
}

fn slider(label: &str, initial: i64) -> In {
    In::Slider { label: label.to_owned(), min: 0, max: 10, initial }
}

fn shown(label: &str) -> Out {
    Out::Slider { label: label.to_owned(), min: 0, max: 20 }
}

#[test]
fn composition_takes_inputs_from_the_first_and_outputs_from_the_last() {
    let inputs = GuiCat.input::<(i64, i64)>(In::Pair(Box::new(slider("x", 3)), Box::new(slider("y", 4))));
    let ui = GuiCat.compose(GuiCat.output(shown("sum")), GuiCat.compose(GuiCat.sum(), inputs));
    assert_eq!(ui.to_string(), "in  x: slider 0..=10 at 3\nin  y: slider 0..=10 at 4\nout sum: slider 0..=20\n");
    assert_eq!(sum(3, 4), 7);
}

#[test]
fn a_fork_shows_both_outputs() {
    let left = GuiCat.compose(GuiCat.output::<i64>(shown("a")), GuiCat.input(slider("x", 1)));
    let right = GuiCat.output::<i64>(shown("b"));
    let ui = GuiCat.fork(left, right);
    assert_eq!(ui.to_string(), "in  x: slider 0..=10 at 1\nout a: slider 0..=20\nout b: slider 0..=20\n");
}
