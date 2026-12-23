import { expose } from "comlink";
import init, { Search } from "@/wasm/next-guess/next_guess_wasm.js";
import { BAYS, DEPTHS, NEAR, bestAt, cellOf, costAt, type Test } from "@/core/roof/landscape";
import type { MethodId } from "./methods";

const ready = init();

const PARAMETERS = [
  [BAYS[0], BAYS.at(-1)!, 1],
  [DEPTHS[0], DEPTHS.at(-1)!, 0.05],
].flat();

function search(method: MethodId, seed: number, tests: number, jointPrice: number): Test[] {
  const search = new Search(method, PARAMETERS, seed, tests);
  const done: Test[] = [];
  try {
    while (done.length < tests) {
      const design = search.ask();
      if (!design) break;
      const cell = cellOf(design[0], design[1]);
      const cost = costAt(cell, jointPrice);
      search.tell(design, cost);
      done.push({ ...cell, cost });
    }
  } finally {
    search.free();
  }
  return done;
}

/** After each test from the first, how far over the best the cheapest design so far is, as a share. */
function overBest(tests: Test[], best: number): number[] {
  let cheapest = Infinity;
  return tests.map(({ cost = Infinity }) => {
    cheapest = Math.min(cheapest, cost);
    return cheapest / best - 1;
  });
}

const median = (values: number[]) => values.toSorted((a, b) => a - b)[Math.floor(values.length / 2)];

export type Typical = { method: MethodId; tests: number; over: number; found: number };

const api = {
  /** One search by one method: the designs it tested, in order. */
  async run(method: MethodId, seed: number, tests: number, jointPrice: number): Promise<Test[]> {
    await ready;
    return search(method, seed, tests, jointPrice);
  },

  /**
   * How a method does over many random starts: after each number of tests, how far over the best it
   * typically is, and the share of starts that have found it. A grid has no luck in it, only a size,
   * so it's a new grid for each number of tests.
   */
  async typical(method: MethodId, starts: number, tests: number, jointPrice: number): Promise<Typical[]> {
    await ready;
    const best = bestAt(jointPrice).cost;
    const counts = Array.from({ length: tests }, (_, at) => at + 1);
    if (method === "grid") {
      return counts.map((count) => {
        const over = overBest(search(method, 0, count, jointPrice), best).at(-1)!;
        return { method, tests: count, over, found: over <= NEAR ? 1 : 0 };
      });
    }
    const runs = Array.from({ length: starts }, (_, seed) => overBest(search(method, seed, tests, jointPrice), best));
    return counts.map((count) => {
      const over = runs.map((run) => run[count - 1]);
      const found = over.filter((share) => share <= NEAR).length / starts;
      return { method, tests: count, over: median(over), found };
    });
  },
};

export type RivalsApi = typeof api;

expose(api);
