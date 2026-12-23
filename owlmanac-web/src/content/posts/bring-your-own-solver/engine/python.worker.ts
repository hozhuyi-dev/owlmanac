import { expose } from "comlink";
import { version } from "pyodide";
import { ROOFS, forSolver } from "@/core/roof/roofs";
import startEngine, { Engine } from "@/wasm/next-guess/next_guess_wasm.js";
import startRoofs, { RoofModel } from "@/wasm/space-truss/space_truss_wasm.js";
import harness from "./harness.py?raw";
import { startPython, type Opened, type Outcome, type Problem, type Python, type SolveRoof } from "./python";

// The engine beside the reader's Python. Python itself is a few megabytes, so it comes from the CDN it's
// published on, as it does for the site's notebooks, and only once somebody presses the button.
const CDN = `https://cdn.jsdelivr.net/pyodide/v${version}/full/`;

/** One test of a search. `settled` is whether the engine thinks this one is hardly worth it. */
export type SearchStep = { design: number[]; outcome: Outcome; settled: boolean };

/** How a run of tests ended: `all` is that there's no design left to test. */
export type Ended = { all: boolean } | (Problem & { design: number[] });

let starting: Promise<Python> | undefined;
let search: { python: Python; engine: Engine } | undefined;

async function start(): Promise<Python> {
  const [python] = await Promise.all([startPython(harness, CDN), startEngine()]);
  return python;
}

const solveRoof: SolveRoof = (name, bays, depth, letters) => {
  const answer = () => {
    const ready = ROOFS.find(({ id }) => id === name);
    if (!ready) return { problem: `there's no roof called ${name}, only ${ROOFS.map(({ id }) => id).join(", ")}` };
    const model = new RoofModel(forSolver({ ...ready.roof, depth }));
    try {
      const values: Record<string, number> = JSON.parse(letters);
      const missing = [...model.letters()].find((letter) => !Number.isFinite(values[letter]));
      if (missing) return { problem: `the depth needs a value for ${missing}` };
      const tested = model.test(bays, Float64Array.from(model.letters(), (letter) => values[letter]));
      const found = tested.cost() === undefined ? null : { steel: tested.steel(), joints: tested.joints(), sag: tested.sag() };
      tested.free();
      return found;
    } finally {
      model.free();
    }
  };
  try {
    return JSON.stringify(answer());
  } catch (error) {
    return JSON.stringify({ problem: error instanceof Error ? error.message : String(error) });
  }
};

const api = {
  /** Reads the reader's code and starts a new search. */
  async open(source: string, seed: number): Promise<Opened> {
    search?.engine.free();
    search = undefined;
    starting ??= start();
    const python = await starting.catch((error) => {
      starting = undefined;
      throw error;
    });
    if (/\broofs\b/.test(source)) {
      await startRoofs();
      python.offerRoofs(solveRoof);
    }
    const loaded = await python.load(source);
    if ("problem" in loaded) return loaded;
    const each = loaded.ranges.flatMap(({ from, to, step }) => [from, to, step]);
    search = { python, engine: new Engine(Float64Array.from(each), seed, 2 * loaded.ranges.length + 1) };
    return loaded;
  },

  /** Up to `most` more tests of the search that's open. `report` hears of each, and answers whether to go on. */
  async run(most: number, report: (step: SearchStep) => Promise<boolean>): Promise<Ended> {
    const { python, engine } = search!;
    for (let tests = 0; tests < most; tests++) {
      const design = engine.ask();
      if (!design) return { all: true };
      const settled = engine.settled();
      const outcome = python.test(design);
      if ("problem" in outcome) return { ...outcome, design: [...design] };
      engine.tell(design, outcome.cost, Float64Array.from(Object.values(outcome.uses ?? {})));
      if (!(await report({ design: [...design], outcome, settled }))) break;
    }
    return { all: false };
  },
};

export type PythonApi = typeof api;

expose(api);
