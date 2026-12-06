//! A network of two layers: affine maps with `relu` between them, as concat's `Deep` states them.

use aluxcat_category::cat;

/// Every parameter of the network: the hidden layer's weights and biases, 3 units over 2 inputs,
/// then the output unit's weights and bias.
pub type Params = (([[f64; 2]; 3], [f64; 3]), ([f64; 3], f64));

/// `relu`: the input where it is positive, else 0.
#[cat]
pub fn relu(x: f64) -> f64 {
    if x < 0.0 { 0.0 } else { x }
}

/// `affine`: each hidden unit's weighted sum of the inputs plus its bias, before `relu`.
#[cat]
pub fn preact(layer: ([[f64; 2]; 3], [f64; 3]), x: [f64; 2]) -> [f64; 3] {
    let w = layer.0;
    let b = layer.1;
    std::array::from_fn(|i| w[i][0] * x[0] + w[i][1] * x[1] + b[i])
}

/// `affRelu`: each unit's preactivation through `relu`.
#[cat]
pub fn hidden(layer: ([[f64; 2]; 3], [f64; 3]), x: [f64; 2]) -> [f64; 3] {
    let z: [f64; 3] = preact(layer, x);
    std::array::from_fn(|i| relu(z[i]))
}

/// `affine`: the weighted sum of the hidden units plus the bias.
#[cat]
pub fn readout(layer: ([f64; 3], f64), h: [f64; 3]) -> f64 {
    let w = layer.0;
    let b = layer.1;
    w[0] * h[0] + w[1] * h[1] + w[2] * h[2] + b
}

/// `lr2`: the network.
#[cat]
pub fn predict(p: (([[f64; 2]; 3], [f64; 3]), ([f64; 3], f64)), x: [f64; 2]) -> f64 {
    let h: [f64; 3] = hidden(p.0, x);
    readout(p.1, h)
}

/// `errSqr`: how far the network misses one sample, squared.
#[cat]
pub fn err_sqr(p: (([[f64; 2]; 3], [f64; 3]), ([f64; 3], f64)), x: [f64; 2], y: f64) -> f64 {
    let e = predict(p, x) - y;
    e * e
}
