import { NEAR, type Test } from "./landscape";

// Ways to search for the best roof, and how to score them. What runs them is `searches.ts`, in a worker.

export type RivalId = "grid" | "random" | "genetic" | "walk";
/** Those that go by the engine's surface: the engine, and two simpler rules. */
export type SurfaceId = "engine" | "cheapest" | "doubt";
export type MethodId = RivalId | SurfaceId;

/** The usual ways. */
export const RIVALS: { id: RivalId; name: string }[] = [
  { id: "grid", name: "Grid" },
  { id: "random", name: "Random" },
  { id: "genetic", name: "Genetic" },
  { id: "walk", name: "One at a time" },
];

/** How many tests the engine only spreads out, before its surface has a say: two for each number, and one more. */
export const SPREAD_OUT = 5;

/** After each test from the first, how far over the best the cheapest design so far is, as a share. */
export function overBest(tests: Test[], best: number): number[] {
  let cheapest = Infinity;
  return tests.map(({ cost = Infinity }) => {
    cheapest = Math.min(cheapest, cost);
    return cheapest / best - 1;
  });
}

export const median = (values: number[]) => values.toSorted((a, b) => a - b)[Math.floor(values.length / 2)];

/** How a method is doing after this many tests: how far over the best it typically is, and the share of searches there. */
export type Typical = { method: MethodId; tests: number; over: number; found: number };

/** Sums up many searches by one method, each as `overBest` gives it. */
export function typical(method: MethodId, runs: number[][]): Typical[] {
  return runs[0].map((_, at) => {
    const over = runs.map((run) => run[at]);
    const found = over.filter((share) => share <= NEAR).length / runs.length;
    return { method, tests: at + 1, over: median(over), found };
  });
}
