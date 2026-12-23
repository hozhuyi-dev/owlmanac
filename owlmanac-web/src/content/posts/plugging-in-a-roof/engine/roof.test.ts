import { describe, expect, it } from "vitest";
import { forEngine, stepOf } from "./roof";

describe("what the engine hears", () => {
  it("gets a low, a high and a step for each number", () => {
    expect([...forEngine([{ from: 0.4, to: 4 }])]).toEqual([4, 16, 1, 0.4, 4, 0.05]);
  });

  it("steps a narrow range finely", () => {
    expect(stepOf({ from: 0, to: 0.01 })).toBeCloseTo(0.01 / 60);
    expect(stepOf({ from: 0, to: 100 })).toBe(1);
  });
});
