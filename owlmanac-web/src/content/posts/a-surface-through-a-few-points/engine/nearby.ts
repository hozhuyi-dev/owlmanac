// Guessing one depth from the tests near it, by hand: what the engine's Gaussian process does (gaussian.rs),
// with its settings chosen by the reader instead of learnt.
import { tested, type DepthTest } from "@/core/roof/depth-line";
import { leastSquares } from "./quadratic";

/** The post's five tests along the depth. */
export const START = [1, 1.75, 2.5, 3.25, 4].map(tested);
/** What's expected before any test: about this much, give or take. */
export const [MEAN, SPREAD] = [94_000, 10_000];
/** How fast the cost can change: over how many metres (the length scale). */
export const SPEEDS = [
  { value: 0.25, name: "Fast" },
  { value: 1, name: "Medium" },
  { value: 3, name: "Slow" },
];

/** How much a test tells us about a depth this many metres away: 1 is everything, 0 nothing. */
export function tells(apart: number, length: number): number {
  const r = (Math.sqrt(5) * Math.abs(apart)) / length;
  return (1 + r + (r * r) / 3) * Math.exp(-r);
}

/** What a depth probably costs, given the tests. Far from all of them, that's what's expected before any. */
export function guessAt(depth: number, tests: DepthTest[], length: number): number {
  const pulls = leastSquares(
    tests.map((a) => tests.map((b) => tells(a.depth - b.depth, length))),
    tests.map((test) => test.cost - MEAN),
  );
  return MEAN + tests.reduce((sum, test, at) => sum + pulls[at] * tells(depth - test.depth, length), 0);
}
