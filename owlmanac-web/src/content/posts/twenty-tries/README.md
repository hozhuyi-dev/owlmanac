# twenty-tries: how it's made

- **Data:** the roofs and what they cost, shared by the series: see [core/roof](../../../core/roof/README.md). The roof drawn is the solver's own truss, never a sketch of it: near a column its grid bends, because the nearest lower node moves onto the column.
- **WASM:** `next-guess-wasm`, shared by the series, into `src/wasm/next-guess/` (generated): `cd owlmanac-web && npm run wasm -- next-guess-wasm`.
- **Cover:** twenty roofs drawn by `cover.mjs`, none near the best at any price of a joint, so the cover never gives the game away: `cd owlmanac-web && npm run covers -- twenty-tries`.
- **The numbers in the prose** come from the second figure (200 starts, seeds 0 to 199, the same on every machine).
