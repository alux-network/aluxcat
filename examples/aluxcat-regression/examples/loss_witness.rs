//! The loss is 1. Which way should the bias move? Prints what a learner sees, then the experimenter's
//! table for the two hidden targets that produce it.

use aluxcat_regression::witness;

fn main() {
    let rows = [witness(1.0, 0.0, 0.25), witness(-1.0, 0.0, 0.25)];
    println!("Current bias: 0. Current loss: {}. Which way is downhill?", rows[0].center);
    println!();
    println!(
        "| Hidden target | Loss at 0 | Loss at −¼ | Loss at +¼ | Bias derivative from probes | Bias derivative from AD |"
    );
    println!("|---:|---:|---:|---:|---:|---:|");
    for w in rows {
        println!("| {:+} | {} | {} | {} | {:+} | {:+} |", w.target, w.center, w.left, w.right, w.probed, w.derived);
    }
    println!();
    println!("Same loss, opposite derivatives: no rule from the loss alone picks the direction.");
    println!("The two probes do: (L(b + h) − L(b − h)) / 2h = 2(b − t) for every h ≠ 0.");
}
