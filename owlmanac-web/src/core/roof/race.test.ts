import { expect, it } from "vitest";
import { overBest, typical } from "./race";

const costs = (...each: (number | undefined)[]) => each.map((cost) => ({ row: 0, col: 0, cost }));

it("measures the cheapest so far against the best, once something can be built", () => {
  const over = overBest(costs(undefined, 150, 200, 100), 100);
  expect(over).toEqual([Infinity, 0.5, 0.5, 0]);
});

it("sums up many searches after each test", () => {
  const runs = [[0.5, 0.005], [0.3, 0.2], [0.4, 0.01]];
  expect(typical("walk", runs)).toEqual([
    { method: "walk", tests: 1, over: 0.4, found: 0 },
    { method: "walk", tests: 2, over: 0.01, found: 2 / 3 },
  ]);
});
