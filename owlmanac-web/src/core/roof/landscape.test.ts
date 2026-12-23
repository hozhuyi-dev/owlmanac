import { describe, expect, it } from "vitest";
import { costColour } from "./bands";
import { BAYS, DEPTHS, JOINT_PRICE, bestAt, cellOf, cheapest, costAt, everyCell, testsToBest } from "./landscape";

describe("the roof's landscape", () => {
  it("finds the cell of a design, whatever the rounding", () => {
    for (const cell of everyCell) expect(cellOf(BAYS[cell.row], DEPTHS[cell.col])).toEqual(cell);
  });

  it("has a different best roof when joints cost more", () => {
    const [usual, dear] = [JOINT_PRICE, 4 * JOINT_PRICE].map(bestAt);
    expect([BAYS[usual.row], DEPTHS[usual.col]]).toEqual([7, 2.8]);
    expect(BAYS[dear.row]).toBeLessThan(BAYS[usual.row]);
  });

  it("gives no cost for a roof that can't be built", () => {
    expect(costAt({ row: 0, col: 0 }, JOINT_PRICE)).toBeUndefined();
    expect(cheapest([{ row: 0, col: 0 }])).toBeUndefined();
  });

  it("counts the tests until one is within 1% of the best", () => {
    const tests = [{ cost: 120 }, {}, { cost: 101 }, { cost: 100 }].map((test) => ({ row: 0, col: 0, ...test }));
    expect(testsToBest(tests, 100)).toBe(3);
    expect(testsToBest(tests.slice(0, 2), 100)).toBeUndefined();
  });

  it("colours the cheapest strongest", () => {
    expect(costColour(100, 100)).toContain("100%");
    expect(costColour(500, 100)).toContain(" 5%");
  });
});
