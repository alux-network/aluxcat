# aluxcat-gui

`GuiCat` interprets the categorical vocabulary as user interfaces, concat's `Gui` after Tangible Functional Programming: a morphism from `A` to `B` carries the `In` widgets that enter an `A` and the `Out` widgets that show a `B`. A widget is none, a slider, a pair of widgets, or, for a function, the widgets of its argument and its result.

| Morphism | Inputs, outputs |
|---|---|
| `input w`, `output w` | `w`, none; none, `w` |
| `g ∘ f` | `f`'s inputs, `g`'s outputs |
| `f △ g` | either side's inputs, both outputs side by side |
| anything else | none |

`Display` lists the widgets, one per line. Running them is the host's: the morphism only states what to show.

```rust ignore
let ui = GuiCat.compose(GuiCat.output(slider_out("sum", 0, 20)), GuiCat.compose(GuiCat.add(), GuiCat.input(both_sliders)));
ui.to_string();   // in x: slider 0..=10 at 3 / in y: slider 0..=10 at 4 / out sum: slider 0..=20
```
