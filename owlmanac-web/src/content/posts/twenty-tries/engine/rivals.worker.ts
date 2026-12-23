import { expose } from "comlink";
import { bestAt, type Test } from "@/core/roof/landscape";
import { overBest, typical, type RivalId, type Typical } from "@/core/roof/race";
import { ready, search } from "@/core/roof/searches";

const api = {
  /** One search by one method: the designs it tested, in order. */
  async run(method: RivalId, seed: number, tests: number, jointPrice: number): Promise<Test[]> {
    await ready;
    return search(method, seed, tests, jointPrice);
  },

  /**
   * How a method does over many random starts. A grid has no luck in it, only a size, so it's a new
   * grid for each number of tests.
   */
  async typical(method: RivalId, starts: number, tests: number, jointPrice: number): Promise<Typical[]> {
    await ready;
    const best = bestAt(jointPrice).cost;
    const run = (seed: number, count: number) => overBest(search(method, seed, count, jointPrice), best);
    if (method !== "grid") return typical(method, Array.from({ length: starts }, (_, seed) => run(seed, tests)));
    return typical(method, [Array.from({ length: tests }, (_, at) => run(0, at + 1).at(-1)!)]);
  },
};

export type RivalsApi = typeof api;

expose(api);
