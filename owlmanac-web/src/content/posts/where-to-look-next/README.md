# where-to-look-next: how it's made

- **Data:** the roofs and what they cost, shared by the series: see [core/roof](../../../core/roof/README.md). `data/` holds the two harder races, too slow for a browser, from `next-guess`'s race with 200 (halved for the roof) and 100 starts; each takes under a minute:
  - `cd owlmanac-wasm && cargo run --release -p next-guess --example race -- 200 "extra depth" ../owlmanac-web/src/content/posts/where-to-look-next/data/four-numbers.json`
  - `cd owlmanac-wasm && cargo run --release -p next-guess --example race -- 100 bracket ../owlmanac-web/src/content/posts/where-to-look-next/data/bracket.json`
- **WASM:** `next-guess-wasm`, shared by the series, into `src/wasm/next-guess/` (generated): `cd owlmanac-web && npm run wasm -- next-guess-wasm`.
- **Cover:** what a test is worth on a made-up landscape, drawn by `cover.mjs` with the WASM package, so build that first: `cd owlmanac-web && npm run covers -- where-to-look-next`.
- **The numbers in the prose** come from the figures as they open (seed 0; with a limit, seed 6), from 60 searches by our engine and each rule and 200 by each usual method (seeds from 0, the same on every machine), and from `data/`.
