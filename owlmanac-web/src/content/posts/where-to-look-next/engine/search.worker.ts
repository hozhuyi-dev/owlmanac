import { expose } from "comlink";
import type { DepthTest } from "@/core/roof/depth-line";
import { JOINT_PRICE, bestAt, type Cell, type Test } from "@/core/roof/landscape";
import { overBest, type RivalId, type SurfaceId } from "@/core/roof/race";
import { alongDepth, ready, search, steps, type Guess } from "@/core/roof/searches";

/** What a search knew after some tests, and what it did next. */
export type Moment = {
  /** For each of `everyCell`. */
  guesses: Guess[];
  next: Cell;
  /** Whether it would have stopped here instead. */
  settled: boolean;
};

export type Watched = {
  tests: Test[];
  /** One for each number of tests, from the first that were chosen. */
  moments: Moment[];
};

/** How far over the best a search was after each test, and after how many it would have stopped. */
export type Run = { over: number[]; stopped?: number };

const api = {
  /** One search with everything it saw on the way, up to `most` tests. */
  async watch(method: SurfaceId, seed: number, most: number, mostSteel?: number): Promise<Watched> {
    await ready;
    const watched: Watched = { tests: [], moments: [] };
    for (const { test, guesses, settled } of steps(method, seed, { jointPrice: JOINT_PRICE, mostSteel }, true)) {
      if (guesses) watched.moments.push({ guesses, next: { row: test.row, col: test.col }, settled });
      if (watched.tests.length === most) break;
      watched.tests.push(test);
    }
    return watched;
  },

  /** Searches from these seeds by one of the usual ways. */
  async rivalRuns(method: RivalId, seeds: number[], tests: number): Promise<Run[]> {
    await ready;
    const best = bestAt(JOINT_PRICE).cost;
    return seeds.map((seed) => ({ over: overBest(search(method, seed, tests, JOINT_PRICE), best) }));
  },

  /** The same by the engine, or by a rule on its surface. */
  async runs(method: SurfaceId, seeds: number[], tests: number): Promise<Run[]> {
    await ready;
    const best = bestAt(JOINT_PRICE).cost;
    return seeds.map((seed) => {
      const done: Test[] = [];
      let stopped: number | undefined;
      for (const step of steps(method, seed, { jointPrice: JOINT_PRICE })) {
        if (step.settled) stopped ??= done.length;
        done.push(step.test);
        if (done.length === tests) break;
      }
      return { over: overBest(done, best), stopped };
    });
  },

  /** The surface along the depth, at every depth of `LINE`. */
  async along(tests: DepthTest[]): Promise<Guess[]> {
    await ready;
    return alongDepth(tests);
  },
};

export type SearchApi = typeof api;

expose(api);
