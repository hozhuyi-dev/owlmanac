# a-surface-through-a-few-points: how it's made

- **Data:** the roofs and what they cost, shared by the series: see [core/roof](../../../core/roof/README.md).
- **WASM:** `next-guess-wasm`, shared by the series, into `src/wasm/next-guess/` (generated): `cd owlmanac-web && npm run wasm -- next-guess-wasm`. The Gaussian process is the engine's own; the quadratic is `engine/quadratic.ts`, and the second figure's guess by hand is `engine/nearby.ts`, the engine's formula with the settings fixed.
- **Cover:** random curves drawn by `cover.mjs` with the WASM package, so build that first: `cd owlmanac-web && npm run covers -- a-surface-through-a-few-points`.
- **The numbers in the prose** come from the first figure as it opens (five tests), and from the last (60 sets of tests, seeds 0 to 59, the same on every machine).
