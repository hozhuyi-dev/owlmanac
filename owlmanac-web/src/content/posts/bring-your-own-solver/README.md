# bring-your-own-solver: how it's made

- **WASM:** the series' two shared packages, both generated: `next-guess-wasm` (the engine) and `space-truss-wasm` (the Roof example): `cd owlmanac-web && npm run wasm -- next-guess-wasm space-truss-wasm`.
- **Python:** the `pyodide` package, pinned. Its loader is bundled, and Python itself (6.2 MB) comes from jsDelivr at the same version, once a reader presses the button. Tests and `telling.mjs` run the package's own copy in Node.
- **Data:** `data/telling.json`, searches for the best bracket by what its code returns when a limit is broken. It runs `examples/bracket.py` itself, and takes about a minute: `cd owlmanac-web && node src/content/posts/bring-your-own-solver/telling.mjs`.
- **Cover:** the costs of a search for the best canopy as a cable, drawn by `cover.mjs` once the WASM is built: `cd owlmanac-web && npm run covers -- bring-your-own-solver`.
- **The numbers in the prose** come from the haunt (always seed 0, so the same code gets the same search) and from `data/`. `engine/python.test.ts` checks the examples' best against an answer worked out separately: by hand (can), by trying everything (bakery) and with SciPy (bracket).

## The haunt

- `examples/*.py` are what the editor opens on. Their lines stay short, as the editor wraps at about 33 characters on a phone.
- `engine/harness.py` reads the reader's code and turns whatever goes wrong into a sentence and a line number. `engine/python.ts` starts Python with it, in a browser or in Node. `engine/python.worker.ts` puts it beside the engine.
- **Stop always works.** The search gets half a second to finish its test, then the worker is killed, as the reader's code may never return. The next run starts Python again, from the browser's cache.
- **The reader pays for tests 20 at a time,** and the engine only says whether it's sure. It was wrong about that on the canopy, so it never stops by itself.
- What a reader writes is kept in their browser (`localStorage`), one version for each example. Code never comes from a link, so nobody can be sent somebody else's code to run.
