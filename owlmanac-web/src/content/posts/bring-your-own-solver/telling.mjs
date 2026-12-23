// Writes data/telling.json: how far from the best bracket the engine typically is, by how the bracket's code
// says that a design broke a limit. It's the reader's own example (examples/bracket.py), run by the same
// Python. Takes about a minute. Build the WASM package first (npm run wasm).
//
//   node src/content/posts/bring-your-own-solver/telling.mjs
import fs from "node:fs";
import { availableParallelism } from "node:os";
import { Worker, isMainThread, parentPort, workerData } from "node:worker_threads";
import startEngine, { Engine } from "../../../wasm/next-guess/next_guess_wasm.js";
import { startPython } from "./engine/python.ts";

const STARTS = 40;
const TESTS = 60;
/** From SciPy: see check_bracket.py in owlmanac-wasm. */
const BEST = 28.6352;

/** What the engine is told of a test, given its cost, how much of each limit it uses, and how far it's over them in all. */
const WAYS = {
  uses: (cost, uses) => [cost, Float64Array.from(uses)],
  nothing: (cost, _, over) => [over > 0 ? undefined : cost],
  fine: (cost, _, over) => [cost * (1 + over)],
  million: (cost, _, over) => [over > 0 ? 1_000_000 : cost],
};

const read = (path) => fs.readFileSync(new URL(path, import.meta.url));

if (isMainThread) {
  const jobs = Array.from({ length: STARTS }, (_, seed) => Object.keys(WAYS).map((way) => ({ way, seed }))).flat();
  const crew = Math.max(1, availableParallelism() - 4);
  const parts = await Promise.all(
    Array.from({ length: crew }, (_, at) => {
      const worker = new Worker(new URL(import.meta.url), { workerData: jobs.filter((_, job) => job % crew === at) });
      return new Promise((resolve, reject) => worker.once("message", resolve).once("error", reject));
    }),
  );
  const runs = parts.flat();
  const round = (share) => (Number.isFinite(share) ? Number(share.toFixed(4)) : null);
  const ways = Object.keys(WAYS).map((id) => {
    const mine = runs.filter(({ way }) => way === id);
    const each = Array.from({ length: TESTS }, (_, test) => mine.map(({ cheapest }) => cheapest[test] / BEST - 1).sort((a, b) => a - b));
    return {
      id,
      over: each.map((all) => round(all[STARTS / 2])),
      found: each.map((all) => round(all.filter((share) => share <= 0.01).length / STARTS)),
    };
  });
  for (const { id, over, found } of ways) console.log(id.padEnd(8), [19, 39, 59].map((at) => `${over[at]} (${found[at]})`).join("  "));
  fs.writeFileSync(new URL("./data/telling.json", import.meta.url), `${JSON.stringify({ starts: STARTS, ways }).replaceAll('{"id"', '\n{"id"')}\n`);
  console.log("wrote data/telling.json");
} else {
  await startEngine({ module_or_path: read("../../../wasm/next-guess/next_guess_wasm_bg.wasm") });
  const python = await startPython(read("./engine/harness.py").toString());
  const { ranges } = await python.load(read("./examples/bracket.py").toString());
  const search = ({ way, seed }) => {
    const engine = new Engine(Float64Array.from(ranges.flatMap(({ from, to, step }) => [from, to, step])), seed, 2 * ranges.length + 1);
    let best = Infinity;
    const cheapest = Array.from({ length: TESTS }, () => {
      const design = engine.ask();
      const { cost, uses } = python.test(design);
      const over = Object.values(uses).reduce((sum, use) => sum + Math.max(0, use - 1), 0);
      if (!over) best = Math.min(best, cost);
      engine.tell(design, ...WAYS[way](cost, Object.values(uses), over));
      return best;
    });
    engine.free();
    return { way, seed, cheapest };
  };
  parentPort.postMessage(workerData.map(search));
}
