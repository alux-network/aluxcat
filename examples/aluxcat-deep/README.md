# aluxcat-deep

A small neural network, after concat's `Deep`: two layers stated as `#[cat]` functions over arrays, an affine map through ReLU (`affRelu`) and an affine readout (`affine`), composed as `lr2`. Its squared error is differentiated in reverse mode and descended with `aluxcat-ad`'s `chase_l`, fitting `y = |x₀ − x₁|`, which no single affine map can.

Run it with `cargo run -p aluxcat-deep`: the loss falls from about 15 to about 1e-4 in 2000 steps.
