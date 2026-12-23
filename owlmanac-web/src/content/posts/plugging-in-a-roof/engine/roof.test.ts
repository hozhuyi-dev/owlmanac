import { describe, expect, it } from "vitest";
import { ROOFS, forEngine, forSolver, stepOf } from "./roof";

describe("what the solver hears", () => {
  const { roof } = ROOFS[0];
  const middle = (points: number[][]) => [0, 1].map((axis) => (points[0][axis] + 3 * points[1][axis] + 3 * points[2][axis] + points[3][axis]) / 8);

  it("pushes every edge outwards by its bulge", () => {
    const [south, north, west, east] = forSolver({ ...roof, bulges: [2, 2, 2, 2] }).edges.map(middle);
    expect(south[1]).toBeCloseTo(-2);
    expect(north[1]).toBeCloseTo(32);
    expect(west[0]).toBeCloseTo(-2);
    expect(east[0]).toBeCloseTo(42);
  });

  it("puts a height on each of nine pins", () => {
    const { pins } = forSolver(roof);
    expect(pins[0]).toEqual([0, 0, 5]);
    expect(pins[2]).toEqual([1, 0, 0]);
    expect(pins[8]).toEqual([1, 1, 5]);
  });
});

describe("what the engine hears", () => {
  it("gets a low, a high and a step for each number", () => {
    expect([...forEngine([{ from: 0.4, to: 4 }])]).toEqual([4, 16, 1, 0.4, 4, 0.05]);
  });

  it("steps a narrow range finely", () => {
    expect(stepOf({ from: 0, to: 0.01 })).toBeCloseTo(0.01 / 60);
    expect(stepOf({ from: 0, to: 100 })).toBe(1);
  });
});
