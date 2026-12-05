# aluxcat-image

Functional images, concat's `graphics`: a region is a `#[cat]` function from a point of the plane to whether the point is in it, and a shade one to a brightness. One source is run to render the image as text and drawn as a circuit to write it as a GLSL function, for a fragment shader to call per pixel.

| Image | Source |
|---|---|
| `disk` | `x * x + y * y < 1.0` |
| `checker` | the parity of `x.floor() + y.floor()` |
| `picture` | `disk(x, y) ^ checker(x, y)` |
| `glow` | `1 - r` inside the unit circle, `0` beyond |

```text
cargo run -p aluxcat-image
```
