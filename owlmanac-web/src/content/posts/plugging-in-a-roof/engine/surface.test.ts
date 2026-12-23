import { describe, expect, it } from "vitest";
import type { Plan } from "@/core/roof/roofs";
import { STEPS, placeOn, placeUnder } from "./surface";

// A roof that's skewed, bulges on one side, and domes.
const surface = Float32Array.from(
  Array.from({ length: (STEPS + 1) ** 2 }, (_, at) => {
    const [u, v] = [Math.floor(at / (STEPS + 1)) / STEPS, (at % (STEPS + 1)) / STEPS];
    return [40 * u + 5 * v, 30 * v - 8 * u * (1 - u) * (1 - v) + 4 * u, 3 * u * (1 - u)];
  }).flat(),
);

describe("the surface", () => {
  it("passes through its own points", () => {
    expect(placeOn(surface, [0, 0])).toEqual([0, 0, 0]);
    expect(placeOn(surface, [1, 1])[0]).toBeCloseTo(45);
    expect(placeOn(surface, [0.5, 1])[2]).toBeCloseTo(0.75);
  });

  it("finds a place again from where it is on plan", () => {
    const places: Plan[] = [
      [0.3, 0.3],
      [0.05, 0.9],
      [0.97, 0.03],
      [0.5, 0.5],
    ];
    for (const place of places) {
      const [x, y] = placeOn(surface, place);
      const found = placeUnder(surface, [x, y], [0.5, 0.5]);
      expect(found[0]).toBeCloseTo(place[0], 3);
      expect(found[1]).toBeCloseTo(place[1], 3);
    }
  });

  it("stays on the roof when asked for somewhere off it", () => {
    const [u, v] = placeUnder(surface, [-30, 15], [0.5, 0.5]);
    expect(u).toBe(0);
    expect(v).toBeGreaterThanOrEqual(0);
    expect(v).toBeLessThanOrEqual(1);
  });
});
