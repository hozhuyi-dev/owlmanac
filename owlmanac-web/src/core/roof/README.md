# The roof

What every roof of the series "The next best guess" costs: 40 × 30 m, by its number of bays and its depth. Worked out beforehand by `space-truss`, with one command that writes both files:

`cd owlmanac-wasm && cargo run --release -p space-truss --bin landscape -- ../owlmanac-web/src/core/roof/data`

- `data/landscape.json` holds steel and joints, not costs: `landscape.ts` sets the prices, so a figure (or its reader) can move the best roof by changing what a joint costs.
- `roofs.ts` is for roofs of any shape instead: what can be set about one, the ready-made ones, and how `space-truss-wasm` wants them.
- `race.ts` names the ways of searching and scores them, for the page; `searches.ts` runs them, and the engine's surface, for workers only, as it loads the WASM (`src/wasm/next-guess`).
- `depth-line.ts` is the roof with 7 bays and only its depth to choose, for the charts with one number.
- `data/trusses.json` holds the solver's own nodes and members, to draw any of the roofs.
