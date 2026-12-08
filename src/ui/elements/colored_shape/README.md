# ColoredShape

A liftable, generic colored shape element (`ColoredShape<S>`).

Configured entirely through `ColoredShapeOptions` (`color`, `shape`, `draggable`)
injected at construction time; no app-specific colors, assets, or palettes are
referenced internally.

## Usage

```rust
let shape = ColoredShape::<State>::new(ColoredShapeOptions {
    color: 9,
    shape: '▲',
    draggable: true,
});
```
