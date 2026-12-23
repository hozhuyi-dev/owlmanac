// Writes data/extra-number.json: how searches with two, three and four numbers do on two of the roofs, from
// many random starts, and what the engine's own stopping rule would have cost the haunt's search. Takes
// about a minute. Build the WASM packages first (npm run wasm).
//
//   node src/content/posts/plugging-in-a-roof/extra-number.mjs
import fs from "node:fs";
import { availableParallelism } from "node:os";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import startEngine, { Engine } from "../../../wasm/next-guess/next_guess_wasm.js";
import { ROOFS, forSolver } from "../../../core/roof/roofs.ts";
import { FIRST, forEngine } from "./engine/roof.ts";
import startSolver, { RoofModel } from "../../../wasm/space-truss/space_truss_wasm.js";

const STARTS = 40;
const TESTS = 60;
const DEPTH = { from: 0.4, to: 4 };
const EXTRA = { from: 0, to: 4 };
const FORMULAS = [
  { numbers: 2, depth: "a", ranges: [DEPTH] },
  { numbers: 3, depth: "a + b*(1-s)", ranges: [DEPTH, EXTRA] },
  { numbers: 4, depth: "a + b*(1-s)^c", ranges: [DEPTH, EXTRA, { from: 0.5, to: 4 }] },
];
const ON = ["canopy", "dome"];

/**
 * The cheapest roof so far after each test, and after how many the engine would have stopped. Like the haunt,
 * it can be told of a first guess before it starts, which isn't counted.
 */
function search({ roof, formula, seed, told }) {
  const { depth, ranges } = FORMULAS[formula];
  const solver = new RoofModel(forSolver({ ...ROOFS.find(({ id }) => id === roof).roof, depth }));
  const engine = new Engine(forEngine(ranges), seed, 2 * (ranges.length + 1) + 1);
  let best = Infinity;
  let stopped;
  const test = (design) => {
    const result = solver.test(design[0], design.slice(1));
    engine.tell(design, result.cost());
    best = Math.min(best, result.cost() ?? Infinity);
    result.free();
    return best;
  };
  if (told) test(Float64Array.of(FIRST.bays, FIRST.a, ...ranges.slice(1).map(() => 0)));
  const cheapest = Array.from({ length: TESTS }, (_, tests) => {
    const design = engine.ask();
    if (engine.settled()) stopped ??= tests;
    return test(design);
  });
  return { cheapest, stopped: stopped ?? TESTS };
}

const wasm = (path) => ({ module_or_path: fs.readFileSync(new URL(path, import.meta.url)) });

if (isMainThread) {
  const jobs = ON.flatMap((roof) => FORMULAS.flatMap((_, formula) => Array.from({ length: STARTS }, (_, seed) => ({ roof, formula, seed }))));
  // The haunt as it opens.
  jobs.push(...Array.from({ length: STARTS }, (_, seed) => ({ roof: "canopy", formula: 1, seed, told: true })));
  const crew = Math.max(1, availableParallelism() - 4);
  const parts = await Promise.all(
    Array.from({ length: crew }, (_, at) => {
      const worker = new Worker(new URL(import.meta.url), { workerData: jobs.filter((_, job) => job % crew === at) });
      return new Promise((resolve, reject) => worker.once("message", resolve).once("error", reject));
    }),
  );
  const runs = parts.flat();
  const out = ON.map((roof) => {
    const here = runs.filter((run) => run.roof === roof && !run.told);
    const best = Math.min(...here.map(({ cheapest }) => cheapest.at(-1)));
    const searches = FORMULAS.map(({ numbers, depth }, formula) => {
      const mine = here.filter((run) => run.formula === formula);
      const after = (test) => mine.map(({ cheapest }) => cheapest[test] / best - 1).sort((a, b) => a - b);
      const each = Array.from({ length: TESTS }, (_, test) => after(test));
      const round = (share) => (Number.isFinite(share) ? Number(share.toFixed(4)) : null);
      return {
        numbers,
        depth,
        over: each.map((all) => round(all[Math.floor(all.length / 2)])),
        found: each.map((all) => round(all.filter((share) => share <= 0.01).length / all.length)),
      };
    });
    return { roof, best: Math.round(best), searches };
  });
  const haunt = runs.filter((run) => run.told);
  const best = Math.min(...haunt.map(({ cheapest }) => cheapest.at(-1)));
  const over = haunt.map(({ cheapest, stopped }) => cheapest[stopped - 1] / best - 1).sort((a, b) => a - b);
  const within = (shares) => shares.filter((share) => share <= 0.01).length / haunt.length;
  const stopping = {
    typically: haunt.map(({ stopped }) => stopped).sort((a, b) => a - b)[STARTS / 2],
    foundByThen: within(over),
    worst: Number(over.at(-1).toFixed(4)),
    foundByTheEnd: within(haunt.map(({ cheapest }) => cheapest.at(-1) / best - 1)),
  };
  console.log("stopping", stopping);
  const file = new URL("./data/extra-number.json", import.meta.url);
  fs.writeFileSync(file, `${JSON.stringify({ starts: STARTS, stopping, roofs: out }).replaceAll(',{"', ',\n{"')}\n`);
  console.log("wrote data/extra-number.json");
} else {
  await Promise.all([startEngine(wasm("../../../wasm/next-guess/next_guess_wasm_bg.wasm")), startSolver(wasm("../../../wasm/space-truss/space_truss_wasm_bg.wasm"))]);
  parentPort.postMessage(workerData.map((job) => ({ ...job, ...search(job) })));
}
