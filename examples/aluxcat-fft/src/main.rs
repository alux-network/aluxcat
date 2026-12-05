//! Runs an 8-point FFT written as ordinary Rust, checks it against the DFT, and draws its circuit.

mod fft;

use aluxcat_category::Denote as _;
use aluxcat_circuit::CircuitCat;
use aluxcat_fn::FnCat;
use aluxcat_verilog::VerilogExt as _;
use fft::{Complex, Fft8Cat as _, dft, fft8};

fn main() {
    let signal = [1.0, 2.0, 0.0, -1.0, 1.5, 0.0, 0.25, -3.0].map(|re| Complex { re, im: 0.0 });

    println!("== run: the FFT of {:?}", signal.map(|c| c.re));
    let (fast, slow) = (FnCat.denote(&FnCat.fft8(), signal), dft(signal));
    assert_eq!(fast, fft8(signal), "the morphism runs as the plain function");
    for (k, (f, s)) in fast.iter().zip(&slow).enumerate() {
        println!("X_{k} = {:>8.4} {:+8.4}i   (DFT {:>8.4} {:+8.4}i)", f.re, f.im, s.re, s.im);
    }

    let graph = CircuitCat.fft8().graph();
    let count = |label: &str| graph.nodes().iter().filter(|node| node.label == label).count();
    println!("\n== drawn: {} components: {} ×, {} +, {} −", graph.nodes().len(), count("×"), count("+"), count("−"));
    println!("{}", graph.dot());

    println!("\n== netlist: concat's fft_fc_octet, as a SystemVerilog module");
    println!("{}", graph.verilog("fft_octet"));
}
