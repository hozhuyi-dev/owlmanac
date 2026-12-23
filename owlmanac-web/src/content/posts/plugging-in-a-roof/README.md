# plugging-in-a-roof: how it's made

- **WASM:** two packages that know nothing of each other, joined in `engine/roof.worker.ts`. `space-truss-wasm` into this post's `wasm/`, and `next-guess-wasm`, shared by the series, into `src/wasm/next-guess/` (both generated): `cd owlmanac-web && npm run wasm -- space-truss-wasm next-guess-wasm`.
- **Data:** `data/extra-number.json`, searches with two to four numbers on two of the roofs, and what stopping early would cost. Written by this post's own roofs, engine and solver, in about a minute, once the WASM is built: `cd owlmanac-web && node src/content/posts/plugging-in-a-roof/extra-number.mjs`.
- **Cover:** the wave roof as the solver sized it, drawn by `cover.mjs`: `cd owlmanac-web && npm run covers -- plugging-in-a-roof`.
- **The numbers in the prose** come from the haunt as it opens (seed 0), from `data/extra-number.json` (`stopping` is the haunt's own search from 40 starts), and for "Things to try" from the best of three searches of 60 tests each.

## The haunt

- What the reader decides and what the engine tunes never share a panel: five tabs under "You set", in the text's colour, and a last one under "Engine tunes", in the accent colour, as are its sliders and "Design it". The accent means the engine, and nothing else.
- The drawing is always above the controls, and takes the height they leave on the screen (`.view` in `figures/Studio.vue`). The layout is the same at every width.
- `engine/use-studio.ts` is its state: the roof, the truss on show, and the search. Changing the roof, prices or ranges ends a search; changing only the truss doesn't, as it's still the same problem.
- The reader's own truss is the first thing the engine is told, so a search can't end with something worse.
- It always runs 60 tests, whatever the engine's stopping rule says: tests here are nearly free, and stopping early left one search in three over 1% off.
- `engine/scene.ts` is all of three.js, and draws only when something changes. Handles are HTML buttons laid over it (`figures/RoofScene.vue`), so a thumb on one drags it while a thumb beside it still scrolls the page, and the arrow keys work. Every handle also has sliders below.
- Nearly 10,000 random roofs and formulas, folded and self-crossing ones included, neither crashed the solver nor took it over a second.
