//! Renders a functional image as text, and writes it and a shade as GLSL.

mod image;

use aluxcat::category::Denote as _;
use aluxcat::circuit::CircuitCat;
use aluxcat::function::FnCat;
use aluxcat::glsl::GlslExt as _;
use image::{GlowCat as _, PictureCat as _, glow, picture, render};

fn main() {
    let morphism = FnCat.picture();
    let rendered = render(|x, y| FnCat.denote(&morphism, (x, y)), 32, 16);
    assert_eq!(rendered, render(picture, 32, 16), "the morphism renders as the function");
    println!("== the checkerboard, inverted inside the disk");
    print!("{rendered}");
    println!("\n== the glow at the center: {}", glow(0.0, 0.0));
    println!("\n== as GLSL");
    println!("{}", CircuitCat.picture().graph().glsl("picture").expect("a region holds no state"));
    println!("{}", CircuitCat.glow().graph().glsl("glow").expect("a shade holds no state"));
}
