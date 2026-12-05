//! Images as functions of a point of the plane, concat's `graphics`: a region answers whether the point is in it,
//! a shade how bright it is there.

use aluxcat::cat;

/// The unit disk.
#[cat]
pub fn disk(x: f64, y: f64) -> bool {
    x * x + y * y < 1.0
}

/// A checkerboard of unit squares, by the parity of the square's corner.
// Whole numbers and their halves are exact in floating point.
#[allow(clippy::float_cmp)]
#[cat]
pub fn checker(x: f64, y: f64) -> bool {
    let half: f64 = (x.floor() + y.floor()) * 0.5;
    half == half.floor()
}

/// The checkerboard, inverted inside the disk.
#[cat]
pub fn picture(x: f64, y: f64) -> bool {
    disk(x, y) ^ checker(x, y)
}

/// Brightness falling from 1 at the center to 0 at the unit circle, and 0 beyond.
#[cat]
pub fn glow(x: f64, y: f64) -> f64 {
    let r: f64 = (x * x + y * y).sqrt();
    if r < 1.0 { 1.0 - r } else { 0.0 }
}

/// The plain region over a grid of `columns × rows` points spanning `[-2, 2]²`, one character per point.
pub fn render(region: impl Fn(f64, f64) -> bool, columns: u32, rows: u32) -> String {
    let coordinate = |k: u32, n: u32| -2.0 + 4.0 * (f64::from(k) + 0.5) / f64::from(n);
    (0..rows)
        .map(|j| {
            let line: String = (0..columns)
                .map(|i| if region(coordinate(i, columns), -coordinate(j, rows)) { '#' } else { '.' })
                .collect();
            line + "\n"
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use aluxcat::category::Denote as _;
    use aluxcat::circuit::CircuitCat;
    use aluxcat::function::FnCat;
    use aluxcat::glsl::GlslExt as _;

    #[test]
    fn the_morphisms_render_as_the_functions() {
        let morphism = FnCat.picture();
        let converted = render(|x, y| FnCat.denote(&morphism, (x, y)), 16, 8);
        assert_eq!(converted, render(picture, 16, 8));
        assert_eq!(converted.lines().next(), Some("....####....####"));
    }

    #[test]
    fn the_glow_is_brightest_at_the_center() {
        let shade = FnCat.glow();
        assert!((FnCat.denote(&shade, (0.0, 0.0)) - 1.0).abs() < 1e-12);
        assert!(FnCat.denote(&shade, (0.6, 0.8)).abs() < 1e-12);
        assert!((FnCat.denote(&shade, (0.3, 0.4)) - glow(0.3, 0.4)).abs() < 1e-12);
    }

    #[test]
    fn a_region_is_a_glsl_function() {
        let shader = CircuitCat.picture().graph().glsl("picture").unwrap();
        assert!(shader.starts_with("void picture(in float i0, in float i1, out bool o0)"), "{shader}");
        assert!(shader.contains("floor("), "{shader}");
    }
}
