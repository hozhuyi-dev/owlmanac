# twenty-tries: how it's made

- **Data:** the landscape, `data/landscape.json`, and the nodes and members to draw, `data/trusses.json`, both from `space-truss`'s `landscape` binary: `cd owlmanac-wasm && cargo run --release -p space-truss --bin landscape -- ../owlmanac-web/src/content/posts/twenty-tries/data`. The landscape holds steel and joints, not costs: `engine/landscape.ts` sets the prices, so each round of the game can hide a different best roof. The roof drawn is the solver's own truss, never a sketch of it: near a column its grid bends, because the nearest lower node moves onto the column.
- **WASM:** `next-guess-wasm`, into `wasm/` (generated): `cd owlmanac-web && npm run wasm -- next-guess-wasm`.
- **Cover:** twenty roofs drawn by `cover.mjs`, none near the best in any round, so the cover never gives the game away: `cd owlmanac-web && npm run covers -- twenty-tries`.
- **The numbers in the prose** come from the second figure (200 starts, seeds 0 to 199, the same on every machine).
