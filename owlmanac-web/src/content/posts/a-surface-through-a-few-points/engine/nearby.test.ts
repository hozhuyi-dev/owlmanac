import { expect, test } from "vitest";
import { MEAN, SPEEDS, START, guessAt, tells } from "./nearby";

test("a test tells everything about its own depth, and less the further away", () => {
  expect(tells(0, 1)).toBe(1);
  const further = [0.1, 0.5, 1, 2, 4].map((apart) => tells(apart, 1));
  expect(further).toEqual(further.toSorted((a, b) => b - a));
  expect(tells(-0.5, 1)).toBe(tells(0.5, 1));
  expect(tells(10, 1)).toBeLessThan(0.001);
});

test("the guess meets every test, at any speed", () => {
  for (const { value } of SPEEDS) {
    for (const { depth, cost } of START) expect(guessAt(depth, START, value)).toBeCloseTo(cost, 0);
  }
});

test("far from every test, the guess is what was expected all along", () => {
  expect(guessAt(20, START, 1)).toBeCloseTo(MEAN, 0);
});
